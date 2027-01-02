/*
 * Copyright (c) 2027 Symfona contributors
 *
 * This file is part of Symfona
 *
 * Symfona is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * Symfona is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with Symfona. If not, see <http://www.gnu.org/licenses/>.
 */

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;

namespace Common
{
    /// <summary>
    /// Reads a remote file piece by piece, a few pieces ahead of the reader. YouTube sends a song asked for in one go only as
    /// fast as it plays, which makes it start seconds late; pieces arrive at full speed.
    /// </summary>
    public sealed class RangeReader
    {
        public const int Piece = 128 * 1024; // 8 seconds of sound at 128 kbps
        const int Ahead = 4;
        const int Attempts = 6; // about 15 seconds without a connection, less than what is already read ahead

        readonly long length;
        readonly Func<long, long, CancellationToken, Task<byte[]>> fetch;
        readonly Dictionary<long, Task<byte[]>> pieces = new Dictionary<long, Task<byte[]>>();
        readonly CancellationTokenSource stop = new CancellationTokenSource();

        /// <param name="fetch">Returns the bytes from the first to the second position, both included. An <see cref="InvalidOperationException"/> means the server refused.</param>
        public RangeReader(long length, Func<long, long, CancellationToken, Task<byte[]>> fetch)
        {
            this.length = length;
            this.fetch = fetch;
        }

        /// <summary>A piece could not be had, so the file ended early for the reader.</summary>
        public bool Failed { get; private set; }

        /// <summary>Lets a waiting <see cref="Read"/> return at once; nothing can be read after this.</summary>
        public void Stop() => stop.Cancel();

        /// <summary>Waits for the bytes at a position. Returns how many were copied, or -1 at the end, after a failure or once stopped.</summary>
        public int Read(long position, byte[] buffer, int offset, int count)
        {
            if (count <= 0) { return 0; }
            if (position < 0 || position >= length) { return -1; }
            long index = position / Piece;
            byte[] piece;
            try
            {
                var wanted = Get(index);
                wanted.Wait(stop.Token);
                piece = wanted.Result;
            }
            catch (Exception)
            {
                if (!stop.IsCancellationRequested) { Failed = true; }
                lock (pieces) { pieces.Remove(index); } // asked for again after a seek
                return -1;
            }
            lock (pieces)
            {
                foreach (long old in pieces.Keys.Where(k => k < index - 1 || k > index + Ahead).ToList()) { pieces.Remove(old); }
            }
            for (int i = 1; i <= Ahead && (index + i) * Piece < length; i++) { _ = Get(index + i); }
            int from = (int)(position - index * Piece);
            int copied = Math.Min(count, piece.Length - from);
            Array.Copy(piece, from, buffer, offset, copied);
            return copied;
        }

        Task<byte[]> Get(long index)
        {
            lock (pieces)
            {
                return pieces.TryGetValue(index, out var known) ? known : pieces[index] = Task.Run(() => Fetch(index));
            }
        }

        async Task<byte[]> Fetch(long index)
        {
            long from = index * Piece, to = Math.Min(from + Piece, length) - 1;
            for (int attempt = 1; ; attempt++)
            {
                try
                {
                    var bytes = await fetch(from, to, stop.Token);
                    return bytes.Length == to - from + 1 ? bytes : throw new IOException("got " + bytes.Length + " bytes of " + (to - from + 1));
                }
                // a server that answers with a refusal gets one more try, a lost connection gets time to come back
                catch (Exception ex) when (!stop.IsCancellationRequested && attempt < (ex is InvalidOperationException ? 2 : Attempts))
                {
                    await Task.Delay(250 << attempt, stop.Token);
                }
            }
        }
    }
}
