// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Struk: the queue is a till receipt, and its barcode is the song.
use super::*;
pub struct T;

const B: F = f(Face::CousB, 700);
const X: F = f(Face::Cous, 400);
const K: u32 = 0x17171A;
const R: u32 = 0xE0341F;
const Y: u32 = 0xFFD400;
const PAPER: [u32; 4] = [0xFFF7D6, 0xFFE3EA, 0xFFFFFF, 0xE3F4FF];

/// Paper torn off at the top and bottom.
fn paper(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, c: C, torn: (bool, bool)) {
    let n = (w / 12.).round().max(2.);
    let q = w / n;
    let mut p = vec![(x, y)];
    if torn.0 { for i in 0..n as usize { p.push((x + q * (i as f32 + 0.5), y - 8.)); p.push((x + q * (i as f32 + 1.), y)) } } else { p.push((x + w, y)) }
    p.push((x + w, y + h));
    if torn.1 { for i in (0..n as usize).rev() { p.push((x + q * (i as f32 + 0.5), y + h + 8.)); p.push((x + q * i as f32, y + h)) } } else { p.push((x, y + h)) }
    u.shape(&p, c);
}
/// Bars that are always the same for one song; those before `part` are red.
fn bars(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, sd: u64, part: f32) {
    let (mut at, mut i) = (x, 0);
    while at < x + w - 3. {
        let (b, tall) = (1.6 + rnd(sd, i) * 4., h * (0.45 + rnd(sd, i + 1) * 0.55));
        u.rect(at, y + h - tall, b, tall, if at < x + w * part { hex(R) } else { hex(K) });
        at += b + 1.5 + rnd(sd, i + 2) * 3.;
        i += 3;
    }
}
fn cut(u: &mut Ui, x: f32, x2: f32, y: f32) { u.dashes(x, y, x2, y, 1.6, 5., 4., hex(K)) }

