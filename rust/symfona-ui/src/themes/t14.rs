// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Kawung: every song weaves its own batik, dyed motif by motif while it plays.
use super::*;
pub struct T;

const H: F = f(Face::Marc, 400);
const B: F = f(Face::Mulish, 800);
const M: F = f(Face::Mulish, 700);
const X: F = f(Face::Mulish, 500);
const N: u32 = 0x1B2A5B;
const R: u32 = 0x8A4B20;
const P: u32 = 0xF3E3C3;
const G: u32 = 0xC98B3A;
const L: u32 = 0xF6ECD8;
/// Cloth, motif and dot colours.
const DYE: [[u32; 3]; 6] = [[R, P, N], [N, P, G], [0x3A2013, P, G], [0x5B1F2A, P, G], [0x1F4A45, P, G], [P, N, R]];

/// One motif in a square of side `s`; the seed chooses among eight.
fn motif(u: &mut Ui, x: f32, y: f32, s: f32, sd: u64, c: C, bg: C, dot: C) {
    u.at(x, y, s / 40., |u| match sd % 8 {
        0 | 5 => for a in [45., 135., 225., 315.] { let p = pol(0., 0., 14.5, a - 90.); u.turn(0., 0., a, |u| u.oval(0., -14.5, 7.4, 12.2, c)); u.circ(p.0, p.1, 1.9, dot); if sd % 8 == 5 { u.circ(0., 0., 3.2, dot) } },
        1 => { u.shape(&[(-20., 6.), (6., -20.), (20., -20.), (-20., 20.)], c); u.shape(&[(6., 20.), (20., 6.), (20., 20.)], c); u.circ(9., 9., 4.2, dot); u.circ(-12., -12., 4.2, dot) }
        2 => { for i in 0..8 { let p = pol(0., 0., 11.5, i as f32 * 45.); u.circ(p.0, p.1, 2.9, c) } u.circ(0., 0., 4.6, dot) }
        3 => for (r, k) in [(20., c), (14., dot), (8., c)] { u.clip(-20., -20., 40., 40., 0., |u| { u.circ(0., 20., r, k); u.ring(0., 20., r, 1.6, bg) }) },
        4 => { u.shape(&[(0., -18.), (18., 0.), (0., 18.), (-18., 0.)], c); u.shape(&[(0., -9.), (9., 0.), (0., 9.), (-9., 0.)], bg); u.circ(0., 0., 3.4, dot) }
        6 => { for a in 0..4 { u.turn(0., 0., a as f32 * 90., |u| { u.at(0., 0., 1., |u| u.path("M0 0C8 -6 8 -16 0 -19C-8 -16 -8 -6 0 0z", c)) }) } for (x, y) in [(-14., -14.), (14., -14.), (-14., 14.), (14., 14.)] { u.circ(x, y, 2.6, dot) } }
        _ => { u.circ(0., 0., 17., c); u.circ(0., 0., 12., bg); u.circ(0., 0., 7., dot); for (x, y) in [(-20., -20.), (20., -20.), (-20., 20.), (20., 20.)] { u.clip(-20., -20., 40., 40., 0., |u| u.circ(x, y, 5., c)) } }
    });
}
fn dye(sd: u64, dyed: bool) -> [C; 3] { if dyed { DYE[(sd >> 5) as usize % 5].map(hex) } else { [hex(L), hex(0xC9B48C), hex(0xC9B48C)] } }
fn cloth(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, sd: u64, cell: f32, dyed: bool) {
    let [bg, c, dot] = dye(sd, dyed);
    u.tile(id("batik", (sd % 8, if dyed { (sd >> 5) % 5 } else { 9 })), cell, x, y, w, h, |u| { u.rect(0., 0., cell, cell, bg); motif(u, cell / 2., cell / 2., cell, sd, c, bg, dot) });
}

