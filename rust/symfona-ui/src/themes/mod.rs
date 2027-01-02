// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! What a theme decides, with a plain version of every part that themes replace as they like.

pub use crate::app::{Act, App, Row, Side, mmss, seed};
pub use crate::icons::{Ic, icon};
pub use crate::ui::*;
pub use femtovg::Paint;

mod t01; mod t02; mod t03; mod t04; mod t05; mod t06; mod t07; mod t08; mod t09; mod t10;
mod t11; mod t12; mod t13; mod t14; mod t15; mod t16; mod t17; mod t18; mod t19; mod t20;

pub const COUNT: u8 = 20;
static ALL: [&dyn Theme; COUNT as usize] = [&t01::T, &t02::T, &t03::T, &t04::T, &t05::T, &t06::T, &t07::T, &t08::T, &t09::T, &t10::T,
    &t11::T, &t12::T, &t13::T, &t14::T, &t15::T, &t16::T, &t17::T, &t18::T, &t19::T, &t20::T];
pub fn get(n: u8) -> &'static dyn Theme { ALL[usize::from(n.clamp(1, COUNT)) - 1] }

#[derive(Clone, Copy)]
pub struct Look {
    pub bg: C, pub ink: C, pub soft: C, pub accent: C, pub on: C, pub surface: C, pub line: C,
    pub title: F, pub bold: F, pub body: F,
    pub r: f32, pub stroke: f32, pub nav_h: f32, pub mini_h: f32, pub mini: [C; 2], pub head: f32,
}
#[allow(clippy::too_many_arguments)]
pub const fn look(bg: u32, ink: u32, soft: u32, accent: u32, on: u32, surface: u32, title: F, bold: F, body: F) -> Look {
    Look { bg: hex(bg), ink: hex(ink), soft: hex(soft), accent: hex(accent), on: hex(on), surface: hex(surface), line: al(hex(ink), 0.16), title, bold, body,
        r: 16., stroke: 2., nav_h: 68., mini_h: 66., mini: [hex(surface), hex(ink)], head: 32. }
}

/// The bar at the bottom.
pub struct Nav { pub bg: C, pub on: C, pub off: C, pub pill: Option<C>, pub icons: bool, pub size: f32, pub font: F, pub font_on: F, pub rule: f32 }

