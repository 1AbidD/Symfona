// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Kolam Koi: seen from above. Albums are koi, and one of them swims a full circle for every song.
use super::*;
pub struct T;

const H: F = f(Face::ZenB, 900);
const X: F = f(Face::Zen, 500);
const K: u32 = 0x10383B;
const W1: u32 = 0x7B4B2A;
const SKIN: [(u32, u32); 6] = [(0xFFFFFF, 0xFF6A2B), (0xFFD9A0, 0x2B3A55), (0xFFFFFF, 0xE0341F), (0xFF8A4C, 0x8E2B0E), (0xFFE14D, 0xC46A1E), (0xF2F4F8, 0x2B3A55)];

/// Head up, about 130 long. `wag` bends the tail.
fn koi(u: &mut Ui, x: f32, y: f32, deg: f32, s: f32, sd: u64, wag: f32) {
    let (c, p) = SKIN[(sd >> 2) as usize % 6];
    let (c, p) = (hex(c), hex(p));
    u.turn(x, y, deg, |u| u.at(x, y, s, |u| {
        u.fade(0.82, |u| {
            u.turn(-14., -14., wag * 0.7, |u| u.path("M-14 -14Q-40 -6 -36 14Q-22 10 -12 2z", c));
            u.turn(14., -14., wag * 0.7, |u| u.path("M14 -14Q40 -6 36 14Q22 10 12 2z", c));
            u.turn(0., 26., wag, |u| u.path("M0 34Q-4 52 -22 70Q-6 66 0 58Q6 66 22 70Q4 52 0 34z", c));
        });
        u.path("M0 -52C15 -48 20 -26 17 -4C14 20 6 36 0 46C-6 36 -14 20 -17 -4C-20 -26 -15 -48 0 -52z", c);
        match (sd >> 5) % 4 {
            0 => { u.path("M-15 -34Q0 -24 14 -36Q17 -24 17 -14Q2 -6 -17 -16Q-18 -26 -15 -34z", p); u.path("M-14 8Q0 0 15 6Q12 22 6 32Q-6 34 -10 22z", p) }
            1 => u.circ(0., -30., 11., p),
            2 => { u.path("M-17 -6Q0 -18 17 -4Q14 14 9 24Q-2 12 -14 14z", p); u.circ(3., -34., 6., p) }
            _ => { u.line(0., -50., 0., 40., 5., p); for (y, w) in [(-20., 14.), (-4., 15.), (12., 12.)] { u.line(-w, y, w, y, 3., p) } }
        }
        u.circ(-9., -38., 2.6, hex(0x10242B));
        u.circ(9., -38., 2.6, hex(0x10242B));
    }));
}
fn pad(u: &mut Ui, x: f32, y: f32, r: f32, a: f32) {
    u.sector(x, y, 0., r, a, a + 326., hex(0x3F8F5B));
    for d in [80., 160., 240.] { let p = pol(x, y, r * 0.8, a + d); u.line(x, y, p.0, p.1, 2., hex(0x2F7448)) }
}
fn water(u: &mut Ui) {
    let h = u.h;
    u.rect(0., 0., W, h, hex(0x1C8C8C));
    u.path("M0 0H360V120Q280 90 190 124T0 110z", hex(0x25A09E));
    u.at(0., h - 220., 1., |u| u.path("M0 0Q120 -40 220 0T360 -20V400H0z", hex(0x167577)));
}
fn planks(u: &mut Ui, y: f32, h: f32) { u.rect(0., y, W, h, hex(W1)); let mut q = y + 30.; while q < y + h { u.rect(0., q, W, 2., hex(0x5F3719)); q += 30. } }

