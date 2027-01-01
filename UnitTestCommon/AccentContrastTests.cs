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
using System.Xml.Linq;
using NUnit.Framework;

namespace UnitTestCommon
{
    /// <summary>Every accent swatch users can pick (Seeker/Resources/values*/appearance.xml) must stay readable in both themes.</summary>
    public class AccentContrastTests
    {
        const double MinAgainstPage = 3.0; // the accent paints icons, tabs and large text: the WCAG minimum for those
        const double MinOnAccent = 4.5;    // body text on an accent-filled button

        static string Resources()
        {
            var dir = new DirectoryInfo(TestContext.CurrentContext.TestDirectory);
            while (dir != null && !Directory.Exists(Path.Combine(dir.FullName, "Seeker", "Resources"))) { dir = dir.Parent; }
            Assert.That(dir, Is.Not.Null, "repo root not found");
            return Path.Combine(dir.FullName, "Seeker", "Resources");
        }

        static Dictionary<string, string> Colors(string folder, string file) =>
            XDocument.Load(Path.Combine(Resources(), folder, file)).Root.Elements("color")
                .ToDictionary(e => (string)e.Attribute("name"), e => e.Value.Trim());

        static double Luminance(string hex)
        {
            hex = hex.TrimStart('#');
            if (hex.Length == 8) { hex = hex.Substring(2); }
            double Channel(int i)
            {
                double c = Convert.ToInt32(hex.Substring(i, 2), 16) / 255.0;
                return c <= 0.03928 ? c / 12.92 : Math.Pow((c + 0.055) / 1.055, 2.4);
            }
            return 0.2126 * Channel(0) + 0.7152 * Channel(2) + 0.0722 * Channel(4);
        }

        static double Contrast(string a, string b)
        {
            double x = Luminance(a), y = Luminance(b);
            return (Math.Max(x, y) + 0.05) / (Math.Min(x, y) + 0.05);
        }

        [TestCase("values", "light")]
        [TestCase("values-night", "dark")]
        public void EverySwatchIsReadable(string folder, string theme)
        {
            var tokens = Colors("values", "colors.xml");
            var pages = new[] { "bg", "surface", "raised" }.Select(p => tokens[$"mb_{theme}_{p}"]).ToArray();
            var swatches = Colors(folder, "appearance.xml");
            var names = swatches.Keys.Where(k => !k.EndsWith("_on") && !k.EndsWith("_inverse")).ToList();
            Assert.That(names, Has.Count.GreaterThan(0));

            foreach (var name in names)
            {
                string accent = swatches[name];
                foreach (var page in pages)
                {
                    Assert.That(Contrast(accent, page), Is.GreaterThanOrEqualTo(MinAgainstPage), $"{name} {accent} on {theme} page {page}");
                }
                Assert.That(Contrast(accent, swatches[name + "_on"]), Is.GreaterThanOrEqualTo(MinOnAccent), $"{name}_on in {theme}");
            }
        }

        [Test]
        public void InverseIsTheOtherThemesSwatch()
        {
            var light = Colors("values", "appearance.xml");
            var dark = Colors("values-night", "appearance.xml");
            foreach (var name in light.Keys.Where(k => !k.EndsWith("_on") && !k.EndsWith("_inverse")))
            {
                Assert.That(light[name + "_inverse"], Is.EqualTo(dark[name]), name);
                Assert.That(dark[name + "_inverse"], Is.EqualTo(light[name]), name);
            }
        }
    }
}
