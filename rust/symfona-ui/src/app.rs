// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! What the app knows, where the user is in it, and every screen that is the same in all themes.

use crate::icons::{Ic, icon};
use crate::themes::{self, Theme};
use crate::ui::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Song { pub id: i64, pub title: String, pub artist: String, pub album: String, pub ms: i64, pub art: i64, pub stream: bool }
/// `songs` are positions in the library.
#[derive(Deserialize, Clone, Default, Debug)]
pub struct Album { pub key: String, pub title: String, pub artist: String, pub art: i64, pub songs: Vec<u32>, pub plays: u32 }
#[derive(Deserialize, Clone, Default, Debug)]
pub struct List { pub id: i64, pub name: String, pub art: i64, pub songs: Vec<u32> }
#[derive(Deserialize, Default, Debug)]
pub struct Library { pub songs: Vec<Song>, pub albums: Vec<Album>, pub lists: Vec<List>, pub recent: Vec<Song>, pub fav: i64 }
#[derive(Deserialize, Default, Debug)]
pub struct Now { pub song: Option<Song>, pub playing: bool, pub pos: i64, pub ms: i64, pub shuffle: bool, pub repeat: u8, pub loved: bool, pub index: i32, pub queue: Vec<Song>, pub timer: i64, pub timer_all: i64, pub note: String, pub rate: f32 }
/// `state`: 0 can be downloaded, 1 on its way, 2 on the phone, 3 opens a page, 4 failed.
#[derive(Deserialize, Clone, Default, Debug)]
pub struct Found { pub key: String, pub title: String, pub sub: String, pub right: String, pub state: u8, pub part: f32, pub art: i64, pub mb: f32, pub ms: i64 }
/// `status`: 0 nothing searched, 1 searching, 2 done, 3 failed, 4 needs an account (`note` says what).
#[derive(Deserialize, Default, Debug)]
pub struct Search { pub source: u8, pub query: String, pub status: u8, pub note: String, pub items: Vec<Found> }
#[derive(Deserialize, Default, Debug)]
pub struct Loads { pub items: Vec<Found>, pub note: String }
#[derive(Deserialize, Default, Debug, Clone)]
pub struct Env { pub theme: u8, pub indonesian: bool, pub calm: bool, pub clock: String, pub hour: f32, pub day: String }
/// A page of songs that is not in the library, such as a YouTube playlist.
#[derive(Deserialize, Default, Debug)]
pub struct Remote { pub key: String, pub title: String, pub sub: String, pub art: i64, pub list: bool, pub status: u8, pub songs: Vec<Song> }

#[derive(Deserialize, Debug)]
pub enum Msg { Library(Library), Now(Now), Search(Search), Loads(Loads), Env(Env), Remote(Remote), Typing(String), Entry(bool), Go(String), Back }

#[derive(Clone, Debug, PartialEq)]
pub enum Page { Album(String), List(i64), Artist(String), Remote(String), Queue, Themes }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Toggle, Next, Prev, Love, Shuffle, Repeat, Queue, Close, More, Mix, Resume, Timer(i32), Open }

/// How a row's right side looks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side { Nothing, More, Get, Busy(f32), Have, Go, Failed }
pub struct Row<'a> { pub id: u64, pub i: usize, pub art: i64, pub title: &'a str, pub sub: &'a str, pub right: &'a str, pub side: Side, pub now: bool, pub ms: i64, pub mb: f32, pub seed: u64 }

/// An album for the home screens.
#[derive(Clone, Default)]
pub struct Top { pub key: String, pub title: String, pub artist: String, pub art: i64, pub n: usize, pub ms: i64, pub seed: u64, pub plays: u32 }

pub struct App {
    pub lib: Library, pub now: Now, pub search: Search, pub loads: Loads, pub env: Env, pub remote: Remote,
    pub typing: String, pub tab: usize, pub pages: Vec<Page>, pub open: bool, pub seeking: bool, pub out: Vec<String>,
    /// How far the player is open, 0..1.
    pub sheet: f32, pub stamp: f64, pub lib_tab: usize,
    /// The albums played most, for the home screens; then artists, and the last search on the phone.
    pub tops: Rc<Vec<Top>>, artists: Rc<Vec<(String, usize, i64)>>, hits: Rc<Vec<u32>>, hits_for: Option<String>,
    /// Where the search words go (x, y, w, h, size), and their colours.
    pub entry: [f32; 5], pub entry_ink: [C; 2], pub typing_now: bool,
    pub total_ms: i64,
    /// Seconds of playing so far, easing in and out with play and pause.
    pub turns: f32, pub step: f32, pub time: f64,
    was_tab: usize, seek: Option<f32>, pub loaded: bool,
    leaving: Option<Page>, icons_light: Option<bool>, entry_sent: [f32; 5],
}

pub fn mmss(ms: i64) -> String { let s = ms.max(0) / 1000; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }
pub fn seed(s: &str) -> u64 { id(s, 7) }

impl App {
    pub fn new() -> App {
        App { lib: Library::default(), now: Now::default(), search: Search::default(), loads: Loads::default(), env: Env { indonesian: true, theme: 1, ..Env::default() }, remote: Remote::default(),
            typing: String::new(), tab: 0, pages: vec![], open: false, seeking: false, out: vec![], sheet: 0., stamp: 0., lib_tab: 0,
            tops: Rc::default(), artists: Rc::default(), hits: Rc::default(), hits_for: None, entry: [0.; 5], entry_ink: [hex(0); 2], typing_now: false, total_ms: 0, turns: 0., step: 1., time: 0.,
            was_tab: 0, seek: None, loaded: false, leaving: None, icons_light: None, entry_sent: [0.; 5] }
    }
    pub fn say(&self, id: &'static str, en: &'static str) -> &'static str { if self.env.indonesian { id } else { en } }
    pub fn count(&self, n: usize) -> String { if self.env.indonesian { format!("{n} lagu") } else if n == 1 { "1 song".into() } else { format!("{n} songs") } }
    pub fn emit(&mut self, s: impl Into<String>) { self.out.push(s.into()) }
    pub fn theme(&self) -> &'static dyn Theme { themes::get(self.env.theme) }

