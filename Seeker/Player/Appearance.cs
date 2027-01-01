/*
 * Copyright (c) 2026 Arsen
 * Copyright (c) 2026 MusicBay contributors
 * Modified: the image import is shared with playlist covers; resetting before an image was picked no longer crashes
 *
 * This file is part of MusicBay
 *
 * MusicBay is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * MusicBay is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with MusicBay. If not, see <http://www.gnu.org/licenses/>.
 */

using Android.Animation;
using Android.App;
using Android.Content;
using Android.Graphics;
using Android.Graphics.Drawables;
using Android.Provider;
using Android.Views;
using Android.Widget;
using AndroidX.Core.Graphics;
using Seeker.Helpers;
using System;
using System.IO;
using System.Linq;
using System.Threading.Tasks;

namespace Seeker.Player
{
    /// <summary>
    /// The look users can change: a background image behind Home and the player, one of a few accent swatches,
    /// and a spinning disc on the player. All of it is off until the user turns it on.
    /// </summary>
    internal static class Appearance
    {
        public const int PickBackgroundRequest = 7301, PickDiscRequest = 7302;
        public enum ArtStyle { Cover, Disc, DiscCustom }
        public static readonly int[] ReadabilitySteps = { 0, 20, 40, 60, 80, 100 };

        // the first swatch is the theme's own accent; every other one is checked for contrast by AccentContrastTests
        public static readonly (string Key, int Style, int Label)[] Accents =
        {
            ("", 0, Resource.String.appearance_accent_default),
            ("blue", Resource.Style.MB_Accent_Blue, Resource.String.appearance_accent_blue),
            ("teal", Resource.Style.MB_Accent_Teal, Resource.String.appearance_accent_teal),
            ("green", Resource.Style.MB_Accent_Green, Resource.String.appearance_accent_green),
            ("orange", Resource.Style.MB_Accent_Orange, Resource.String.appearance_accent_orange),
            ("purple", Resource.Style.MB_Accent_Purple, Resource.String.appearance_accent_purple),
            ("indigo", Resource.Style.MB_Accent_Indigo, Resource.String.appearance_accent_indigo),
            ("graphite", Resource.Style.MB_Accent_Graphite, Resource.String.appearance_accent_graphite),
        };

        const string PrefsName = "musicbay_appearance";
        const string ReadabilityKey = "readability", AccentKey = "accent", ArtStyleKey = "art_style";
        const int DefaultReadability = 60;
        const int MaxSidePx = 1440; // sharp enough for a phone screen, small enough to decode in a few ms
        const int ReadabilityPerHalving = 20; // each step of the setting halves the pixels once more: up to 1/32
        const int UpscaleLeftToView = 4; // the last, mild stretch is the ImageView's
        const float MaxDimAlpha = 2.2f; // per readability point: 100 leaves a little of the image showing through

        static int version;
        static int backdropVersion = -1, labelVersion = -1;
        static Bitmap backdrop, label;

        static ISharedPreferences Prefs(Context context) => context.GetSharedPreferences(PrefsName, FileCreationMode.Private);
        static string FilePath(Context context, string name) => System.IO.Path.Combine(context.FilesDir.AbsolutePath, "appearance", name);
        static string BackgroundPath(Context context) => FilePath(context, "background.jpg");
        static string DiscPath(Context context) => FilePath(context, "disc.jpg");

        public static bool HasBackground(Context context) => File.Exists(BackgroundPath(context));
        public static int Readability(Context context) => Prefs(context).GetInt(ReadabilityKey, DefaultReadability);
        public static string AccentKeyValue(Context context) => Prefs(context).GetString(AccentKey, "");
        public static int AccentLabel(Context context)
        {
            string key = AccentKeyValue(context);
            return Accents.FirstOrDefault(a => a.Key == key, Accents[0]).Label;
        }
        public static ArtStyle PlayerArt(Context context) => (ArtStyle)Prefs(context).GetInt(ArtStyleKey, 0);

        public static void SetReadability(Context context, int value)
        {
            Prefs(context).Edit().PutInt(ReadabilityKey, value).Apply();
            version++;
        }

