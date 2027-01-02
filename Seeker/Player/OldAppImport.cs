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

using Android.App;
using Android.Content;
using Android.Content.PM;
using Common;
using Seeker.Helpers;
using Org.Json;
using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Security.Cryptography;
using System.Xml.Linq;

namespace Seeker.Player
{
    /// <summary>
    /// Brings playlists, settings and history over from app.musicbay, once. Android keeps them private to that package, so its
    /// small "mover" update (same package, same key) offers them through a provider that only answers Symfona.
    /// </summary>
    internal static class OldAppImport
    {
        const string Authority = "app.musicbay.move";
        const string MoverCert = "AACFBE232FF05AB22F301FB4D19A9B748C58052C8A03E21B1DC3DD1AA5E01A80";
        const string Tag = "OldAppImport";
        const string DoneKey = "old_app_imported";
        const string PlaylistsEntry = "files/playlists.json";

        // Android's folder permissions belong to one app: a folder already picked in Symfona must not be replaced by one it cannot open.
        // Transfers point into those folders.
        static readonly string[] KeptKeys =
        {
            KeyConsts.M_SaveDataDirectoryUri, KeyConsts.M_SaveDataDirectoryUriIsFromTree,
            KeyConsts.M_ManualIncompleteDirectoryUri, KeyConsts.M_ManualIncompleteDirectoryUriIsFromTree,
            KeyConsts.M_SharedDirectoryInfo, KeyConsts.M_TransferList_v2, KeyConsts.M_TransferListUpload_v2,
        };

        static bool tried;

        static ISharedPreferences Prefs(Context context) => context.GetSharedPreferences("musicbay_player", FileCreationMode.Private);

        static bool Pending(Context context)
        {
            if (tried || Prefs(context).GetBoolean(DoneKey, false)) { return false; }
            var provider = context.PackageManager.ResolveContentProvider(Authority, PackageInfoFlags.MatchDefaultOnly);
            return provider != null && SignedByMover(context, provider.PackageName);
        }

        static bool SignedByMover(Context context, string package)
        {
            var signers = OperatingSystem.IsAndroidVersionAtLeast(28)
                ? context.PackageManager.GetPackageInfo(package, PackageInfoFlags.SigningCertificates).SigningInfo.GetApkContentsSigners()
#pragma warning disable CS0618 // the only way before Android 9
                : context.PackageManager.GetPackageInfo(package, PackageInfoFlags.Signatures).Signatures;
#pragma warning restore CS0618
            return signers.Count() == 1 && Convert.ToHexString(SHA256.HashData(signers[0].ToByteArray())) == MoverCert;
        }

        /// <summary>Call before anything reads preferences or playlists. A failure leaves everything as it was and is tried again on the next start.</summary>
        public static void RunIfPending(Context context)
        {
            try
            {
                if (!Pending(context)) { return; }
                tried = true;
                Import(context);
            }
            catch (Exception ex) { Android.Util.Log.Error(Tag, "import from the old app failed: " + ex); } // Logger has no backend this early
        }

        /// <summary>The mover was installed while Symfona was running: start over, so the import runs before anything is read.</summary>
        public static void RestartIfPending(Activity activity)
        {
            if (!Pending(activity)) { return; }
            activity.StartActivity(Intent.MakeRestartActivityTask(activity.ComponentName));
            Android.OS.Process.KillProcess(Android.OS.Process.MyPid());
        }

        static void Import(Context context)
        {
            var entries = new Dictionary<string, byte[]>();
            using (var source = context.ContentResolver.OpenInputStream(Android.Net.Uri.Parse("content://" + Authority + "/all")))
            using (var copy = new MemoryStream())
            {
                source.CopyTo(copy, 81920); // without a size CopyTo asks for the position, which a pipe does not have
                using var zip = new ZipArchive(copy, ZipArchiveMode.Read);
                foreach (var entry in zip.Entries)
                {
                    using var content = new MemoryStream();
                    using (var opened = entry.Open()) { opened.CopyTo(content); }
                    entries[entry.FullName] = content.ToArray();
                }
            }
            if (!entries.ContainsKey("end")) { throw new InvalidDataException("the old app's data arrived incomplete"); }

            string root = Path.GetFullPath(context.FilesDir.AbsolutePath) + "/";
            foreach (var (name, bytes) in entries)
            {
                if (name == PlaylistsEntry) { MergePlaylists(Path.Combine(root, "playlists.json"), bytes); }
                else if (name.StartsWith("files/"))
                {
                    string target = Path.GetFullPath(Path.Combine(root, name.Substring("files/".Length)));
                    if (!target.StartsWith(root) || File.Exists(target)) { continue; }
                    Directory.CreateDirectory(Path.GetDirectoryName(target));
                    File.WriteAllBytes(target, bytes);
                }
                else if (name.StartsWith("shared_prefs/") && name.EndsWith(".xml")) { ImportPrefs(context, Path.GetFileNameWithoutExtension(name), bytes); }
            }
            Prefs(context).Edit().PutBoolean(DoneKey, true).Commit();
            Android.Util.Log.Info(Tag, $"imported {entries.Count - 1} files from the old app");
        }

        static void MergePlaylists(string path, byte[] old)
        {
            var merged = new JSONArray(System.Text.Encoding.UTF8.GetString(old));
            if (File.Exists(path))
            {
                var ids = Enumerable.Range(0, merged.Length()).Select(i => merged.GetJSONObject(i).GetLong("id")).ToHashSet();
                var mine = new JSONArray(File.ReadAllText(path));
                for (int i = 0; i < mine.Length(); i++) { if (!ids.Contains(mine.GetJSONObject(i).GetLong("id"))) { merged.Put(mine.GetJSONObject(i)); } }
            }
            File.WriteAllText(path + ".tmp", merged.ToString());
            File.Move(path + ".tmp", path, true);
        }

        static void ImportPrefs(Context context, string file, byte[] xml)
        {
            // only this app's own files: libraries keep theirs in the same folder
            if (file != Constants.SharedPrefFile && !file.StartsWith("musicbay_")) { return; }
            var prefs = context.GetSharedPreferences(file, FileCreationMode.Private);
            var editor = prefs.Edit();
            using var stream = new MemoryStream(xml);
            foreach (var item in XDocument.Load(stream).Root.Elements())
            {
                string key = (string)item.Attribute("name"), value = (string)item.Attribute("value");
                if (KeptKeys.Contains(key) && prefs.Contains(key)) { continue; }
                if (file == "musicbay_stream" && key == "session") { continue; } // encrypted with a key only the old app has
                switch (item.Name.LocalName)
                {
                    case "string": editor.PutString(key, item.Value); break;
                    case "int": editor.PutInt(key, int.Parse(value)); break;
                    case "long": editor.PutLong(key, long.Parse(value)); break;
                    case "float": editor.PutFloat(key, float.Parse(value, System.Globalization.CultureInfo.InvariantCulture)); break;
                    case "boolean": editor.PutBoolean(key, value == "true"); break;
                    case "set": editor.PutStringSet(key, item.Elements().Select(e => e.Value).ToList()); break;
                }
            }
            editor.Commit();
        }
    }
}