pub trait Theme: Sync {
    fn name(&self) -> &'static str;
    fn look(&self) -> Look;
    /// Colours for covers of songs without a picture.
    fn pal(&self) -> [C; 4];
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Beranda", "Home"), ("Cari", "Search"), ("Koleksi", "Library"), ("Unduhan", "Downloads")] }
    fn word(&self, i: usize, a: &App) -> &'static str { let w = self.words()[i.min(3)]; a.say(w.0, w.1) }
    /// Behind a screen: 0..3 are the tabs, 4 is a page over them.
    fn back(&self, u: &mut Ui, _a: &mut App, _level: usize) { let (h, c) = (u.h, self.look().bg); u.rect(0., 0., W, h, c) }
    fn top(&self, _a: &App, _u: &mut Ui) -> C { self.look().bg }
    fn player_top(&self, a: &App, u: &mut Ui) -> C { self.top(a, u) }
    fn home(&self, u: &mut Ui, a: &mut App);
    /// Where the way to the settings sits on the home screen, below the status bar, and its colour.
    fn gear(&self, a: &App, u: &mut Ui) -> (f32, C) {
        let (ink, dark) = (self.look().ink, lum(self.top(a, u)) < 0.3);
        (34., if dark == (lum(ink) < 0.3) { hex(if dark { 0xFFFFFF } else { 0x141414 }) } else { ink })
    }
    fn player(&self, u: &mut Ui, a: &mut App);
    /// Where the button that opens the plain seek panel sits on the player, below the status bar. None where the theme's own bar is as easy.
    fn seek_at(&self) -> Option<(f32, f32)> { Some((112., 26.)) }
    /// The home screen already shows what is playing, so it needs no bar for it.
    fn home_has_now(&self) -> bool { false }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Unduh", "Download"), ("Ada di HP", "On phone")] }

    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, seed: u64) { cover(u, self.pal(), x, y, s, seed) }

    fn title(&self, u: &mut Ui, _a: &App, text: &str, _back: bool) -> f32 {
        let (l, y) = (self.look(), u.top);
        u.fit(20., y + 48., l.head, text, l.title, l.ink, 320., A::L);
        y + 66.
    }
    /// Returns where the page goes on, and 1 for a tap on the field or 2 on its cross.
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        let l = self.look();
        u.rr(20., y, 320., 56., l.r.min(28.), l.surface);
        self.field_text(u, a, y, 56., value, hint, 20.)
    }
    #[allow(clippy::too_many_arguments)]
    fn field_text(&self, u: &mut Ui, a: &mut App, y: f32, h: f32, value: &str, hint: &str, size: f32) -> (f32, u8) {
        let (l, m) = (self.look(), y + h / 2.);
        icon(u, Ic::Search, 44., m, 23., l.ink, l.stroke);
        field_words(u, a, [66., y, 226., h], value, hint, size, l.bold, l.ink, l.soft, l.surface);
        (y + h + 12., field_hits(u, a, &l, [20., y, 320., h], value))
    }
    fn chips(&self, u: &mut Ui, a: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) {
        let l = self.look();
        let (size, w) = chip_sizes(u, names, l.bold, 15., 30., 8.);
        let (mut x, mut pick) = (20., None);
        for (i, n) in names.iter().enumerate() {
            let key = id(id_, i);
            if u.tap(key, x, y, w[i], 40., n) { pick = Some(i) }
            let (p, s) = (u.press(key), u.spring(id("chip", key), f32::from(i == on)));
            grow(u, p, x, y, w[i], 40., |u| {
                u.rr(x, y, w[i], 40., l.r.min(20.), mix(l.surface, l.ink, s));
                u.text(x + w[i] / 2., y + 25.5, size, n, l.bold, mix(l.ink, l.bg, s), A::M);
            });
            x += w[i] + 8.;
        }
        let _ = a;
        (y + 54., pick)
    }
    #[allow(clippy::too_many_arguments)]
    fn button(&self, u: &mut Ui, id_: u64, x: f32, y: f32, w: f32, text: &str, ic: Option<Ic>, main: bool) -> bool {
        let l = self.look();
        let hit = u.tap(id_, x, y, w, 56., text);
        let p = u.press(id_);
        grow(u, p, x, y, w, 56., |u| {
            if main { u.rr(x, y, w, 56., l.r, l.accent) } else { u.frame(x, y, w, 56., l.r, 1.6, al(l.ink, 0.5)) }
            inside(u, x, y, w, 56., text, ic, l.bold, 17., if main { l.on } else { l.ink }, l.stroke);
        });
        hit
    }
    fn row_h(&self, _r: &Row) -> f32 { 72. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) { self.plain_row(u, a, r, 72.) }
    fn plain_row(&self, u: &mut Ui, a: &App, r: &Row, h: f32) {
        let l = self.look();
        under(u, r, h, al(l.ink, 0.07));
        let m = h / 2.;
        u.art(r.art, 20., m - 26., 52., l.r.min(14.), |u, x, y, s| self.blank(u, x, y, s, r.seed));
        let room = W - 86. - side_room(r);
        u.fit(86., m - 2., 17., r.title, l.bold, if r.now { l.accent } else { l.ink }, room, A::L);
        sub(u, r, 86., m + 18., 14., l.body, l.soft, room);
        self.side(u, a, r, W - 44., m);
    }
    /// The right end of a row.
    fn side(&self, u: &mut Ui, _a: &App, r: &Row, x: f32, y: f32) {
        let l = self.look();
        match r.side {
            Side::Get => { let p = u.press(id("get", r.id)); grow(u, p, x - 24., y - 24., 48., 48., |u| { u.rr(x - 24., y - 24., 48., 48., l.r.min(24.), l.accent); icon(u, Ic::Down, x, y, 24., l.on, l.stroke) }) }
            Side::Busy(p) => { u.ring(x, y, 20., 5., al(l.accent, 0.22)); u.arc(x, y, 20., -90., -90. + 360. * p.max(0.02), 5., l.accent, true); u.clock(x, y + 4.6, 13., &format!("{:.0}", p * 100.), l.bold, l.ink, A::M); }
            s => mark(u, s, x + 12., y, l.ink, l.soft, l.stroke),
        }
    }
    fn card_h(&self) -> f32 { 214. }
    /// An album in the library grid, 156 wide.
    #[allow(clippy::too_many_arguments)]
    fn card(&self, u: &mut Ui, _a: &mut App, key: u64, art: i64, title: &str, by: &str, seed: u64) {
        let (l, p) = (self.look(), u.press(key));
        grow(u, p, 0., 0., 156., 156., |u| u.art(art, 0., 0., 156., l.r, |u, x, y, s| self.blank(u, x, y, s, seed)));
        u.fit(0., 176., 16., title, l.bold, l.ink, 154., A::L);
        u.fit(0., 194., 14., by, l.body, l.soft, 154., A::L);
    }
    #[allow(clippy::too_many_arguments)]
    fn big_cover(&self, u: &mut Ui, _a: &App, art: i64, x: f32, y: f32, s: f32, seed: u64) { let r = self.look().r; u.art(art, x, y, s, r, |u, x, y, s| self.blank(u, x, y, s, seed)) }
    /// Three bars that take turns while something is fetched.
    fn loading(&self, u: &mut Ui, _a: &App, y: f32) {
        let (l, t) = (self.look(), u.t());
        for i in 0..3 { let k = if u.calm { 0.5 } else { (t * 5. - i as f32 * 0.9).sin() * 0.5 + 0.5 }; u.rr(168. + i as f32 * 10., y + 60. - 14. * k, 6., 12. + 28. * k, 3., l.accent) }
        u.flow(true);
    }
    fn mini(&self, u: &mut Ui, a: &mut App, y: f32) {
        let (l, h) = (self.look(), self.look().mini_h);
        u.rect(0., y, W, h, l.mini[0]);
        mini_words(u, a, self.as_dyn(), y, h, 12., l.r.min(12.), l.mini[1], l.bold, l.body, l.stroke);
        let p = a.part_u(u);
        u.rect(0., y, W, 2.5, al(l.mini[1], 0.15));
        u.rect(0., y, W * p, 2.5, if l.mini[0] == l.accent { l.mini[1] } else { l.accent });
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32);
    fn as_dyn(&self) -> &dyn Theme;
}