        public static void SetPlayerArt(Context context, ArtStyle style)
        {
            Prefs(context).Edit().PutInt(ArtStyleKey, (int)style).Apply();
            version++;
        }

        public static void SetAccent(Context context, string key)
        {
            if (key == AccentKeyValue(context)) { return; }
            Prefs(context).Edit().PutString(AccentKey, key).Apply();
            RecreateAll();
        }

        // File.Delete throws when the folder is not there yet, as before the first image is picked
        static void Delete(string path)
        {
            if (File.Exists(path)) { File.Delete(path); }
        }

        public static void RemoveBackground(Context context)
        {
            Delete(BackgroundPath(context));
            version++;
        }

        public static void Reset(Context context)
        {
            bool accentChanged = AccentKeyValue(context) != "";
            Prefs(context).Edit().Clear().Apply();
            Delete(BackgroundPath(context));
            Delete(DiscPath(context));
            version++;
            if (accentChanged) { RecreateAll(); }
        }

        /// <summary>Called right after the activity's theme is set, before any view is inflated.</summary>
        public static void ApplyAccent(Activity activity)
        {
            string key = AccentKeyValue(activity);
            int style = Accents.FirstOrDefault(a => a.Key == key).Style; // an unknown key, say from a newer version, keeps the default
            if (style != 0) { activity.Theme.ApplyStyle(style, true); }
        }

        // theme colours are read once when views are made, so every open screen is rebuilt
        static void RecreateAll()
        {
            foreach (var reference in SeekerApplication.Activities.ToArray())
            {
                if (reference.TryGetTarget(out var activity) && !activity.IsFinishing) { activity.Recreate(); }
            }
        }

        /// <summary>The Android photo picker where there is one (13+), else the system's image chooser. No storage permission either way.</summary>
        public static void Pick(Activity activity, int requestCode)
        {
            var intent = OperatingSystem.IsAndroidVersionAtLeast(33)
                ? new Intent(MediaStore.ActionPickImages)
                : new Intent(Intent.ActionGetContent).SetType("image/*").AddCategory(Intent.CategoryOpenable);
            activity.StartActivityForResult(intent, requestCode);
        }

        /// <summary>True when the result was one of ours. done runs on the UI thread once the image is saved, or failed.</summary>
        public static bool HandleResult(Activity activity, int requestCode, Result result, Intent data, Action done)
        {
            if (requestCode != PickBackgroundRequest && requestCode != PickDiscRequest) { return false; }
            if (result != Result.Ok || data?.Data == null) { return true; }
            var uri = data.Data;
            var context = activity.ApplicationContext;
            bool isDisc = requestCode == PickDiscRequest;
            string path = isDisc ? DiscPath(context) : BackgroundPath(context);
            Task.Run(() =>
            {
                bool saved = Import(context, uri, path);
                activity.RunOnUiThread(() =>
                {
                    if (!saved) { Toast.MakeText(context, Resource.String.appearance_image_failed, ToastLength.Long).Show(); }
                    else if (isDisc) { SetPlayerArt(context, ArtStyle.DiscCustom); }
                    else { version++; }
                    done();
                });
            });
            return true;
        }

