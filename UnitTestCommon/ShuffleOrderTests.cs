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
using System.Linq;
using Common;
using NUnit.Framework;

namespace UnitTestCommon
{
    /// <summary>Shuffle plays one random order of the queue, the way PlayerService walks it.</summary>
    public class ShuffleOrderTests
    {
        static readonly List<int> Songs = Enumerable.Range(1, 25).ToList();

        // what the player would play, starting at index, until it stops or has played limit songs
        static List<T> Walk<T>(List<T> queue, int index, bool repeatAll, int limit)
        {
            var played = new List<T>();
            while (index >= 0 && played.Count < limit)
            {
                played.Add(queue[index]);
                index = ShuffleOrder.Step(index, 1, queue.Count, repeatAll);
            }
            return played;
        }

        [Test]
        public void EverySongPlaysOncePerRound_CurrentSongFirst()
        {
            for (int seed = 0; seed < 50; seed++)
            {
                var order = ShuffleOrder.Shuffled(Songs, 7, new Random(seed));
                Assert.That(order[0], Is.EqualTo(Songs[7]), "the song playing keeps playing");
                Assert.That(Walk(order, 0, false, 1000), Is.EquivalentTo(Songs), "each song exactly once");
            }
        }

        [Test]
        public void RepeatAll_StartsOverInTheSameOrder()
        {
            var order = ShuffleOrder.Shuffled(Songs, 0, new Random(1));
            var played = Walk(order, 0, true, 75);
            Assert.That(played.Skip(25).Take(25), Is.EqualTo(order));
            Assert.That(played.Skip(50), Is.EqualTo(order));
        }

        [Test]
        public void RepeatOff_StopsAtTheEnd()
        {
            var order = ShuffleOrder.Shuffled(Songs, 3, new Random(2));
            Assert.That(ShuffleOrder.Step(24, 1, 25, false), Is.EqualTo(-1));
            Assert.That(Walk(order, 0, false, 1000).Count, Is.EqualTo(25));
        }

        [Test]
        public void Previous_GoesBackThroughTheOrderPlayed()
        {
            var order = ShuffleOrder.Shuffled(Songs, 0, new Random(3));
            int index = 0;
            for (int i = 0; i < 5; i++) { index = ShuffleOrder.Step(index, 1, 25, false); }
            var back = new List<int>();
            for (int i = 0; i < 5; i++) { index = ShuffleOrder.Step(index, -1, 25, false); back.Add(order[index]); }
            Assert.That(back, Is.EqualTo(order.Take(5).Reverse()));
            Assert.That(ShuffleOrder.Step(0, -1, 25, true), Is.EqualTo(0), "Previous on the first song stays there");
        }

        [Test]
        public void RemovedSong_IsSkippedAndStaysGoneAfterUnshuffle()
        {
            var order = ShuffleOrder.Shuffled(Songs, 0, new Random(4));
            order.Remove(13);
            Assert.That(Walk(order, 0, false, 1000), Is.EquivalentTo(Songs.Where(s => s != 13)));
            Assert.That(ShuffleOrder.Unshuffled(Songs, order), Is.EqualTo(Songs.Where(s => s != 13)));
        }

        [Test]
        public void Unshuffle_RestoresOrder_AddedSongsGoLast()
        {
            var order = ShuffleOrder.Shuffled(Songs, 10, new Random(5));
            order.Insert(1, 100); // Play next
            order.Add(200);       // Add to queue
            Assert.That(ShuffleOrder.Unshuffled(Songs, order), Is.EqualTo(Songs.Concat(new[] { 100, 200 })));
        }
    }
}