    pub fn take(&mut self, m: Msg, time: f64) {
        match m {
            Msg::Library(l) => { self.lib = l; self.loaded = true; self.index() }
            Msg::Now(n) => {
                if self.now.index != n.index { self.step = if n.index < self.now.index { -1. } else { 1. } }
                self.now = n; self.stamp = time;
                if self.now.song.is_none() { self.open = false }
            }
            Msg::Search(s) => self.search = s,
            Msg::Loads(l) => self.loads = l,
            Msg::Env(e) => self.env = e,
            Msg::Remote(r) => self.remote = r,
            Msg::Typing(t) => self.typing = t,
            Msg::Entry(on) => self.typing_now = on,
            Msg::Go(w) => match w.as_str() {
                "player" => self.open = self.now.song.is_some(),
                "themes" => { self.open = false; self.push(Page::Themes) }
                "remote" => { let k = self.remote.key.clone(); self.push(Page::Remote(k)) }
                _ => if let Ok(t) = w.parse::<usize>() { self.pages.clear(); self.open = false; self.set_tab(t.min(3)) },
            },
            Msg::Back => self.back(),
        }
    }
    fn index(&mut self) {
        let l = &self.lib;
        let mut tops: Vec<Top> = l.albums.iter().map(|a| Top { key: a.key.clone(), title: a.title.clone(), artist: a.artist.clone(), art: a.art, n: a.songs.len(), ms: self.time_of(&a.songs), seed: seed(&a.title), plays: a.plays }).collect();
        tops.sort_by_key(|t| std::cmp::Reverse((t.plays, t.n.min(3))));
        tops.truncate(40);
        let mut names: Vec<(String, usize, i64)> = vec![];
        let mut at: HashMap<&str, usize> = HashMap::new();
        for s in &l.songs { let n = names.len(); let e = *at.entry(&s.artist).or_insert(n); if e == n { names.push((s.artist.clone(), 0, s.art)) } names[e].1 += 1 }
        names.sort_by_cached_key(|n| n.0.to_lowercase());
        self.total_ms = l.songs.iter().map(|s| s.ms).sum();
        (self.tops, self.artists, self.hits_for) = (Rc::new(tops), Rc::new(names), None);
    }
    /// 0..1 after the song changed.
    pub fn fresh(&self, u: &mut Ui) -> f32 { let s = self.now.song.as_ref().map_or(0, |s| s.id); u.spring_as(id("fresh", s), 0., 1., 0.45, 1.) }
    pub fn back(&mut self) {
        // the theme picker opened from the classic screens goes back to them
        if self.env.theme == 0 && self.pages.len() < 2 { self.pages.clear(); self.emit("classic") } else if self.open && self.seeking { self.seeking = false } else if self.open { self.open = false } else if !self.pages.is_empty() { self.leaving = self.pages.pop() } else if self.tab != 0 { self.set_tab(0) } else { self.emit("exit") }
    }
    pub fn push(&mut self, p: Page) { if self.pages.last() != Some(&p) { self.leaving = None; self.pages.push(p) } }
    /// Leaves every page on top of the tabs.
    pub fn home(&mut self) { if let Some(p) = self.pages.pop() { self.leaving = Some(p); self.pages.clear() } }
    pub fn set_tab(&mut self, t: usize) { if t != self.tab { self.was_tab = self.tab; self.tab = t; self.emit(format!("tab\t{t}")) } }

    // ---- playing ----
    pub fn song(&self) -> Option<&Song> { self.now.song.as_ref().or(self.lib.recent.first()).or(self.lib.songs.first()) }
    pub fn len(&self) -> i64 { if self.now.ms > 0 { self.now.ms } else { self.now.song.as_ref().map_or(0, |s| s.ms) } }
    /// Where the song is now: the last report plus the time since.
    pub fn pos(&self, time: f64) -> i64 {
        if let Some(p) = self.seek { return (p * self.len() as f32) as i64 }
        let run = if self.now.playing { ((time - self.stamp) * 1000. * f64::from(if self.now.rate > 0. { self.now.rate } else { 1. })) as i64 } else { 0 };
        (self.now.pos + run).clamp(0, self.len().max(0))
    }
    pub fn part(&self, time: f64) -> f32 { if self.len() > 0 { cl(self.pos(time) as f32 / self.len() as f32) } else { 0. } }
    pub fn part_u(&self, u: &mut Ui) -> f32 {
        if self.now.playing { let px = self.len().max(1) as f32 / 1000. / 340. / u.k; u.wake_in(px.clamp(0.033, 0.25)) } // no more frames than the bar can show
        self.part(u.st.time)
    }
    pub fn clock(&self, u: &Ui) -> String { mmss(self.pos(u.st.time)) }
    pub fn rest(&self, u: &Ui) -> String { mmss(self.len() - self.pos(u.st.time)) }
    pub fn total(&self) -> String { mmss(self.len()) }
    pub fn next_up(&self) -> Option<&Song> { usize::try_from(self.now.index + 1).ok().and_then(|i| self.now.queue.get(i)) }

    pub fn act(&mut self, a: Act) {
        match a {
            Act::Toggle => { self.now.pos = self.pos(self.time); self.stamp = self.time; self.now.playing = !self.now.playing; self.emit("toggle") }
            Act::Next => self.emit("next"), Act::Prev => self.emit("prev"),
            Act::Love => { self.now.loved = !self.now.loved; self.emit("love") }
            Act::Shuffle => { self.now.shuffle = !self.now.shuffle; self.emit("shuffle") }
            Act::Repeat => { self.now.repeat = (self.now.repeat + 1) % 3; self.emit("repeat") }
            Act::Queue => { self.push(Page::Queue); self.open = false }
            Act::Close => self.open = false,
            Act::Open => self.open = self.now.song.is_some(),
            Act::More => if let Some(s) = &self.now.song { self.out.push(format!("more\t{}", s.id)) },
            Act::Mix => { let n = self.lib.songs.len(); if n > 0 { self.out.push("mix".into()) } }
            Act::Resume => if self.now.song.is_some() { if !self.now.playing { self.act(Act::Toggle) } self.open = true } else {
                let list: Vec<Song> = if self.lib.recent.is_empty() { self.lib.songs.clone() } else { self.lib.recent.clone() };
                self.play(&list, 0);
                self.open = true;
            },
            Act::Timer(m) => self.emit(format!("timer\t{m}")),
        }
    }
    pub fn play(&mut self, list: &[Song], at: usize) {
        if list.is_empty() { return }
        let ids: Vec<String> = list.iter().map(|s| s.id.to_string()).collect();
        self.emit(format!("play\t{at}\t{}", ids.join(",")));
    }
    pub fn play_lib(&mut self, songs: &[u32], at: usize) { let l = self.pick(songs); self.play(&l, at) }
    pub fn pick(&self, songs: &[u32]) -> Vec<Song> { songs.iter().filter_map(|&i| self.lib.songs.get(i as usize).cloned()).collect() }
    pub fn time_of(&self, songs: &[u32]) -> i64 { songs.iter().filter_map(|&i| self.lib.songs.get(i as usize)).map(|s| s.ms).sum() }

