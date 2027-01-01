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

namespace Common
{
    /// <summary>
    /// Shuffle as one random order of the whole queue: the player then walks that order like a normal queue,
    /// so each song plays once per round and Previous, Repeat All and the queue sheet all just work.
    /// </summary>
    public static class ShuffleOrder
    {
        /// <summary>The queue in a new random order with the song at <paramref name="index"/> first, so it keeps playing.</summary>
        public static List<T> Shuffled<T>(IReadOnlyList<T> queue, int index, Random random)
        {
            var rest = new List<T>(queue);
            var result = new List<T>(queue.Count);
            if (index >= 0 && index < rest.Count)
            {
                result.Add(rest[index]);
                rest.RemoveAt(index);
            }
            for (int i = rest.Count - 1; i > 0; i--) // Fisher-Yates
            {
                int j = random.Next(i + 1);
                (rest[i], rest[j]) = (rest[j], rest[i]);
            }
            result.AddRange(rest);
            return result;
        }

        /// <summary>
        /// The shuffled queue back in the original order. Songs removed since shuffling stay removed;
        /// songs added since then (not in <paramref name="original"/>) go at the end, in their queue order.
        /// </summary>
        public static List<T> Unshuffled<T>(IReadOnlyList<T> original, IReadOnlyList<T> queue)
        {
            var left = new List<T>(queue);
            var result = new List<T>(queue.Count);
            foreach (var song in original)
            {
                if (left.Remove(song)) { result.Add(song); }
            }
            result.AddRange(left);
            return result;
        }

        /// <summary>Index to play after <paramref name="index"/>, moving by <paramref name="delta"/>; -1 means stop at the end.</summary>
        public static int Step(int index, int delta, int count, bool repeatAll)
        {
            int next = Math.Max(index + delta, 0);
            if (next < count) { return next; }
            return repeatAll && count > 0 ? 0 : -1;
        }
    }
}