impl Theme for T {
    fn name(&self) -> &'static str { "Struk" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Kasir", "Till"), ("Cari", "Search"), ("Laci", "Drawer"), ("Cetak", "Print")] }
    fn look(&self) -> Look { Look { r: 10., nav_h: 70., head: 27., line: hex(K), mini: [hex(Y), hex(K)], ..look(0x14897B, 0xFFFFFF, 0xE4F6F2, R, 0xFFFFFF, 0x0C5B52, B, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(0xFFF7D6), hex(K), hex(R), hex(Y)] }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        // the till's own display
        let l = Look { ink: hex(Y), soft: hex(0xB5A33A), bg: hex(K), ..self.look() };
        u.rr(16., y, 328., 66., 10., l.bg);
        field_words(u, a, [32., y, 256., 66.], value, hint, 24., B, l.ink, l.soft, l.bg);
        (y + 78., field_hits(u, a, &l, [16., y, 328., 66.], value))
    }
    fn row_h(&self, _: &Row) -> f32 { 74. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        // one line of a long receipt
        paper(u, 16., 0., 328., 74.5, hex(0xFFFFFF), (r.i == 0, true));
        let p = u.press(r.id);
        if p > 0.01 { u.rect(16., 0., 328., 74., al(hex(Y), 0.45 * p)) }
        if r.now { u.rect(16., 0., 328., 74., hex(K)) }
        let (ink, soft) = if r.now { (hex(0xFFFFFF), hex(0xD8D8DC)) } else { (hex(K), hex(0x4A4A50)) };
        if r.i > 0 { cut(u, 28., 332., 0.) }
        if matches!(r.side, Side::More | Side::Go) {
            u.art(r.art, 28., 13., 48., 4., |u, x, y, s| { u.rect(x, y, s, s, hex(PAPER[(r.seed % 4) as usize])); bars(u, x + 5., y + 8., s - 10., s - 16., r.seed, 0.) });
            let room = 320. - 88. - side_room(r);
            u.fit(88., 34., 17., r.title, B, ink, room, A::L);
            u.fit(88., 54., 14., r.sub, X, soft, room, A::L);
            u.clock(308., 41., 15., r.right, X, ink, A::R);
            mark(u, r.side, 332., 37., ink, soft, 2.4);
            return;
        }
        let (bg, ic) = match r.side { Side::Have => (hex(0xD8D8DC), Some(Ic::Check)), Side::Busy(_) => (hex(Y), Some(Ic::Down)), Side::Failed => (hex(0xFFFFFF), Some(Ic::Repeat)), _ => (hex(0xFFFFFF), None) };
        let g = u.press(id("get", r.id));
        u.fit(28., 31., 17., r.title, B, ink, 200., A::L);
        u.fit(28., 53., 14., r.sub, X, soft, 200., A::L);
        let word = side_word(self, a, r.side);
        if matches!(r.side, Side::Get | Side::Failed) { grow(u, g, 236., 14., 96., 46., |u| { u.rr(236., 14., 96., 46., 8., hex(R)); inside(u, 236., 14., 96., 46., &word, None, B, 15.5, hex(0xFFFFFF), 2.) }) } else {
            u.rr(298., 20., 34., 34., 4., bg); u.frame(298., 20., 34., 34., 4., 2., hex(K));
            if let Some(i) = ic { icon(u, i, 315., 37., 22., hex(K), 2.8) }
            if let Side::Busy(k) = r.side { u.fit(290., 43., 16., &word, B, ink, 60., A::R); u.rect(28., 64., 304. * k, 4., hex(R)) }
        }
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 46., 26., a.say("Struk tersimpan", "Saved receipts"), B, hex(0xFFFFFF), 272., A::L);
            let y = t + 64.;
            // pay and go
            if let Some(s) = a.song().cloned() {
                if u.tap(id("hero", 0), 16., y, 196., 72., a.say("Lanjut mendengarkan", "Keep listening")) { a.act(Act::Resume) }
                let p = u.press(id("hero", 0));
                let sub = if a.now.song.is_some() { a.clock(u) } else { s.artist.clone() };
                a.part_u(u);
                grow(u, p, 16., y, 196., 72., |u| { u.rr(16., y, 196., 72., 12., hex(R)); a.play_icon(u, 46., y + 36., 30., hex(0xFFFFFF)); u.fit(72., y + 33., 16., &s.title, B, hex(0xFFFFFF), 130., A::L); u.fit(72., y + 54., 14., &sub, X, hex(0xFFFFFF), 130., A::L); });
            }
            let p = a.btn(u, Act::Mix, 220., y, 124., 72.);
            grow(u, p, 220., y, 124., 72., |u| { u.rr(220., y, 124., 72., 12., hex(Y)); icon(u, Ic::Shuffle, 282., y + 27., 24., hex(K), 2.4); u.fit(282., y + 58., 15., a.say("Cetak acak", "Print random"), B, hex(K), 116., A::M); });
            let mut y = y + 108.;
            for (r, row) in tops.chunks(2).enumerate().take(18) {
                if u.vis(y - 20., 260.) { for (i, t) in row.iter().enumerate() {
                    let tilt = (rnd(t.seed, 5) - 0.5) * 7.;
                    let (x, y) = (14. + 172. * i as f32, y + 14. * rnd(t.seed, 6));
                    let p = album_tap(u, a, &t.key, &t.title, x, y, 160., 208.);
                    let e = u.enter(id("h17", (r, i)), r * 2 + i);
                    // printed: paper comes out of a slot, then lies crooked
                    u.turn(x + 80., y + 100., tilt * e * (1. - p), |u| u.clip(x - 10., y - 10., 180., 230. * e, 0., |u| {
                        u.rect(x + 3., y + 4., 160., 202., al(hex(0), 0.12));
                        paper(u, x, y, 160., 200., hex(PAPER[(t.seed >> 6) as usize % 4]), (true, true));
                        let (z, l) = u.wrap(16., 13., &t.title, B, 144., 1);
                        u.fit(x + 80., y + 28., z, &l[0], B, hex(K), 144., A::M);
                        u.fit(x + 80., y + 46., 13., &t.artist, X, hex(K), 144., A::M);
                        cut(u, x + 10., x + 150., y + 56.);
                        u.text(x + 12., y + 78., 14., a.say("Jumlah", "Items"), X, hex(K), A::L);
                        u.fit(x + 148., y + 78., 14., &a.count(t.n), X, hex(K), 80., A::R);
                        u.text(x + 12., y + 100., 14., "Total", X, hex(K), A::L);
                        u.clock(x + 148., y + 101., 18., &mmss(t.ms), B, hex(K), A::R);
                        if t.art != 0 { u.art(t.art, x + 12., y + 114., 72., 0., |_, _, _, _| ()); bars(u, x + 92., y + 114., 56., 72., t.seed, 0.) } else { bars(u, x + 12., y + 114., 136., 72., t.seed, 0.) }
                    }));
                } }
                y += 236.;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { Some((112., 20.)) }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, k) = (u.h - u.bot, u.top, hex(K));
        u.rect(0., 0., W, u.h, hex(0x14897B));
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 124.;
        let e = a.fresh(u);
        let (y0, end) = (t + 62., low - 32.);
        // the paper feeds one line when the song changes
        let feed = (1. - e) * 28. * a.step;
        u.clip(0., y0 - 6., W, u.h - y0, 0., |u| {
            paper(u, 40., y0 - 20., 280., end - y0 + 20., hex(0xFFFFFF), (false, true));
            let mut y = y0 + 34.;
            u.text(180., y, 20., "SYMFONA", B, k, A::M);
            let day = if a.env.day.is_empty() { a.env.clock.clone() } else { format!("{}, {}", a.env.day, a.env.clock) };
            u.fit(180., y + 21., 14., &day, X, k, 250., A::M);
            cut(u, 56., 304., y + 36.);
            y += 62.;
            let (q, at) = (a.now.queue.clone(), a.now.index.max(0) as usize);
            let code = (end - y0 - 260.).clamp(70., 142.);
            let bars_y = end - 30. - code;
            let room = ((bars_y - 62. - y - 62.) / 28.).max(0.) as usize; // other songs that fit
            let before = at.min(room.div_ceil(2)).min(2);
            u.clip(40., y - 20., 280., bars_y - 50. - y + 20., 0., |u| u.at(0., feed, 1., |u| {
                for (i, x) in q.iter().enumerate().skip(at - before).take(room + 2) {
                    if i == at || q.is_empty() {
                        u.rect(40., y - 20., 280., 60., k);
                        u.fit(56., y + 5., 18., &s.title, B, hex(0xFFFFFF), 194., A::L);
                        u.clock(304., y + 5., 18., &mmss(s.ms), B, hex(0xFFFFFF), A::R);
                        u.fit(56., y + 27., 14.5, &s.artist, X, hex(0xFFFFFF), 244., A::L);
                        y += 68.;
                    } else {
                        let c = if i < at { hex(0x6A6A70) } else { k };
                        let w = u.fit(56., y, 15.5, &x.title, X, c, 184., A::L);
                        u.clock(304., y, 15.5, &mmss(x.ms), X, c, A::R);
                        if i < at { u.rect(56., y - 5.5, w, 1.5, c) }
                        y += 28.;
                    }
                }
                if q.is_empty() { u.rect(40., y - 20., 280., 60., k); u.fit(56., y + 5., 18., &s.title, B, hex(0xFFFFFF), 194., A::L); u.clock(304., y + 5., 18., &mmss(s.ms), B, hex(0xFFFFFF), A::R); u.fit(56., y + 27., 14.5, &s.artist, X, hex(0xFFFFFF), 244., A::L); }
            }));
            cut(u, 56., 304., bars_y - 46.);
            let all: i64 = if q.is_empty() { s.ms } else { q.iter().map(|x| x.ms).sum() };
            u.text(56., bars_y - 19., 18., "Total", B, k, A::L);
            u.clock(304., bars_y - 19., 18., &mmss(all), B, k, A::R);
            a.scrub(u, 40., bars_y - 12., 280., code + 24., |x, _| (x - 56.) / 248.);
            let p = a.part_u(u);
            u.fade(e, |u| bars(u, 56., bars_y, 248., code, seed(&s.title), p));
            let hold = u.spring_as(id("knob", 0), 0., f32::from(a.scrubbing()), 0.25, 0.8);
            let x = 56. + 248. * p;
            u.rect(x - 2. - hold, bars_y - 8., 4. + 2. * hold, code + 16., hex(R));
            u.shape(&[(x - 9. - 4. * hold, bars_y - 14.), (x + 9. + 4. * hold, bars_y - 14.), (x, bars_y - 2.)], hex(R));
            u.flow(a.now.playing);
            let (now, rest) = (a.clock(u), a.rest(u));
            u.clock(56., end - 6., 16., &now, B, hex(R), A::L);
            u.fit(304., end - 6., 16., &format!("{} {}", a.say("sisa", "left"), rest), X, k, 130., A::R);
        });
        u.rect(0., t + 40., W, 26., hex(0x0C5B52));
        u.line(30., t + 54., 330., t + 54., 8., hex(0x063A34));
        for (act, x) in [(Act::Close, 32.), (Act::Love, 244.), (Act::Queue, 288.), (Act::More, 332.)] { ctl(u, a, act, x, t + 20., 24., hex(0xFFFFFF), 2.2) }
        for (act, x, w, c, fg, z) in [(Act::Prev, 20., 96., 0xFFFFFF, K, 36.), (Act::Toggle, 128., 104., R, 0xFFFFFF, 44.), (Act::Next, 244., 96., 0xFFFFFF, K, 36.)] {
            let p = a.btn(u, act, x, low, w, 100.);
            u.rr(x, low + 5., w, 100., 14., mix(hex(c), hex(0), 0.3));
            u.rr(x, low + 5. * p, w, 100., 14., hex(c));
            face(u, a, act, x + w / 2., low + 50. + 5. * p, z, hex(fg), 2.);
        }
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        u.rect(0., 0., W, bar, hex(0x14897B));
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [10. + i as f32 * 86., 4., 82., bar - 4.]), |u, i, name, on, p| {
            let x = 10. + 86. * i as f32;
            u.rr(x, 9. + 3. * p, 82., 52., 8., mix(hex(0x0C5B52), hex(Y), cl(on)));
            u.fit(x + 41., 41. + 3. * p, 15., name, B, mix(hex(0xFFFFFF), hex(K), cl(on)), 76., A::M);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
