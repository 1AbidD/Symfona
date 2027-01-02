// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Pita: cassettes. The left reel empties into the right one as the song plays.
use super::*;
pub struct T;

const H: F = f(Face::Right, 400);
const B: F = f(Face::PopB, 600);
const X: F = f(Face::Pop, 400);
const K: u32 = 0x2A3B3C;
const P: u32 = 0xF7E9CC;
const R: u32 = 0xD9534A;
const SHELL: [u32; 5] = [0xD9534A, 0xE8A13A, 0x2F6F70, 0x8C4A6B, 0x2A3B3C];

fn reel(u: &mut Ui, x: f32, y: f32, r: f32, turn: f32) {
    u.circ(x, y, r, hex(0x3B2A24));
    u.circ(x, y, 19., hex(P));
    for i in 0..6 { let (p, q) = (pol(x, y, 19., turn + i as f32 * 60.), pol(x, y, 11., turn + i as f32 * 60.)); u.line(p.0, p.1, q.0, q.1, 5., hex(0x3B2A24)) }
    u.circ(x, y, 7., hex(0x3B2A24));
}
/// 320 by 208. `f` is how far the tape has run.
fn tape(u: &mut Ui, shell: u32, stripe: u32, label: &str, sub: &str, f: f32, turns: f32) {
    u.rr(2., 2., 316., 204., 16., hex(shell));
    u.rr(20., 18., 280., 134., 8., hex(P));
    u.rect(20., 58., 280., 14., hex(stripe));
    u.rect(20., 76., 280., 8., hex(0xE8A13A));
    u.fit(34., 46., 21., label, H, hex(K), 186., A::L);
    u.fit(286., 45., 13., sub, X, hex(K), 60., A::R);
    u.rr(62., 88., 196., 56., 28., hex(K));
    u.clip(62., 88., 196., 56., 28., |u| { reel(u, 98., 116., 42. - f * 18., -turns * 70.); reel(u, 222., 116., 24. + f * 18., -turns * 70.) });
    u.shape(&[(70., 206.), (82., 168.), (238., 168.), (250., 206.)], al(hex(0), 0.19));
    u.circ(100., 190., 6., hex(P));
    u.circ(220., 190., 6., hex(P));
}
/// A tape key that goes down when pressed.
#[allow(clippy::too_many_arguments)]
fn key(u: &mut Ui, a: &mut App, act: Act, x: f32, y: f32, w: f32, h: f32, name: &str, down: bool) {
    let p = a.btn(u, act, x, y, w, h);
    let k = u.spring(id("key", x as i32), f32::from(down)).max(p);
    let (bg, edge, fg) = if act == Act::Toggle { (hex(R), hex(0xA93A33), hex(0xFFFFFF)) } else { (hex(P), hex(0xD6C49B), hex(K)) };
    let lip = lerp(12., 3., k);
    let y = y + 9. * k;
    u.rr(x, y, w, h - 9. * k, 10., edge);
    u.rr(x, y, w, h - 9. * k - lip, 10., bg);
    face(u, a, act, x + w / 2., y + h * 0.36, 28., fg, 2.);
    u.fit(x + w / 2., y + h * 0.36 + 34., 13., name, B, fg, w - 8., A::M);
}