        // Only a downscaled copy is kept: the picked file may be huge, and the picker's permission to read it does not last.
        internal static bool Import(Context context, Android.Net.Uri uri, string path)
        {
            try
            {
                Bitmap bitmap;
                if (OperatingSystem.IsAndroidVersionAtLeast(28))
                {
                    bitmap = ImageDecoder.DecodeBitmap(ImageDecoder.CreateSource(context.ContentResolver, uri), new FitOnDecode());
                }
                else
                {
                    // shortcut: no EXIF rotation before Android 9, so a sideways camera photo stays sideways; add AndroidX ExifInterface if reported
                    var bounds = new BitmapFactory.Options { InJustDecodeBounds = true };
                    using (var stream = context.ContentResolver.OpenInputStream(uri)) { BitmapFactory.DecodeStream(stream, null, bounds); }
                    int sample = 1;
                    while (Math.Max(bounds.OutWidth, bounds.OutHeight) / (sample * 2) >= MaxSidePx) { sample *= 2; }
                    using (var stream = context.ContentResolver.OpenInputStream(uri)) { bitmap = BitmapFactory.DecodeStream(stream, null, new BitmapFactory.Options { InSampleSize = sample }); }
                }
                if (bitmap == null) { return false; }
                float scale = Math.Min(1f, (float)MaxSidePx / Math.Max(bitmap.Width, bitmap.Height));
                if (scale < 1f) { bitmap = Bitmap.CreateScaledBitmap(bitmap, Math.Max(1, (int)(bitmap.Width * scale)), Math.Max(1, (int)(bitmap.Height * scale)), true); }

                Directory.CreateDirectory(System.IO.Path.GetDirectoryName(path));
                string temp = path + ".tmp"; // a failed write never replaces the image in use
                using (var stream = File.Create(temp)) { bitmap.Compress(Bitmap.CompressFormat.Jpeg, 88, stream); }
                File.Move(temp, path, true);
                return true;
            }
            catch (Exception ex)
            {
                Logger.Debug("appearance image import failed: " + ex.Message);
                return false;
            }
        }

        [System.Runtime.Versioning.SupportedOSPlatform("android28.0")]
        class FitOnDecode : Java.Lang.Object, ImageDecoder.IOnHeaderDecodedListener
        {
            public void OnHeaderDecoded(ImageDecoder decoder, ImageDecoder.ImageInfo info, ImageDecoder.Source source)
            {
                int w = info.Size.Width, h = info.Size.Height;
                float scale = Math.Min(1f, (float)MaxSidePx / Math.Max(w, h));
                decoder.SetTargetSize(Math.Max(1, (int)(w * scale)), Math.Max(1, (int)(h * scale)));
                decoder.Allocator = ImageDecoderAllocator.Software; // a hardware bitmap cannot be compressed to a file
            }
        }

        /// <summary>The background softened by the readability setting, or null when there is none.</summary>
        public static Bitmap Backdrop(Context context)
        {
            if (backdropVersion == version) { return backdrop; }
            backdropVersion = version;
            backdrop = null;
            var full = File.Exists(BackgroundPath(context)) ? BitmapFactory.DecodeFile(BackgroundPath(context)) : null;
            if (full == null) { return null; }
            // Fewer pixels scaled back up is the blur: made once, it costs nothing while the glass bars redraw.
            // Halving down and doubling back up, each step filtered, keeps it smooth; one big step shows blocks.
            var soft = full;
            for (int i = Readability(context) / ReadabilityPerHalving; i > 0 && soft.Width > 1; i--) { soft = Resize(soft, 0.5f); }
            while (soft.Width < full.Width / UpscaleLeftToView) { soft = Resize(soft, 2f); }
            backdrop = soft;
            return backdrop;
        }

        static Bitmap Resize(Bitmap bitmap, float factor) =>
            Bitmap.CreateScaledBitmap(bitmap, Math.Max(1, (int)(bitmap.Width * factor)), Math.Max(1, (int)(bitmap.Height * factor)), true);

        /// <summary>The page colour laid over the image: white in light mode, black in dark, so text keeps its usual contrast.</summary>
        public static Color Dim(Context context)
        {
            int page = PlayerFormat.ThemeColor(context, Android.Resource.Attribute.ColorBackground);
            return new Color(ColorUtils.SetAlphaComponent(page, (int)(Readability(context) * MaxDimAlpha)));
        }

        /// <summary>Puts the background image behind a page whose root is a FrameLayout, or takes it away. Safe to call on every resume.</summary>
        public static void ApplyBackground(View root)
        {
            if (!(root is FrameLayout frame)) { return; }
            var image = frame.FindViewById<ImageView>(Resource.Id.appearance_background);
            var bitmap = Backdrop(root.Context);
            if (bitmap == null)
            {
                if (image != null) { frame.RemoveView(image); }
                return;
            }
            if (image == null)
            {
                image = new ImageView(root.Context) { Id = Resource.Id.appearance_background, ImportantForAccessibility = ImportantForAccessibility.No };
                image.SetScaleType(ImageView.ScaleType.CenterCrop);
                frame.AddView(image, 0, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MatchParent, ViewGroup.LayoutParams.MatchParent));
            }
            image.SetImageBitmap(bitmap);
            image.SetColorFilter(Dim(root.Context), PorterDuff.Mode.SrcAtop);
        }