    /// A control: touch area, label, action. Returns how far it is pressed, 0..1.
    pub fn btn(&mut self, u: &mut Ui, a: Act, x: f32, y: f32, w: f32, h: f32) -> f32 {
        let key = id("act", (format!("{a:?}"), x as i32, y as i32));
        let label = match a {
            Act::Toggle => if self.now.playing { self.say("Jeda", "Pause") } else { self.say("Putar", "Play") },
            Act::Next => self.say("Berikutnya", "Next"), Act::Prev => self.say("Sebelumnya", "Previous"),
            Act::Love => if self.now.loved { self.say("Hapus dari favorit", "Remove from favourites") } else { self.say("Suka", "Like") },
            Act::Shuffle => self.say("Acak", "Shuffle"), Act::Repeat => self.say("Ulangi", "Repeat"), Act::Queue => self.say("Antrean", "Queue"),
            Act::Close => self.say("Tutup pemutar", "Close player"), Act::Open => self.say("Buka pemutar", "Open player"), Act::More => self.say("Pilihan lain", "More options"),
            Act::Mix => self.say("Acak semua lagu", "Shuffle all songs"), Act::Resume => self.say("Lanjut mendengarkan", "Keep listening"), Act::Timer(_) => self.say("Timer tidur", "Sleep timer"),
        };
        if u.tap(key, x, y, w, h, label) { self.act(a) }
        u.press(key)
    }
    /// A control centred on a point.
    pub fn btn_at(&mut self, u: &mut Ui, a: Act, x: f32, y: f32, s: f32) -> f32 { self.btn(u, a, x - s / 2., y - s / 2., s, s) }
    /// Play and pause in one place, turning into each other.
    pub fn play_icon(&self, u: &mut Ui, x: f32, y: f32, s: f32, c: C) {
        let p = u.spring_as(id("pp", (x as i32, y as i32)), f32::from(self.now.playing), f32::from(self.now.playing), 0.24, 0.9);
        // two halves of the triangle become the two bars
        let (k, m) = (s / 24., |a: f32, b: f32| lerp(a, b, p));
        let q = |px: f32, py: f32| (x + (px - 12.) * k, y + (py - 12.) * k);
        u.shape(&[q(m(7., 6.), 4.), q(m(13.6, 10.), m(8., 4.)), q(m(13.6, 10.), m(16., 20.)), q(m(7., 6.), 20.)], c);
        u.shape(&[q(m(13., 14.), m(7.7, 4.)), q(m(20., 18.), m(12., 4.)), q(m(20., 18.), m(12., 20.)), q(m(13., 14.), m(16.3, 20.))], c);
    }
    /// A seek area; `to` turns a touch point into 0..1. The song jumps when the finger lifts.
    pub fn scrub(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, h: f32, to: impl Fn(f32, f32) -> f32) -> bool {
        self.scrub_as(u, id("scrub", 0), x, y, w, h, to)
    }
    #[allow(clippy::too_many_arguments)]
    fn scrub_as(&mut self, u: &mut Ui, key: u64, x: f32, y: f32, w: f32, h: f32, to: impl Fn(f32, f32) -> f32) -> bool {
        let d = u.drag(key, x, y, w, h, Kind::DragNow);
        // a finger where the shape says nothing (NaN) leaves the place as it was
        if d.on { let p = to(d.x, d.y); if !p.is_nan() { self.seek = Some(cl(p)) } u.busy = true }
        if d.ended && let Some(p) = self.seek.take() {
            self.seek_to(u, (p * self.len() as f32) as i64);
        }
        d.on
    }
    fn seek_to(&mut self, u: &Ui, ms: i64) {
        (self.now.pos, self.stamp) = (ms.clamp(0, self.len()), u.st.time);
        self.emit(format!("seek\t{}", self.now.pos));
    }
    /// An easy way to move within a song in the themes that draw it as something other than a bar: a button at the top of the player, and the panel it opens.
    fn seeker(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let Some((x, y)) = th.seek_at().filter(|_| self.len() > 0) else { self.seeking = false; return };
        let (key, top) = (id("seeker", 0), th.player_top(self, u));
        let (y, ink) = (u.top + y, hex(if lum(top) < 0.3 { 0xFFFFFF } else { 0x141414 }));
        if u.tap(key, x - 36., y - 16., 72., 32., self.say("Maju mundurkan lagu", "Move within the song")) { self.seeking = true }
        let p = u.press(key);
        u.rr(x - 36., y - 16., 72., 32., 16., mix(top, ink, 0.16 + 0.14 * p));
        for (at, d) in [(-7., -1.), (-16., -1.), (7., 1.), (16., 1.)] { u.shape(&[(x + at, y - 6.), (x + at + 9. * d, y), (x + at, y + 6.)], ink) }

        let e = u.spring_as(id("seeker", 1), 0., f32::from(self.seeking), 0.3, 1.);
        if e < 0.002 { return }
        let (l, h) = (th.look(), 232. + u.bot);
        let y = u.h - h * e;
        u.block(0., 0., W, u.h);
        u.rect(0., 0., W, u.h, al(hex(0), 0.5 * e));
        if u.tap(id("seeker", 2), 0., 0., W, y, self.say("Selesai", "Done")) { self.seeking = false }
        u.rr(0., y, W, h + 40., 26., l.bg);
        let title = self.now.song.as_ref().map(|s| s.title.clone()).unwrap_or_default();
        u.fit(20., y + 36., 17., &title, l.bold, l.ink, 320., A::L);
        u.fit(20., y + 84., 40., &self.clock(u), l.title, l.ink, 200., A::L);
        u.fit(340., y + 84., 17., &format!("{} {}", self.say("dari", "of"), self.total()), l.bold, l.ink, 130., A::R);
        let held = self.scrub_as(u, id("seeker", 3), 0., y + 96., W, 54., |px, _| (px - 32.) / 296.);
        let (part, k) = (self.part_u(u), u.spring_as(id("seeker", 4), 0., f32::from(held), 0.25, 0.8));
        u.rr(26., y + 117., 308., 12., 6., mix(l.bg, l.ink, 0.22));
        u.rr(26., y + 117., 6. + 296. * part, 12., 6., l.accent);
        u.circ(32. + 296. * part, y + 123., 13. + 5. * k, l.accent);
        for (i, s) in [-30i64, -10, 10, 30].into_iter().enumerate() {
            let (key, x) = (id("skip", i), 20. + 82.67 * i as f32);
            let label = if s < 0 { format!("{} {} {}", self.say("Mundur", "Back"), -s, self.say("detik", "seconds")) } else { format!("{} {s} {}", self.say("Maju", "Forward"), self.say("detik", "seconds")) };
            if u.tap(key, x, y + 158., 72., 56., &label) { self.seek_to(u, self.pos(u.st.time) + s * 1000) }
            let p = u.press(key);
            u.rr(x, y + 158., 72., 56., l.r.min(18.), mix(l.bg, l.ink, 0.1 + 0.12 * p));
            u.fit(x + 36., y + 184., 20., &format!("{}{}", if s < 0 { "-" } else { "+" }, s.abs()), l.bold, l.ink, 64., A::M);
            u.fit(x + 36., y + 202., 13., self.say("detik", "sec"), l.body, l.ink, 64., A::M);
        }
    }
    pub fn scrubbing(&self) -> bool { self.seek.is_some() }

