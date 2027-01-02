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

using Android.Media;
using Common;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Threading;
using System.Threading.Tasks;
using YoutubeExplode;
using YoutubeExplode.Videos.Streams;

namespace Seeker.Player
{
    /// <summary>YouTube gives the start of songs but not the rest. It does this to apps it does not know, for a while and to most songs at once.</summary>
    internal sealed class StreamRefusedException : Exception
    {
        public StreamRefusedException() : base("YouTube refused the sound") { }
    }

    /// <summary>Finds the sound of a YouTube song and feeds it to the player.</summary>
    internal static class StreamAudio
    {
        public static readonly YoutubeClient Youtube = new YoutubeClient(new HttpClient(new SoundOnly { InnerHandler = new SocketsHttpHandler() }));
        static readonly HttpClient http = new HttpClient(new SocketsHttpHandler()) { Timeout = TimeSpan.FromSeconds(30) };

        static readonly TimeSpan Lasts = TimeSpan.FromHours(4); // YouTube's addresses stop working after about six
        static readonly Dictionary<string, (Task<IStreamInfo> Audio, DateTime Since)> found = new Dictionary<string, (Task<IStreamInfo>, DateTime)>();

        /// <summary>Where a song's sound is. Remembered for a while, so asking early makes the song start sooner later.</summary>
        public static Task<IStreamInfo> Find(string id)
        {
            lock (found)
            {
                foreach (string old in found.Where(f => f.Value.Audio.IsFaulted || DateTime.UtcNow - f.Value.Since > Lasts).Select(f => f.Key).ToList()) { found.Remove(old); }
                if (found.TryGetValue(id, out var known)) { return known.Audio; }
                // off the main thread: Android's HTTP handler connects on the calling thread
                var audio = Task.Run(async () => Best(await Youtube.Videos.Streams.GetManifestAsync(id)));
                found[id] = (audio, DateTime.UtcNow);
                return audio;
            }
        }

        /// <summary>For an address that turned out not to work.</summary>
        public static void Forget(string id) { if (id != null) { lock (found) { found.Remove(id); } } }

        // AAC in MP4 plays on every Android version; opus in WebM only when no MP4 stream is offered
        static IStreamInfo Best(StreamManifest manifest) =>
            manifest.GetAudioOnlyStreams()
                .OrderByDescending(s => s.Container == Container.Mp4)
                .ThenByDescending(s => s.Bitrate.BitsPerSecond)
                .First();

        static async Task<byte[]> Range(string url, long from, long to, CancellationToken token)
        {
            using var request = new HttpRequestMessage(HttpMethod.Get, url);
            request.Headers.Range = new RangeHeaderValue(from, to);
            using var response = await http.SendAsync(request, token);
            if (!response.IsSuccessStatusCode) { throw new InvalidOperationException("YouTube answered " + (int)response.StatusCode); }
            return await response.Content.ReadAsByteArrayAsync(token);
        }

        /// <summary>
        /// The library checks the end of every stream of a video before it returns, and starts over six times when one is refused.
        /// Only the sound is used here, so the pictures count as missing without asking YouTube, a refused spare format is left
        /// out, and a refusal of the sound itself ends the search: asking again gets the same answer.
        /// </summary>
        sealed class SoundOnly : DelegatingHandler
        {
            protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken token)
            {
                string url = Uri.UnescapeDataString(request.RequestUri.Query);
                bool media = request.RequestUri.AbsolutePath == "/videoplayback";
                if (media && url.Contains("mime=video/")) { return Missing(request); }
                var response = await base.SendAsync(request, token);
                if (!media || response.StatusCode != HttpStatusCode.Forbidden) { return response; }
                response.Dispose();
                return url.Contains("mime=audio/mp4") ? throw new StreamRefusedException() : Missing(request);
            }

            static HttpResponseMessage Missing(HttpRequestMessage request) => new HttpResponseMessage(HttpStatusCode.NotFound) { RequestMessage = request };
        }

        /// <summary>A song for <see cref="MediaPlayer"/>, which would ask for the whole file at once on its own.</summary>
        public sealed class Source : MediaDataSource
        {
            readonly RangeReader reader;

            public Source(IStreamInfo audio)
            {
                Size = audio.Size.Bytes;
                reader = new RangeReader(Size, (from, to, token) => Range(audio.Url, from, to, token));
            }

            public override long Size { get; }
            public bool Failed => reader.Failed;
            public override int ReadAt(long position, byte[] buffer, int offset, int size) => reader.Read(position, buffer, offset, size);

            /// <summary>Call before releasing the player: it waits for a read in progress, on the main thread.</summary>
            public void Stop() => reader.Stop();
            public override void Close() => reader.Stop();
        }
    }
}
