// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Sampul Depan: a magazine whose colour comes from the cover, with the title cut by the picture.
use super::*;
pub struct T;

const H: F = f(Face::Bodoni, 600).sp(-0.03);
const I: F = f(Face::BodoniI, 500);
const B: F = f(Face::Public, 650);
const X: F = f(Face::Public, 430);
const K: u32 = 0x3A0A1E;
const ED: [(u32, u32); 5] = [(0x0F4C4A, 0xFFF7F8), (0x7A0F33, 0xF0B7C6), (0xF0B7C6, 0x7A0F33), (0xE9EFE6, 0x0F4C4A), (0x1D2B5C, 0xF2D7C9)];

/// Paper and ink for a cover: from its picture, or one of the house pairs.
fn pair(u: &mut Ui, art: i64, seed: u64) -> (C, C) {
    if let Some([c, _]) = u.tone(art) {
        // pale and even enough for dark print
        let paper = mix(c, hex(0xFFFFFF), if lum(c) > 0.35 { 0.25 } else { 0.55 });
        return (paper, mix(c, hex(0), 0.82));
    }
    let p = ED[(seed % 5) as usize];
    (hex(p.0), hex(p.1))
}
impl Theme for T {
    fn name(&self) -> &'static str { "Sampul Depan" }
    fn look(&self) -> Look { Look { r: 0., stroke: 1.6, line: hex(0xD9A3B2), head: 42., nav_h: 64., mini: [hex(0x7A0F33), hex(0xFFF7F8)], ..look(0xFFF7F8, K, 0x6E4252, 0x7A0F33, 0xFFF7F8, 0xF8E3E9, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(0x7A0F33), hex(0xF0B7C6), hex(0x0F4C4A), hex(0xFFF7F8)] }
    fn top(&self, a: &App, u: &mut Ui) -> C {
        if a.tab != 0 || !a.pages.is_empty() || u.offset(id("home", 0)) > 340. { return self.look().bg }
        match a.tops.first() { Some(t) => pair(u, t.art, t.seed).0, None => self.look().bg }
    }
    fn player_top(&self, a: &App, u: &mut Ui) -> C { a.now.song.as_ref().map_or(hex(0xEE9DB3), |s| ground(u, s.art)) }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        let l = self.look();
        field_words(u, a, [20., y, 272., 62.], value, hint, 36., I, l.ink, l.soft, l.bg);
        u.rect(20., y + 62., 320., 2., l.ink);
        if value.is_empty() { icon(u, Ic::Search, 322., y + 32., 26., l.ink, 1.5) }
        (y + 70., field_hits(u, a, &l, [20., y, 320., 62.], value))
    }
    fn chips(&self, u: &mut Ui, _: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) { underlined(u, y, id_, names, on, B, 15.5, hex(0x6E4252), hex(K), hex(K), 2.) }
    fn row_h(&self, _: &Row) -> f32 { 80. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let l = self.look();
        under(u, r, 80., hex(0xF8E3E9));
        let song = matches!(r.side, Side::More | Side::Go);
        let x = if song { u.art(r.art, 20., 12., 56., 0., |u, x, y, s| self.blank(u, x, y, s, r.seed)); 90. } else { 20. };
        let room = W - x - if song { side_room(r) } else { 124. };
        u.fit(x, 39., 23., r.title, f(if r.now { Face::BodoniI } else { Face::Bodoni }, 540).sp(-0.015), if r.now { l.accent } else { l.ink }, room, A::L);
        sub(u, r, x, 60., 14., X, l.soft, room);
        if song { mark(u, r.side, 342., 40., l.ink, l.ink, 1.6) } else {
            let (w, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            let n = u.width(16., &w, B);
            u.text(340., 46., 16., &w, B, l.ink, A::R);
            if matches!(r.side, Side::Get | Side::Failed) { u.rect(340. - n, 52., n * (1. - p), 1.5, l.ink) }
            if let Side::Busy(k) = r.side { u.rect(20., 78., 320. * k, 2., l.accent) }
        }
        u.rect(20., 79., 320., 1., l.line);
    }
    fn gear(&self, a: &App, u: &mut Ui) -> (f32, C) { (34., a.tops.first().map(|h| (h.art, h.seed)).map_or(self.look().ink, |(art, s)| pair(u, art, s).1)) }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        let Some(h) = tops.first().cloned() else { return };
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            let (bg, ink) = pair(u, h.art, h.seed);
            let tall = t + 396.;
            let p = album_tap(u, a, &h.key, &h.title, 0., 0., W, tall);
            // the picture lags behind the page while it scrolls
            let off = u.offset(id("home", 0));
            u.clip(0., 0., W, tall, 0., |u| {
                u.rect(0., 0., W, tall, bg);
                let (cx, cy, r) = (214., t + 236. + off * 0.28, 112. * (1. - 0.04 * p));
                u.art_circ(h.art, cx, cy, r, |u| { u.circ(cx, cy, r, ink); for k in [0.82, 0.62, 0.42] { u.ring(cx, cy, r * k, 5., bg) } });
                u.at(0., t + off * 0.12, 1., |u| u.path("M0 396V318q90 -60 180 -18t180 -36v140z", mix(bg, hex(0), 0.3)));
            });
            u.para(20., t + 68., 64., 30., 1.02, &h.title, H, ink, 272., 3, A::L);
            let on = if lum(bg) > 0.3 { hex(0xFFFFFF) } else { ink };
            u.fit(20., tall - 42., 16., &h.artist, X, on, 250., A::L);
            u.fit(20., tall - 19., 16., &format!("{}, {}", a.count(h.n), mmss(h.ms)), X, on, 250., A::L);
            if u.tap(id("hplay", 0), 276., tall - 78., 64., 64., a.say("Putar", "Play")) { let s = a.lib.albums.iter().find(|x| x.key == h.key).map(|x| x.songs.clone()).unwrap_or_default(); a.play_lib(&s, 0); a.open = true }
            let q = u.press(id("hplay", 0));
            u.circ(308., tall - 46., 30. * (1. - 0.08 * q), hex(0xFFF7F8));
            icon(u, Ic::Play, 309., tall - 46., 26., hex(K), 2.);
            let mut y = tall + 42.;
            u.text(20., y, 26., a.say("Edisi lain", "Other issues"), H, l.ink, A::L);
            y += 18.;
            for (r, row) in tops[1..].chunks(2).enumerate().take(18) {
                if u.vis(y, 200.) { for (i, t) in row.iter().enumerate() {
                    let x = 20. + 164. * i as f32;
                    let p = album_tap(u, a, &t.key, &t.title, x, y, 156., 190.);
                    let (bg, ink) = pair(u, t.art, t.seed);
                    let e = u.enter(id("h9", (r, i)), r * 2 + i);
                    u.fade(e, |u| grow(u, p, x, y, 156., 190., |u| {
                        u.rect(x, y, 156., 190., bg);
                        let n = u.para(x + 12., y + 30., 23., 15., 1., &t.title, H, ink, 134., 3, A::L);
                        let (cy, r) = (y + 140., ((y + 182. - n) / 2.).clamp(24., 46.));
                        u.art_circ(t.art, x + 102., cy, r, |u| { u.circ(x + 102., cy, r, ink); u.ring(x + 102., cy, r * 0.7, 3., bg); u.ring(x + 102., cy, r * 0.42, 3., bg) });
                        u.fit(x + 12., y + 178., 13., &t.artist, X, ink, 44., A::L);
                    }));
                } }
                y += 200.;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { None }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        let Some(s) = a.now.song.clone() else { return };
        // the page changes colour with the cover
        let goal = ground(u, s.art);
        let (r_, g_, b_) = (u.spring_as(id("gr", 0), goal.r, goal.r, 0.7, 1.), u.spring_as(id("gr", 1), goal.g, goal.g, 0.7, 1.), u.spring_as(id("gr", 2), goal.b, goal.b, 0.7, 1.));
        u.rect(0., 0., W, u.h, C { r: r_, g: g_, b: b_, a: 1. });
        let ink = hex(K);
        ctl(u, a, Act::Close, 32., t + 26., 26., ink, 1.6);
        ctl(u, a, Act::More, 332., t + 26., 24., ink, 1.6);
        let low = b - 236.;
        let (size, lines) = { let words: Vec<&str> = s.title.split_whitespace().collect(); if words.len() == 2 { (0., vec![words[0].to_owned(), words[1].to_owned()]) } else { u.wrap(64., 30., &s.title, H, 320., 3) } };
        let e = a.fresh(u);
        let room = low - t - 50.;
        let r = (room * 0.3).clamp(84., 128.);
        // a long title sits whole under the picture, a short one runs through it
        let first = low - 14. - (lines.len() as f32 - 1.) * size * 1.04 - size * 0.8;
        let cy = if size > 0. && lines.len() > 1 { (t + 50. + room * 0.5).min(first - r - 10.) } else { t + 50. + room * 0.5 };
        let art = |u: &mut Ui| {
            let r = r * lerp(0.86, 1., e);
            u.turn(184., cy, a.turns * 12., |u| u.art_circ(s.art, 184., cy, r, |u| { u.circ(184., cy, r, hex(0x7A0F33)); for k in [0.81, 0.62, 0.44] { u.ring(184., cy, r * k, 5., goal) } u.circ(184., cy, r * 0.2, hex(0xFFF7F8)); u.circ(184. + r * 0.28, cy, 3.5, hex(0xFFF7F8)) }));
        };
        u.flow(a.now.playing);
        if size == 0. {
            // two words: one above the picture and under it, one below and over it
            let w = |u: &mut Ui, x: &str, max: f32| (max / u.width(1., x, H)).min(118.);
            let (s1, s2) = (w(u, &lines[0], 330.), w(u, &lines[1], 330.));
            u.fade(e, |u| u.text(12. - 20. * (1. - e), cy - r + s1 * 0.34, s1, &lines[0], H, ink, A::L));
            art(u);
            u.fade(e, |u| u.text(348. + 20. * (1. - e), cy + r + s2 * 0.34, s2, &lines[1], H, ink, A::R));
        } else {
            art(u);
            let y = low - 14. - (lines.len() as f32 - 1.) * size * 1.04;
            u.fade(e, |u| for (i, x) in lines.iter().enumerate() { u.fit(20., y + size * 1.04 * i as f32, size, x, H, ink, 322., A::L); });
        }
        u.fit(20., low + 32., 18., &s.artist, B, ink, 190., A::L);
        let note = a.now.note.clone();
        u.fit(340., low + 32., 14.5, &note, X, ink, 126., A::R);
        seekbar(u, a, 20., low + 66., 320., 3., 0., al(ink, 0.35), ink, 5.);
        let (now, all) = (a.clock(u), a.total());
        u.clock(20., low + 92., 15., &now, X, ink, A::L);
        u.clock(340., low + 92., 15., &all, X, ink, A::R);
        let y = low + 160.;
        round_trio(u, a, y, 40., 82., ink, ink, hex(0xFFF7F8));
        ctl(u, a, Act::Love, 36., y, 26., ink, 1.6);
        ctl(u, a, Act::Queue, 324., y, 26., ink, 1.6);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let (l, h) = (self.look(), bar - u.bot);
        u.rect(0., 0., W, bar, l.bg);
        u.rect(0., 0., W, 1., l.line);
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [i as f32 * 90., 0., 90., bar]), |u, i, name, on, _| {
            let (x, font) = (45. + 90. * i as f32, if on > 0.5 { B } else { X });
            let w = u.width(15., name, font);
            u.text(x, h / 2. + 4., 15., name, font, l.ink, A::M);
            u.rect(x - w / 2. * cl(on), h / 2. + 12., w * cl(on), 2., l.ink);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
fn ground(u: &Ui, art: i64) -> C { u.tone(art).map_or(hex(0xEE9DB3), |[c, _]| { let m = mix(c, hex(0xFFFFFF), 0.3); if lum(m) < 0.3 { mix(m, hex(0xFFFFFF), 0.42) } else { m } }) }
