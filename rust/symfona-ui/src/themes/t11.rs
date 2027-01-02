// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Pasar Malam: albums are stalls, and the song is a martabak that gets eaten slice by slice.
use super::*;
pub struct T;

const H: F = f(Face::Lilita, 400);
const B: F = f(Face::Nunito, 800);
const M: F = f(Face::Nunito, 600);
const N: u32 = 0x1E2258;
const Y: u32 = 0xFFD75E;
const P: u32 = 0xFFF6E0;
const W1: u32 = 0x5A2E1B;
const K: u32 = 0x2A1408;
const ST: [u32; 6] = [0xF2472E, 0x2FA36B, 0xE59A1C, 0x3C7BD9, 0x9B4FC0, 0x1FA6A6];

/// A striped awning with a scalloped edge that sways a little.
fn awning(u: &mut Ui, x: f32, y: f32, w: f32, n: usize, c: C, h: f32) {
    let q = w / n as f32;
    for i in 0..n { let c = if i % 2 == 1 { hex(P) } else { c }; let x = x + q * i as f32; u.rect(x, y, q + 0.4, h, c); u.clip(x, y + h - 0.5, q + 0.4, q, 0., |u| u.circ(x + q / 2., y + h - 0.5, q / 2., c)) }
}
fn lamps(u: &mut Ui, y: f32, n: usize) {
    u.at(0., y, 1., |u| u.stroke("M0 0Q90 34 180 8T360 4", 2., hex(0x0B0D2A)));
    let t = u.t();
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let at = |k: f32| { let (k, a, c, b) = if k < 0.5 { (k * 2., 0., 34., 8.) } else { (k * 2. - 1., 8., -18., 4.) }; (1. - k) * (1. - k) * a + 2. * k * (1. - k) * c + k * k * b };
        let glow = if u.calm { 0.9 } else { 0.8 + 0.2 * (t * 1.7 + i as f32 * 2.1).sin() };
        u.circ(k * W, y + at(k) + 7., 15., al(hex(Y), 0.16 * glow));
        u.circ(k * W, y + at(k) + 7., 6.5, mix(hex(0xE0A83A), hex(Y), glow));
    }
}

fn slice(u: &mut Ui, x: f32, y: f32, r: f32, i: usize, out: f32, a: f32) {
    let g = -90. + 30. * i as f32;
    let o = pol(0., 0., out, g + 15.);
    u.fade(a, |u| u.at(x + o.0, y + o.1, 1., |u| {
        u.sector(0., 0., 6., r, g + 1.8, g + 28.2, hex(0xE59A1C));
        u.sector(0., 0., r * 0.17, r * 0.885, g + 4., g + 26., hex(0xF7C766));
        for (d, e) in [(0.49, 12.), (0.69, 19.), (0.75, 9.)] { let p = pol(0., 0., r * d, g + e); u.circ(p.0, p.1, r * 0.029, hex(W1)) }
    }));
}

