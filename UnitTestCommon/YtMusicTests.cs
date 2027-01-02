// Copyright (c) 2027 Symfona contributors
// Modified: tests for the region fallback and repeated cookies
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using Common;
using NUnit.Framework;

namespace UnitTestCommon
{
    /// <summary>Parses saved YouTube Music responses (trimmed to three items each) from TestData/YtMusic.</summary>
    [TestFixture]
    public class YtMusicTests
    {
        static string Data(string name) => File.ReadAllText(Path.Combine(TestContext.CurrentContext.TestDirectory, "TestData", "YtMusic", name + ".json"));

        [Test]
        public void ParseSearch_Playlists()
        {
            var playlist = YtMusic.ParseSearch(Data("search_playlists"), YtKind.Playlist)[0];
            Assert.That(playlist.Title, Does.StartWith("AKUSTIK LAGU INDONESIA"));
            Assert.That(playlist.Artist, Does.StartWith("MUSIC GALAU"));
            Assert.That(playlist.BrowseId, Is.EqualTo("VLPLTrCmDigdrpUZYWppZtQSzWHyxebDhpnG"));
            Assert.That(YtMusic.IsPlaylist(playlist.BrowseId!), Is.True);
        }

        [TestCase("https://music.youtube.com/playlist?list=PLabc_12-3&si=x", "VLPLabc_12-3")]
        [TestCase("lihat ini https://www.youtube.com/watch?v=abc&list=PLx", "VLPLx")]
        [TestCase("https://music.youtube.com/watch?v=abc", null)]
        [TestCase("list=lagu santai", null)]
        public void PlaylistFromLink(string text, string? expected) => Assert.That(YtMusic.PlaylistFromLink(text), Is.EqualTo(expected));

        [Test]
        public void SearchSongs()
        {
            var songs = YtMusic.ParseSearch(Data("search_songs"), YtKind.Song);
            Assert.That(songs, Has.Count.EqualTo(3));
            var first = songs[0];
            Assert.That(first.Title, Is.EqualTo("Get Lucky (feat. Pharrell Williams and Nile Rodgers)"));
            Assert.That(first.VideoId, Is.EqualTo("4D7u5KF7SP8"));
            Assert.That(first.Artist, Is.EqualTo("Daft Punk, Pharrell Williams & Nile Rodgers"));
            Assert.That(first.Album, Is.EqualTo("Random Access Memories"));
            Assert.That(first.DurationMs, Is.EqualTo((6 * 60 + 10) * 1000));
            Assert.That(first.ThumbUrl, Does.Contain("=w544-h544"));
        }

        [Test]
        public void SearchVideosAreSongs()
        {
            var videos = YtMusic.ParseSearch(Data("search_videos"), YtKind.Video);
            Assert.That(videos, Has.Count.EqualTo(3));
            var first = videos[0];
            Assert.That(first.Kind, Is.EqualTo(YtKind.Video));
            Assert.That(first.Title, Is.EqualTo("Somebody's Pleasure - Aziz hedra [Speed Up] (Lyrics)"));
            Assert.That(first.VideoId, Is.EqualTo("XwzyYMA8YXw"));
            Assert.That(first.Artist, Is.EqualTo("Morgan Arthur"));
            Assert.That(first.Album, Is.Empty);
            Assert.That(first.DurationMs, Is.EqualTo((3 * 60 + 7) * 1000));
            Assert.That(videos.All(v => v.ThumbUrl != null), Is.True);
        }

        [Test]
        public void SearchAlbumsAndArtists()
        {
            var album = YtMusic.ParseSearch(Data("search_albums"), YtKind.Album)[0];
            Assert.That(album.Title, Is.EqualTo("Random Access Memories"));
            Assert.That(album.Artist, Is.EqualTo("Daft Punk"));
            Assert.That(album.BrowseId, Is.EqualTo("MPREb_K8qWMWVqXGi"));

            var artist = YtMusic.ParseSearch(Data("search_artists"), YtKind.Artist)[0];
            Assert.That(artist.Title, Is.EqualTo("Daft Punk"));
            Assert.That(artist.BrowseId, Is.EqualTo("UCRr1xG_2WIDs18a6cIiCxeA"));
        }

        [Test]
        public void AlbumTracksTakeAlbumNameAndArt()
        {
            var tracks = YtMusic.ParseSongs(Data("album"), out string? allSongs);
            Assert.That(allSongs, Is.Null);
            Assert.That(tracks, Has.Count.EqualTo(3));
            Assert.That(tracks[0].Title, Is.EqualTo("Give Life Back to Music"));
            Assert.That(tracks[0].VideoId, Is.EqualTo("IluRBvnYMoY"));
            Assert.That(tracks[0].DurationMs, Is.EqualTo((4 * 60 + 36) * 1000));
            Assert.That(tracks.All(t => t.Album == "Random Access Memories" && t.ThumbUrl != null), Is.True);
        }