    // ---- the frame ----
    pub fn draw(&mut self, u: &mut Ui) {
        let th = self.theme();
        self.time = u.st.time;
        let speed = f32::from(self.now.playing);
        self.turns += u.dt * u.spring_as(id("speed", 0), speed, speed, 0.9, 1.);
        let goal = f32::from(self.open);
        let key = id("sheet", 0);
        // the finger moves the player directly; letting go hands its speed to the spring
        let pull = u.drag(key, 0., 0., 0., 0., Kind::DragDown);
        if pull.on && self.sheet > 0. {
            self.sheet = if self.open { cl(1. - (pull.dy - 7.).max(0.) / u.h) } else { cl(-pull.dy / u.h) };
        } else if pull.ended {
            self.open = if self.open { !(pull.vy > 500. || (pull.dy > u.h * 0.28 && pull.vy > -300.)) } else { pull.vy < -500. || pull.dy < -u.h * 0.28 };
            u.kick(key, self.sheet, -pull.vy / u.h);
            self.sheet = u.spring_as(key, self.sheet, f32::from(self.open), 0.38, 1.);
        } else { self.sheet = u.spring_as(key, goal, goal, 0.42, 1.) }
        let p = cl(self.sheet);
        if !self.open { self.seeking = false }

        self.entry = [0.; 5];
        if p < 0.999 { self.base(u, th) }
        if p > 0.001 {
            u.block(0., 0., W, u.h);
            if p < 1. { u.rect(0., 0., W, u.h, al(hex(0), 0.45 * p)) }
            let y = ((1. - p) * u.h * u.k).round() / u.k;
            let r = 34. * smooth((1. - p) * 8.);
            u.at(0., y, 1., |u| u.clip(0., 0., W, u.h + 40., r, |u| {
                u.drag(key, 0., 0., W, u.h, Kind::DragDown);
                self.swipe(u);
                th.player(u, self);
                self.seeker(u, th);
            }));
        }
        // the phone's text field follows the one drawn here
        if self.typing_now && self.entry != self.entry_sent {
            self.entry_sent = self.entry;
            let (e, k) = (self.entry, u.k);
            let rgb = |c: C| format!("{:02x}{:02x}{:02x}", (c.r * 255.) as u8, (c.g * 255.) as u8, (c.b * 255.) as u8);
            if e[2] == 0. || p > 0.3 { self.emit("hide") } else { self.emit(format!("entry\t{}\t{}\t{}\t{}\t{}\t{}\t{}", u.gx + e[0] * k, e[1] * k, e[2] * k, e[3] * k, e[4] * k, rgb(self.entry_ink[0]), rgb(self.entry_ink[1]))) }
        }
        let top = if p > 0.5 { th.player_top(self, u) } else { th.top(self, u) };
        let light = lum(top) < 0.3;
        if self.icons_light != Some(light) { self.icons_light = Some(light); self.emit(format!("bar\t{}\t{:02x}{:02x}{:02x}", u8::from(light), (top.r * 255.) as u8, (top.g * 255.) as u8, (top.b * 255.) as u8)) }
    }

    // sideways over the player: next or previous song
    fn swipe(&mut self, u: &mut Ui) {
        let d = u.drag(id("swipe", 0), 0., u.top, W, u.h * 0.72, Kind::DragX);
        if d.ended && (d.vx.abs() > 420. || d.dx.abs() > 110.) && d.vx * d.dx >= 0. { self.act(if d.dx < 0. { Act::Next } else { Act::Prev }) }
    }

    fn base(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        // tabs slide past each other, the one behind a little slower
        let go = u.spring_as(id("tab", 0), self.tab as f32, self.tab as f32, 0.34, 1.);
        let d = go - self.tab as f32;
        let depth = u.spring_as(id("depth", 0), self.pages.len() as f32, self.pages.len() as f32, 0.4, 1.);
        let under = self.pages.len() as f32;
        // the page on top, and how far the one over it (coming or going) covers it
        let cover = depth - under; // above 0 while a page leaves
        if d.abs() > 0.004 && self.pages.is_empty() && cover < 0.01 {
            let from = self.was_tab;
            let side = if from as f32 > self.tab as f32 { 1. } else { -1. };
            let q = cl(d.abs() / (from as f32 - self.tab as f32).abs().max(1.));
            let dead = std::mem::replace(&mut u.dead, true);
            u.at(side * (1. - q) * W * 0.3, 0., 1., |u| self.tab_page(u, th, from));
            u.dead = dead;
            u.at(-side * q * W, 0., 1., |u| u.clip(0., 0., W, u.h, 0., |u| { u.block(0., 0., W, u.h); self.tab_page(u, th, self.tab) }));
        } else if cover.abs() > 0.004 {
            let (q, top) = if cover > 0. { (cl(cover), self.leaving.clone()) } else { (cl(1. + cover), self.pages.last().cloned()) };
            let below = if cover > 0. { self.pages.last() } else { self.pages.len().checked_sub(2).and_then(|i| self.pages.get(i)) }.cloned();
            let dead = std::mem::replace(&mut u.dead, true);
            u.at(-q * W * 0.28, 0., 1., |u| self.level(u, th, below.as_ref()));
            u.rect(0., 0., W, u.h, al(hex(0), 0.22 * q));
            u.at((1. - q) * W, 0., 1., |u| u.clip(0., 0., W, u.h, 0., |u| self.level(u, th, top.as_ref())));
            u.dead = dead;
        } else { let top = self.pages.last().cloned(); self.level(u, th, top.as_ref()) }

        let bar = th.look().nav_h + u.bot;
        u.block(0., u.h - bar, W, bar);
        if self.now.song.is_some() && !(self.tab == 0 && self.pages.is_empty() && th.home_has_now()) {
            let up = u.spring_as(id("mini", 0), 0., 1., 0.5, 0.82);
            let h = th.look().mini_h;
            let y = u.h - bar - h * up;
            u.drag(id("sheet", 0), 0., y, W, h, Kind::DragY);
            if u.tap(id("mini", 1), 0., y, W, h, self.say("Buka pemutar", "Open player")) { self.open = true }
            th.mini(u, self, y);
            if self.sheet == 0. && !self.open && u.drag(id("sheet", 0), 0., 0., 0., 0., Kind::DragY).on { self.sheet = 0.002 }
        }
        u.at(0., u.h - bar, 1., |u| th.nav(u, self, bar));
    }

