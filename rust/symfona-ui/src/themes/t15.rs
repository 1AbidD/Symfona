// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Peta Bintang: a printed star map. Albums are constellations, and a song draws one as it plays.
use super::t12::draw_part;
use super::*;
pub struct T;

const H: F = f(Face::Josefin, 700);
const M: F = f(Face::Josefin, 600);
const X: F = f(Face::Josefin, 450);
const S: u32 = 0xBFE0EE;
const N: u32 = 0x14307A;
const Y: u32 = 0xFFC53D;
const P: u32 = 0xF6F1DA;
const O: u32 = 0xF06A1F;

fn star(u: &mut Ui, x: f32, y: f32, s: f32, c: C) { u.path_at("M0 -1L.28 -.28 1 0 .28 .28 0 1 -.28 .28 -1 0 -.28 -.28z", x, y, s, c) }
/// Points of a constellation in a box of side one, never too near each other.
fn points(sd: u64, n: usize) -> Vec<(f32, f32)> {
    let n = n.clamp(2, 12);
    (0..n).map(|i| {
        let k = i as f32 / (n - 1) as f32;
        let bend = if i % 2 == 0 { 0.2 } else { 0.72 };
        (0.04 + 0.92 * k, (bend + 0.26 * (rnd(sd, i as u64) - 0.3)).clamp(0., 1.))
    }).collect()
}

