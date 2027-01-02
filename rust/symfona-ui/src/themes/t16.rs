// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Kebun: albums are plants that fill out the more they are played, and a song opens a flower petal by petal.
use super::*;
pub struct T;

const H: F = f(Face::Baloo, 800);
const B: F = f(Face::Baloo, 700);
const X: F = f(Face::Baloo, 550);
const G: u32 = 0x1F4D34;
const P: u32 = 0xF3FBE8;
const Y: u32 = 0xFFD23F;
const R: u32 = 0xFF5D8F;
const PET: [(u32, u32); 5] = [(R, Y), (0x6C7BFF, Y), (Y, 0xE4703A), (0xE4703A, G), (0xB45CE0, Y)];
const POT: [u32; 4] = [0xE4703A, 0xF2E3C6, 0x4A8FB8, 0xC9569A];

fn pot(u: &mut Ui, x: f32, y: f32, c: u32, w: f32) {
    u.shape(&[(x - w / 2., y), (x + w / 2., y), (x + w / 2. - 8., y + 46.), (x - w / 2. + 8., y + 46.)], hex(c));
    u.rr(x - w / 2. - 5., y - 8., w + 10., 14., 4., hex(c));
    u.rect(x - w / 2. - 5., y + 3., w + 10., 3., al(hex(0), 0.19));
}
fn leaf(u: &mut Ui, x: f32, y: f32, l: f32, a: f32, c: u32) {
    if l < 1. { return }
    u.turn(x, y, a, |u| { let mut p = vec![]; for i in 0..=8 { let k = i as f32 / 8.; p.push((x + l * k, y - l * 0.84 * k * (1. - k))) } for i in (0..8).rev() { let k = i as f32 / 8.; p.push((x + l * k, y + l * 0.84 * k * (1. - k))) } u.shape(&p, hex(c)) });
}
fn flower(u: &mut Ui, x: f32, y: f32, r: f32, n: usize, c: C, d: C) {
    for i in 0..n { let a = i as f32 * 360. / n as f32; u.turn(x, y, a, |u| u.oval(x, y - r * 0.62, r * (1.9 / n as f32).min(0.3), r * 0.42, c)) }
    u.circ(x, y, r * 0.27, d);
}
/// A whole plant, `k` grown from 0 to 1, standing in a pot whose rim is at `y`.
#[allow(clippy::too_many_arguments)]
fn plant(u: &mut Ui, x: f32, y: f32, tall: f32, k: f32, sd: u64, blooms: usize, art: i64, lean: f32) {
    let (c, d) = PET[(sd >> 3) as usize % 5];
    let (g1, g2) = (0x3E8E4F, 0x57A965);
    u.turn(x, y, lean, |u| {
        let top = y - tall * k;
        for (i, side) in [-1., 1.].into_iter().enumerate().take(blooms.saturating_sub(1)) {
            let (bx, by) = (x + side * 44. * k, y - tall * (0.66 - 0.08 * i as f32) * k);
            u.stroke_line(x, y - tall * 0.2 * k, bx, by, 4.5, hex(g1));
            flower(u, bx, by, 22. * smooth(k * 1.6 - 0.6), 7, hex(c), hex(d));
        }
        u.poly(&[(x, y), (x, top)], 6., hex(g1), false);
        for (i, a) in [-30., 210., -24., 204.].into_iter().enumerate() { leaf(u, x, y - tall * (0.2 + 0.15 * i as f32) * k, 40. * smooth(k * 2. - i as f32 * 0.25), a, if i % 2 == 0 { g1 } else { g2 }) }
        let r = 42. * smooth(k * 1.5 - 0.5);
        flower(u, x, top, r, 6 + (sd >> 7) as usize % 4, hex(c), hex(d));
        if art != 0 && r > 4. { u.art_circ(art, x, top, r * 0.4, |_| ()) }
    });
}
trait Stem { fn stroke_line(&mut self, x: f32, y: f32, x2: f32, y2: f32, t: f32, c: C); }
impl Stem for Ui<'_> {
    fn stroke_line(&mut self, x: f32, y: f32, x2: f32, y2: f32, t: f32, c: C) { let p: Vec<_> = (0..=8).map(|i| { let k = i as f32 / 8.; (lerp(x, x2, k.sqrt() * k.sqrt()), lerp(y, y2, k * k * 0.5 + k * 0.5)) }).collect(); self.poly(&p, t, c, true) }
}

