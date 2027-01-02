// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Peti Vinyl: thick lines, hard shadows, and albums as spines in a crate.
use super::*;
pub struct T;

const H: F = f(Face::Mega, 800).sp(-0.09);
const B: F = f(Face::Public, 800);
const X: F = f(Face::Public, 500);
const SP: [u32; 5] = [0xFF7FB0, 0xFFE14D, 0x6FE3A5, 0xFFFFFF, 0x8FB8FF];
const Y: u32 = 0xFFE14D;

/// A box that sinks into its shadow when pressed.
fn slab<R>(u: &mut Ui, p: f32, x: f32, y: f32, w: f32, h: f32, c: u32, go: impl FnOnce(&mut Ui) -> R) -> R {
    u.rect(x + 5., y + 5., w, h, hex(0));
    u.at(5. * p, 5. * p, 1., |u| { u.rect(x, y, w, h, hex(c)); u.frame(x, y, w, h, 0., 3., hex(0)); go(u) })
}
fn key(u: &mut Ui, a: &mut App, act: Act, x: f32, y: f32, w: f32, h: f32, c: u32, fg: u32, s: f32) {
    let p = a.btn(u, act, x, y, w, h);
    slab(u, p, x, y, w, h, c, |u| face(u, a, act, x + w / 2., y + h / 2., s, hex(fg), 3.));
}