impl Theme for T {
    fn name(&self) -> &'static str { "Pasar Malam" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Lapak", "Stalls"), ("Cari", "Search"), ("Punyaku", "Mine"), ("Pesanan", "Orders")] }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Pesan", "Order"), ("Dibungkus", "Packed")] }
    fn look(&self) -> Look { Look { r: 10., nav_h: 68., mini: [hex(Y), hex(K)], ..look(N, P, 0xC9CBEA, Y, K, 0x34397E, H, B, M) } }
    fn pal(&self) -> [C; 4] { [hex(0xF2472E), hex(P), hex(Y), hex(0x2FA36B)] }
    fn title(&self, u: &mut Ui, _: &App, text: &str, _: bool) -> f32 { let t = u.top; lamps(u, t + 2., 9); u.fit(20., t + 74., 32., text, H, hex(P), 320., A::L); t + 90. }
    fn row_h(&self, _: &Row) -> f32 { 76. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        // a line on the menu board
        under(u, r, 76., al(hex(P), 0.1));
        let song = matches!(r.side, Side::More | Side::Go);
        let (ink, soft) = (if r.now { hex(Y) } else { hex(P) }, hex(0xC9CBEA));
        let x = if song { u.art(r.art, 20., 11., 54., 8., |u, x, y, s| self.blank(u, x, y, s, r.seed)); 88. } else { 20. };
        let room = W - x - if song { side_room(r) } else { 134. };
        let w = u.fit(x, 34., 19.5, r.title, H, ink, room, A::L);
        sub(u, r, x, 56., 14.5, M, soft, room);
        if song { mark(u, r.side, 342., 38., hex(P), soft, 2.); return }
        if w < room - 14. { let mut q = x + w + 9.; while q < 228. { u.circ(q, 30., 1.1, soft); q += 7. } }
        let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
        grow(u, p, 236., 15., 104., 46., |u| {
            match r.side { Side::Get => u.rr(236., 15., 104., 46., 8., hex(Y)), Side::Have => {} , _ => u.frame(236., 15., 104., 46., 8., 2., hex(Y)) }
            if let Side::Busy(k) = r.side { u.clip(236., 15., 104. * k, 46., 0., |u| u.rr(236., 15., 104., 46., 8., hex(0xF2472E))) }
            inside(u, 236., 15., 104., 46., &word, None, B, 16., if r.side == Side::Get { hex(K) } else { hex(P) }, 2.);
        });
    }
    fn gear(&self, _: &App, _: &mut Ui) -> (f32, C) { (75., hex(P)) }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            lamps(u, t + 8., 9);
            u.flow(false);
            u.fit(20., t + 86., 32., a.say("Mau ke lapak mana?", "Which stall first?"), H, hex(P), 272., A::L);
            let mut y = t + 112.;
            for (r, row) in tops.chunks(2).enumerate().take(20) {
                if u.vis(y, 200.) { for (i, t) in row.iter().enumerate() {
                    let (x, n) = (14. + 172. * i as f32, r * 2 + i);
                    let c = hex(ST[(n + r) % 6]);
                    let p = album_tap(u, a, &t.key, &t.title, x, y, 160., 184.);
                    let e = u.enter(id("h11", n), n);
                    u.fade(e, |u| u.at(x, y + (1. - e) * 30., 1., |u| {
                        u.rect(8., 34., 144., 116., hex(0xF9E3B4));
                        // the goods come forward when the stall is touched
                        let g = 1. + 0.1 * p;
                        u.art(t.art, 80. - 34. * g, 88. - 34. * g, 68. * g, 6., |u, x, y, s| cover(u, [c, hex(P), hex(Y), hex(W1)], x, y, s, t.seed));
                        let open = spring_open(u, n);
                        awning(u, 0., 0., 160., 8, c, 34. * open);
                        u.rr(0., 124., 160., 58., 4., hex(W1));
                        let (z, l) = u.wrap(17., 13., &t.title, H, 148., 1);
                        u.fit(80., 148., z, &l[0], H, hex(P), 148., A::M);
                        u.fit(80., 169., 13.5, &t.artist, M, hex(0xFFDFA3), 148., A::M);
                    }));
                } }
                y += 200.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, hex(N));
        let Some(s) = a.now.song.clone() else { return };
        let counter = b - 262.;
        u.rect(0., t + 150., W, counter - t - 150., hex(0xF9E3B4));
        awning(u, 0., 0., W, 6, hex(0xF2472E), t + 56.);
        u.rect(0., 0., W, t, hex(N)); // the phone's clock cannot be read on stripes
        let p2 = hex(K);
        u.circ(32., t + 30., 21., hex(Y));
        u.circ(328., t + 30., 21., hex(Y));
        ctl(u, a, Act::Close, 32., t + 30., 25., p2, 2.4);
        ctl(u, a, Act::Queue, 328., t + 30., 23., p2, 2.4);
        let room = counter - (t + 96.);
        let r = ((room + 24.) / 2.).min(150.);
        let cy = counter - r + 12.;
        u.rect(0., t + 84., W, cy - t - 84., hex(0xF9E3B4));
        u.circ(180., cy, r, hex(0x2B2B33));
        u.circ(180., cy, r * 0.893, hex(0x45454F));
        a.scrub(u, 180. - r, cy - r, r * 2., r * 2., |x, y| { let d = (y - cy).atan2(x - 180.).to_degrees() + 90.; (if d < 0. { d + 360. } else { d }) / 360. });
        let part = a.part_u(u);
        let e = a.fresh(u);
        let gone = part * 12.;
        for i in 0..12 {
            let eaten = u.spring_as(id("bite", i), f32::from((i as f32) < gone.floor()), f32::from((i as f32) < gone.floor()), 0.5, 0.9);
            if eaten < 0.99 { slice(u, 180., cy, r * 0.813, i, eaten * r * 0.7 + (1. - e) * 60., (1. - eaten) * e * if i as f32 == gone.floor() { 1. - 0.45 * gone.fract() } else { 1. }) }
        }
        u.rect(0., counter, W, u.h - counter, hex(W1));
        u.rect(0., counter, W, 12., hex(0x7C4429));
        u.fade(e, |u| { let (z, l) = u.wrap(36., 22., &s.title, H, 320., 1); u.fit(180., counter + 58., z, &l[0], H, hex(P), 320., A::M); u.fit(180., counter + 84., 17., &s.artist, M, hex(P), 320., A::M); });
        let now = a.clock(u);
        u.clock(24., counter + 120., 16., &now, B, hex(P), A::L);
        let left = 12 - gone as usize;
        let text = if a.env.indonesian { format!("sisa {left} potong") } else { format!("{left} slices left") };
        u.fit(336., counter + 120., 16., &text, B, hex(P), 200., A::R);
        round_trio(u, a, counter + 176., 42., 84., hex(P), hex(Y), hex(K));
        for (act, x) in [(Act::Love, 32.), (Act::More, 328.)] { ctl(u, a, act, x, counter + 176., 25., hex(P), 2.) }
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let h = bar - u.bot;
        u.rect(0., 0., W, bar, hex(0x3A2A4A));
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [10. + i as f32 * 86., 0., 82., bar]), |u, i, name, on, p| {
            let x = 10. + 86. * i as f32;
            let y = h / 2. - 24. + 3. * p;
            // signs on two hooks
            u.rect(x + 14., 0., 2., y, hex(0x0B0D2A));
            u.rect(x + 66., 0., 2., y, hex(0x0B0D2A));
            u.rr(x, y, 82., 48., 6., mix(hex(W1), hex(Y), cl(on)));
            u.fit(x + 41., y + 30., 15., name, B, mix(hex(P), hex(K), cl(on)), 76., A::M);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
/// Awnings roll down one after another.
fn spring_open(u: &mut Ui, n: usize) -> f32 { u.spring_as(id("awn", n), 0.2, 1., 0.6 + 0.05 * n.min(8) as f32, 0.6) }
