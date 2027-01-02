// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! Draws screens into a hidden window and saves them: `preview OUT THEMES SCREENS [HEIGHT]`, e.g. `preview out 1,2 home,player`.
//! Every picture is taken twice: after the arrival has finished, and the time a frame took is printed.

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::{io::Write, time::Instant};
use symfona_ui::{Stage, app::*, gl::Gl, ui::Touch};
use winit::{application::ApplicationHandler, event_loop::*, window::WindowAttributes};

fn song(id: i64, title: &str, artist: &str, album: &str, ms: i64, art: i64) -> Song { Song { id, title: title.into(), artist: artist.into(), album: album.into(), ms, art, stream: false } }
fn library() -> Library {
    let data: &[(&str, &str, &[(&str, i64)])] = &[
        ("Paper Lanterns", "Nila Aruna", &[("First Light", 204), ("Slow River", 250), ("Lantern Street", 183), ("Home by Nine", 221)]),
        ("Night Bus", "Kota Senja", &[("Neon Rain", 207), ("Window Seat", 228), ("Last Stop", 192)]),
        ("Small Machines", "Oktaf", &[("Clockwork", 171), ("Tiny Motors", 185), ("Hum", 242)]),
        ("Soft Weather", "Rinai", &[("Drizzle", 178), ("Cloud Nine-ish", 222), ("Warm Front", 211)]),
        ("Everything I Never Told You About the Sea (Deluxe Edition)", "The Long Goodbye Orchestra", &[("A Very Long Song Title That Does Not Fit (Live at the Harbour)", 754), ("Sea", 95)]),
        ("夜に駆ける", "ヨアソビ", &[("夜に駆ける", 261)]),
    ];
    let (mut songs, mut albums) = (vec![], vec![]);
    for (i, (al, ar, list)) in data.iter().enumerate() {
        let from = songs.len() as u32;
        let art = if i == 1 || i == 2 { i as i64 + 1 } else { 0 };
        for (t, s) in *list { let n = songs.len() as i64 + 1; songs.push(song(n, t, ar, al, s * 1000, art)) }
        albums.push(Album { key: al.to_string(), title: al.to_string(), artist: ar.to_string(), art, songs: (from..songs.len() as u32).collect(), plays: 10 - i as u32 });
    }
    let lists = vec![List { id: 1, name: "Favorit".into(), art: 0, songs: vec![1, 2, 5] }, List { id: 2, name: "Buat mudik".into(), art: 2, songs: vec![0, 3, 4, 5, 6, 7] }, List { id: 3, name: "Antrean (2 Jan 2027)".into(), art: 0, songs: vec![8, 9] }];
    Library { recent: songs[1..5].to_vec(), songs, albums, lists, fav: 1 }
}
fn found(t: &str, sub: &str, state: u8, part: f32, mb: f32, ms: i64) -> Found { Found { key: t.into(), title: t.into(), sub: sub.into(), right: String::new(), state, part, art: 0, mb, ms } }

fn set(s: &mut Stage, screen: &str) {
    let mut lib = library();
    // the home screen leads with the album played most
    if screen == "home-long" { lib.albums[4].plays = 99 }
    if screen == "home-jp" { lib.albums[5].plays = 99; lib.albums[5].title = "TVアニメ「時々ボソッとロシア語でデレる隣のアーリャさん」".into() }
    let q: Vec<Song> = lib.songs[0..6].to_vec();
    let long = screen.ends_with("-long");
    let i = if long { 0 } else { 2 };
    let mut q = q;
    if long { q[0] = lib.songs[13].clone() }
    if screen == "player-jp" { q[2].title = "時々ボソッとロシア語でデレる隣のアーリャさん".into() }
    if screen.starts_with("queue") { for s in &mut q { s.stream = true } }
    s.take(Msg::Now(Now { song: Some(q[i].clone()), playing: true, pos: q[i].ms * 366 / 1000, ms: q[i].ms, loved: true, index: i as i32, queue: q, timer: 660_000, timer_all: 1_800_000, note: "FLAC, 44,1 kHz".into(), ..Now::default() }));
    s.take(Msg::Library(lib));
    let items = vec![found("Neon Rain", "Kota Senja, FLAC, 24 MB", 0, 0., 24., 0), found("Window Seat", "Kota Senja, FLAC, 27 MB", 2, 1., 27., 0), found("Last Stop", "Kota Senja, MP3 320, 8 MB", 1, 0.62, 8., 0), found("Night Bus", "Album, 3 lagu, 59 MB", 0, 0., 59., 0), found("Senja di Kota yang Judulnya Sangat Panjang Sekali", "Rinai, MP3, 9 MB", 4, 0., 9., 0), found("Kota Tua", "Oktaf, FLAC, 31 MB", 0, 0., 31., 0)];
    s.take(Msg::Search(Search { source: 0, query: "kota senja".into(), status: 2, note: String::new(), items: items.clone() }));
    s.take(Msg::Loads(Loads { items: items[1..5].to_vec(), note: "1 jalan, 1 gagal".into() }));
    s.take(Msg::Typing("kota senja".into()));
    let a = &mut s.app;
    (a.pages, a.open, a.tab, a.lib_tab) = (vec![], false, 0, 0);
    match screen.trim_end_matches("-long").trim_end_matches("-jp") {
        "player" => a.open = true, "search" => a.tab = 1, "library" => a.tab = 2, "songs" => (a.tab, a.lib_tab) = (2, 1), "lists" => (a.tab, a.lib_tab) = (2, 2), "loads" => a.tab = 3,
        "album" => a.pages.push(Page::Album("Night Bus".into())), "queue" => a.pages.push(Page::Queue), "themes" => a.pages.push(Page::Themes), "playlist" => a.pages.push(Page::List(2)), _ => {}
    }
}

