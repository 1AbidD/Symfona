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
using Common;
using NUnit.Framework;
using Seeker;
using System;
using System.Collections.Generic;
using System.Linq;

namespace UnitTestCommon
{
    [TestFixture]
    public class TransferSortTests
    {
        static readonly DateTime T0 = new DateTime(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc);

        [TearDown]
        public void ResetSort() => PreferencesState.TransferViewSort = TransferSort.Oldest;

        static TransferItem Item(string name, int minutes, string folder = "f") => new TransferItem
        {
            Username = "u",
            Filename = name,
            FullFilename = folder + "\\" + name,
            FolderName = folder,
            DateAdded = T0.AddMinutes(minutes),
        };

        static TransferItemManager Fill(TransferSort sort)
        {
            PreferencesState.TransferViewSort = sort;
            var m = new TransferItemManager(false);
            // arrival order differs from both date and name order
            m.Add(Item("b.mp3", 2, "Beta"));
            m.Add(Item("c.mp3", 3, "Alpha"));
            m.Add(Item("a.mp3", 1, "Gamma"));
            return m;
        }

        static string[] Names(TransferItemManager m) => m.AllTransferItems.Select(t => t.Filename).ToArray();
        static string[] Folders(TransferItemManager m) => m.AllFolderItems.Select(f => f.FolderName).ToArray();

        [TestCase(TransferSort.Oldest, new[] { "a.mp3", "b.mp3", "c.mp3" }, new[] { "Gamma", "Beta", "Alpha" })]
        [TestCase(TransferSort.Newest, new[] { "c.mp3", "b.mp3", "a.mp3" }, new[] { "Alpha", "Beta", "Gamma" })]
        [TestCase(TransferSort.NameAZ, new[] { "a.mp3", "b.mp3", "c.mp3" }, new[] { "Alpha", "Beta", "Gamma" })]
        [TestCase(TransferSort.NameZA, new[] { "c.mp3", "b.mp3", "a.mp3" }, new[] { "Gamma", "Beta", "Alpha" })]
        public void AddKeepsOrder_AndResortMatches(TransferSort sort, string[] items, string[] folders)
        {
            var added = Fill(sort);
            Assert.That(Names(added), Is.EqualTo(items));
            Assert.That(Folders(added), Is.EqualTo(folders));

            var resorted = Fill(TransferSort.Oldest);
            resorted.Resort(sort);
            Assert.That(Names(resorted), Is.EqualTo(items));
            Assert.That(Folders(resorted), Is.EqualTo(folders));
        }

        [Test]
        public void ItemsInsideAFolderFollowTheSort()
        {
            PreferencesState.TransferViewSort = TransferSort.Newest;
            var m = new TransferItemManager(false);
            m.Add(Item("1.mp3", 1));
            m.Add(Item("2.mp3", 2));
            Assert.That(m.AllFolderItems.Single().TransferItems.Select(t => t.Filename), Is.EqualTo(new[] { "2.mp3", "1.mp3" }));
        }

        [Test]
        public void NewItemGetsDateAndGoesOnTopWhenNewestFirst()
        {
            PreferencesState.TransferViewSort = TransferSort.Newest;
            var m = new TransferItemManager(false);
            m.Add(Item("old.mp3", 0));
            m.Add(new TransferItem { Username = "u", Filename = "new.mp3", FullFilename = "f\\new.mp3", FolderName = "f" });
            Assert.That(m.AllTransferItems[0].Filename, Is.EqualTo("new.mp3"));
            Assert.That(m.AllTransferItems[0].DateAdded, Is.GreaterThan(T0));
        }

        [Test]
        public void BackfillKeepsSavedOrderAndStaysOlderThanRealDates()
        {
            var legacy = new List<TransferItem> { Item("x", 0), Item("y", 0), Item("z", 0) };
            legacy.ForEach(t => t.DateAdded = default);
            var dated = Item("dated", 0);
            legacy.Insert(1, dated);

            TransferSorting.BackfillDates(legacy);

            Assert.That(legacy[0].DateAdded, Is.LessThan(legacy[2].DateAdded));
            Assert.That(legacy[2].DateAdded, Is.LessThan(legacy[3].DateAdded));
            Assert.That(legacy[3].DateAdded, Is.LessThan(dated.DateAdded));
            Assert.That(dated.DateAdded, Is.EqualTo(T0));
        }

        [Test]
        public void DateAddedSurvivesXmlSave()
        {
            var list = new List<TransferItem> { Item("a", 5) };
            var serializer = new System.Xml.Serialization.XmlSerializer(list.GetType());
            var writer = new System.IO.StringWriter();
            serializer.Serialize(writer, list);
            var back = (List<TransferItem>)serializer.Deserialize(new System.IO.StringReader(writer.ToString()))!;
            Assert.That(back[0].DateAdded, Is.EqualTo(T0.AddMinutes(5)));
        }
    }
}