        [Test]
        public void ArtistLinksToAllSongs()
        {
            var top = YtMusic.ParseSongs(Data("artist"), out string? allSongs);
            Assert.That(allSongs, Is.EqualTo("VLOLAK5uy_lNVBcjNtiCwq-n95uoxJ-Gd4vsfMkyZNs"));
            Assert.That(top[0].Title, Is.EqualTo("Instant Crush (feat. Julian Casablancas)"));

            var all = YtMusic.ParseSongs(Data("artist_songs"), out string? next);
            Assert.That(next, Is.Null);
            Assert.That(all, Has.Count.EqualTo(3));
            Assert.That(all.All(s => s.VideoId != null && s.Title != "" && s.Artist != "" && s.DurationMs > 0 && s.ThumbUrl != null), Is.True);
            Assert.That(all.Select(s => s.Album), Has.None.EqualTo("Top songs")); // the playlist's title is not an album
        }

        [Test]
        public void PlaylistPagesChain()
        {
            var first = YtMusic.ParseSongs(Data("playlist_page"), out _);
            Assert.That(first, Has.Count.EqualTo(2));
            Assert.That(YtMusic.NextPage(Data("playlist_page")), Does.StartWith("4qmFsg"));

            var more = YtMusic.ParseSongs(Data("playlist_continuation"), out _);
            Assert.That(more, Has.Count.EqualTo(3));
            Assert.That(more.All(s => s.VideoId != null && s.DurationMs > 0), Is.True);
            Assert.That(YtMusic.NextPage(Data("playlist_continuation")), Is.Null);
            Assert.That(YtMusic.NextPage(Data("album")), Is.Null);
        }

        [Test]
        public void Cards()
        {
            var cards = YtMusic.ParseCards(Data("cards"));
            Assert.That(cards, Has.Count.EqualTo(3));
            Assert.That(cards[0].Title, Is.EqualTo("Random Access Memories (Drumless Edition)"));
            Assert.That(cards[0].BrowseId, Is.EqualTo("MPREb_OgeEnoHTsCm"));
            Assert.That(cards[0].ThumbUrl, Does.Contain("=w544-h544"));
        }

        [Test]
        public void SignInHeader()
        {
            const string cookie = "PREF=x; SAPISID=abcDEF/123; SID=y";
            Assert.That(YtMusic.IsSession(cookie), Is.True);
            Assert.That(YtMusic.IsSession("PREF=x"), Is.False);
            Assert.That(YtMusic.IsSession(null), Is.False);
            // expected value computed separately: sha1("1700000000 abcDEF/123 https://music.youtube.com")
            Assert.That(YtMusic.AuthHeader(cookie, 1700000000), Is.EqualTo("SAPISIDHASH 1700000000_a7ca805bfb7d44212f4eb3f5e51d74ed968bb718"));
            Assert.That(YtMusic.AuthHeader("__Secure-3PAPISID=abcDEF/123", 1700000000), Is.EqualTo("SAPISIDHASH 1700000000_a7ca805bfb7d44212f4eb3f5e51d74ed968bb718"));
        }

        // YouTube Music answers 400 for a region it does not know, such as .NET's "IV" when Android does not report one
        [Test]
        public async Task UnknownRegionFallsBackToUs()
        {
            var (http, region) = (YtMusic.Http, YtMusic.Region);
            var server = new RegionServer(Data("search_songs"));
            try
            {
                YtMusic.Http = new HttpClient(server);
                YtMusic.Region = "IV";
                // at once, as streaming mode searches songs and albums
                var found = await Task.WhenAll(YtMusic.SearchAsync("daft punk", YtKind.Song), YtMusic.SearchAsync("daft punk", YtKind.Song));
                Assert.That(found.Select(f => f.Count), Is.All.EqualTo(3));
                Assert.That(server.Requests, Is.EqualTo(4));
                await YtMusic.SearchAsync("daft punk", YtKind.Song);
                Assert.That(server.Requests, Is.EqualTo(5)); // the working region is remembered
            }
            finally
            {
                (YtMusic.Http, YtMusic.Region) = (http, region);
            }
        }

        class RegionServer : HttpMessageHandler
        {
            readonly string json;
            public int Requests;
            public RegionServer(string json) => this.json = json;

            protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken token)
            {
                Interlocked.Increment(ref Requests);
                string body = await request.Content!.ReadAsStringAsync(token);
                await Task.Delay(50, token); // both searches are on their way before either is answered
                return body.Contains("\"gl\":\"US\"")
                    ? new HttpResponseMessage(HttpStatusCode.OK) { Content = new StringContent(json) }
                    : new HttpResponseMessage(HttpStatusCode.BadRequest);
            }
        }

        [Test]
        public void RepeatedCookieNamesAreAccepted()
        {
            Assert.That(YtMusic.IsSession("PREF=x; PREF=y; SAPISID=abcDEF/123"), Is.True);
        }

        [TestCase("4:36", 276000)]
        [TestCase("1:02:03", 3723000)]
        [TestCase("55M plays", 0)]
        [TestCase(null, 0)]
        public void ParseDuration(string? text, long expected)
        {
            Assert.That(YtMusic.ParseDuration(text), Is.EqualTo(expected));
        }
    }
}
