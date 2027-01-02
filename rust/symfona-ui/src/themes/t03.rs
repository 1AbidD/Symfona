// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Bentuk Dasar: circle, square and triangle are the buttons and the covers.
use super::*;
pub struct T;

const B: F = f(Face::Outfit, 800);
const M: F = f(Face::Outfit, 650);
const X: F = f(Face::Outfit, 420);
const R: u32 = 0xD5281E;
const U: u32 = 0x1646B8;
const Y: u32 = 0xF2BE1A;
const K: u32 = 0x141414;
const P: u32 = 0xF4F0E6;

/// Play and pause at any size: two halves of a triangle that pull apart into bars.
fn big_play(u: &mut Ui, a: &App, x: f32, y: f32, s: f32, c: C) {
    let p = u.spring_as(id("bigpp", (x as i32, y as i32)), f32::from(a.now.playing), f32::from(a.now.playing), 0.34, 0.72);
    let q = |fx: f32, fy: f32| (x + fx * s, y + fy * s);
    let m = |a: f32, b: f32| lerp(a, b, p);
    u.shape(&[q(m(-0.42, -0.48), -0.5), q(m(0.02, -0.11), m(-0.25, -0.5)), q(m(0.02, -0.11), m(0.25, 0.5)), q(m(-0.42, -0.48), 0.5)], c);
    u.shape(&[q(m(0.0, 0.11), m(-0.26, -0.5)), q(m(0.48, 0.48), m(0., -0.5)), q(m(0.48, 0.48), m(0., 0.5)), q(m(0.0, 0.11), m(0.26, 0.5))], c);
}