    fn level(&mut self, u: &mut Ui, th: &'static dyn Theme, p: Option<&Page>) {
        match p {
            None => self.tab_page(u, th, self.tab),
            Some(p) => { th.back(u, self, 4); self.page(u, th, p) }
        }
    }
    /// Room the list leaves at the bottom for the bars.
    pub fn foot(&self, u: &Ui) -> f32 {
        let l = self.theme().look();
        l.nav_h + u.bot + if self.now.song.is_some() { l.mini_h } else { 0. } + 20.
    }
    fn tab_page(&mut self, u: &mut Ui, th: &'static dyn Theme, tab: usize) {
        th.back(u, self, tab);
        match tab {
            0 => {
                if self.loaded && self.lib.songs.is_empty() && self.now.song.is_none() { self.nothing(u, th) } else { th.home(u, self) }
                let (y, c) = th.gear(self, u);
                let y = u.top + y - u.offset(id("home", 0));
                if u.tap(id("gear", 0), W - 56., y - 24., 48., 48., self.say("Setelan", "Settings")) { self.emit("settings") }
                let p = u.press(id("gear", 0));
                icon(u, Ic::Gear, W - 32., y, 25. - 3. * p, c, th.look().stroke);
            }
            1 => self.searching(u, th),
            2 => self.library(u, th),
            _ => self.downloads(u, th),
        }
    }

    fn nothing(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let l = th.look();
        let y = th.title(u, self, self.say("Belum ada lagu", "No songs yet"), false);
        let t = self.say("Cari lagu untuk diunduh, atau izinkan Symfona membaca musik di HP ini.", "Find songs to download, or let Symfona read the music on this phone.");
        let y = u.para(20., y + 26., 17., 14., 1.45, t, l.body, l.ink, 320., 4, A::L);
        if th.button(u, id("none", 0), 20., y + 8., 320., self.say("Cari lagu", "Find songs"), Some(Ic::Search), true) { self.set_tab(1) }
        if th.button(u, id("none", 1), 20., y + 76., 320., self.say("Izinkan akses musik", "Allow music access"), None, false) { self.emit("allow") }
    }