struct P { done: bool }
impl ApplicationHandler for P {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if std::mem::replace(&mut self.done, true) { return }
        let args: Vec<String> = std::env::args().collect();
        let (w, h) = (720u32, args.get(4).and_then(|h| h.parse().ok()).unwrap_or(1560u32));
        let win = el.create_window(WindowAttributes::default().with_visible(false).with_inner_size(winit::dpi::PhysicalSize::new(w, h))).expect("window");
        // SAFETY: the window outlives everything below
        let (gl, cv) = unsafe { Gl::new(win.display_handle().expect("display").as_raw(), win.window_handle().expect("handle").as_raw(), w, h) }.expect("gl");
        let mut s = Stage::new(cv);
        s.resize(w, h, (72., std::env::var("BOT").ok().and_then(|b| b.parse().ok()).unwrap_or(32.)));
        s.app.env.indonesian = true;
        s.app.env.clock = "21:40".into();
        for k in [2i64, 3] { for big in [false, true] {
            let n = if big { 512 } else { 192 };
            let px: Vec<u8> = (0..n * n).flat_map(|i| { let (x, y) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32); let c = ((x - 0.7).hypot(y - 0.3) < 0.14) as u8; if k == 2 { [40 + (160. * y) as u8 + 30 * c, 50 + 120 * c, 120, 255] } else { [20, 110 + (80. * x) as u8, 100 + 60 * c, 255] } }).collect();
            s.st.put_art(&mut s.cv, (k, big), n, n, &px);
        } }
        let mut t = 0f64;
        for th in args[2].split(',').map(|x| x.parse::<u8>().expect("theme")) {
            for screen in args[3].split(',') {
                s.app.env.theme = th;
                set(&mut s, screen);
                let mut worst = 0f32;
                let mut sum = 0f32;
                for i in 0..150 {
                    t += 1. / 60.;
                    let ev: &[Touch] = &[];
                    let at = Instant::now();
                    s.frame(ev, t, 1. / 60.);
                    let ms = at.elapsed().as_secs_f32() * 1000.;
                    if i > 5 { worst = worst.max(ms); sum += ms }
                    if i == 149 {
                        let img = s.cv.screenshot().expect("pixels");
                        let mut f = std::io::BufWriter::new(std::fs::File::create(format!("{}/{th:02}-{screen}.ppm", args[1])).expect("file"));
                        write!(f, "P6\n{} {}\n255\n", img.width(), img.height()).expect("write");
                        for p in img.pixels() { f.write_all(&[p.r, p.g, p.b]).expect("write") }
                    }
                    gl.swap();
                }
                println!("{th:02} {screen}: CPU {:.2} ms a frame, worst {worst:.2}", sum / 144.);
            }
        }
        for e in &s.app.out { if !e.starts_with("art") && !e.starts_with("bar") { println!("out: {e}") } }
        el.exit();
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: winit::window::WindowId, _: winit::event::WindowEvent) {}
}
fn main() { EventLoop::new().expect("loop").run_app(&mut P { done: false }).expect("run") }
