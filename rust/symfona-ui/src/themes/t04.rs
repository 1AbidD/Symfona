// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Garis Waktu: the line under a song is as long as the song.
use super::*;
pub struct T;

const B: F = f(Face::Archivo, 800).wide(108.).sp(-0.03);
const M: F = f(Face::Archivo, 620);
const X: F = f(Face::Archivo, 430);
const K: u32 = 0x0A0A0A;
const U: u32 = 0x1F3BFF;

/// 320 wide is six minutes, or 60 MB for files.
fn long(r: &Row) -> f32 { if r.ms > 0 { (r.ms as f32 / 360_000. * 320.).clamp(12., 320.) } else if r.mb > 0. { (r.mb / 60. * 320.).clamp(12., 320.) } else { 0. } }

impl Theme for T {
    fn name(&self) -> &'static str { "Garis Waktu" }
    fn look(&self) -> Look { Look { r: 0., head: 42., line: hex(0xB9BFC8), nav_h: 64., mini: [hex(U), hex(0xFFFFFF)], ..look(0xFFFFFF, K, 0x4A4F57, U, 0xFFFFFF, 0xE9EDF2, B, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(0xE9EDF2), hex(K), hex(U), hex(0xFFFFFF)] }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(U) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, seed: u64) {
        u.at(x, y, s / 100., |u| { u.rect(0., 0., 100., 100., hex(0xE9EDF2)); for i in 0..5 { u.rect(16., 20. + 13. * i as f32, 20. + 48. * rnd(seed, i), 8., if i == seed % 5 { hex(U) } else { hex(K) }) } });
    }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        let l = self.look();
        field_words(u, a, [20., y, 270., 56.], value, hint, 30., f(Face::Archivo, 720).sp(-0.02), l.ink, l.soft, l.bg);
        u.rect(20., y + 56., 320., 4., l.ink);
        if value.is_empty() { icon(u, Ic::Search, 322., y + 28., 25., l.ink, 2.) }
        (y + 66., field_hits(u, a, &l, [20., y, 320., 60.], value))
    }
    fn chips(&self, u: &mut Ui, _: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) { underlined(u, y, id_, names, on, M, 16., hex(K), hex(U), hex(U), 3.) }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 62. } else { 88. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let (l, h) = (self.look(), self.row_h(r));
        under(u, r, h, al(hex(U), 0.1));
        let c = if r.now { l.accent } else { l.ink };
        let e = u.enter(id("len", r.id), r.i);
        if h < 80. {
            let room = if r.right.is_empty() { 290. } else { 236. };
            u.fit(20., 24., 17., r.title, M, c, room, A::L);
            u.fit(20., 43., 13.5, r.sub, X, if r.now { c } else { l.soft }, room, A::L);
            u.clock(308., 24., 17., r.right, M, c, A::R);
            mark(u, r.side, 346., 24., c, c, 2.);
            let w = long(r) * smooth(e);
            u.rect(20., 51., w, 5., if r.now { hex(0xC9D1FF) } else { l.ink });
            if r.now { let p = a.part_u(u); u.rect(20., 51., w * p, 5., l.accent) }
            return;
        }
        u.fit(20., 30., 20., r.title, f(Face::Archivo, 720), l.ink, 222., A::L);
        let word = side_word(self, a, r.side);
        u.fit(340., 30., 17., &word, if matches!(r.side, Side::Have) { X } else { M }, if matches!(r.side, Side::Have) { l.soft } else { l.accent }, 96., A::R);
        u.fit(20., 51., 14., r.sub, X, l.ink, 320., A::L);
        let w = long(r).max(80.) * smooth(e);
        u.rect(20., 64., w, 5., match r.side { Side::Busy(_) => hex(0xC9D1FF), Side::Have => l.ink, _ => l.line });
        if let Side::Busy(p) = r.side { u.rect(20., 64., w * p, 5., l.accent) }
        u.rect(20., 86., 320., 1., l.line);
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        let now = a.now.song.as_ref().map(|s| s.id);
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            let n = a.lib.songs.len();
            u.fit(20., t + 56., 46., &format!("{},", a.count(n)), B, l.ink, 272., A::L);
            u.clock(20., t + 101., 46., &mmss(a.total_ms), B, l.ink, A::L);
            let mut y = t + 122.;
            for t in tops.iter().take(12) {
                let Some(al_) = a.lib.albums.iter().find(|x| x.key == t.key) else { continue };
                let songs: Vec<u32> = al_.songs.iter().take(8).copied().collect();
                let h = 34. + 62. * songs.len() as f32;
                if u.vis(y, h) {
                    album_tap(u, a, &t.key, &t.title, 0., y, W, 34.);
                    u.fit(20., y + 24., 14., &format!("{}, {}", t.title, t.artist), X, l.soft, 300., A::L);
                    icon(u, Ic::Right, 332., y + 19., 17., l.soft, 2.);
                    let all = al_songs(a, &t.key);
                    for (i, &n) in songs.iter().enumerate() {
                        let Some(s) = a.lib.songs.get(n as usize).cloned() else { continue };
                        let (_, hit) = a.song_row(u, self.as_static(), y + 34. + 62. * i as f32, &s, i, "home", now == Some(s.id));
                        if hit { a.play_lib(&all, i) }
                    }
                }
                y += h;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { None }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, w) = (u.h - u.bot, u.top, hex(0xFFFFFF));
        u.rect(0., 0., W, u.h, hex(U));
        ctl(u, a, Act::Close, 32., t + 26., 26., w, 2.);
        ctl(u, a, Act::More, 332., t + 26., 24., w, 2.);
        ctl(u, a, Act::Queue, 288., t + 26., 24., w, 2.);
        ctl(u, a, Act::Love, 244., t + 26., 24., w, 2.);
        let low = b - 120.;
        let room = low - t - 52.;
        let now = a.clock(u);
        let (k, n) = (if now.len() > 4 { 0.74 } else { 1. }, room / 540.);
        let big = 148. * k * n.clamp(0.75, 1.05);
        let y = t + 52. + room * 0.28;
        u.clock(12., y, big, &now, f(Face::Archivo, 800).wide(100.).sp(-0.04), w, A::L);
        let y = y + 34. * n;
        a.scrub(u, 0., y - 18., W, 60., |x, _| x / W);
        let p = a.part_u(u);
        u.rect(0., y, W, 16., hex(0x5A70FF));
        u.rect(0., y, W * p, 16., w);
        // one tick every half minute, or a step that leaves room for the numbers
        let all = a.len().max(1000) as f32 / 1000.;
        let step = [30., 60., 120., 300., 600., 1800., 3600.].into_iter().find(|s| all / s <= 7.).unwrap_or(7200.);
        let mut i = 0.;
        while i * step < all {
            let x = i * step / all * W;
            let even = i as i32 % 2 == 0;
            u.rect(x, y + 16., 2., if even { 14. } else { 8. }, hex(0x8E9DFF));
            if x < W - 30. { u.text(x + 5., y + 42., 12., &mmss((i * step * 1000.) as i64), X, w, A::L) }
            i += 1.;
        }
        let Some(s) = a.now.song.clone() else { return };
        let e = a.fresh(u);
        u.fade(e, |u| {
            let (size, lines) = u.wrap(40., 24., &s.title, B, 320., 2);
            let mut ty = low - 46. - (lines.len() as f32 - 1.) * size * 0.98;
            for x in &lines { u.fit(20., ty, size, x, B, w, 320., A::L); ty += size * 0.98 }
            u.fit(20., low - 18., 17., &s.artist, X, w, 250., A::L);
        });
        let all = a.total();
        u.clock(340., low - 18., 17., &all, X, w, A::R);
        u.rect(0., low, W, 2., hex(0x8E9DFF));
        for (act, x, wd, s) in [(Act::Prev, 0., 90., 30.), (Act::Toggle, 90., 180., 52.), (Act::Next, 270., 90., 30.)] {
            let p = a.btn(u, act, x, low + 2., wd, 118. + u.bot);
            u.rect(x, low + 2., wd, 118. + u.bot, al(w, 0.18 * p));
            face(u, a, act, x + wd / 2., low + 60., s, w, 2.);
            if x > 0. { u.rect(x - 1., low, 2., 120. + u.bot, hex(0x8E9DFF)) }
        }
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let l = self.look();
        let h = bar - u.bot;
        u.rect(0., 0., W, bar, l.bg);
        u.rect(0., 0., W, 2., l.ink);
        let x = u.spring_as(id("pill", 0), a.tab as f32, a.tab as f32, 0.28, 1.);
        u.rect(x * 90., 0., 90., 6., l.accent);
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [i as f32 * 90., 0., 90., bar]), |u, i, name, on, _| {
            let (x, c) = (12. + 90. * i as f32, mix(l.ink, l.accent, cl(on)));
            icon(u, [Ic::Home, Ic::Search, Ic::Lib, Ic::Down][i], x + 12., h / 2. - 8., 23., c, 2.);
            u.fit(x, h / 2. + 21., 13., name, if on > 0.5 { f(Face::Archivo, 800) } else { M }, c, 76., A::L);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
impl T { fn as_static(&self) -> &'static dyn Theme { &T } }
fn al_songs(a: &App, key: &str) -> Vec<u32> { a.lib.albums.iter().find(|x| x.key == key).map(|x| x.songs.clone()).unwrap_or_default() }