    /// Notes in the middle of a page: nothing found, no connection.
    fn note(&mut self, u: &mut Ui, th: &'static dyn Theme, y: f32, text: &str) { let l = th.look(); u.para(20., y + 30., 17., 14., 1.45, text, l.body, l.soft, 320., 5, A::L); }

    fn searching(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let y = th.title(u, self, th.word(1, self), false);
        let (y, hit) = th.field(u, self, y, &self.typing.clone(), self.say("Judul, artis, atau tempel link", "Title, artist, or a link"));
        if hit == 1 && !self.typing_now { (self.typing_now, self.entry_sent) = (true, [-1.; 5]); self.emit("type") }
        if hit == 2 { self.typing.clear(); self.emit("clear") }
        let names = ["Soulseek", "YouTube", self.say("Di HP", "On phone")];
        let (y, pick) = th.chips(u, self, y, "src", &names, self.search.source as usize);
        if let Some(i) = pick.filter(|i| *i != self.search.source as usize) { self.search.source = i as u8; self.search.items.clear(); self.emit(format!("source\t{i}")); u.st.rewind(id("found", 0)) }
        let (top, mut foot) = (y, self.foot(u));
        if self.search.source == 2 {
            let q = self.typing.trim().to_lowercase();
            if self.hits_for.as_ref() != Some(&q) {
                let hit = |s: &Song| !q.is_empty() && [&s.title, &s.artist, &s.album].iter().any(|t| t.to_lowercase().contains(&q));
                self.hits = Rc::new(self.lib.songs.iter().enumerate().filter(|(_, s)| hit(s)).map(|(i, _)| i as u32).collect());
                self.hits_for = Some(q.clone());
            }
            let hits = self.hits.clone();
            if q.is_empty() { self.note(u, th, y, self.say("Ketik judul, artis, atau album yang ada di HP.", "Type a title, artist or album on this phone.")) }
            else if hits.is_empty() { self.note(u, th, y, self.say("Tidak ada lagu yang cocok di HP.", "Nothing on this phone matches.")) }
            else { u.scroll(id("found", 1), 0., top, W, u.h - top, |u| { let y = self.songs(u, th, 4., &hits, "hit"); y + foot }); }
            return;
        }
        match (self.search.status, self.search.items.is_empty()) {
            (0, _) => { let t = if self.search.source == 0 { self.say("Cari file musik yang dibagikan orang di Soulseek.", "Find music files people share on Soulseek.") } else { self.say("Cari lagu, atau tempel link playlist YouTube untuk mengunduh isinya.", "Find songs, or paste a YouTube playlist link to download it.") }; self.note(u, th, y, t); return }
            (4, _) => {
                let note = self.search.note.clone();
                self.note(u, th, y, &note);
                if th.button(u, id("signin", 0), 20., y + 120., 320., self.say("Masuk", "Sign in"), None, true) { self.emit("signin") }
                return;
            }
            (1, true) => { th.loading(u, self, y); return }
            (3, true) => { self.note(u, th, y, self.say("Pencarian gagal. Cek sambungan internet, lalu coba lagi.", "The search failed. Check the connection and try again.")); return }
            (_, true) => { self.note(u, th, y, self.say("Tidak ada hasil. Coba kata lain.", "No results. Try other words.")); return }
            _ => {}
        }
        foot += 20.;
        let items = std::mem::take(&mut self.search.items);
        u.scroll(id("found", 0), 0., top, W, u.h - top, |u| { let y = self.found(u, th, 4., &items, "res"); y + foot });
        if self.search.items.is_empty() { self.search.items = items }
    }

    /// Search results or downloads.
    fn found(&mut self, u: &mut Ui, th: &'static dyn Theme, y: f32, items: &[Found], from: &str) -> f32 {
        let mut y = y;
        for (i, f) in items.iter().enumerate() {
            let key = id(from, &f.key);
            let part = u.spring_as(id("part", key), f.part, f.part, 0.6, 1.);
            let row = Row { id: key, i, art: f.art, title: &f.title, sub: &f.sub, right: &f.right, now: false, ms: f.ms, mb: f.mb, seed: seed(&f.title),
                side: match f.state { 0 => Side::Get, 1 => Side::Busy(part), 2 => Side::Have, 3 => Side::Go, _ => Side::Failed } };
            let h = th.row_h(&row);
            if u.vis(y, h) {
                let e = u.enter(id("in", key), i);
                u.fade(e, |u| u.at(0., y + (1. - e) * 22., 1., |u| {
                    let label = format!("{}, {}", f.title, f.sub);
                    if u.tap(key, 0., 0., W, h, &label) { self.emit(format!("{from}\t{}\t{}", f.key, f.state)) }
                    if !matches!(row.side, Side::Have | Side::Go) && u.tap(id("get", key), W - 104., 0., 104., h, &format!("{} {}", side_say(self, row.side), f.title)) { self.emit(format!("{from}-get\t{}\t{}", f.key, f.state)) }
                    if u.long(key) { self.emit(format!("{from}-more\t{}", f.key)) }
                    th.row(u, self, &row);
                }));
            }
            y += h;
        }
        y
    }

    /// Library songs as rows; a tap plays from there.
    pub fn songs(&mut self, u: &mut Ui, th: &'static dyn Theme, y: f32, list: &[u32], from: &str) -> f32 {
        let mut y = y;
        let now = self.now.song.as_ref().map(|s| s.id);
        let mut play = None;
        for (i, &n) in list.iter().enumerate() {
            let Some(s) = self.lib.songs.get(n as usize) else { continue };
            let h = th.row_h(&song_view(s, 0, i, "", false));
            if !u.vis(y, h) { y += h; continue }
            let s = s.clone();
            let (h, tapped) = self.song_row(u, th, y, &s, i, from, now == Some(s.id));
            if tapped { play = Some(i) }
            y += h;
        }
        if let Some(i) = play { self.play_lib(list, i) }
        y
    }
    pub fn song_row(&mut self, u: &mut Ui, th: &'static dyn Theme, y: f32, s: &Song, i: usize, from: &str, now: bool) -> (f32, bool) {
        let key = id(from, (s.id, i));
        let time = if s.ms > 0 { mmss(s.ms) } else { String::new() };
        let row = song_view(s, key, i, &time, now);
        let h = th.row_h(&row);
        if !u.vis(y, h) { return (h, false) }
        let e = u.enter(id("in", key), i);
        let hit = u.fade(e, |u| u.at(0., y + (1. - e) * 18., 1., |u| {
            let hit = u.tap(key, 0., 0., W, h, &format!("{}, {}", s.title, s.artist));
            if u.long(key) || u.tap(id("more", key), W - 52., (h - 48.) / 2., 48., 48., self.say("Pilihan lain", "More options")) { self.emit(format!("more\t{}\t{from}", s.id)) }
            th.row(u, self, &row);
            hit
        }));
        (h, hit)
    }

    fn library(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let y = th.title(u, self, th.word(2, self), false);
        let names = [self.say("Album", "Albums"), self.say("Lagu", "Songs"), "Playlist", self.say("Artis", "Artists")];
        let (top, pick) = th.chips(u, self, y, "lib", &names, self.lib_tab);
        if let Some(i) = pick { self.lib_tab = i; u.st.rewind(id("lib", 0)) }
        let foot = self.foot(u);
        let tab = self.lib_tab;
        if tab == 0 && self.lib.albums.is_empty() && self.loaded { self.note(u, th, y + 50., self.say("Album muncul di sini setelah ada lagu di HP.", "Albums show up here once there are songs on the phone.")); return }
        u.scroll(id("lib", tab), 0., top, W, u.h - top, |u| {
            let mut y = 6.;
            match tab {
                0 => {
                    let albums = std::mem::take(&mut self.lib.albums);
                    for (i, pair) in albums.chunks(2).enumerate() {
                        let h = th.card_h();
                        if u.vis(y, h) { for (j, a) in pair.iter().enumerate() {
                            let (key, e) = (id("alb", &a.key), u.enter(id("albin", &a.key), i));
                            u.fade(e, |u| u.at(20. + j as f32 * 164., y + (1. - e) * 20., 1., |u| {
                                if u.tap(key, 0., 0., 156., h - 8., &format!("{}, {}", a.title, a.artist)) { self.push(Page::Album(a.key.clone())) }
                                th.card(u, self, key, a.art, &a.title, &a.artist, seed(&a.title));
                            }));
                        } }
                        y += h;
                    }
                    self.lib.albums = albums;
                }
                1 => {
                    if th.button(u, id("mixall", 0), 20., y, 320., self.say("Acak semua", "Shuffle all"), Some(Ic::Shuffle), true) { self.act(Act::Mix) }
                    let all: Vec<u32> = (0..self.lib.songs.len() as u32).collect();
                    y = self.songs(u, th, y + 68., &all, "songs");
                }
                2 => {
                    if th.button(u, id("newlist", 0), 20., y, 320., self.say("Playlist baru", "New playlist"), Some(Ic::Plus), false) { self.emit("newlist") }
                    y += 68.;
                    let lists = std::mem::take(&mut self.lib.lists);
                    for (i, l) in lists.iter().enumerate() {
                        let n = self.count(l.songs.len());
                        y += self.plain_row(u, th, y, id("list", l.id), i, l.art, &l.name, &n, Page::List(l.id));
                    }
                    self.lib.lists = lists;
                }
                _ => {
                    let names = self.artists.clone();
                    for (i, (n, c, art)) in names.iter().enumerate() { let c = self.count(*c); y += self.plain_row(u, th, y, id("artist", n), i, *art, n, &c, Page::Artist(n.clone())) }
                }
            }
            y + foot
        });
    }
    #[allow(clippy::too_many_arguments)]
    pub fn plain_row(&mut self, u: &mut Ui, th: &'static dyn Theme, y: f32, key: u64, i: usize, art: i64, title: &str, sub: &str, to: Page) -> f32 {
        let row = Row { id: key, i, art, title, sub, right: "", side: Side::Go, now: false, ms: 0, mb: 0., seed: seed(title) };
        let h = th.row_h(&row);
        if u.vis(y, h) {
            let e = u.enter(id("in", key), i);
            u.fade(e, |u| u.at(0., y + (1. - e) * 18., 1., |u| { if u.tap(key, 0., 0., W, h, &format!("{title}, {sub}")) { self.push(to) } th.row(u, self, &row) }));
        }
        h
    }

    fn downloads(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let y = th.title(u, self, th.word(3, self), false);
        let note = self.loads.note.clone();
        let l = th.look();
        if !note.is_empty() { u.fit(20., y + 16., 15., &note, l.body, l.soft, 320., A::L); }
        let top = y + if note.is_empty() { 4. } else { 30. };
        let foot = self.foot(u);
        if self.loads.items.is_empty() {
            self.note(u, th, top, self.say("Belum ada unduhan. Lagu yang kamu unduh tampil di sini.", "No downloads yet. Songs you download show up here."));
            self.extras(u, th, top + 110.);
            return;
        }
        let items = std::mem::take(&mut self.loads.items);
        u.scroll(id("loads", 0), 0., top, W, u.h - top, |u| {
            self.extras(u, th, 4.);
            self.found(u, th, 72., &items, "load") + foot
        });
        if self.loads.items.is_empty() { self.loads.items = items }
    }

    // the way to what only the classic screens have
    fn extras(&mut self, u: &mut Ui, th: &'static dyn Theme, y: f32) {
        if th.button(u, id("upl", 0), 20., y, 156., self.say("Transfer", "Transfers"), None, false) { self.emit("transfers") }
        if th.button(u, id("upl", 1), 184., y, 156., self.say("Setelan", "Settings"), None, false) { self.emit("settings") }
    }

    fn page(&mut self, u: &mut Ui, th: &'static dyn Theme, p: &Page) {
        let foot = self.foot(u);
        let (title, sub, art, list, from, extra): (String, String, i64, Vec<u32>, &str, u8) = match p {
            Page::Themes => return self.picker(u, th),
            Page::Queue => return self.queue(u, th),
            Page::Remote(k) => return self.remote_page(u, th, k),
            Page::Album(k) => { let Some(a) = self.lib.albums.iter().find(|a| &a.key == k) else { return }; (a.title.clone(), a.artist.clone(), a.art, a.songs.clone(), "album", 0) }
            Page::List(k) => { let Some(a) = self.lib.lists.iter().find(|a| &a.id == k) else { return }; (a.name.clone(), "Playlist".into(), a.art, a.songs.clone(), "list", 1) }
            Page::Artist(k) => { let l: Vec<u32> = self.lib.songs.iter().enumerate().filter(|(_, s)| &s.artist == k).map(|(i, _)| i as u32).collect(); (k.clone(), String::new(), 0, l, "artist", 0) }
        };
        let top = u.top;
        let sub = [sub, self.count(list.len()), mmss(self.time_of(&list))].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        let key = match p { Page::Album(k) | Page::Artist(k) => id("pg", k), Page::List(k) => id("pg", k), _ => 0 };
        let listed = if let Page::List(k) = p { format!("{from}:{k}") } else { from.to_owned() };
        u.scroll(key, 0., top, W, u.h - top, |u| {
            let mut y = self.head(u, th, art, &title, &sub, extra, p);
            if !list.is_empty() {
                if th.button(u, id("pplay", key), 20., y, 156., self.say("Putar", "Play"), Some(Ic::Play), true) { self.play_lib(&list, 0) }
                if th.button(u, id("pmix", key), 184., y, 156., self.say("Acak", "Shuffle"), Some(Ic::Shuffle), false) { let l = self.pick(&list); let ids: Vec<_> = l.iter().map(|s| s.id.to_string()).collect(); self.emit(format!("mixof\t{}", ids.join(","))) }
                y += 68.;
            } else { self.note(u, th, y, self.say("Belum ada lagu. Tambahkan lewat titik tiga di sebelah lagu.", "No songs yet. Add them from the dots next to a song.")); y += 110. }
            y = self.songs(u, th, y, &list, &listed);
            y + foot
        });
    }
    #[allow(clippy::too_many_arguments)]
    fn head(&mut self, u: &mut Ui, th: &'static dyn Theme, art: i64, title: &str, sub: &str, extra: u8, p: &Page) -> f32 {
        let l = th.look();
        if u.tap(id("back", 0), 8., 4., 48., 48., self.say("Kembali", "Back")) { self.back() }
        icon(u, Ic::Back, 32., 28., 24., l.ink, l.stroke);
        if extra == 1 && let Page::List(k) = p {
            if u.tap(id("plmore", 0), W - 56., 4., 48., 48., self.say("Pilihan playlist", "Playlist options")) { self.emit(format!("list-more\t{k}")) }
            icon(u, Ic::Dots, W - 32., 28., 24., l.ink, l.stroke);
        }
        let mut y = 64.;
        if art != 0 { th.big_cover(u, self, art, 20., y, 150., seed(title)); y += 150. }
        let y = u.para(20., y + 44., 34., 24., 1.08, title, l.title, l.ink, 320., 3, A::L) + 4.;
        u.fit(20., y - 8., 15., sub, l.body, l.soft, 320., A::L);
        y + 14.
    }

    fn queue(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let (foot, top) = (self.foot(u), u.top);
        let songs = self.now.queue.clone();
        let sub = format!("{}, {}", self.count(songs.len()), mmss(songs.iter().map(|s| s.ms).sum()));
        let first = id("queue", 0);
        u.scroll(first, 0., top, W, u.h - top, |u| {
            let title = self.say("Antrean", "Queue");
            let mut y = self.head(u, th, 0, title, &sub, 0, &Page::Queue);
            if songs.iter().any(|s| s.stream) {
                if th.button(u, id("qget", 0), 20., y, 320., self.say("Unduh antrean", "Download queue"), Some(Ic::Down), true) { self.emit("getqueue") }
                y += 68.;
            }
            for (i, s) in songs.iter().enumerate() {
                let (h, hit) = self.song_row(u, th, y, s, i, "queue", i as i32 == self.now.index);
                if hit { self.emit(format!("jump\t{i}")) }
                y += h;
            }
            y + foot
        });
    }

    fn remote_page(&mut self, u: &mut Ui, th: &'static dyn Theme, key: &str) {
        let (foot, top) = (self.foot(u), u.top);
        let here = self.remote.key == key;
        let (songs, title, sub, art, list, status) = if here { (self.remote.songs.clone(), self.remote.title.clone(), self.remote.sub.clone(), self.remote.art, self.remote.list, self.remote.status) } else { (vec![], String::new(), String::new(), 0, false, 1) };
        let now = self.now.song.as_ref().map(|s| s.id);
        u.scroll(id("remote", key), 0., top, W, u.h - top, |u| {
            let sub = [sub, if songs.is_empty() { String::new() } else { self.count(songs.len()) }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            let mut y = self.head(u, th, art, &title, &sub, 0, &Page::Queue);
            if songs.is_empty() {
                if status == 1 { th.loading(u, self, y) } else { self.note(u, th, y, self.say("Halaman ini tidak bisa dibuka. Cek sambungan internet.", "This page could not be opened. Check the connection.")) }
                return y + 200.;
            }
            if th.button(u, id("rplay", 0), 20., y, 156., self.say("Putar", "Play"), Some(Ic::Play), true) { self.play(&songs, 0) }
            let get = if list { self.say("Unduh playlist", "Get playlist") } else { self.say("Unduh semua", "Download all") };
            if th.button(u, id("rget", 0), 184., y, 156., get, Some(Ic::Down), false) { self.emit(format!("getpage\t{key}")) }
            y += 68.;
            let mut play = None;
            for (i, s) in songs.iter().enumerate() {
                let (h, hit) = self.song_row(u, th, y, s, i, "remote", now == Some(s.id));
                if hit { play = Some(i) }
                y += h;
            }
            if let Some(i) = play { self.play(&songs, i) }
            y + foot
        });
    }

    // every theme as a live miniature of its own home screen
    fn picker(&mut self, u: &mut Ui, th: &'static dyn Theme) {
        let (foot, top, l) = (self.foot(u), u.top, th.look());
        u.scroll(id("picker", 0), 0., top, W, u.h - top, |u| {
            let title = self.say("Tema", "Themes");
            let sub = self.say("Ketuk untuk memakai", "Tap to use");
            let mut y = self.head(u, th, 0, title, sub, 0, &Page::Themes);
            let (w, tall) = (152., 330.);
            let chosen = self.env.theme;
            for n in 0..=themes::COUNT as usize {
                let (cx, cy) = (20. + (n % 2) as f32 * 168., y + (n / 2) as f32 * (tall + 52.));
                if !u.vis(cy, tall + 52.) { continue }
                let key = id("pick", n);
                let name = if n == 0 { self.say("Klasik", "Classic") } else { themes::get(n as u8).name() };
                let hit = u.tap(key, cx, cy, w, tall + 40., name);
                let p = u.press(key);
                let on = u.spring(id("pon", n), f32::from(n == chosen as usize));
                u.at(cx + w * 0.02 * p, cy + tall * 0.02 * p, 1. - 0.04 * p, |u| {
                    if on > 0. { u.frame(-5. * on, -5. * on, w + 10. * on, tall + 10. * on, 22., 3. * on, l.accent) }
                    u.clip(0., 0., w, tall, 18., |u| if n == 0 { classic(u, self, w, tall) } else { self.mini_home(u, n as u8, w / W, tall) });
                });
                u.fit(cx + 2., cy + tall + 26., 16., name, l.bold, l.ink, w, A::L);
                if hit && (n == 0 || n != chosen as usize) { self.emit(format!("theme\t{n}")); if n > 0 { self.env.theme = n as u8 } }
            }
            y += ((themes::COUNT as usize + 2) / 2) as f32 * (tall + 52.);
            y + foot
        });
    }
    fn mini_home(&mut self, u: &mut Ui, n: u8, s: f32, tall: f32) {
        let old = (u.salt, u.dead, u.h, u.top, u.bot, u.calm, u.busy, u.wake, self.env.theme);
        (u.salt, u.dead, u.h, u.top, u.bot) = (id("mini", n), true, tall / s, 20., 0.);
        self.env.theme = n;
        let th = themes::get(n);
        u.at(0., 0., s, |u| {
            th.back(u, self, 0);
            th.home(u, self);
            let bar = th.look().nav_h;
            u.at(0., u.h - bar, 1., |u| th.nav(u, self, bar));
        });
        (u.salt, u.dead, u.h, u.top, u.bot, u.calm, _, _, self.env.theme) = old;
    }
}

fn side_say(a: &App, s: Side) -> &'static str { match s { Side::Busy(_) => a.say("Batal", "Cancel"), Side::Failed => a.say("Coba lagi", "Try again"), _ => a.say("Unduh", "Download") } }
fn song_view<'a>(s: &'a Song, id: u64, i: usize, right: &'a str, now: bool) -> Row<'a> { Row { id, i, art: s.art, title: &s.title, sub: &s.artist, right, side: Side::More, now, ms: s.ms, mb: 0., seed: seed(&s.title) } }

// the look the app had before themes, for the "Classic" choice
fn classic(u: &mut Ui, a: &App, w: f32, h: f32) {
    u.rect(0., 0., w, h, hex(0xF2F2F7));
    for i in 0..6 {
        let (x, y) = (8. + (i % 2) as f32 * 70., 36. + (i / 2) as f32 * 26.);
        u.rr(x, y, 66., 22., 4., hex(0xffffff));
        u.art(a.lib.songs.get(i).map_or(0, |s| s.art), x, y, 22., 4., |u, x, y, s| u.rect(x, y, s, s, hex(0xE9758F)));
    }
    u.rr(8., 126., 60., 7., 3., hex(0x1C1C1E));
    for i in 0..2 { u.art(a.lib.albums.get(i).map_or(0, |s| s.art), 8. + i as f32 * 74., 142., 68., 7., |u, x, y, s| u.rect(x, y, s, s, hex(0xC9CAD3))) }
    u.rr(8., h - 40., w - 16., 32., 16., hex(0xffffff));
    for i in 0..4 { u.circ(28. + i as f32 * 32., h - 24., 5., if i == 0 { hex(0xD70F45) } else { hex(0x8E8E93) }) }
}