impl Theme for T {
    fn name(&self) -> &'static str { "Kolam Koi" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Kolam", "Pond"), ("Cari", "Search"), ("Ikanku", "My koi"), ("Unduhan", "Downloads")] }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Tangkap", "Catch"), ("Di kolam", "In the pond")] }
    fn look(&self) -> Look { Look { r: 28., nav_h: 60., line: hex(0xBFDAD6), mini: [hex(0xFFFFFF), hex(K)], ..look(0xE9FBF8, K, 0x3B6266, 0x0E5E63, 0xFFFFFF, 0xCFEBE6, H, H, X) } }
    fn pal(&self) -> [C; 4] { [hex(0x1C8C8C), hex(0xFFFFFF), hex(0xFF6A2B), hex(0x3F8F5B)] }
    fn back(&self, u: &mut Ui, _: &mut App, level: usize) { if level == 0 { water(u) } else { let h = u.h; u.rect(0., 0., W, h, hex(0xE9FBF8)) } }
    fn top(&self, a: &App, _: &mut Ui) -> C { if a.tab == 0 && a.pages.is_empty() { hex(0x1C8C8C) } else { hex(0xE9FBF8) } }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(0x1C8C8C) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, sd: u64) {
        u.rect(x, y, s, s, hex(if sd % 2 == 0 { 0x1C8C8C } else { 0x25A09E }));
        for r in [0.3, 0.46] { u.ring(x + s / 2., y + s / 2., s * r, (s * 0.015).max(1.), al(hex(0xDDF6F2), 0.5)) }
        koi(u, x + s / 2., y + s * 0.48, 20. + 60. * (rnd(sd, 2) - 0.5), s / 150., sd, 14. * (rnd(sd, 3) - 0.5));
    }
    fn row_h(&self, _: &Row) -> f32 { 82. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let l = self.look();
        under(u, r, 82., hex(0xCFEBE6));
        let song = matches!(r.side, Side::More | Side::Go);
        if song && r.art != 0 { u.art(r.art, 20., 13., 56., 28., |_, _, _, _| ()) } else {
            // a koi still out of reach is a pale shape
            let k = match r.side { Side::Busy(k) => 0.4 + 0.5 * k, Side::Get | Side::Failed => 0.4, _ => 1. };
            let k = u.spring_as(id("koi", r.id), k, k, 0.5, 1.);
            let swim = if (matches!(r.side, Side::Busy(_)) || (r.now && a.now.playing)) && !u.calm { u.flow(true); (u.t() * 6.).sin() * 12. } else { 0. };
            u.circ(48., 41., 28., hex(0x1C8C8C));
            u.ring(48., 41., 20., 1., al(hex(0xDDF6F2), 0.5));
            u.fade(k, |u| koi(u, 50., 41., 90., 0.42, r.seed, swim));
        }
        let room = W - 92. - if song { side_room(r) } else { 118. };
        u.fit(92., 38., 18., r.title, H, if r.now { hex(0xC2410C) } else { l.ink }, room, A::L);
        sub(u, r, 92., 59., 14.5, X, l.soft, room);
        if song { mark(u, r.side, 342., 41., l.ink, l.soft, 2.2) } else {
            let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            if matches!(r.side, Side::Get | Side::Failed) { grow(u, p, 248., 17., 92., 48., |u| { u.rr(248., 17., 92., 48., 24., l.accent); inside(u, 248., 17., 92., 48., &word, None, H, 15.5, l.on, 2.) }) } else { u.fit(340., 46., 15.5, &word, H, l.accent, 108., A::R); }
            if let Side::Busy(k) = r.side { u.rr(92., 70., 248., 5., 2.5, hex(0xCFE6E2)); u.rr(92., 70., 248. * k, 5., 2.5, hex(0x1C8C8C)) }
        }
        u.rect(20., 81., 320., 1., l.line);
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        let now = a.now.song.as_ref().map(|s| s.album.clone());
        u.wake_in(0.033);
        let time = if u.calm { 0. } else { u.t() };
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 52., 29., a.say("Siapa yang lapar?", "Who is hungry?"), H, hex(0xFFFFFF), 272., A::L);
            let mut y = t + 76.;
            for (r, row) in tops.chunks(2).enumerate().take(18) {
                if u.vis(y - 20., 260.) {
                    if r % 2 == 0 { pad(u, if r % 4 == 0 { 334. } else { 22. }, y + 8., 42., 200.); pad(u, if r % 4 == 0 { 14. } else { 340. }, y + 236., 34., 20.) }
                    for (i, t) in row.iter().enumerate() {
                        let p = album_tap(u, a, &t.key, &t.title, 8. + 172. * i as f32, y, 172., 226.);
                        let e = u.enter(id("h18", (r, i)), r * 2 + i);
                        // each idles around its own spot, and comes closer when touched
                        let (f1, f2) = (0.5 + 0.3 * rnd(t.seed, 7), 0.4 + 0.3 * rnd(t.seed, 8));
                        let ph = t.seed as f32 % 6.3;
                        let (x, ky) = (94. + 172. * i as f32, y + 92.);
                        let (dx, dy) = ((time * f1 + ph).sin() * 12., (time * f2 + ph * 2.).cos() * 9.);
                        let turn = [28., -42., 118., -150.][(t.seed >> 9) as usize % 4] + (time * f1 + ph).cos() * 9.;
                        let on = now.as_ref() == Some(&t.title) && !t.title.is_empty();
                        if on { for k in 0..3 { let q = (time * 0.25 + k as f32 / 3.).fract(); u.ring(x, ky, 30. + 66. * q, 2., al(hex(0xDDF6F2), 0.6 * (1. - q))) } }
                        let size = (1. + 0.14 * p) * lerp(0.6, 1.05, e);
                        let (sx, sy) = (x + dx - (1. - e) * 120. * if i == 0 { 1. } else { -1. }, ky + dy);
                        u.fade(0.16 * e, |u| u.oval(sx + 8., sy + 16., 24. * size, 44. * size, hex(0x0B3A3C)));
                        u.fade(e, |u| {
                            koi(u, sx, sy, turn, size, t.seed, (time * 3.6 + ph).sin() * (11. + 12. * p));
                            u.fit(x, y + 186., 16.5, &t.title, H, hex(0xFFFFFF), 160., A::M);
                            u.fit(x, y + 206., 14., &t.artist, X, hex(0xFFFFFF), 160., A::M);
                        });
                    }
                }
                y += 236.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, w) = (u.h - u.bot, u.top, hex(0xFFFFFF));
        water(u);
        let Some(s) = a.now.song.clone() else { return };
        let deck = b - 120.;
        let info = deck - 126.;
        let r = ((info - t - 90.) / 2. - 30.).clamp(84., 128.);
        let cy = t + 62. + (info - t - 62.) / 2. - 8.;
        pad(u, 26., cy + r + 34., 40., 60.);
        pad(u, 338., info + 40., 40., 210.);
        // rings leave the middle while it plays
        let live = u.spring_as(id("live", 0), 0., f32::from(a.now.playing), 0.8, 1.);
        for i in 0..5 { let q = (a.turns * 0.16 + i as f32 / 5.).fract(); u.ring(180., cy, 44. + q * 200., 2., al(hex(0xDDF6F2), (0.2 + 0.45 * live) * (1. - q) * cl(q * 8.))) }
        u.flow(a.now.playing);
        a.scrub(u, 180. - r - 50., cy - r - 50., r * 2. + 100., r * 2. + 100., |x, y| { let d = (y - cy).atan2(x - 180.).to_degrees() + 90.; (if d < 0. { d + 360. } else { d }) / 360. });
        let (p, e) = (a.part_u(u), a.fresh(u));
        for i in 0..72 { let q = pol(180., cy, r, i as f32 * 5.); u.circ(q.0, q.1, 1.4, hex(0x0E5E63)) }
        u.arc(180., cy, r, -90., -90. + 360. * p.max(0.001), 4., al(hex(0xDDF6F2), 0.85), true);
        u.art_circ(s.art, 180., cy, r * 0.42, |u| { u.circ(180., cy, r * 0.1, hex(0xDDF6F2)); for k in [0.23, 0.42] { u.ring(180., cy, r * k, 2., al(hex(0xDDF6F2), 0.75)) } });
        let at = -90. + 360. * p;
        let q = pol(180., cy, r, at);
        let wag = if u.calm { 0. } else { (a.turns * 5.).sin() * (6. + 10. * live) };
        let sd = seed(if s.album.is_empty() { &s.title } else { &s.album });
        u.fade(0.18, |u| { let d = pol(180., cy + 14., r, at); u.circ(d.0 + 6., d.1, 30., hex(0x0B3A3C)) });
        u.fade(e, |u| koi(u, q.0, q.1, at + 180. + wag * 0.25, 1.2 * lerp(0.7, 1., e), sd, wag));
        ctl(u, a, Act::Close, 32., t + 26., 26., w, 2.4);
        ctl(u, a, Act::Love, 244., t + 26., 24., w, 2.4);
        ctl(u, a, Act::Queue, 288., t + 26., 24., w, 2.4);
        ctl(u, a, Act::More, 332., t + 26., 24., w, 2.4);
        u.fade(e, |u| { u.fit(24., info + 46., 34., &s.title, H, w, 312., A::L); u.fit(24., info + 73., 17., &s.artist, X, w, 290., A::L); });
        let now = format!("{} {} {}", a.clock(u), a.say("dari", "of"), a.total());
        u.clock(24., info + 103., 16., &now, H, w, A::L);
        planks(u, deck, 120. + u.bot);
        round_trio(u, a, deck + 58., 38., 96., hex(0xFFE9D2), hex(0xE5551A), w);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { planks(u, 0., bar); nav_bar(u, a, self, bar, Nav { bg: al(hex(W1), 0.), on: hex(0xFFD9A0), off: hex(0xF2DCC6), pill: None, icons: false, size: 16., font: X, font_on: H, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
