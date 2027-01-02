// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Alur: the seek bar is the outermost groove of a record.
use super::*;
pub struct T;

const B: F = f(Face::Flex, 800).wide(120.);
fn disc(u: &mut Ui, a: &mut App, x: f32, y: f32, r: f32, rings: usize) {
    u.circ(x, y, r, hex(0x2E1409));
    for i in 0..rings { u.ring(x, y, r * (0.46 + 0.05 * i as f32), 1.2, al(hex(0xFFD9C9), 0.2)) }
    let (song, turn) = (a.song().cloned(), a.turns * 34.);
    u.turn(x, y, turn, |u| {
        u.art_circ(song.map_or(0, |s| s.art), x, y, r * 0.38, |u| { u.circ(x, y, r * 0.38, hex(0xF2663B)); u.ring(x, y, r * 0.29, r * 0.025, hex(0xFFF1EA)); u.ring(x, y, r * 0.2, r * 0.025, hex(0xFFF1EA)); });
        u.circ(x + r * 0.33, y, r * 0.018, al(hex(0xFFF1EA), 0.9)); // shows that it turns
    });
    u.circ(x, y, r * 0.04, hex(0x2E1409));
    u.flow(a.now.playing);
}
fn key(u: &mut Ui, a: &mut App, act: Act, x: f32, y: f32, w: f32, h: f32, r: f32, bg: u32, fg: u32, s: f32) {
    let p = a.btn(u, act, x, y, w, h);
    // the shape itself answers: round turns square under the finger
    u.rr(x, y, w, h, lerp(r, 16., p), hex(bg));
    face(u, a, act, x + w / 2., y + h / 2., s, hex(fg), 2.);
}

