// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Balok: every source has its colour, and downloads are blocks that fill up and stack.
use super::*;
pub struct T;

const B: F = f(Face::Rubik, 800);
const M: F = f(Face::Rubik, 700);
const X: F = f(Face::Rubik, 430);
const K: u32 = 0x1E1450;
const O: u32 = 0xFF6B4A;
const G: u32 = 0x21C2A6;
const Y: u32 = 0xFFC933;
const V: u32 = 0x3D2C8D;
const D: u32 = 0x2A1D69;

impl Theme for T {
    fn name(&self) -> &'static str { "Balok" }
    fn look(&self) -> Look { Look { r: 0., stroke: 2.4, head: 34., mini: [hex(D), hex(0xFFFFFF)], ..look(V, 0xFFFFFF, 0xCFC6FF, Y, K, D, B, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(O), hex(G), hex(Y), hex(D)] }
    fn top(&self, a: &App, u: &mut Ui) -> C { if a.tab == 0 && a.pages.is_empty() && u.offset(id("home", 0)) < 200. { hex(Y) } else { hex(V) } }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(Y) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, seed: u64) {
        let p = self.pal();
        u.at(x, y, s / 100., |u| { let n = (seed % 4) as usize; u.rect(0., 0., 100., 100., p[n]); for i in 0..3 { let h = 25. + 65. * rnd(seed, i); u.rect(i as f32 * 33.4, 100. - h, 33.4, h, p[(n + 1 + i as usize) % 4]) } });
    }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 70. } else { 88. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        if matches!(r.side, Side::More | Side::Go) {
            if r.now { u.rect(0., 0., W, 70., hex(Y)) }
            let (ink, soft) = if r.now { (hex(K), hex(K)) } else { (hex(0xFFFFFF), hex(0xCFC6FF)) };
            under(u, r, 70., al(hex(0xFFFFFF), 0.14));
            u.art(r.art, 20., 8., 54., 0., |u, x, y, s| self.blank(u, x, y, s, r.seed));
            let room = W - 88. - side_room(r);
            u.fit(88., 32., 17.5, r.title, M, ink, room, A::L);
            sub(u, r, 88., 53., 14.5, X, soft, room);
            mark(u, r.side, 338., 35., ink, soft, 2.4);
            return;
        }
        let src = if a.tab == 1 && a.search.source == 1 { hex(G) } else { hex(O) };
        let p = u.press(r.id);
        grow(u, p * 0.5, 20., 0., 320., 80., |u| {
            u.rect(20., 0., 320., 80., hex(0xCFC6FF));
            let full = match r.side { Side::Busy(k) => k, Side::Have => 1., _ => 0. };
            u.rect(20., 0., 320. * full, 80., if matches!(r.side, Side::Have) { hex(Y) } else { src });
            u.fit(38., 35., 19., r.title, M, hex(K), 172., A::L);
            u.fit(38., 58., 14.5, r.sub, f(Face::Rubik, 500), hex(K), 172., A::L);
            let (word, q) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            if matches!(r.side, Side::Get | Side::Failed) { u.rect(250., 0., 90., 80., mix(src, hex(0xFFFFFF), 0.25 * q)); icon(u, if r.side == Side::Get { Ic::Down } else { Ic::Repeat }, 295., 40. + 5. * q, 32., hex(K), 2.6) } else { u.fit(326., 47., 18., &word, M, hex(K), 112., A::R); }
        });
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u) - 20., a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let (t, ink) = (u.top, hex(K));
            let room = (u.h - foot - t).max(560.);
            let (h1, h2, h3) = (room * 0.46, room * 0.29, room * 0.25);
            if u.tap(id("hero", 0), 0., 0., W, t + h1, a.say("Lanjut mendengarkan", "Keep listening")) { a.act(Act::Resume) }
            let p = u.press(id("hero", 0));
            u.rect(0., -400., W, 400. + t + h1, hex(Y));
            let n = a.count(a.lib.songs.len());
            u.fit(20., t + 52., 40., &n, B, ink, 320., A::L);
            u.fit(20., t + 94., 40., a.say("di HP", "on this phone"), B, ink, 320., A::L);
            // the phone's songs as a stack of blocks
            for (i, x) in tops.iter().take(7).enumerate() {
                let e = u.enter(id("stack", i), i);
                let (bw, yb) = (45., t + h1 - 104.);
                let bh = 10. + 46. * (x.n as f32 / tops.iter().map(|t| t.n).max().unwrap_or(1) as f32);
                u.rect(20. + i as f32 * bw, yb - bh * e - (1. - e) * 300., bw, bh, [hex(O), hex(G), hex(V), hex(D)][i % 4]);
            }
            if let Some(s) = a.song().cloned() {
                u.fit(20., t + h1 - 52., 17., &s.title, M, ink, 226., A::L);
                let sub = if a.now.song.is_some() { format!("{} {}", a.say("sampai di", "at"), a.clock(u)) } else { s.artist.clone() };
                u.fit(20., t + h1 - 28., 16., &sub, X, ink, 226., A::L);
                a.part_u(u);
            }
            u.circ(304., t + h1 - 56., 36. * (1. - 0.08 * p), hex(D));
            a.play_icon(u, 304., t + h1 - 56., 34., hex(Y));
            for (i, (y, h, c, name, sub, ic)) in [(t + h1, h2, O, "Soulseek", a.say("Cari file kualitas penuh", "Find full-quality files"), Ic::Search), (t + h1 + h2, h3, G, "YouTube", a.say("Dengar langsung tanpa unduh", "Listen without downloading"), Ic::Play)].into_iter().enumerate() {
                if u.tap(id("src", i), 0., y, W, h, name) { a.search.source = i as u8; a.emit(format!("source\t{i}")); a.set_tab(1) }
                let p = u.press(id("src", i));
                u.rect(0., y, W, h, mix(hex(c), hex(0xFFFFFF), 0.16 * p));
                u.text(20., y + h - 48., 34., name, B, ink, A::L);
                u.fit(20., y + h - 22., 16., sub, X, ink, 260., A::L);
                icon(u, ic, 318., y + h - 42. - 6. * p, 40., ink, 2.4);
            }
            let mut y = t + room + 40.;
            u.text(20., y, 26., a.say("Album", "Albums"), B, hex(0xFFFFFF), A::L);
            y += 16.;
            for row in tops.chunks(2).take(15) {
                if u.vis(y, 210.) { for (i, t) in row.iter().enumerate() { u.at(180. * i as f32, y, 1., |u| { let p = album_tap(u, a, &t.key, &t.title, 0., 0., 180., 210.); grow(u, p, 0., 0., 180., 180., |u| u.art(t.art, 0., 0., 180., 0., |u, x, y, s| self.blank(u, x, y, s, t.seed))); u.fit(12., 200., 15.5, &t.title, M, hex(0xFFFFFF), 160., A::L); }) } }
                y += 216.;
            }
            y + foot + 90.
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, ink) = (u.h - u.bot, u.top, hex(K));
        u.rect(0., 0., W, u.h, hex(V));
        let keys = b - 132.;
        let base = keys - 118.;
        u.rect(0., 0., W, base, hex(Y));
        ctl(u, a, Act::Close, 32., t + 26., 27., ink, 2.4);
        ctl(u, a, Act::Love, 240., t + 26., 25., ink, 2.4);
        ctl(u, a, Act::Queue, 286., t + 26., 25., ink, 2.4);
        ctl(u, a, Act::More, 332., t + 26., 25., ink, 2.4);
        let Some(s) = a.now.song.clone() else { return };
        // blocks belong to the song; they bounce while it plays
        let (sd, e) = (seed(&s.title), a.fresh(u));
        a.scrub(u, 0., t + 56., W, base - t - 56., |x, _| x / W);
        let p = a.part_u(u);
        let room = base - t - 70.;
        let live = u.spring_as(id("live", 0), 0., f32::from(a.now.playing), 0.8, 1.);
        for i in 0..12u64 {
            let beat = ((a.turns * (3.1 + rnd(sd, i + 40) * 3.)) + i as f32).sin() * 0.06 * live;
            let h = room * (0.24 + 0.68 * rnd(sd, i) + beat).clamp(0.1, 0.98) * smooth(e * 1.6 - i as f32 * 0.05);
            let (x, w) = (i as f32 * 30., 30.);
            let lit = cl(p * 12. - i as f32);
            u.rect(x, base - h, w + 0.5, h, hex(V));
            u.rect(x, base - h, w * lit + if lit > 0. { 0.5 } else { 0. }, h, hex(O));
        }
        u.flow(a.now.playing);
        u.rect(W * p - 2.5, t + 62., 5., base - t - 62., ink);
        u.fade(e, |u| { u.fit(20., base + 48., 34., &s.title, B, hex(0xFFFFFF), 320., A::L); u.fit(20., base + 78., 17., &s.artist, X, hex(0xFFFFFF), 200., A::L); });
        let now = format!("{} {} {}", a.clock(u), a.say("dari", "of"), a.total());
        u.clock(340., base + 78., 16., &now, X, hex(0xFFFFFF), A::R);
        let h = 132. + u.bot;
        for (act, x, w, c, fg, z) in [(Act::Prev, 0., 106., D, 0xFFFFFF, 34.), (Act::Toggle, 106., 148., O, K, 52.), (Act::Next, 254., 106., D, 0xFFFFFF, 34.)] {
            let p = a.btn(u, act, x, keys, w, h);
            u.rect(x, keys + 10. * p, w, h, hex(c));
            face(u, a, act, x + w / 2., keys + 66. + 10. * p, z, hex(fg), 2.);
        }
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(D), on: hex(0xFFFFFF), off: hex(0xCFC6FF), pill: None, icons: true, size: 13., font: X, font_on: M, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