// ---- parts themes are put together from ----

/// The page for an album, from `App::tops`.
pub fn album_tap(u: &mut Ui, a: &mut App, key: &str, title: &str, x: f32, y: f32, w: f32, h: f32) -> f32 {
    let k = id("home-album", key);
    if u.tap(k, x, y, w, h, title) { a.push(crate::app::Page::Album(key.to_owned())) }
    u.press(k)
}
/// Drawn a little smaller while pressed.
pub fn grow<R>(u: &mut Ui, p: f32, x: f32, y: f32, w: f32, h: f32, go: impl FnOnce(&mut Ui) -> R) -> R {
    if p == 0. { return go(u) }
    let s = 1. - 0.05 * p;
    let (cx, cy) = (x + w / 2., y + h / 2.);
    u.at(cx * (1. - s), cy * (1. - s), s, go)
}
/// A tint behind a row that is being pressed or playing.
pub fn under(u: &mut Ui, r: &Row, h: f32, c: C) { let p = u.press(r.id); if p > 0.01 { u.rect(0., 0., W, h, al(c, p.min(1.))) } }
pub fn side_room(r: &Row) -> f32 { match r.side { Side::Nothing => 20., Side::More if !r.right.is_empty() => 92., Side::More | Side::Go | Side::Have => 58., _ => 84. } }
/// The second line, with the length of a song in front of the dots.
#[allow(clippy::too_many_arguments)]
pub fn sub(u: &mut Ui, r: &Row, x: f32, y: f32, size: f32, font: F, c: C, room: f32) {
    u.fit(x, y, size, r.sub, font, c, room, A::L);
    if matches!(r.side, Side::More) && !r.right.is_empty() { u.clock(W - 50., y - 13., size, r.right, font, c, A::R); }
}
pub fn mark(u: &mut Ui, s: Side, x: f32, y: f32, ink: C, soft: C, t: f32) {
    match s {
        Side::More => icon(u, Ic::Dots, x - 2., y, 22., soft, t), Side::Go => icon(u, Ic::Right, x - 2., y, 22., soft, t),
        Side::Have => icon(u, Ic::Check, x - 4., y, 24., ink, t), Side::Failed => icon(u, Ic::Repeat, x - 4., y, 23., ink, t), _ => {}
    }
}
/// "Download", "On phone", "62%" in the theme's own words.
pub fn side_word(t: &dyn Theme, a: &App, s: Side) -> String {
    let w = t.get_words();
    match s { Side::Get => a.say(w[0].0, w[0].1).into(), Side::Have => a.say(w[1].0, w[1].1).into(), Side::Busy(p) => format!("{:.0}%", p * 100.), Side::Failed => a.say("Coba lagi", "Try again").into(), _ => String::new() }
}
#[allow(clippy::too_many_arguments)]
pub fn inside(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, text: &str, ic: Option<Ic>, font: F, size: f32, c: C, stroke: f32) {
    let extra = if ic.is_some() { size * 1.55 } else { 0. };
    let room = w - 20. - extra;
    let full = u.width(size, text, font);
    let size = if full > room { (size * room / full).max(12.) } else { size };
    let tw = u.width(size, text, font).min(room);
    let x0 = x + (w - tw - extra) / 2.;
    if let Some(i) = ic { icon(u, i, x0 + size * 0.6, y + h / 2., size * 1.3, c, stroke) }
    u.fit(x0 + extra, y + h / 2. + size * 0.35, size, text, font, c, room, A::L);
}
#[allow(clippy::too_many_arguments)]
pub fn field_words(u: &mut Ui, a: &mut App, [x, y, w, h]: [f32; 4], value: &str, hint: &str, size: f32, font: F, ink: C, soft: C, bg: C) {
    a.entry = [x, y, w, h, size];
    a.entry_ink = [ink, bg];
    if a.typing_now { return } // the phone's own text field is on top, so paste and selection work
    if value.is_empty() { u.fit(x, y + h / 2. + size * 0.34, (size - 3.).max(15.), hint, F { w: 500., ..font }, soft, w, A::L); } else { u.fit(x, y + h / 2. + size * 0.34, size, value, font, ink, w, A::L); }
}
pub fn field_hits(u: &mut Ui, a: &App, l: &Look, [x, y, w, h]: [f32; 4], value: &str) -> u8 {
    let mut hit = u8::from(u.tap(id("field", 0), x, y, w, h, a.say("Kolom pencarian", "Search field")));
    if !value.is_empty() {
        if u.tap(id("field", 1), x + w - 50., y + h / 2. - 24., 48., 48., a.say("Hapus tulisan", "Clear")) { hit = 2 }
        icon(u, Ic::X, x + w - 26., y + h / 2., 21., l.ink, l.stroke);
    }
    hit
}
pub fn chip_sizes(u: &mut Ui, names: &[&str], font: F, size: f32, pad: f32, gap: f32) -> (f32, Vec<f32>) {
    let words: f32 = names.iter().map(|n| u.width(size, n, font)).sum();
    let n = names.len() as f32;
    let k = ((320. - gap * (n - 1.) - 12. * n) / words).min(1.);
    let pad = ((320. - gap * (n - 1.) - words * k) / n).min(pad);
    (size * k, names.iter().map(|s| u.width(size * k, s, font) + pad).collect())
}
/// Words with a line that slides under the chosen one.
#[allow(clippy::too_many_arguments)]
pub fn underlined(u: &mut Ui, y: f32, id_: &str, names: &[&str], on: usize, font: F, size: f32, ink: C, on_ink: C, bar: C, t: f32) -> (f32, Option<usize>) {
    let (size, w) = chip_sizes(u, names, font, size, 4., 18.);
    let (mut x, mut pick, mut at) = (20., None, (20., 10.));
    for (i, n) in names.iter().enumerate() {
        if u.tap(id(id_, i), x - 6., y, w[i] + 12., 44., n) { pick = Some(i) }
        u.text(x, y + 27., size, n, font, if i == on { on_ink } else { ink }, A::L);
        if i == on { at = (x, w[i] - 4.) }
        x += w[i] + 18.;
    }
    let (lx, lw) = (u.spring(id("ulx", id_), at.0), u.spring(id("ulw", id_), at.1));
    u.rect(lx, y + 36., lw, t, bar);
    (y + 52., pick)
}
#[allow(clippy::too_many_arguments)]
pub fn mini_words(u: &mut Ui, a: &mut App, t: &dyn Theme, y: f32, h: f32, x: f32, r: f32, c: C, bold: F, body: F, stroke: f32) {
    let Some(s) = a.now.song.clone() else { return };
    let m = y + h / 2.;
    if r >= 0. { u.art(s.art, x, m - 22., 44., r, |u, x, y, z| t.blank(u, x, y, z, seed(&s.title))) }
    let tx = if r >= 0. { x + 56. } else { x + 8. };
    let e = a.fresh(u);
    u.fade(e, |u| { u.fit(tx, m - 2., 16., &s.title, bold, c, 246. - tx, A::L); u.fit(tx, m + 16., 13.5, &s.artist, body, al(c, 0.8), 246. - tx, A::L); });
    ctl(u, a, Act::Toggle, 276., m, 30., c, stroke);
    ctl(u, a, Act::Next, 328., m, 26., c, stroke);
}
/// An icon button. Play, pause, like, shuffle and repeat show their own state.
pub fn ctl(u: &mut Ui, a: &mut App, act: Act, x: f32, y: f32, s: f32, c: C, t: f32) {
    let p = a.btn_at(u, act, x, y, s.max(48.));
    u.at(x * 0.14 * p, y * 0.14 * p, 1. - 0.14 * p, |u| face(u, a, act, x, y, s, c, t));
}
#[allow(clippy::too_many_arguments)]
pub fn face(u: &mut Ui, a: &App, act: Act, x: f32, y: f32, s: f32, c: C, t: f32) {
    let ic = match act {
        Act::Toggle => return a.play_icon(u, x, y, s, c),
        Act::Next => Ic::Next, Act::Prev => Ic::Prev, Act::Queue => Ic::List, Act::Close => Ic::Chevron, Act::More => Ic::Dots, Act::Timer(_) => Ic::Moon, Act::Mix => Ic::Shuffle, Act::Resume | Act::Open => Ic::Play,
        Act::Love => {
            let k = u.spring_as(id("love", 0), f32::from(a.now.loved), f32::from(a.now.loved), 0.3, 0.45);
            icon(u, Ic::Heart, x, y, s, c, t);
            if k > 0.01 { icon(u, Ic::HeartOn, x, y, s * k, c, t) }
            return;
        }
        Act::Shuffle | Act::Repeat => {
            let on = if act == Act::Shuffle { a.now.shuffle } else { a.now.repeat > 0 };
            let k = u.spring(id("state", format!("{act:?}")), f32::from(on));
            icon(u, if act == Act::Shuffle { Ic::Shuffle } else { Ic::Repeat }, x, y, s, al(c, 0.55 + 0.45 * k), t);
            if k > 0.01 { u.circ(x, y + s * 0.78, 2.6 * k, c) }
            if act == Act::Repeat && a.now.repeat == 2 { u.text(x, y + s * 0.17, s * 0.42, "1", f(Face::PopB, 600), c, A::M) }
            return;
        }
    };
    icon(u, ic, x, y, s, c, t);
}
/// Shuffle, like, repeat, queue and more in one line.
#[allow(clippy::too_many_arguments)]
pub fn extras(u: &mut Ui, a: &mut App, y: f32, x0: f32, x1: f32, s: f32, c: C, t: f32) {
    for (i, act) in [Act::Shuffle, Act::Repeat, Act::Love, Act::Queue, Act::More].into_iter().enumerate() { ctl(u, a, act, lerp(x0, x1, i as f32 / 4.), y, s, c, t) }
}
/// Previous, play, next, spread around the middle.
#[allow(clippy::too_many_arguments)]
pub fn trio(u: &mut Ui, a: &mut App, y: f32, gap: f32, side: f32, mid: f32, c: C, mid_c: C) {
    ctl(u, a, Act::Prev, 180. - gap, y, side, c, 2.);
    ctl(u, a, Act::Toggle, 180., y, mid, mid_c, 2.);
    ctl(u, a, Act::Next, 180. + gap, y, side, c, 2.);
}
/// A round play button with the two beside it.
#[allow(clippy::too_many_arguments)]
pub fn round_trio(u: &mut Ui, a: &mut App, y: f32, r: f32, gap: f32, c: C, bg: C, fg: C) {
    let p = a.btn_at(u, Act::Toggle, 180., y, r * 2.);
    u.circ(180., y, r * (1. - 0.07 * p), bg);
    a.play_icon(u, 180., y, r * 0.92, fg);
    ctl(u, a, Act::Prev, 180. - gap, y, 34., c, 2.);
    ctl(u, a, Act::Next, 180. + gap, y, 34., c, 2.);
}
/// A plain seek bar with a handle that grows under the finger.
#[allow(clippy::too_many_arguments)]
pub fn seekbar(u: &mut Ui, a: &mut App, x: f32, y: f32, w: f32, t: f32, r: f32, base: C, on: C, knob: f32) -> f32 {
    let held = a.scrub(u, x - 8., y - 24., w + 16., 48., |px, _| (px - x) / w);
    let (p, k) = (a.part_u(u), u.spring_as(id("knob", 0), 0., f32::from(held), 0.25, 0.8));
    let t = t * (1. + 0.5 * k);
    u.rr(x, y - t / 2., w, t, r, base);
    u.rr(x, y - t / 2., (w * p).max(t.min(w)), t, r, on);
    if knob > 0. { u.circ(x + w * p, y, knob * (1. + 0.6 * k), on) }
    p
}
/// Called for each tab: its words, where it is, and how chosen it is.
pub fn tabs(u: &mut Ui, a: &mut App, t: &dyn Theme, slots: [[f32; 4]; 4], mut go: impl FnMut(&mut Ui, usize, &'static str, f32, f32)) {
    for (i, r) in slots.into_iter().enumerate() {
        let (key, name) = (id("tab", i), t.word(i, a));
        if u.tap(key, r[0], r[1], r[2], r[3], name) {
            a.home();
            a.set_tab(i);
        }
        let (p, on) = (u.press(key), u.spring_as(id("tabon", i), f32::from(a.tab == i), f32::from(a.tab == i), 0.3, 0.85));
        go(u, i, name, on, p);
    }
}
pub fn nav_bar(u: &mut Ui, a: &mut App, t: &dyn Theme, bar: f32, n: Nav) {
    let h = bar - u.bot;
    u.rect(0., 0., W, bar, n.bg);
    if n.rule > 0. { u.rect(0., 0., W, n.rule, n.off) }
    if let Some(c) = n.pill {
        let x = u.spring_as(id("pill", 0), a.tab as f32, a.tab as f32, 0.34, 0.82);
        if n.icons { u.rr(13. + x * 90., h / 2. - 27., 64., 32., 16., c) } else { u.rr(4. + x * 88., h / 2. - 20., 88., 40., 20., c) }
    }
    tabs(u, a, t, [0, 1, 2, 3].map(|i| [i as f32 * 90., 0., 90., bar]), |u, i, name, on, p| {
        let (x, c, font) = (45. + i as f32 * 90., mix(n.off, n.on, cl(on)), if on > 0.5 { n.font_on } else { n.font });
        let size = { let w = u.width(n.size, name, font); if w > 86. { n.size * 86. / w } else { n.size } };
        if n.icons {
            icon(u, [Ic::Home, Ic::Search, Ic::Lib, Ic::Down][i], x, h / 2. - 11. - 2. * p, 24., c, t.look().stroke);
            u.text(x, h / 2. + 20., size, name, font, c, A::M);
        } else { u.text(x, h / 2. + size * 0.35, size, name, font, c, A::M) }
    });
}
/// Shapes in place of a missing cover, always the same for one song.
pub fn cover(u: &mut Ui, pal: [C; 4], x: f32, y: f32, s: f32, seed: u64) {
    let k = (seed >> 8) as usize % 4;
    let [a, b, d] = [pal[k], pal[(k + 1 + (seed >> 12) as usize % 3) % 4], pal[(k + 1 + ((seed >> 12) as usize + 1) % 3) % 4]];
    u.at(x, y, s / 100., |u| {
        u.rect(0., 0., 100., 100., a);
        match seed % 4 {
            0 => { u.circ(74., 28., 12., d); u.path("M0 62L44 34 100 66V100H0z", b) }
            1 => { for r in [40., 29., 18.] { u.ring(50., 50., r, 5., b) } u.circ(50., 50., 8., d) }
            2 => for (j, h) in [30., 52., 40., 70., 60.].into_iter().enumerate() { u.rect(14. + j as f32 * 15., 84. - h, 10., h, if j == 3 { d } else { b }) },
            _ => { u.circ(34., 58., 22., b); u.circ(62., 50., 28., b); u.circ(76., 22., 11., d) }
        }
    });
}
