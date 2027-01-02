// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Satu Jempol: everything to press sits on a wheel in the corner, within reach of one thumb.
use super::*;
pub struct T;

const H: F = f(Face::Sora, 800);
const B: F = f(Face::Sora, 700);
const X: F = f(Face::Sora, 420);
const K: u32 = 0x2C2350;
const V: u32 = 0xC7B8FF;
const M: u32 = 0x8F7BE8;
const O: u32 = 0xFF7A59;
const P: u32 = 0xF4F0FF;
const STEP: f32 = 86.; // finger travel from one album to the next
const AT: f32 = 222.; // where the chosen one rests

impl Theme for T {
    fn name(&self) -> &'static str { "Satu Jempol" }
    fn look(&self) -> Look { Look { r: 24., nav_h: 166., mini_h: 0., head: 33., mini: [hex(K), hex(0xFFFFFF)], ..look(P, K, 0x5D5388, 0xC8431F, 0xFFFFFF, 0xE2DAFF, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(V), hex(M), hex(O), hex(K)] }
    fn player_top(&self, a: &App, u: &mut Ui) -> C { a.now.song.as_ref().and_then(|s| u.tone(s.art)).map_or(hex(V), |t| t[0]) }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, tops, t, h) = (self.look(), a.tops.clone(), u.top, u.h);
        let n = tops.len().min(60);
        if n == 0 { return }
        let key = id("wheel", 0);
        let off = u.offset(key);
        let sel = ((off / STEP).round().max(0.) as usize).min(n - 1);
        let top = &tops[sel];
        let e = u.spring_as(id("pick", sel), 0., 1., 0.34, 1.);
        u.fade(e, |u| {
            u.para(24., t + 50. + 8. * (1. - e), 29., 21., 1.08, &top.title, H, l.ink, 272., 2, A::L);
            let two = u.width(21., &top.title, H) > 272. || u.width(29., &top.title, H) > 272.;
            let y = t + if two && u.width(21., &top.title, H) > 272. { 104. } else { 76. };
            u.fit(24., y, 16., &format!("{}, {}", top.artist, a.count(top.n)), X, l.soft, 312., A::L);
        });
        let size = (h - u.bot - t - 500.).clamp(140., 236.);
        let p = album_tap(u, a, &top.key, &top.title, 24., t + 124., size, size);
        u.fade(0.35 + 0.65 * e, |u| grow(u, p, 24., t + 124., size, size, |u| u.art(top.art, 24., t + 124., size, 24., |u, x, y, s| self.blank(u, x, y, s, top.seed))));
        // the wheel follows the finger one to one and clicks into place
        let cy = h - u.bot;
        u.strip(key, 0., cy - 412., W, 412. + u.bot, STEP, |u| {
            let off = u.offset(key);
            u.at(off, 412., 1., |u| {
                let from = ((off / STEP) as usize).saturating_sub(3);
                for (i, al_) in tops.iter().enumerate().take(n).skip(from).take(7) {
                    let d = i as f32 - off / STEP;
                    let mid = AT + d * 23.;
                    if !(160. ..=284.).contains(&mid) { continue }
                    let near = cl(1. - d.abs());
                    let q = pol(W, 0., 300., mid);
                    let k = id("home-album", &al_.key);
                    if u.tap(k, q.0 - 70., q.1 - 32., 140., 64., &al_.title) { if i == sel { a.push(crate::app::Page::Album(al_.key.clone())) } else { u.scroll_to(key, i as f32 * STEP) } }
                    let out = 372. + 26. * near - 6. * u.press(k);
                    u.sector(W, 0., 174., out, mid - 11., mid + 11., mix(hex(M), hex(O), near));
                    let r = pol(W, 0., out - 14., mid);
                    u.turn(r.0, r.1, mid - 180., |u| { u.fit(r.0, r.1 + 6., 16.5, &al_.title, B, hex(0x1E1640), out - 200., A::L); });
                }
            });
            STEP * (n as f32 - 1.) + W
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (h, t, k) = (u.h, u.top, hex(K));
        let Some(s) = a.now.song.clone() else { return };
        let cy = h - u.bot;
        let bg = u.tone(s.art).map_or(hex(V), |[c, _]| mix(c, hex(0xFFFFFF), 0.62));
        u.rect(0., 0., W, h, bg);
        let e = a.fresh(u);
        let two = u.width(29., &s.title, H) > 300.;
        let tall = (cy - if two { 416. } else { 384. }).clamp(130., W + t * 0.5);
        // the cover is only for looking, so it goes where no thumb reaches
        u.clip(0., 0., W, tall, 0., |u| u.fade(0.4 + 0.6 * e, |u| { let z = lerp(1.06, 1., e) * W.max(tall); u.art(s.art, (W - z) / 2., (tall - z) / 2., z, 0., |u, x, y, s_| self.blank(u, x, y, s_, seed(&s.title))) }));
        for (act, x) in [(Act::Close, 36.), (Act::Queue, 272.), (Act::More, 324.)] { u.circ(x, t + 30., 22., al(hex(0xFFFFFF), 0.86)); ctl(u, a, act, x, t + 30., 24., k, 2.4) }
        u.fade(e, |u| {
            u.para(24., tall + 40., 29., 20., 1.1, &s.title, H, k, 300., 2, A::L);
        });
        let y = tall + 40. + if two { 56. } else { 26. };
        u.fit(24., y, 16., &s.artist, X, k, 190., A::L);
        let time = format!("{} / {}", a.clock(u), a.total());
        u.clock(336., y, 16., &time, B, k, A::R);
        // the outer ring is the song
        a.scrub(u, W - 330., cy - 330., 330., 330., |x, y| { let d = (y - cy).atan2(x - W).to_degrees(); let d = if d < 0. { d + 360. } else { d }; let r = (y - cy).hypot(x - W); if r < 240. { f32::NAN } else { (d - 181.) / 88. } });
        let p = a.part_u(u);
        let hold = u.spring_as(id("knob", 0), 0., f32::from(a.scrubbing()), 0.25, 0.75);
        u.circ(W, cy, 304., bg);
        u.sector(W, cy, 262. - 4. * hold, 296. + 4. * hold, 180., 270., mix(bg, k, 0.28));
        u.sector(W, cy, 262. - 4. * hold, 296. + 4. * hold, 180., 181. + 88. * p, hex(O));
        for (i, (act, from, to, c, fg, z)) in [(Act::Prev, 180., 209., K, 0xFFFFFF, 34.), (Act::Toggle, 210.5, 239.5, O, K, 46.), (Act::Next, 241., 270., K, 0xFFFFFF, 34.)].into_iter().enumerate() {
            let q = pol(W, cy, 180., [195., 225., 255.][i]);
            let pr = a.btn_at(u, act, q.0, q.1, 88.);
            u.sector(W, cy, 104. + 3. * pr, 250. - 5. * pr, from, to, hex(c));
            u.at(q.0 * 0.1 * pr, q.1 * 0.1 * pr, 1. - 0.1 * pr, |u| face(u, a, act, q.0, q.1, z, hex(fg), 2.));
        }
        let q = pol(W, cy, 279., 181. + 88. * p);
        u.circ(q.0, q.1, 24. + 5. * hold, hex(0xFFFFFF));
        u.ring(q.0, q.1, 24. + 5. * hold, 5., hex(O));
        if u.bot > 0. { for (r1, r2, c) in [(262., 296., O), (104., 250., K)] { u.rect(W - r2, cy - 0.5, r2 - r1, u.bot + 0.5, hex(c)) } }
        u.circ(W, cy, 92., hex(P));
        u.rect(W - 92., cy, 92., u.bot, hex(P));
        ctl(u, a, Act::Love, W - 38., cy - 40., 34., k, 2.4);
        if u.bot > 30. { u.rect(0., cy, W, u.bot, k) } // the phone's three buttons get a plain strip
    }
    fn mini(&self, _: &mut Ui, _: &mut App, _: f32) {}
    /// No bar: the song's name on the left, the wheel's hub on the right.
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        let (cy, k) = (bar - u.bot, hex(K));
        if u.bot > 0. { u.rect(0., cy, W, u.bot, hex(P)) }
        // lists fade out behind the pill
        if a.tab != 0 || !a.pages.is_empty() { u.rrp(0., cy - 112., 230., 112., 0., &Paint::linear_gradient(0., cy - 112., 0., cy - 60., al(hex(P), 0.), hex(P))) }
        if let Some(s) = a.song().cloned() {
            let hit = u.tap(id("mini", 1), 10., cy - 70., 176., 58., a.say("Buka pemutar", "Open player"));
            if hit { if a.now.song.is_some() { a.open = true } else { a.act(Act::Resume) } }
            let p = u.press(id("mini", 1));
            let part = a.part_u(u);
            grow(u, p, 10., cy - 70., 176., 58., |u| {
                u.rr(10., cy - 70., 176., 58., 20., k);
                u.art(s.art, 17., cy - 63., 44., 14., |u, x, y, z| self.blank(u, x, y, z, seed(&s.title)));
                u.fit(70., cy - 44., 14., &s.title, B, hex(0xFFFFFF), 108., A::L);
                u.fit(70., cy - 27., 12.5, &s.artist, X, hex(V), 108., A::L);
                u.rr(70., cy - 20., 104., 3., 1.5, al(hex(0xFFFFFF), 0.25));
                u.rr(70., cy - 20., 104. * part, 3., 1.5, hex(O));
            });
        }
        u.circ(W, cy, 172., hex(P));
        u.sector(W, cy, 96., 166., 180., 270., k);
        u.rect(W - 166., cy, 70., u.bot, k);
        let x = u.spring_as(id("pill", 0), a.tab as f32, a.tab as f32, 0.34, 0.8);
        let ang = |i: f32| 191.5 + 22.4 * i;
        let c = pol(W, cy, 131., ang(x));
        u.circ(c.0, c.1, 26., hex(V));
        let slots = [0., 1., 2., 3.].map(|i| { let q = pol(W, cy, 131., ang(i)); [q.0 - 26., q.1 - 26., 52., 52.] });
        tabs(u, a, self, slots, |u, i, _, on, p| { let q = pol(W, cy, 131., ang(i as f32)); icon(u, [Ic::Home, Ic::Search, Ic::Lib, Ic::Down][i], q.0, q.1, 25. - 3. * p, mix(hex(0xE6DFFF), k, cl(on)), 2.3) });
        let act = if a.now.song.is_some() { Act::Toggle } else { Act::Resume };
        let p = a.btn(u, act, W - 84., cy - 84., 84., 84.);
        u.circ(W, cy, 90. - 4. * p, hex(O));
        u.rect(W - 90. + 4. * p, cy, 90., u.bot, hex(O));
        a.play_icon(u, W - 36., cy - 38., 40. - 4. * p, k);
        if u.bot > 30. { u.rect(0., cy, W, u.bot, k) }
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