impl Theme for T {
    fn name(&self) -> &'static str { "Alur" }
    fn look(&self) -> Look { Look { mini: [hex(0xB7410E), hex(0xFFF1EA)], head: 34., r: 16., mini_h: 68., nav_h: 76., ..look(0xFFF3ED, 0x2E1409, 0x6E4231, 0xB7410E, 0xFFF1EA, 0xFFD9C9, B, f(Face::Flex, 650), f(Face::Flex, 420)) } }
    fn pal(&self) -> [C; 4] { [hex(0x5A2A6B), hex(0xF09A6B), hex(0x2F5D50), hex(0xD9E58C)] }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(0xB7410E) }
    fn home_has_now(&self) -> bool { true }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), self.look().nav_h + u.bot + 20., a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            let (l1, l2) = if a.now.song.is_some() { (a.say("Lanjut dari", "Pick up"), a.say("yang tadi?", "where you left?")) } else { (a.say("Mau dengar", "What will"), a.say("apa hari ini?", "it be today?")) };
            u.fit(20., t + 46., 36., l1, B, l.ink, 272., A::L);
            u.fit(20., t + 84., 36., l2, B, l.ink, 320., A::L);
            let y = t + 106.;
            let p = { if u.tap(id("hero", 0), 20., y, 320., 216., a.say("Lanjut mendengarkan", "Keep listening")) { a.act(Act::Resume) } u.press(id("hero", 0)) };
            grow(u, p, 20., y, 320., 216., |u| {
                u.rr(20., y, 320., 216., 32., hex(0xB7410E));
                u.clip(20., y, 320., 216., 32., |u| disc(u, a, 277., y + 111., 122., 5));
                if let Some(s) = a.song().cloned() {
                    let (size, lines) = u.wrap(24., 16., &s.title, f(Face::Flex, 720), 130., 3);
                    let mut ty = y + 170. - (lines.len() as f32 - 1.) * size * 1.12;
                    for s in &lines { u.fit(42., ty, size, s, f(Face::Flex, 720), l.on, 150., A::L); ty += size * 1.12 }
                    u.fit(42., y + 193., 14., &s.artist, l.body, l.on, 150., A::L);
                }
                let (bx, by) = (252., y + 140.);
                u.rr(bx, by, 72., 60., lerp(22., 30., p), hex(0xD9E58C));
                a.play_icon(u, bx + 36., by + 30., 28., l.ink);
            });
            let mut y = y + 248.;
            u.text(20., y, 20., a.say("Album di HP", "Albums on this phone"), f(Face::Flex, 720), l.ink, A::L);
            y += 12.;
            for (i, t) in tops.iter().enumerate().take(30) {
                if u.vis(y, 72.) {
                    let p = album_tap(u, a, &t.key, &t.title, 0., y, W, 72.);
                    let e = u.enter(id("ha", i), i);
                    u.fade(e, |u| grow(u, p, 0., y + (1. - e) * 20., W, 72., |u| {
                        let y = y + (1. - e) * 20.;
                        // each album keeps its own corner shape
                        u.art(t.art, 20., y + 8., 56., [28., 4., 18., 10.][i % 4], |u, x, y, s| self.blank(u, x, y, s, t.seed));
                        u.fit(92., y + 32., 17., &t.title, l.bold, l.ink, 248., A::L);
                        u.fit(92., y + 52., 14., &format!("{}, {}, {}", t.artist, a.count(t.n), mmss(t.ms)), l.body, l.soft, 248., A::L);
                    }));
                }
                y += 72.;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { None }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (h, b, l) = (u.h, u.h - u.bot, self.look());
        u.rect(0., 0., W, h, hex(0xB7410E));
        let (on, t) = (l.on, u.top);
        ctl(u, a, Act::Close, 32., t + 26., 26., on, 2.);
        ctl(u, a, Act::Queue, 328., t + 26., 24., on, 2.);
        ctl(u, a, Act::More, 284., t + 26., 24., on, 2.);
        let low = b - 92.; // the keys
        let room = low - 128. - (t + 52.);
        let r = (room / 2. - 6.).min(180.);
        let (cx, cy) = (180., t + 52. + room / 2.);
        disc(u, a, cx, cy, r, 7);
        // drag round the groove; the top is the start
        let held = a.scrub(u, cx - r - 6., cy - r - 6., r * 2. + 12., r * 2. + 12., |x, y| { let d = (y - cy).atan2(x - cx).to_degrees() + 90.; (if d < 0. { d + 360. } else { d }) / 360. });
        let (p, k) = (a.part_u(u), u.spring_as(id("knob", 0), 0., f32::from(held), 0.25, 0.8));
        let g = r * 0.88;
        u.ring(cx, cy, g, r * 0.09, hex(0x6B2C14));
        u.arc(cx, cy, g, -90., -90. + 360. * p, r * 0.09, hex(0xD9E58C), true);
        let q = pol(cx, cy, g, -90. + 360. * p);
        u.circ(q.0, q.1, r * (0.095 + 0.04 * k), on);
        let Some(s) = a.now.song.clone() else { return };
        let (e, y) = (a.fresh(u), low - 78.);
        u.fade(e, |u| { u.fit(24. + (1. - e) * 24. * a.step, y, 31., &s.title, B, on, 262., A::L); u.fit(24. + (1. - e) * 34. * a.step, y + 26., 17., &s.artist, l.body, on, 262., A::L); });
        ctl(u, a, Act::Love, 322., y, 27., on, 2.);
        let y = low - 20.;
        let (now, all) = (a.clock(u), a.total());
        u.clock(24., y, 14., &now, l.bold, on, A::L);
        u.clock(336., y, 14., &all, l.bold, on, A::R);
        u.fit(180., y, 13.5, &a.now.note.clone(), l.body, al(on, 0.85), 180., A::M);
        key(u, a, Act::Prev, 24., low, 80., 72., 24., 0x8C2F08, 0xFFF1EA, 28.);
        key(u, a, Act::Toggle, 112., low, 136., 72., 36., 0xFFF1EA, 0x8C2F08, 34.);
        key(u, a, Act::Next, 256., low, 80., 72., 24., 0x8C2F08, 0xFFF1EA, 28.);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let l = self.look();
        nav_bar(u, a, self, bar, Nav { bg: hex(0xFFE4D9), on: l.ink, off: l.soft, pill: Some(hex(0xFFC7B0)), icons: true, size: 12.5, font: l.bold, font_on: f(Face::Flex, 800), rule: 0. });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