        /// <summary>The user's own disc label, or null to use the album cover.</summary>
        public static Bitmap DiscLabel(Context context)
        {
            if (labelVersion == version) { return label; }
            labelVersion = version;
            label = PlayerArt(context) == ArtStyle.DiscCustom && File.Exists(DiscPath(context)) ? BitmapFactory.DecodeFile(DiscPath(context)) : null;
            return label;
        }

        /// <summary>False when the system "remove animations" setting is on.</summary>
        public static bool AnimationsEnabled(Context context) => OperatingSystem.IsAndroidVersionAtLeast(26)
            ? ValueAnimator.AreAnimatorsEnabled()
            : Android.Provider.Settings.Global.GetFloat(context.ContentResolver, Android.Provider.Settings.Global.AnimatorDurationScale, 1f) != 0f;
    }

    /// <summary>A vinyl record: grooves on black, with the cover as the round label. Drawn once; the view's rotation spins it.</summary>
    internal class VinylDrawable : Drawable
    {
        const float LabelRatio = 0.4f, HoleRatio = 0.035f, OuterGroove = 0.96f;
        const int Grooves = 14;

        readonly Paint disc = new Paint(PaintFlags.AntiAlias) { Color = Color.Rgb(18, 18, 20) };
        readonly Paint groove = new Paint(PaintFlags.AntiAlias) { Color = Color.Argb(30, 255, 255, 255) };
        readonly Paint labelPaint = new Paint(PaintFlags.AntiAlias | PaintFlags.FilterBitmap);
        readonly Paint hole = new Paint(PaintFlags.AntiAlias);
        readonly Color accent;
        Bitmap label;

        public VinylDrawable(Context context)
        {
            groove.SetStyle(Paint.Style.Stroke);
            accent = new Color(PlayerFormat.ThemeColor(context, Resource.Attribute.mainPurple));
            hole.Color = new Color(PlayerFormat.ThemeColor(context, Android.Resource.Attribute.ColorBackground));
        }

        public void SetLabel(Bitmap bitmap)
        {
            label = bitmap;
            InvalidateSelf();
        }

        public override void Draw(Canvas canvas)
        {
            var bounds = Bounds;
            float cx = bounds.ExactCenterX(), cy = bounds.ExactCenterY(), r = Math.Min(bounds.Width(), bounds.Height()) / 2f;
            canvas.DrawCircle(cx, cy, r, disc);
            groove.StrokeWidth = Math.Max(1f, r / 220f);
            for (int i = 1; i <= Grooves; i++)
            {
                canvas.DrawCircle(cx, cy, r * (LabelRatio + (OuterGroove - LabelRatio) * i / Grooves), groove);
            }

            float labelRadius = r * LabelRatio;
            if (label != null)
            {
                var shader = new BitmapShader(label, Shader.TileMode.Clamp, Shader.TileMode.Clamp);
                float scale = 2 * labelRadius / Math.Min(label.Width, label.Height);
                var matrix = new Matrix();
                matrix.SetScale(scale, scale);
                matrix.PostTranslate(cx - label.Width * scale / 2, cy - label.Height * scale / 2);
                shader.SetLocalMatrix(matrix);
                labelPaint.SetShader(shader);
            }
            else
            {
                labelPaint.SetShader(null);
                labelPaint.Color = accent;
            }
            canvas.DrawCircle(cx, cy, labelRadius, labelPaint);
            canvas.DrawCircle(cx, cy, r * HoleRatio, hole);
        }

        public override void SetAlpha(int alpha) { }
        public override void SetColorFilter(ColorFilter colorFilter) { }
#pragma warning disable CA1422 // still required by Drawable, unused by the platform since API 29
        public override int Opacity => (int)Format.Translucent;
#pragma warning restore CA1422
    }

    internal class OvalOutline : ViewOutlineProvider
    {
        public override void GetOutline(View view, Outline outline) => outline.SetOval(0, 0, view.Width, view.Height);
    }
}
