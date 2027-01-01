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

namespace Seeker
{
    /// <summary>The order of the Transfers list. Oldest first is how the list always was.</summary>
    public enum TransferSort { Oldest, Newest, NameAZ, NameZA }

    public static class TransferSorting
    {
        public static Comparison<TransferItem> ForItems(TransferSort sort) => sort switch
        {
            TransferSort.Newest => (a, b) => b.DateAdded.CompareTo(a.DateAdded),
            TransferSort.NameAZ => (a, b) => CompareNames(a.Filename, b.Filename),
            TransferSort.NameZA => (a, b) => CompareNames(b.Filename, a.Filename),
            _ => (a, b) => a.DateAdded.CompareTo(b.DateAdded),
        };

        // a folder dates from its first song added
        public static Comparison<FolderItem> ForFolders(TransferSort sort) => sort switch
        {
            TransferSort.Newest => (a, b) => Added(b).CompareTo(Added(a)),
            TransferSort.NameAZ => (a, b) => CompareNames(a.FolderName, b.FolderName),
            TransferSort.NameZA => (a, b) => CompareNames(b.FolderName, a.FolderName),
            _ => (a, b) => Added(a).CompareTo(Added(b)),
        };

        static DateTime Added(FolderItem folder)
        {
            lock (folder.TransferItems)
            {
                return folder.TransferItems.Count == 0 ? DateTime.MaxValue : folder.TransferItems.Min(t => t.DateAdded);
            }
        }

        static int CompareNames(string a, string b) => string.Compare(a, b, StringComparison.CurrentCultureIgnoreCase);

        /// <summary>Sorts in place, keeping equal items in their current order (List.Sort would shuffle them).</summary>
        public static void StableSort<T>(List<T> list, Comparison<T> comparison)
        {
            var sorted = list.OrderBy(x => x, Comparer<T>.Create(comparison)).ToList();
            list.Clear();
            list.AddRange(sorted);
        }

        /// <summary>Inserts after the last item that is not after it: ties keep arrival order, and already-sorted input costs O(1) each.</summary>
        public static void InsertSorted<T>(List<T> list, T item, Comparison<T> comparison)
        {
            int i = list.Count;
            while (i > 0 && comparison(list[i - 1], item) > 0) { i--; }
            list.Insert(i, item);
        }

        /// <summary>
        /// Items saved before DateAdded existed get dates in their current order, which was the order they were added in
        /// (the list was never sorted before), all older than any real date.
        /// </summary>
        public static void BackfillDates(List<TransferItem> items)
        {
            for (int i = 0; i < items.Count; i++)
            {
                if (items[i].DateAdded == default) { items[i].DateAdded = DateTime.MinValue.AddTicks(i + 1); }
            }
        }
    }
}
