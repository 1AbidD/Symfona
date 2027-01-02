// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Stabilo: a notebook where the title is highlighted as far as the song has played.
use super::*;
pub struct T;

const B: F = f(Face::Crimson, 700);
const M: F = f(Face::Crimson, 600);
const X: F = f(Face::Crimson, 430);
const I: F = f(Face::CrimsonI, 430);
const K: u32 = 0x1A1A1A;
const Y: u32 = 0xF4F000;

/// A pen stroke: not quite level, and its ends are not square.
fn pen(u: &mut Ui, x: f32, y: f32, w: f32, h: f32) { if w > 1. { u.shape(&[(x - 4., y + h * 0.1), (x + w + 2., y - h * 0.03), (x + w + 5., y + h * 0.92), (x - 1., y + h)], hex(Y)) } }

impl Theme for T {
    fn name(&self) -> &'static str { "Stabilo" }
    fn look(&self) -> Look { Look { r: 0., stroke: 1.6, line: hex(0xA8AAA3), head: 38., nav_h: 64., mini: [hex(0xF7F7F4), hex(K)], ..look(0xF7F7F4, K, 0x50524C, K, 0xF7F7F4, 0xE8E9E3, B, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(0xE8E9E3), hex(K), hex(Y), hex(0xA8AAA3)] }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        let l = self.look();
        field_words(u, a, [20., y, 270., 54.], value, hint, 30., M, l.ink, l.soft, l.bg);
        u.rect(20., y + 54., 320., 2., l.ink);
        if value.is_empty() { icon(u, Ic::Search, 322., y + 27., 25., l.ink, 1.6) }
        (y + 62., field_hits(u, a, &l, [20., y, 320., 56.], value))
    }
    fn chips(&self, u: &mut Ui, _: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) {
        let (size, w) = chip_sizes(u, names, M, 18., 6., 18.);
        let (mut x, mut pick) = (22., None);
        for (i, n) in names.iter().enumerate() {
            if u.tap(id(id_, i), x - 8., y, w[i] + 14., 44., n) { pick = Some(i) }
            let k = u.spring(id("chip", (id_, i)), f32::from(i == on));
            pen(u, x, y + 12., (w[i] - 6.) * k, 23.);
            u.text(x, y + 29., size, n, M, hex(K), A::L);
            x += w[i] + 18.;
        }
        (y + 50., pick)
    }
    fn button(&self, u: &mut Ui, id_: u64, x: f32, y: f32, w: f32, text: &str, ic: Option<Ic>, main: bool) -> bool {
        let hit = u.tap(id_, x, y, w, 56., text);
        let p = u.press(id_);
        if main || p > 0. { u.clip(x, y, w, 56., 0., |u| pen(u, x + 4., y + 6., (w - 8.) * if main { 1. } else { p }, 44.)) }
        u.frame(x, y, w, 56., 0., 2., hex(K));
        inside(u, x, y, w, 56., text, ic, M, 20., hex(K), 1.6);
        hit
    }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 66. } else { 78. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let (l, h, p) = (self.look(), self.row_h(r), u.press(r.id));
        let song = matches!(r.side, Side::More | Side::Go);
        let word = side_word(self, a, r.side);
        let room = if song { W - 20. - side_room(r) } else { 218. };
        let (w, m) = (u.width(22., r.title, M).min(room), h / 2. - 4.);
        // a finger highlights the title; so does the music
        let k = if r.now { a.part_u(u) } else if let Side::Busy(q) = r.side { q } else { 0. };
        pen(u, 20., m - 16., w * k.max(p), 23.);
        u.fit(20., m + 2., 22., r.title, M, l.ink, room, A::L);
        sub(u, r, 20., m + 23., 16., X, l.soft, room);
        if song { mark(u, r.side, 342., h / 2., l.ink, l.ink, 1.6) } else {
            let (w, line) = (u.width(18., &word, M), matches!(r.side, Side::Get | Side::Failed));
            u.text(340., h / 2. + 5., 18., &word, if line { M } else { X }, l.ink, A::R);
            if line { u.rect(340. - w, h / 2. + 10., w, 1.4, l.ink) }
        }
        u.rect(20., h - 1., 320., 1., l.line);
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 48., 40., a.say("Catatan putar,", "Listening notes,"), B, l.ink, 272., A::L);
            let day = if a.env.day.is_empty() { a.say("hari ini", "today").to_owned() } else { a.env.day.clone() };
            u.fit(20., t + 90., 40., &day, B, l.ink, 320., A::L);
            let mut y = t + 128.;
            if let Some(s) = a.song().cloned() {
                let (here, left) = (a.now.song.is_some(), (a.now.queue.len() as i32 - a.now.index - 1).max(0));
                let text = if here { format!("{} [{}] {} {}. {} {} {}.", a.say("Terakhir kamu berhenti di", "You stopped at"), s.title, a.say("menit", "at"), a.clock(u), a.say("Masih ada", "There are"), left, a.say("lagu lagi di antrean", "more songs in the queue")) }
                    else { format!("{} [{}] {} {}.", a.say("Terakhir kamu mendengar", "You last heard"), s.title, a.say("dari", "by"), s.artist) };
                y = marked(u, 20., y, 19.5, 29., &text, 320.) + 16.;
            }
            if self.button(u, id("resume", 0), 20., y, 320., a.say("Lanjutkan", "Carry on"), Some(Ic::Play), false) { a.act(Act::Resume) }
            y += 96.;
            u.text(20., y, 25., a.say("Koleksi", "Library"), B, l.ink, A::L);
            y += 10.;
            for t in tops.iter().take(30) {
                if u.vis(y, 56.) {
                    let p = album_tap(u, a, &t.key, &t.title, 0., y, W, 56.);
                    let w = u.width(22., &t.title, X).min(190.);
                    pen(u, 20., y + 15., w * p, 25.);
                    u.fit(20., y + 35., 22., &t.title, X, l.ink, 190., A::L);
                    u.fit(340., y + 35., 17., &t.artist, I, l.soft, 118., A::R);
                    u.rect(20., y + 55., 320., 1., l.line);
                }
                y += 56.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (l, b, t) = (self.look(), u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, l.bg);
        ctl(u, a, Act::Close, 32., t + 26., 26., l.ink, 1.6);
        ctl(u, a, Act::More, 332., t + 26., 24., l.ink, 1.6);
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 164.;
        let next: Vec<_> = (1..=2).filter_map(|i| a.now.queue.get((a.now.index + i).max(0) as usize).cloned()).collect();
        let after = if next.is_empty() { 0. } else { 40. + 44. * next.len() as f32 };
        let room = low - after - (t + 60.) - 84.;
        let (mut size, mut lines) = u.wrap(98., 34., &s.title, B.sp(-0.03), 318., 3);
        while size > 34. && lines.len() as f32 * size * 0.94 > room { (size, lines) = u.wrap(size * 0.92, 30., &s.title, B.sp(-0.03), 318., 3) }
        let lead = size * 0.94;
        let y = t + 60. + size * 0.72 + ((room - lines.len() as f32 * lead) * 0.3).max(0.);
        // the pen goes along the first line, then the next
        let (font, n) = (B.sp(-0.03), lines.len());
        let widths: Vec<f32> = lines.iter().map(|x| u.width(size, x, font).min(318.)).collect();
        let all: f32 = widths.iter().sum();
        let (y0, w0) = (y - size * 0.72, widths.clone());
        a.scrub(u, 10., y0, 340., lead * n as f32, move |px, py| {
            let i = (((py - y0) / lead) as usize).min(n - 1);
            (w0[..i].iter().sum::<f32>() + (px - 20.).clamp(0., w0[i])) / all
        });
        let mut left = a.part_u(u) * all;
        for (i, w) in widths.iter().enumerate() { pen(u, 20., y - size * 0.6 + lead * i as f32, left.clamp(0., *w), size * 0.78); left -= w }
        let e = a.fresh(u);
        u.fade(e, |u| for (i, x) in lines.iter().enumerate() { u.fit(20., y + lead * i as f32, size, x, font, l.ink, 322., A::L); });
        let y = y + lead * (n as f32 - 1.) + size * 0.3 + 26.;
        let by = if s.album.is_empty() { s.artist.clone() } else { format!("{}, {}", s.artist, s.album) };
        u.fit(20., y, 23., &by, I, l.ink, 320., A::L);
        let now = format!("{} {} {}", a.clock(u), a.say("dari", "of"), a.total());
        u.clock(20., y + 30., 20., &now, X, l.ink, A::L);
        if !next.is_empty() {
            let y = low - after;
            u.rect(20., y, 320., 1.5, l.ink);
            u.text(20., y + 28., 19., a.say("Sesudah ini", "After this"), B, l.ink, A::L);
            for (i, s) in next.iter().enumerate() {
                let y = y + 40. + 44. * i as f32;
                if u.tap(id("nx", i), 0., y, W, 44., &s.title) { a.emit(format!("jump\t{}", a.now.index + 1 + i as i32)) }
                u.fit(20., y + 26., 20., &s.title, X, l.ink, 250., A::L);
                u.clock(340., y + 26., 18., &mmss(s.ms), X, l.ink, A::R);
            }
        }
        let y = low + 54.;
        let p = a.btn_at(u, Act::Toggle, 180., y, 96.);
        if p > 0. { u.circ(180., y, 46. * p, hex(Y)) }
        u.ring(180., y, 46., 3., l.ink);
        a.play_icon(u, 180., y, 42., l.ink);
        ctl(u, a, Act::Prev, 70., y, 34., l.ink, 1.6);
        ctl(u, a, Act::Next, 290., y, 34., l.ink, 1.6);
        for (i, act) in [Act::Shuffle, Act::Love, Act::Repeat, Act::Queue].into_iter().enumerate() { ctl(u, a, act, 60. + 80. * i as f32, low + 134., 23., l.ink, 1.6) }
    }
    fn mini(&self, u: &mut Ui, a: &mut App, y: f32) {
        let l = self.look();
        u.rect(0., y, W, 66., l.bg);
        u.rect(0., y, W, 1.5, l.ink);
        if let Some(s) = a.now.song.clone() { let (w, p) = (u.width(16., &s.title, M).min(226.), a.part_u(u)); pen(u, 20., y + 18., w * p, 18.) }
        mini_words(u, a, self, y, 66., 12., -1., l.ink, M, X, 1.6);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let (l, h) = (self.look(), bar - u.bot);
        u.rect(0., 0., W, bar, l.bg);
        u.rect(0., 0., W, 1.5, l.ink);
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [i as f32 * 90., 0., 90., bar]), |u, i, name, on, p| {
            let (x, w) = (45. + 90. * i as f32, u.width(17., name, M));
            pen(u, x - w / 2., h / 2. - 13., w * cl(on).max(p), 22.);
            u.text(x, h / 2. + 5., 17., name, M, l.ink, A::M);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}

/// Running text where `[...]` is highlighted. Returns where it ends.
fn marked(u: &mut Ui, x: f32, y: f32, size: f32, lead: f32, text: &str, max: f32) -> f32 {
    let (space, mut cx, mut cy, mut on) = (u.width(size, "a b", X) - u.width(size, "ab", X), x, y, false);
    for (glue, word) in words(text) {
        if glue.is_empty() && cx > x { cx -= space }
        let (starts, ends) = (word.starts_with('['), word.contains(']'));
        on |= starts;
        let w: String = word.chars().filter(|c| !matches!(c, '[' | ']')).collect();
        let n = u.width(size, &w, X);
        if cx > x && cx + n > x + max { (cx, cy) = (x, cy + lead) }
        if on { u.rect(cx - 2., cy - size * 0.72, n + 4. + if ends { 0. } else { space }, size, hex(Y)) }
        u.fit(cx, cy, size, &w, X, hex(K), max, A::L);
        cx += n + space;
        if ends { on = false }
    }
    cy
}