impl Theme for T {
    fn name(&self) -> &'static str { "Pita" }
    fn look(&self) -> Look { Look { r: 10., line: hex(0xD6C49B), mini: [hex(0x1E5152), hex(0xFBF0D9)], ..look(0xFBF0D9, K, 0x4B5A58, 0xB83A31, 0xFFFFFF, 0xFFFFFF, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(0x2F6F70), hex(P), hex(R), hex(0xE8A13A)] }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(0x2F6F70) }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Rekam", "Record"), ("Terekam", "Recorded")] }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) { u.rr(20., y, 320., 56., 10., hex(0xFFFFFF)); u.frame(20., y, 320., 56., 10., 2., hex(K)); self.field_text(u, a, y, 56., value, hint, 18.) }
    fn chips(&self, u: &mut Ui, _: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) { underlined(u, y, id_, names, on, B, 15.5, hex(K), hex(K), hex(R), 4.) }
    fn row_h(&self, _: &Row) -> f32 { 76. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let l = self.look();
        under(u, r, 76., al(hex(0xE8A13A), 0.35));
        // a small cassette whose tape shows how far a download or song is
        let (f, turn) = match r.side { Side::Busy(p) => { u.flow(true); (p, u.t()) } Side::Have => (1., 0.), _ if r.now => { u.flow(a.now.playing); (a.part_u(u), a.turns) } _ => (0., 0.) };
        let c = if r.now { hex(R) } else if matches!(r.side, Side::Have) { hex(0x2F6F70) } else if matches!(r.side, Side::Get | Side::Busy(_) | Side::Failed) { hex(K) } else { hex(SHELL[(r.seed % 5) as usize]) };
        u.rr(20., 16., 68., 44., 5., c);
        if r.art != 0 && !matches!(r.side, Side::Busy(_)) { u.art(r.art, 24., 20., 60., 3., |_, _, _, _| {}); u.rect(20., 60., 68., 24., l.bg); }
        for (x, rad) in [(40., 15. - f * 7.), (68., 8. + f * 7.)] { u.circ(x, 38., rad, hex(0xB98B5E)); u.circ(x, 38., 5., l.bg); let q = pol(x, 38., 5., turn * -140.); u.line(x, 38., q.0, q.1, 1.6, hex(K)) }
        let wide = matches!(r.side, Side::More | Side::Go);
        let room = W - 102. - if wide { side_room(r) } else { 92. };
        u.fit(102., 35., 16.5, r.title, B, l.ink, room, A::L);
        sub(u, r, 102., 56., 14., X, l.soft, room);
        if wide { mark(u, r.side, 342., 38., l.ink, l.ink, 2.) } else {
            let (w, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            grow(u, p, 250., 20., 90., 36., |u| { u.fit(340., 43., 15., &w, B, if matches!(r.side, Side::Get | Side::Failed) { l.accent } else { l.ink }, 86., A::R); });
        }
        u.rect(20., 74.5, 320., 1.5, l.line);
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.text(20., t + 46., 32., a.say("Kaset kamu", "Your tapes"), H, l.ink, A::L);
            let y = t + 66.;
            if u.tap(id("hero", 0), 20., y, 320., 208., a.say("Lanjut mendengarkan", "Keep listening")) { a.act(Act::Resume) }
            let p = u.press(id("hero", 0));
            let (song, part) = (a.song().cloned(), a.part_u(u));
            u.flow(a.now.playing);
            if let Some(s) = &song {
                let side = if a.now.queue.is_empty() { String::new() } else { a.count(a.now.queue.len()) };
                let label = if s.album.is_empty() { &s.title } else { &s.album };
                grow(u, p, 20., y, 320., 208., |u| u.at(20., y, 1., |u| tape(u, R, 0x2F6F70, label, &side, part, a.turns)));
                u.fit(20., y + 238., 17., &s.title, B, l.ink, 190., A::L);
                let sub = if a.now.song.is_some() { format!("{} {}", a.say("sampai di", "at"), a.clock(u)) } else { s.artist.clone() };
                u.fit(20., y + 259., 14., &sub, X, l.soft, 190., A::L);
            }
            let by = y + 220.;
            let pp = a.btn(u, if a.now.song.is_some() { Act::Toggle } else { Act::Resume }, 222., by, 118., 52.);
            grow(u, pp, 222., by, 118., 52., |u| { u.rr(222., by, 118., 52., 10., hex(R)); a.play_icon(u, 248., by + 26., 21., l.on); u.fit(266., by + 32., 16., if a.now.playing { a.say("Jeda", "Pause") } else { a.say("Putar", "Play") }, B, l.on, 66., A::L); });
            let mut y = y + 308.;
            u.text(20., y, 21., a.say("Di rak", "On the shelf"), H, l.ink, A::L);
            y += 14.;
            for (i, t) in tops.iter().enumerate().take(30) {
                if u.vis(y, 52.) {
                    let p = album_tap(u, a, &t.key, &t.title, 20., y, 320., 52.);
                    let e = u.enter(id("h7", i), i);
                    // a tape slides out of the shelf under the finger
                    let x = 20. + 14. * p - (1. - e) * 60.;
                    u.fade(e, |u| {
                        u.rr(x, y, 320., 52., 5., hex(SHELL[(i + 1) % 5]));
                        u.rr(x + 5., y + 5., 310., 42., 2., hex(P));
                        let w = u.fit(x + 17., y + 32., 15., &t.title, B, l.ink, 160., A::L);
                        u.fit(x + 27. + w, y + 32., 13., &t.artist, X, l.ink, 222. - w, A::L);
                        u.clock(x + 303., y + 32., 13., &mmss(t.ms), X, l.ink, A::R);
                    });
                }
                y += 58.;
            }
            y + foot
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, w) = (u.h - u.bot, u.top, hex(0xFBF0D9));
        u.rect(0., 0., W, u.h, hex(0x2F6F70));
        ctl(u, a, Act::Close, 32., t + 26., 26., w, 2.);
        ctl(u, a, Act::Queue, 288., t + 26., 24., w, 2.);
        ctl(u, a, Act::More, 332., t + 26., 24., w, 2.);
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 124.;
        let info = low - 158.;
        let k = ((info - t - 66.) / 242.).clamp(0.6, 1.);
        let (tw, th) = (336. * k, 242. * k);
        let (x, y) = (180. - tw / 2., t + 56. + ((info - t - 62. - th) / 2.).max(0.));
        u.rr(x, y, tw, th, 20., hex(0x1E5152));
        // pulling a reel winds the tape
        let from = id("wind", 0);
        let held = a.scrub(u, x, y, tw, th, |px, _| (px - x - tw * 0.12) / (tw * 0.76));
        let hold = u.spring(from, f32::from(held));
        let (part, e) = (a.part_u(u), a.fresh(u));
        let turns = a.turns + a.part(u.st.time) * 60. * hold;
        // the old tape drops out and the next one goes in
        u.fade(e, |u| u.at(x + 16. * k, y + 22. * k + (1. - e) * 40., 0.95 * k, |u| { let side = if a.now.index % 2 == 0 { a.say("sisi A", "side A") } else { a.say("sisi B", "side B") }; tape(u, R, 0x2F6F70, &s.title, side, part, turns) }));
        u.flow(a.now.playing);
        let y = info + 30.;
        u.fade(e, |u| { u.fit(24., y, 33., &s.title, H, w, 312., A::L); u.fit(24., y + 26., 17., &s.artist, X, w, 312., A::L); });
        // the counter rolls
        let y = y + 46.;
        let now = a.pos(u.st.time) / 1000;
        for (i, d) in [now / 600 % 10, now / 60 % 10, now % 60 / 10, now % 10].into_iter().enumerate() {
            let x = 24. + 33. * i as f32;
            u.rr(x, y, 30., 44., 5., hex(K));
            let v = u.spring_as(id("dig", i), d as f32, d as f32, 0.3, 1.);
            u.clip(x, y, 30., 44., 5., |u| for n in [v.floor(), v.floor() + 1.] { let q = (n - v) * 44.; u.text(x + 15., y + 33. + q, 30., &format!("{}", (n as i64).rem_euclid(10)), B, w, A::M) });
        }
        u.fit(170., y + 19., 15., a.say("menit dan detik,", "minutes, seconds,"), X, w, 166., A::L);
        u.fit(170., y + 38., 15., &format!("{} {}", a.say("dari", "of"), a.total()), X, w, 166., A::L);
        let names = [a.say("Mundur", "Back"), if a.now.playing { a.say("Jeda", "Pause") } else { a.say("Putar", "Play") }, a.say("Maju", "Next"), a.say("Suka", "Like")];
        for (i, act) in [Act::Prev, Act::Toggle, Act::Next, Act::Love].into_iter().enumerate() { let down = (act == Act::Toggle && a.now.playing) || (act == Act::Love && a.now.loved); key(u, a, act, 24. + 79. * i as f32, low, 75., 112., names[i], down) }
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(K), on: hex(0xF5B653), off: hex(P), pill: None, icons: true, size: 12.5, font: X, font_on: B, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