impl Theme for T {
    fn name(&self) -> &'static str { "Kawung" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Jemuran", "Line"), ("Cari", "Search"), ("Lemari", "Wardrobe"), ("Unduhan", "Downloads")] }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Celup", "Dye"), ("Selesai", "Done")] }
    fn look(&self) -> Look { Look { r: 4., nav_h: 56., line: hex(0xC9B48C), head: 36., mini: [hex(R), hex(P)], ..look(L, N, 0x5B4630, R, P, 0xE9DABB, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(R), hex(N), hex(P), hex(G)] }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(N) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, sd: u64) { cloth(u, x, y, s, s, sd, if s < 60. { s / 2. } else { s / 4. }, true) }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        let l = self.look();
        field_words(u, a, [20., y, 272., 54.], value, hint, 30., H, l.ink, l.soft, l.bg);
        u.rect(20., y + 54., 320., 2.5, l.ink);
        if value.is_empty() { icon(u, Ic::Search, 322., y + 28., 25., l.ink, 2.) }
        (y + 64., field_hits(u, a, &l, [20., y, 320., 54.], value))
    }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 76. } else { 116. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let l = self.look();
        let h = self.row_h(r);
        under(u, r, h, hex(0xE9DABB));
        if h < 90. {
            u.art(r.art, 20., 10., 56., 0., |u, x, y, s| self.blank(u, x, y, s, r.seed));
            let room = W - 90. - side_room(r);
            u.fit(90., 35., 20., r.title, H, if r.now { l.accent } else { l.ink }, room, A::L);
            sub(u, r, 90., 57., 14., X, l.soft, room);
            mark(u, r.side, 342., 38., l.ink, l.soft, 2.);
            return;
        }
        // plain cloth in the dye bath, coloured from the bottom up
        cloth(u, 20., 8., 84., 100., r.seed, 28., false);
        let k = match r.side { Side::Busy(k) => k, Side::Have => 1., _ => 0. };
        if k > 0. { u.clip(20., 108. - 100. * k, 84., 100. * k, 0., |u| cloth(u, 20., 8., 84., 100., r.seed, 28., true)) }
        u.frame(20., 8., 84., 100., 0., 1.5, l.line);
        u.fit(118., 34., 21., r.title, H, l.ink, 222., A::L);
        u.fit(118., 54., 14., r.sub, X, l.soft, 222., A::L);
        let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
        if matches!(r.side, Side::Get | Side::Failed) { grow(u, p, 232., 64., 108., 44., |u| { u.rr(232., 64., 108., 44., 4., l.ink); inside(u, 232., 64., 108., 44., &word, None, M, 16., hex(P), 2.) }) } else { u.fit(118., 92., 16., &word, B, l.accent, 220., A::L); }
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 50., 34., a.say("Kain minggu ini", "This week's cloth"), H, l.ink, 272., A::L);
            let mut y = t + 82.;
            for (r, row) in tops.chunks(2).enumerate().take(18) {
                if u.vis(y - 10., 264.) {
                    u.rect(0., y - 4., W, 8., hex(0x9A7B3E)); // the bamboo pole
                    for (i, t) in row.iter().enumerate() {
                        let (x, h) = (18. + 168. * i as f32, 160. + 36. * rnd(t.seed, 9));
                        let p = album_tap(u, a, &t.key, &t.title, x, y, 156., 250.);
                        let e = u.enter(id("h14", (r, i)), r * 2 + i);
                        // cloth unrolls from the pole and sways when touched
                        let len = h * smooth(e);
                        u.turn(x + 78., y, 2.2 * p, |u| u.clip(x, y, 156., len, 0., |u| u.art(t.art, x, y + (h - 196.).min(0.) / 2., 196., 0., |u, _, _, _| cloth(u, x, y, 156., h, t.seed, 39., true))));
                        u.fade(e, |u| { u.fit(x, y + h + 25., 19., &t.title, H, l.ink, 154., A::L); u.fit(x, y + h + 45., 14., &t.artist, X, l.soft, 154., A::L); });
                    }
                }
                y += 264.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 236.;
        let sd = seed(&s.title);
        let (cell, cols) = (45., 8usize);
        let rows = (low / cell).ceil() as usize;
        let n = cols * rows;
        a.scrub(u, 0., t + 54., W, low - t - 54., move |x, y| (((y + t + 54.) / cell - (t + 54.) / cell).floor() * cols as f32 + x / cell) / n as f32);
        let done = a.part_u(u) * n as f32;
        cloth(u, 0., 0., W, low, sd, cell, false);
        let (whole, part) = (done as usize / cols, done as usize % cols);
        cloth(u, 0., 0., W, (whole as f32 * cell).min(low), sd, cell, true);
        if whole < rows { cloth(u, 0., whole as f32 * cell, part as f32 * cell, cell, sd, cell, true) }
        // dye soaks outward from the middle of the next motif
        let (x, y, g) = (part as f32 * cell, whole as f32 * cell, cell * smooth(done.fract()));
        u.clip(x + (cell - g) / 2., y + (cell - g) / 2., g, g, g / 2., |u| cloth(u, x, y, cell, cell, sd, cell, true));
        u.rect(0., 0., W, t, hex(N)); // the phone's clock cannot be read on a pattern
        for (act, x) in [(Act::Close, 32.), (Act::Love, 284.), (Act::Queue, 328.)] { u.circ(x, t + 28., 20., hex(N)); ctl(u, a, act, x, t + 28., 23., hex(P), 2.) }
        u.rect(0., low - 2., W, u.h - low + 2., hex(N));
        let e = a.fresh(u);
        u.fade(e, |u| { u.fit(24., low + 50., 35., &s.title, H, hex(P), 312., A::L); u.fit(24., low + 76., 17., &s.artist, X, hex(P), 312., A::L); });
        let now = a.clock(u);
        u.clock(24., low + 112., 16., &now, B, hex(P), A::L);
        let text = if a.env.indonesian { format!("{} dari {n} motif tercelup", done as usize) } else { format!("{} of {n} motifs dyed", done as usize) };
        u.fit(336., low + 112., 15.5, &text, X, hex(P), 240., A::R);
        round_trio(u, a, low + 174., 37., 90., hex(P), hex(G), hex(N));
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(N), on: hex(0xF3D9A4), off: hex(0xB5BEDD), pill: None, icons: false, size: 15.5, font: X, font_on: B, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