impl Theme for T {
    fn name(&self) -> &'static str { "Peti Vinyl" }
    fn look(&self) -> Look { Look { r: 0., stroke: 2.8, line: hex(0), nav_h: 68., mini_h: 70., head: 27., mini: [hex(Y), hex(0)], ..look(0x6FE3A5, 0x000000, 0x000000, 0x000000, Y, 0xFFFFFF, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(0xFF7FB0), hex(0x000000), hex(Y), hex(0x8FB8FF)] }
    fn back(&self, u: &mut Ui, _: &mut App, level: usize) { let h = u.h; u.rect(0., 0., W, h, hex([0xFF7FB0, 0x6FE3A5, 0x8FB8FF, Y, 0xFFFFFF][level])) }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(Y) }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Gali", "Dig"), ("Di peti", "Got it")] }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) { slab(u, 0., 20., y, 320., 58., 0xFFFFFF, |_| ()); self.field_text(u, a, y, 58., value, hint, 18.) }
    fn chips(&self, u: &mut Ui, _: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) {
        let (size, w) = chip_sizes(u, names, B, 15., 28., 8.);
        let (mut x, mut pick, y) = (20., None, y + 6.);
        for (i, n) in names.iter().enumerate() {
            let key = id(id_, i);
            if u.tap(key, x, y, w[i], 40., n) { pick = Some(i) }
            let k = u.spring(id("chip", key), f32::from(i == on)).max(u.press(key));
            slab(u, k, x, y, w[i], 40., if i == on { 0 } else { 0xFFFFFF }, |u| u.text(x + w[i] / 2., y + 25.5, size, n, B, if i == on { hex(Y) } else { hex(0) }, A::M));
            x += w[i] + 8.;
        }
        (y + 58., pick)
    }
    fn button(&self, u: &mut Ui, id_: u64, x: f32, y: f32, w: f32, text: &str, ic: Option<Ic>, main: bool) -> bool {
        let hit = u.tap(id_, x, y, w, 54., text);
        let p = u.press(id_);
        slab(u, p, x, y, w - 5., 51., if main { 0 } else { 0xFFFFFF }, |u| inside(u, x, y, w - 5., 51., text, ic, B, 17., if main { hex(Y) } else { hex(0) }, 2.8));
        hit
    }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 76. } else { 92. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let (h, song, p) = (self.row_h(r) - 10., matches!(r.side, Side::More | Side::Go), u.press(r.id));
        u.at(0., 2. * p, 1., |u| {
            u.rect(20., 0., 320., h, if r.now { hex(Y) } else { hex(0xFFFFFF) });
            if song {
                u.art(r.art, 20., 0., h, 0., |u, x, y, s| self.blank(u, x, y, s, r.seed));
                u.rect(20. + h, 0., 3., h, hex(0));
                let room = W - 100. - side_room(r);
                u.fit(100., 30., 17., r.title, B, hex(0), room, A::L);
                u.fit(100., 50., 14., r.sub, X, hex(0), room, A::L);
                u.clock(308., 41., 14., r.right, X, hex(0), A::R);
                mark(u, r.side, 332., h / 2., hex(0), hex(0), 2.8);
            } else {
                u.fit(34., 36., 18., r.title, B, hex(0), 196., A::L);
                u.fit(34., 58., 14.5, r.sub, X, hex(0), 196., A::L);
                let (c, word, q) = (match r.side { Side::Get => hex(Y), Side::Failed => hex(0xFF7FB0), _ => hex(0xFFFFFF) }, side_word(self, a, r.side), u.press(id("get", r.id)));
                u.rect(241., 0., 99., h, mix(c, hex(0xFF7FB0), q));
                if let Side::Busy(k) = r.side { u.rect(241., h * (1. - k), 99., h * k, hex(0xFF7FB0)) }
                u.rect(241., 0., 3., h, hex(0));
                inside(u, 241., 0., 99., h, &word, None, B, 17., hex(0), 2.);
            }
            u.frame(20., 0., 320., h, 0., 3., hex(0));
        });
    }
    fn card(&self, u: &mut Ui, _: &mut App, key: u64, art: i64, title: &str, by: &str, seed: u64) {
        let p = u.press(key);
        slab(u, p, 0., 0., 150., 150., 0xFFFFFF, |u| { u.art(art, 0., 0., 150., 0., |u, x, y, s| self.blank(u, x, y, s, seed)); u.frame(0., 0., 150., 150., 0., 3., hex(0)) });
        u.fit(0., 178., 16., title, B, hex(0), 152., A::L);
        u.fit(0., 196., 14., by, X, hex(0), 152., A::L);
    }
    fn big_cover(&self, u: &mut Ui, _: &App, art: i64, x: f32, y: f32, s: f32, seed: u64) { slab(u, 0., x, y, s, s, 0xFFFFFF, |u| { u.art(art, x, y, s, 0., |u, x, y, s| self.blank(u, x, y, s, seed)); u.frame(x, y, s, s, 0., 3., hex(0)) }) }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.text(20., t + 42., 27., a.say("Peti kamu", "Your crate"), H, hex(0), A::L);
            // flip through the spines; the nearest one leans out
            let (y, h) = (t + 66., 330.);
            let end = u.strip(id("crate", 0), 0., y - 10., W, h + 10., 0., |u| {
                let mut x = 26.;
                for (i, t) in tops.iter().enumerate() {
                    let wide = 42. + 24. * rnd(t.seed, 3);
                    let tall = 300. - 30. * rnd(t.seed, 4);
                    let p = album_tap(u, a, &t.key, &t.title, x, h + 10. - tall, wide, tall);
                    let e = u.enter(id("h8", i), i);
                    let lift = 22. * p + (1. - e) * -120.;
                    u.turn(x, h, if i % 5 == 4 { 5. * e } else { 0. }, |u| {
                        let y = h + 10. - tall - lift;
                        u.rect(x, y, wide, tall + 30., hex(SP[i % 5]));
                        u.frame(x, y, wide, tall + 30., 0., 3., hex(0));
                        u.turn(x + wide / 2., y + 16., 90., |u| { u.fit(x + wide / 2., y + 22., 17., &t.title, H, hex(0), tall - 34., A::L); });
                    });
                    x += wide - 3. + if i % 5 == 4 { 30. } else { 0. };
                }
                x + 26.
            });
            let _ = end;
            u.rect(16., y + h, 328., 10., hex(0));
            let y = y + h + 32.;
            if let Some(s) = a.song().cloned() {
                if u.tap(id("hero", 0), 20., y, 320., 88., a.say("Lanjut mendengarkan", "Keep listening")) { a.act(Act::Resume) }
                let p = u.press(id("hero", 0));
                let sub = if a.now.song.is_some() { format!("{} {}", a.say("Sampai di", "At"), a.clock(u)) } else { s.artist.clone() };
                a.part_u(u);
                slab(u, p, 20., y, 315., 88., Y, |u| {
                    u.fit(36., y + 40., 19., &s.title, B, hex(0), 212., A::L);
                    u.fit(36., y + 62., 15., &sub, X, hex(0), 212., A::L);
                    u.rect(262., y + 16., 56., 56., hex(0));
                    a.play_icon(u, 290., y + 44., 28., hex(Y));
                });
            }
            if self.button(u, id("mix", 8), 20., y + 110., 320., a.say("Ambil acak dari peti", "Pull one at random"), Some(Ic::Shuffle), false) { a.act(Act::Mix) }
            y + 180. + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { None }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, hex(Y));
        key(u, a, Act::Close, 20., t + 8., 46., 46., 0xFFFFFF, 0, 24.);
        key(u, a, Act::Love, 234., t + 8., 46., 46., 0xFFFFFF, 0, 24.);
        key(u, a, Act::Queue, 290., t + 8., 46., 46., 0xFFFFFF, 0, 24.);
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 92.;
        let info = low - 158.;
        let size = (info - t - 92.).min(262.);
        let y = t + 74. + ((info - t - 92. - size) / 2.).max(0.);
        // the record slides out of its sleeve while it plays
        let out = u.spring_as(id("out", 0), 0., f32::from(a.now.playing), 0.7, 0.8);
        let e = a.fresh(u);
        let (r, turn) = (size * 0.49, a.turns * 60.);
        let cx = 20. + size * 0.5 + 92. * out * e;
        u.turn(cx, y + size / 2., turn, |u| {
            let cy = y + size / 2.;
            u.circ(cx, cy, r, hex(0));
            for g in [0.84, 0.71, 0.57] { u.arc(cx, cy, r * g, 10., 170., 2., al(hex(0xFFFFFF), 0.35), false); u.arc(cx, cy, r * g, 190., 350., 2., al(hex(0xFFFFFF), 0.35), false) }
            u.circ(cx, cy, r * 0.35, hex(0x6FE3A5));
            u.circ(cx + r * 0.2, cy, r * 0.04, hex(0));
        });
        u.flow(a.now.playing);
        let x = 20. - (1. - e) * 300. * a.step;
        u.rect(x + 7., y + 7., size, size, hex(0));
        u.art(s.art, x, y, size, 0., |u, x, y, z| self.blank(u, x, y, z, seed(&s.title)));
        u.frame(x, y, size, size, 0., 3., hex(0));
        let y = info + 26.;
        u.fade(e, |u| { let (z, l) = u.wrap(30., 19., &s.title, H, 316., 1); u.fit(20., y, z, &l[0], H, hex(0), 316., A::L); u.fit(20., y + 25., 17., &s.artist, B, hex(0), 316., A::L); });
        let y = y + 44.;
        a.scrub(u, 20., y - 6., 320., 46., |x, _| (x - 20.) / 320.);
        let p = a.part_u(u);
        u.rect(20., y, 320., 34., hex(0xFFFFFF));
        u.rect(20., y, 320. * p, 34., hex(0xFF7FB0));
        u.rect(20. + (317. * p), y, 3., 34., hex(0));
        u.frame(20., y, 320., 34., 0., 3., hex(0));
        let (now, all) = (a.clock(u), a.total());
        u.clock(20., y + 54., 15., &now, B, hex(0), A::L);
        u.clock(340., y + 54., 15., &all, B, hex(0), A::R);
        key(u, a, Act::Prev, 20., low, 82., 74., 0xFFFFFF, 0, 30.);
        key(u, a, Act::Toggle, 114., low, 128., 74., 0, Y, 38.);
        key(u, a, Act::Next, 254., low, 82., 74., 0xFFFFFF, 0, 30.);
    }
    fn mini(&self, u: &mut Ui, a: &mut App, y: f32) {
        u.rect(0., y, W, 70., hex(Y));
        let p = a.part_u(u);
        u.rect(0., y, W * p, 70., hex(0xFF7FB0));
        u.rect(0., y, W, 3., hex(0));
        mini_words(u, a, self, y, 70., 12., 0., hex(0), B, X, 2.8);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let h = bar - u.bot;
        u.rect(0., 0., W, bar, hex(0xFFFFFF));
        let x = u.spring_as(id("pill", 0), a.tab as f32, a.tab as f32, 0.28, 0.8);
        u.rect(x * 90., 0., 90., bar, hex(Y));
        u.rect(0., 0., W, 3., hex(0));
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [i as f32 * 90., 0., 90., bar]), |u, i, name, _, p| {
            let x = 90. * i as f32;
            if i > 0 { u.rect(x - 1.5, 0., 3., bar, hex(0)) }
            icon(u, [Ic::Home, Ic::Search, Ic::Lib, Ic::Down][i], x + 45., h / 2. - 9. + 3. * p, 25., hex(0), 2.6);
            u.fit(x + 45., h / 2. + 21., 13., name, B, hex(0), 84., A::M);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