impl Theme for T {
    fn name(&self) -> &'static str { "Kebun" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Kebun", "Garden"), ("Cari", "Search"), ("Rak", "Shelf"), ("Bibit", "Seeds")] }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Tanam", "Plant"), ("Sudah mekar", "In bloom")] }
    fn look(&self) -> Look { Look { r: 16., nav_h: 62., head: 34., line: al(hex(G), 0.18), mini: [hex(Y), hex(G)], ..look(0xCBE8B5, G, 0x3B6A4D, G, P, P, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(R), hex(P), hex(Y), hex(0x3E8E4F)] }
    fn row_h(&self, _: &Row) -> f32 { 82. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let l = self.look();
        under(u, r, 82., al(hex(P), 0.7));
        let song = matches!(r.side, Side::More | Side::Go);
        if song {
            u.art(r.art, 20., 13., 54., 27., |u, x, y, s| { let (c, d) = PET[(r.seed >> 3) as usize % 5]; u.rect(x, y, s, s, hex(P)); flower(u, x + s / 2., y + s / 2., s * 0.46, 7, hex(c), hex(d)) });
        } else {
            // a seed, a sprout as it arrives, then a flower
            let k = match r.side { Side::Busy(k) => 0.12 + 0.5 * k, Side::Have => 1., _ => 0. };
            let k = u.spring_as(id("grow", r.id), k, k, 0.9, 0.7);
            u.at(20., 0., 0.5, |u| { if k > 0.01 { plant(u, 52., 106., 62., k, r.seed, 1, 0, 0.) } else { u.oval(52., 92., 11., 8., hex(0x9B6B3F)) } pot(u, 52., 108., POT[(r.seed >> 11) as usize % 4], 64.) });
        }
        let room = W - 88. - if song { side_room(r) } else { 116. };
        u.fit(88., 39., 19., r.title, B, if r.now { hex(0xC22E62) } else { l.ink }, room, A::L);
        sub(u, r, 88., 59., 15., X, l.soft, room);
        if song { mark(u, r.side, 342., 42., l.ink, l.soft, 2.) } else {
            let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            if matches!(r.side, Side::Get | Side::Failed) { grow(u, p, 250., 18., 90., 46., |u| { u.rr(250., 18., 90., 46., 23., l.accent); inside(u, 250., 18., 90., 46., &word, None, B, 17., l.on, 2.) }) } else { u.fit(340., 47., 16., &word, B, l.ink, 104., A::R); }
        }
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 52., 30., a.say("Ada yang mekar hari ini", "Something is in bloom"), H, l.ink, 320., A::L);
            let mut y = t + 84.;
            let most = tops.iter().map(|t| t.plays).max().unwrap_or(0).max(1) as f32;
            for (r, row) in tops.chunks(2).enumerate().take(18) {
                if u.vis(y, 260.) {
                    u.rect(0., y + 196., W, 14., hex(0x9B6B3F));
                    u.rect(0., y + 210., W, 6., hex(0x6E4826));
                    for (i, t) in row.iter().enumerate() {
                        let x = 92. + 176. * i as f32;
                        let p = album_tap(u, a, &t.key, &t.title, x - 86., y, 172., 250.);
                        let love = (t.plays as f32 / most).sqrt();
                        let e = u.enter(id("h16", (r, i)), r * 2 + i);
                        let g = u.spring_as(id("plant", &t.key), 0., 1., 1.1 + 0.1 * i as f32, 0.75);
                        // touched plants sway and settle
                        let lean = u.spring_as(id("lean", &t.key), 0., 7. * p, 0.5, 0.22);
                        plant(u, x, y + 150., 70. + 46. * love, g, t.seed, 1 + (love * 2.4) as usize, t.art, lean);
                        pot(u, x, y + 150., POT[(t.seed >> 11) as usize % 4], 64.);
                        u.fade(e, |u| { u.fit(x, y + 236., 18., &t.title, B, l.ink, 164., A::M); u.fit(x, y + 255., 15., &t.artist, X, l.ink, 164., A::M); });
                    }
                }
                y += 288.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, hex(0xCBE8B5));
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 214.;
        let r = ((low - t - 60.) / 2.35).min(146.);
        let cy = t + 50. + r;
        u.circ(180., cy, r * 1.44, hex(0xFFE9F0));
        u.rect(174., cy, 12., low - cy, hex(0x3E8E4F));
        let (le, e) = (u.spring_as(id("leaves", 0), 0., 1., 1., 0.7), a.fresh(u));
        leaf(u, 180., low - 34., 96. * le, -24., 0x3E8E4F);
        leaf(u, 180., low - 16., 96. * le, 204., 0x57A965);
        a.scrub(u, 180. - r, cy - r, r * 2., r * 2., |x, y| { let d = (y - cy).atan2(x - 180.).to_degrees() + 105.; (if d < 0. { d + 360. } else { d }) / 360. });
        let p = a.part_u(u) * 12.;
        let breath = if u.calm { 0. } else { (a.turns * 1.2).sin() };
        u.flow(a.now.playing);
        u.turn(180., cy, breath * 0.8, |u| for i in 0..12 {
            // pale buds first; the petal of this moment is opening
            let k = cl(p - i as f32);
            let open = u.spring_as(id("petal", i), k, k, 0.35, 0.65) * e;
            u.turn(180., cy, -90. + 30. * i as f32, |u| u.at(180., cy, r / 146., |u| {
                let d = "M30 0Q70 -40 138 -14Q150 0 138 14Q70 40 30 0z";
                u.path(d, hex(0xFFC9DA));
                if open > 0.01 { u.at(0., 0., 0.35 + 0.65 * open.min(1.06), |u| u.path(d, hex(if i % 2 == 0 { R } else { 0xFF7AA3 }))) }
            }));
        });
        let core = r * 0.3;
        u.art_circ(s.art, 180., cy, core, |u| { u.circ(180., cy, core, hex(Y)); for i in 0..14 { let q = pol(180., cy, core * if i < 5 { 0.3 } else { 0.68 }, i as f32 * if i < 5 { 72. } else { 40. }); u.circ(q.0, q.1, core * 0.085, hex(0xB87A00)) } });
        u.ring(180., cy, core, 4., hex(Y));
        u.at(0., low, 1., |u| u.path("M0 0Q90 -28 180 -8T360 -12V400H0z", hex(G)));
        ctl(u, a, Act::Close, 32., t + 26., 26., hex(G), 2.4);
        ctl(u, a, Act::Queue, 328., t + 26., 24., hex(G), 2.4);
        let left = 12 - p as usize;
        let by = if a.env.indonesian { format!("{}, {left} kelopak lagi", s.artist) } else { format!("{}, {left} petals left", s.artist) };
        u.fade(e, |u| { u.fit(180., low + 46., 35., &s.title, H, hex(P), 320., A::M); u.fit(180., low + 72., 18., &by, X, hex(P), 320., A::M); });
        let (now, all) = (a.clock(u), a.total());
        u.clock(24., low + 104., 16., &now, B, hex(P), A::L);
        u.clock(336., low + 104., 16., &all, B, hex(P), A::R);
        round_trio(u, a, low + 148., 38., 84., hex(P), hex(Y), hex(G));
        ctl(u, a, Act::Love, 34., low + 148., 27., hex(P), 2.2);
        ctl(u, a, Act::More, 326., low + 148., 25., hex(P), 2.2);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(G), on: hex(Y), off: hex(0xCFE6C9), pill: None, icons: false, size: 18., font: X, font_on: H, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