impl Theme for T {
    fn name(&self) -> &'static str { "Peta Bintang" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Langit", "Sky"), ("Teropong", "Telescope"), ("Albumku", "Library"), ("Unduhan", "Downloads")] }
    fn look(&self) -> Look { Look { r: 28., nav_h: 60., head: 34., line: al(hex(N), 0.25), mini: [hex(N), hex(P)], ..look(S, N, 0x2E4A8F, N, P, 0xD6EDF5, H, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(N), hex(0xD6EDF5), hex(Y), hex(O)] }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, sd: u64) {
        u.at(x, y, s / 100., |u| {
            let dark = sd % 3 != 0;
            let (bg, ink) = if dark { (hex(N), hex(P)) } else { (hex(0xD6EDF5), hex(N)) };
            u.rect(0., 0., 100., 100., bg);
            for r in [24., 44.] { u.ring(50., 50., r, 1., al(ink, 0.35)) }
            let p: Vec<_> = points(sd, 4 + (sd >> 3) as usize % 3).iter().map(|q| (14. + 72. * q.0, 18. + 64. * q.1)).collect();
            u.poly(&p, 2., ink, true);
            for (i, q) in p.iter().enumerate() { star(u, q.0, q.1, 8. + 7. * rnd(sd, i as u64 + 20), if i == 1 { hex(if dark { Y } else { O }) } else { ink }) }
        });
    }
    fn row_h(&self, _: &Row) -> f32 { 74. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let l = self.look();
        under(u, r, 74., hex(0xD6EDF5));
        // longer songs and bigger files are brighter stars
        let size = if r.mb > 0. { (8. + r.mb * 0.28).min(24.) } else if r.ms > 0 { (8. + r.ms as f32 / 24_000.).min(22.) } else { 17. };
        let e = u.enter(id("tw", r.id), r.i);
        let c = if r.now { hex(O) } else { l.ink };
        if r.now { u.ring(44., 36., 24., 1.5, al(l.ink, 0.5)) }
        star(u, 44., 36., size * e, c);
        let song = matches!(r.side, Side::More | Side::Go);
        let room = W - 80. - if song { side_room(r) } else { 126. };
        u.fit(80., 34., 19.5, r.title, H, l.ink, room, A::L);
        sub(u, r, 80., 56., 15.5, X, l.soft, room);
        if song { mark(u, r.side, 342., 37., l.ink, l.soft, 2.) } else {
            let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            if matches!(r.side, Side::Get | Side::Failed) { grow(u, p, 246., 13., 94., 46., |u| { u.rr(246., 13., 94., 46., 23., hex(Y)); inside(u, 246., 15., 94., 46., &word, None, H, 17., l.ink, 2.) }) } else { u.fit(340., 42., 17., &word, M, l.ink, 100., A::R); }
            if let Side::Busy(k) = r.side { u.rr(80., 66., 260., 4., 2., al(l.ink, 0.2)); u.rr(80., 66., 260. * k, 4., 2., hex(O)) }
        }
        u.rect(20., 73., 320., 1., l.line);
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            let clock = if a.env.clock.is_empty() { String::new() } else { format!(" {} {}", a.say("jam", "at"), a.env.clock) };
            u.fit(20., t + 50., 30., &format!("{}{clock}", a.say("Langit", "The sky")), H, l.ink, 272., A::L);
            // pages of sky, four constellations on each
            let mut y = t + 66.;
            let now = a.now.song.as_ref().map(|s| s.album.clone());
            for (pg, four) in tops.chunks(4).enumerate().take(10) {
                let (cx, cy, r) = (180., y + 268., 268.);
                if u.vis(y, 540.) {
                    u.circ(cx, cy, r, hex(0xD6EDF5));
                    // the chart turns with the hour
                    let turn = a.env.hour * 15. + pg as f32 * 11.;
                    for k in [1., 0.784, 0.485, 0.187] { u.ring(cx, cy, r * k, if k == 1. { 2. } else { 1. }, al(l.ink, 0.35)) }
                    for i in 0..12 { let (p, q) = (pol(cx, cy, r * 0.187, turn + 30. * i as f32), pol(cx, cy, r, turn + 30. * i as f32)); u.line(p.0, p.1, q.0, q.1, 1., al(l.ink, 0.35)) }
                    for (i, t) in four.iter().enumerate() {
                        let (x, top) = ([34., 196., 34., 196.][i], y + [66., 46., 300., 284.][i]);
                        let p = album_tap(u, a, &t.key, &t.title, x - 10., top - 10., 160., 190.);
                        let e = u.enter(id("h15", (pg, i)), i * 2);
                        let on = now.as_ref() == Some(&t.title);
                        let pts: Vec<_> = points(t.seed, t.n.max(3)).iter().map(|q| (x + 130. * q.0, top + 96. * q.1)).collect();
                        draw_part(u, &pts, smooth(e), 2.5 + p, l.ink);
                        for (j, q) in pts.iter().enumerate() {
                            let twinkle = if on && a.now.playing && !u.calm { 1. + 0.16 * (a.turns * 3. + j as f32 * 1.7).sin() } else { 1. };
                            star(u, q.0, q.1, (10. + 14. * rnd(t.seed, j as u64 + 50)) * cl(e * 1.5 - j as f32 * 0.1) * twinkle * (1. + 0.2 * p), if on { hex(O) } else { l.ink });
                        }
                        if on { u.flow(a.now.playing) }
                        u.fade(e, |u| { u.fit(x, top + 128., 18., &t.title, H, l.ink, 140., A::L); u.fit(x, top + 147., 15., &t.artist, X, l.ink, 140., A::L); });
                    }
                }
                y += 548.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (l, b, t) = (self.look(), u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, hex(S));
        let Some(s) = a.now.song.clone() else { return };
        for i in 0..4 { u.ring(360., 0., 180. + 120. * i as f32, 1., al(l.ink, 0.3)) }
        let low = b - 232.;
        let (x0, y0, w, h) = (44., t + 74., 272., low - t - 130.);
        // twelve stars that belong to this song, in a winding path down the page
        let sd = seed(&s.title);
        let n = 12usize;
        let pts: Vec<(f32, f32)> = (0..n).map(|i| {
            let (r, c) = (i / 3, i % 3);
            let c = if r % 2 == 0 { c } else { 2 - c } as f32;
            (x0 + w * (c * 0.5 + 0.2 * (rnd(sd, i as u64) - 0.5)).clamp(0., 1.), y0 + h * (r as f32 / 3. + 0.2 * (rnd(sd, i as u64 + 30) - 0.5)).clamp(0., 1.))
        }).collect();
        let pos = pts.clone();
        a.scrub(u, 0., y0 - 24., W, h + 48., move |px, py| {
            // the nearest point of the line
            let mut best = (f32::MAX, 0.);
            for (i, q) in pos.windows(2).enumerate() {
                let (dx, dy) = (q[1].0 - q[0].0, q[1].1 - q[0].1);
                let k = cl(((px - q[0].0) * dx + (py - q[0].1) * dy) / (dx * dx + dy * dy).max(1.));
                let d = (px - q[0].0 - dx * k).hypot(py - q[0].1 - dy * k);
                if d < best.0 { best = (d, (i as f32 + k) / 11.) }
            }
            best.1
        });
        let (p, e) = (a.part_u(u) * 11., a.fresh(u));
        for q in pts.windows(2) { u.dashes(q[0].0, q[0].1, q[1].0, q[1].1, 2., 3., 7., al(l.ink, 0.45)) }
        let (i, k) = (p.floor() as usize, p.fract());
        let tip = if i + 1 < n { (lerp(pts[i].0, pts[i + 1].0, k), lerp(pts[i].1, pts[i + 1].1, k)) } else { pts[n - 1] };
        let mut done = pts[..=i.min(n - 1)].to_vec();
        done.push(tip);
        u.poly(&done, 5., hex(O), true);
        for (j, q) in pts.iter().enumerate() {
            let on = u.spring_as(id("lit", j), f32::from(j <= i), f32::from(j <= i), 0.5, 0.4);
            star(u, q.0, q.1, (13. + 12. * rnd(sd, j as u64 + 60)) * cl(e * 1.6 - j as f32 * 0.05) * (1. + 0.25 * (on * (1. - on)).max(0.) * 4.), mix(l.ink, hex(O), cl(on)));
        }
        let hold = u.spring_as(id("knob", 0), 0., f32::from(a.scrubbing()), 0.25, 0.7);
        u.circ(tip.0, tip.1, 9. + 6. * hold, hex(Y));
        u.ring(tip.0, tip.1, 9. + 6. * hold, 3., l.ink);
        ctl(u, a, Act::Close, 32., t + 26., 26., l.ink, 2.);
        ctl(u, a, Act::Love, 244., t + 26., 24., l.ink, 2.);
        ctl(u, a, Act::Queue, 288., t + 26., 24., l.ink, 2.);
        ctl(u, a, Act::More, 332., t + 26., 24., l.ink, 2.);
        u.fade(e, |u| {
            u.fit(24., low + 26., 38., &s.title, H, l.ink, 312., A::L);
            let by = if s.album.is_empty() { s.artist.clone() } else { format!("{}, {} {}", s.artist, a.say("rasi", "in"), s.album) };
            u.fit(24., low + 54., 18., &by, X, l.ink, 312., A::L);
        });
        let now = a.clock(u);
        u.clock(24., low + 94., 18., &now, H, l.ink, A::L);
        let text = if a.env.indonesian { format!("bintang ke-{} dari {n}", i + 1) } else { format!("star {} of {n}", i + 1) };
        u.fit(336., low + 94., 17., &text, X, l.ink, 200., A::R);
        round_trio(u, a, low + 164., 40., 98., l.ink, l.ink, hex(Y));
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(S), on: hex(P), off: hex(N), pill: Some(hex(N)), icons: false, size: 15.5, font: M, font_on: H, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
