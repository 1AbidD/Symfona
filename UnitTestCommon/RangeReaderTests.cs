// Copyright (c) 2027 Symfona contributors
using System;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using Common;
using NUnit.Framework;

namespace UnitTestCommon
{
    [TestFixture]
    public class RangeReaderTests
    {
        static readonly byte[] file = Enumerable.Range(0, RangeReader.Piece * 9 + 777).Select(i => (byte)(i * 31 >> 3)).ToArray();

        static Task<byte[]> Slice(long from, long to) => Task.FromResult(file[(int)from..((int)to + 1)]);

        [Test]
        public void ReadsWholeFileAskingForEachPieceOnce()
        {
            int asked = 0;
            var reader = new RangeReader(file.Length, (from, to, _) => { Interlocked.Increment(ref asked); return Slice(from, to); });
            var got = new MemoryStream();
            var buffer = new byte[50_000];
            for (int n; (n = reader.Read(got.Position, buffer, 0, buffer.Length)) > 0;) { got.Write(buffer, 0, n); }
            Assert.That(got.ToArray(), Is.EqualTo(file));
            Assert.That(asked, Is.EqualTo(10));
            Assert.That(reader.Failed, Is.False);
        }

        [Test]
        public void JumpsForwardAndBack()
        {
            var reader = new RangeReader(file.Length, (from, to, _) => Slice(from, to));
            var buffer = new byte[100];
            foreach (int at in new[] { 0, file.Length - 100, 5, RangeReader.Piece * 4 + 9 })
            {
                Assert.That(reader.Read(at, buffer, 0, 100), Is.EqualTo(100));
                Assert.That(buffer, Is.EqualTo(file[at..(at + 100)]));
            }
        }

        [Test]
        public void LostConnectionIsTriedAgain()
        {
            int asked = 0;
            var reader = new RangeReader(100, (from, to, _) => Interlocked.Increment(ref asked) == 1 ? throw new HttpRequestException("lost") : Slice(from, to));
            Assert.That(reader.Read(0, new byte[100], 0, 100), Is.EqualTo(100));
            Assert.That(reader.Failed, Is.False);
        }

        [Test]
        public void RefusalEndsTheFileAndSaysSo()
        {
            int asked = 0;
            var reader = new RangeReader(100, (_, _, _) => { asked++; throw new InvalidOperationException("403"); });
            Assert.That(reader.Read(0, new byte[100], 0, 100), Is.EqualTo(-1));
            Assert.That(reader.Failed, Is.True);
            Assert.That(asked, Is.EqualTo(2));
        }

        [Test, CancelAfter(5000)]
        public void StopFreesAWaitingReader()
        {
            var reader = new RangeReader(100, (_, _, _) => new TaskCompletionSource<byte[]>().Task);
            var waiting = Task.Run(() => reader.Read(0, new byte[100], 0, 100));
            Thread.Sleep(100);
            Assert.That(waiting.IsCompleted, Is.False);
            reader.Stop();
            Assert.That(waiting.Wait(2000), Is.True);
            Assert.That(waiting.Result, Is.EqualTo(-1));
            Assert.That(reader.Failed, Is.False);
        }
    }
}
