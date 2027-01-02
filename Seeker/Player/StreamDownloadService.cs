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
using Android.OS;
using Seeker.Helpers;
using System;

namespace Seeker.Player
{
    /// <summary>Keeps the app alive while <see cref="StreamDownloads"/> works through its list, and carries its notification.</summary>
    [Service(Name = "app.symfona.StreamDownloadService", Exported = false, ForegroundServiceType = Android.Content.PM.ForegroundService.TypeDataSync | Android.Content.PM.ForegroundService.TypeSpecialUse)]
    [MetaData(Constants.AndroidForegroundSpecialUseMetadata, Value = "Downloads the songs of a playlist or queue the user picked, until they are all saved or the user cancels.")]
    public class StreamDownloadService : Service
    {
        public const string ActionCancel = "app.symfona.CANCEL_STREAM_DOWNLOADS";

        PowerManager.WakeLock awake;

        public override IBinder OnBind(Intent intent) => null;

        public override StartCommandResult OnStartCommand(Intent intent, StartCommandFlags flags, int startId)
        {
            if (intent?.Action == ActionCancel) { StreamDownloads.Cancel(); }
            if (!StreamDownloads.Running) { StopSelf(); return StartCommandResult.NotSticky; }
            try { this.StartForegroundWrapper(StreamDownloads.NotificationId, StreamDownloads.Progress(this)); }
            catch (Exception ex) { Logger.Debug("stream downloads run without a foreground service: " + ex.Message); }
            if (awake == null)
            {
                awake = ((PowerManager)GetSystemService(PowerService)).NewWakeLock(WakeLockFlags.Partial, "Symfona:downloads");
                awake.Acquire();
            }
            return StartCommandResult.NotSticky; // the list lives in memory, so there is nothing to restart with
        }

        public override void OnDestroy()
        {
            awake?.Release();
            base.OnDestroy();
        }
    }
}