impl Theme for T {
    fn name(&self) -> &'static str { "Bentuk Dasar" }
    fn look(&self) -> Look { Look { r: 0., stroke: 2.6, line: hex(K), nav_h: 64., mini: [hex(Y), hex(K)], head: 40., ..look(P, K, 0x4A463E, R, P, 0xE2DCCB, B, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(R), hex(U), hex(Y), hex(K)] }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(R) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, seed: u64) {
        let c = [hex(R), hex(U), hex(Y), hex(K), hex(P)];
        let n = (seed >> 7) as usize;
        let [a, b, d] = [c[n % 5], c[(n + 1 + n / 5 % 2) % 5], c[(n + 3 + n / 9 % 2) % 5]];
        u.at(x, y, s / 100., |u| {
            u.rect(0., 0., 100., 100., a);
            match seed % 6 {
                0 => { u.circ(68., 32., 20., b); u.shape(&[(0., 100.), (0., 50.), (60., 100.)], d) }
                1 => { u.path("M50 0A50 50 0 0 1 50 100z", b); u.circ(50., 50., 22., d) }
                2 => { u.rect(0., 50., 50., 50., b); u.rect(50., 0., 50., 50., d); u.circ(25., 25., 14., b) }
                3 => { u.path("M0 50A50 50 0 0 1 100 50z", b); u.path("M0 100A50 50 0 0 1 100 100z", d) }
                4 => { u.shape(&[(0., 0.), (100., 0.), (0., 100.)], b); u.circ(66., 66., 24., d) }
                _ => { u.path("M0 0A100 100 0 0 1 100 100H0z", b); u.rect(0., 60., 40., 40., d) }
            }
        });
    }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        u.rect(0., y, W, 64., hex(U));
        let l = Look { ink: hex(P), ..self.look() };
        field_words(u, a, [20., y, 260., 64.], value, hint, 28., B, hex(P), al(hex(P), 0.85), hex(U));
        u.circ(322., y + 32., 24., hex(Y));
        let hit = field_hits(u, a, &l, [0., y, W, 64.], "");
        let clear = !value.is_empty() && u.tap(id("field", 1), 298., y + 8., 48., 48., a.say("Hapus tulisan", "Clear"));
        icon(u, if value.is_empty() { Ic::Search } else { Ic::X }, 322., y + 32., 25., hex(K), 3.);
        (y + 74., if clear { 2 } else { hit })
    }
    fn row_h(&self, _: &Row) -> f32 { 80. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        under(u, r, 80., al(hex(Y), 0.6));
        if r.now { u.rect(0., 0., W, 77., hex(Y)) }
        if let Side::Busy(p) = r.side { u.rect(0., 0., W * p, 77., hex(Y)) }
        u.rect(0., 77., W, 3., hex(K));
        u.art(r.art, 0., 0., 77., 0., |u, x, y, s| self.blank(u, x, y, s, r.seed));
        let room = W - 92. - side_room(r);
        u.fit(92., 34., 20., r.title, M, hex(K), room, A::L);
        let more = match r.side { Side::Busy(p) => format!("{}, {:.0}%", r.sub, p * 100.), _ => String::new() };
        sub(u, &Row { sub: if more.is_empty() { r.sub } else { &more }, right: r.right, ..*r }, 92., 56., 15., X, hex(K), room);
        self.side(u, a, r, W - 42., 38.);
    }
    fn side(&self, u: &mut Ui, _: &App, r: &Row, x: f32, y: f32) {
        let p = u.press(id("get", r.id));
        let s = 1. - 0.1 * p;
        u.at(x, y, s, |u| match r.side {
            Side::Get => u.shape(&[(-26., -18.), (26., -18.), (0., 24.)], hex(R)),
            Side::Busy(_) => { u.rect(-20., -20., 40., 40., hex(K)); icon(u, Ic::X, 0., 0., 30., hex(P), 3.4) }
            Side::Have => { u.circ(0., 0., 22., hex(U)); icon(u, Ic::Check, 0., 0., 28., hex(P), 3.6) }
            Side::Failed => { u.rect(-20., -20., 40., 40., hex(R)); icon(u, Ic::Repeat, 0., 0., 26., hex(P), 2.6) }
            v => mark(u, v, 10., 0., hex(K), hex(K), 2.6),
        });
    }
    fn gear(&self, _: &App, _: &mut Ui) -> (f32, C) { (34., hex(P)) }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            let mut y = t;
            if let Some(h) = tops.first() {
                let p = album_tap(u, a, &h.key, &h.title, 0., y, W, 240.);
                grow(u, p * 0.5, 0., y, 240., 240., |u| u.art(h.art, 0., y, 240., 0., |u, x, y, s| self.blank(u, x, y, s, h.seed)));
                u.rect(240., y, 120., 240., hex(K));
                let (size, lines) = u.wrap(17., 12., &h.title, M, 98., 4);
                let mut ty = y + 212. - lines.len() as f32 * size * 1.15;
                for s in &lines { u.fit(252., ty, size, s, M, hex(P), 100., A::L); ty += size * 1.15 }
                u.fit(252., y + 222., 14., &h.artist, X, hex(P), 100., A::L);
                y += 240.;
            }
            let (k, name) = (id("act", "all"), a.say("Putar semua", "Play everything"));
            if u.tap(k, 0., y, W, 120., name) { a.act(Act::Mix) }
            let p = u.press(k);
            u.rect(0., y, W, 120., hex(Y));
            let mut w = name.splitn(2, ' ');
            u.text(20., y + 54., 34., w.next().unwrap_or(""), B, hex(K), A::L);
            u.text(20., y + 88., 34., w.next().unwrap_or(""), B, hex(K), A::L);
            let s = 1. + 0.12 * p;
            u.shape(&[(258., y + 60. - 40. * s), (258., y + 60. + 40. * s), (258. + 74. * s, y + 60.)], hex(K));
            y += 120.;
            for (i, t) in tops.iter().enumerate().skip(1).take(24) {
                if u.vis(y, 120.) {
                    let p = album_tap(u, a, &t.key, &t.title, 0., y, W, 120.);
                    u.rect(0., y, W, 120., mix(hex(P), hex(Y), p * 0.6));
                    let (ax, tx) = if i % 2 == 1 { (0., 136.) } else { (240., 20.) };
                    let e = u.enter(id("h3", i), i);
                    u.clip(ax, y, 120., 120., 0., |u| u.art(t.art, ax + (1. - e) * if i % 2 == 1 { -120. } else { 120. }, y, 120., 0., |u, x, y, s| self.blank(u, x, y, s, t.seed)));
                    u.para(tx, y + 38., 22., 17., 1.1, &t.title, M, hex(K), 208., 2, A::L);
                    u.fit(tx, y + 84., 15., &t.artist, X, hex(K), 208., A::L);
                    u.fit(tx, y + 103., 15., &format!("{}, {}", a.count(t.n), mmss(t.ms)), X, hex(K), 208., A::L);
                }
                y += 120.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, hex(R));
        let low = b - 190.;
        let text = 128.;
        let r = ((low - text - t) / 2.).min(184.);
        let cy = t + (low - text - t) / 2.;
        u.path_at("M0 -1A1 1 0 0 1 0 1z", 180., cy, r, hex(P));
        let Some(s) = a.now.song.clone() else { return };
        let (ring, turn) = (r * 0.655, a.turns * 30.);
        u.turn(180., cy, turn, |u| u.art_circ(s.art, 180., cy, r * 0.456, |u| { u.circ(180., cy, r * 0.456, hex(K)); u.rect(180. - r * 0.1, cy - r * 0.4, r * 0.2, r * 0.2, hex(Y)) }));
        u.flow(a.now.playing);
        let held = a.scrub(u, 180. - r * 0.9, cy - r * 0.9, r * 1.8, r * 1.8, |x, y| { let d = (y - cy).atan2(x - 180.).to_degrees() + 90.; (if d < 0. { d + 360. } else { d }) / 360. });
        let (p, k) = (a.part_u(u), u.spring_as(id("knob", 0), 0., f32::from(held), 0.25, 0.7));
        u.arc(180., cy, ring, -90., -90. + 360. * p, r * 0.144, hex(U), false);
        let q = pol(180., cy, ring, -90. + 360. * p);
        u.circ(q.0, q.1, r * (0.117 + 0.05 * k), hex(Y));
        ctl(u, a, Act::Close, 30., t + 26., 27., hex(P), 3.);
        ctl(u, a, Act::Queue, 330., t + 26., 26., hex(K), 3.);
        let e = a.fresh(u);
        let y = low - text + 42.;
        u.fade(e, |u| {
            let (size, lines) = u.wrap(40., 24., &s.title, B, 250., 2);
            let mut ty = y;
            for x in &lines { u.fit(24., ty, size, x, B, hex(P), 250., A::L); ty += size }
            u.fit(24., ty - size + 28., 18., &s.artist, X, hex(P), 250., A::L);
        });
        let (now, all) = (a.clock(u), a.total());
        u.clock(336., y, 18., &now, M, hex(P), A::R);
        u.clock(336., y + 24., 18., &all, X, hex(P), A::R);
        u.rect(0., low, W, u.h - low, hex(P));
        let m = low + 74.;
        for (act, x, d) in [(Act::Prev, 47., -1.), (Act::Next, 313., 1.)] {
            let p = a.btn(u, act, x - 44., m - 62., 88., 124.);
            let s = 1. + 0.15 * p;
            u.shape(&[(x - 25. * d * s, m - 50. * s), (x - 25. * d * s, m + 50. * s), (x + 25. * d * s, m)], hex(U));
        }
        let p = a.btn(u, Act::Toggle, 104., m - 66., 152., 132.);
        big_play(u, a, 180., m, 124. * (1. - 0.08 * p), hex(K));
        for (i, act) in [Act::Shuffle, Act::Repeat, Act::Love, Act::More].into_iter().enumerate() { ctl(u, a, act, 60. + 80. * i as f32, low + 164., 22., hex(K), 2.6) }
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        u.rect(0., 0., W, bar, hex(K));
        let x = u.spring_as(id("pill", 0), a.tab as f32, a.tab as f32, 0.3, 1.);
        u.rect(x * 90., 0., 90., bar, hex(R));
        let h = bar - u.bot;
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [i as f32 * 90., 0., 90., bar]), |u, i, name, _, p| {
            let x = 45. + 90. * i as f32;
            icon(u, [Ic::Home, Ic::Search, Ic::Lib, Ic::Down][i], x, h / 2. - 9. - 3. * p, 24., hex(P), 2.6);
            u.fit(x, h / 2. + 20., 13.5, name, M, hex(P), 86., A::M);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
