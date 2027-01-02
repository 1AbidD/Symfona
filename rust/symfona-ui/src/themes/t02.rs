// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Terang Jelas: every button is as wide as the screen and says what it does.
use super::*;
pub struct T;

const B: F = f(Face::AtkB, 400);
const R: F = f(Face::Atk, 400);
const N: u32 = 0x06215C;
const Y: u32 = 0xFFD400;
#[allow(clippy::too_many_arguments)]
fn bar(u: &mut Ui, a: &mut App, act: Act, x: f32, y: f32, w: f32, h: f32, size: f32, text: &str, fill: Option<u32>, fg: u32) {
    let p = a.btn(u, act, x, y, w, h);
    grow(u, p, x, y, w, h, |u| {
        if let Some(c) = fill { u.rr(x, y, w, h, 14., hex(c)) } else { u.frame(x, y, w, h, 14., 3., hex(fg)) }
        let tw = u.width(size, text, B).min(w - size * 2.);
        let x0 = x + (w - tw - size * 1.6) / 2.;
        face(u, a, act, x0 + size * 0.6, y + h / 2., size * 1.3, hex(fg), 2.6);
        u.fit(x0 + size * 1.6, y + h / 2. + size * 0.35, size, text, B, hex(fg), w - size * 2., A::L);
    });
}

impl Theme for T {
    fn name(&self) -> &'static str { "Terang Jelas" }
    fn look(&self) -> Look { Look { line: hex(N), r: 14., stroke: 2.5, nav_h: 84., mini_h: 76., mini: [hex(Y), hex(N)], head: 34., ..look(0xFFFFFF, N, 0x2B3F6E, N, 0xFFFFFF, 0xDCE8FF, B, B, R) } }
    fn pal(&self) -> [C; 4] { [hex(N), hex(Y), hex(0xDCE8FF), hex(0x2F63D8)] }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(N) }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        u.frame(20., y, 320., 64., 14., 3., hex(N));
        self.field_text(u, a, y, 64., value, hint, 22.)
    }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 76. } else { 142. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let (l, p) = (self.look(), u.press(r.id));
        if matches!(r.side, Side::More | Side::Go) {
            u.rect(0., 0., W, 76., al(hex(0xDCE8FF), p));
            if r.now { u.rect(0., 0., 8., 76., hex(Y)); u.frame(0., 0., W, 76., 0., 2., hex(N)) }
            let room = W - 20. - side_room(r);
            u.fit(20., 32., 20., r.title, B, l.ink, room, A::L);
            sub(u, r, 20., 56., 16., R, l.ink, room);
            self.side(u, a, r, W - 44., 38.);
            u.rect(20., 74., 320., 2., l.line);
            return;
        }
        u.rr(20., 0., 320., 132., 14., l.surface);
        u.fit(38., 32., 21., r.title, B, l.ink, 284., A::L);
        u.fit(38., 55., 16., r.sub, R, l.ink, 284., A::L);
        let word = side_word(self, a, r.side);
        let (ic, press) = (match r.side { Side::Busy(_) => Ic::X, Side::Have => Ic::Check, Side::Failed => Ic::Repeat, _ => Ic::Down }, u.press(id("get", r.id)));
        grow(u, press, 34., 68., 292., 52., |u| match r.side {
            Side::Get | Side::Failed => { u.rr(34., 68., 292., 52., 12., hex(N)); inside(u, 34., 68., 292., 52., &word, Some(ic), B, 18., l.on, 2.8) }
            Side::Busy(p) => {
                u.rr(34., 68., 292., 52., 12., l.on);
                u.clip(34., 68., 292. * p, 52., 0., |u| u.rr(34., 68., 292., 52., 12., hex(Y)));
                inside(u, 34., 68., 292., 52., &format!("{word}, {}", a.say("batal", "cancel")), Some(ic), B, 18., l.ink, 2.8);
            }
            _ => { icon(u, ic, 50., 94., 24., l.ink, 2.8); u.fit(70., 100., 18., &word, B, l.ink, 240., A::L); }
        });
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 46., 34., a.say("Mau dengar apa?", "What to play?"), B, l.ink, 272., A::L);
            let name = a.song().map(|s| format!("{} {}", a.say("Lanjut", "Resume"), s.title)).unwrap_or_default();
            bar(u, a, Act::Resume, 20., t + 72., 320., 84., 22., &name, Some(Y), N);
            let mix = format!("{} {}", a.say("Acak", "Shuffle"), a.count(a.lib.songs.len()));
            bar(u, a, Act::Mix, 20., t + 166., 320., 72., 22., &mix, Some(N), 0xFFFFFF);
            u.text(20., t + 282., 22., a.say("Album", "Albums"), B, l.ink, A::L);
            let mut y = t + 296.;
            for t in tops.iter().take(30) {
                if u.vis(y, 72.) {
                    let p = album_tap(u, a, &t.key, &t.title, 0., y, W, 72.);
                    u.rect(0., y, W, 72., al(l.surface, p));
                    u.fit(20., y + 31., 20., &t.title, B, l.ink, 270., A::L);
                    u.fit(20., y + 54., 16., &format!("{}, {}", t.artist, a.count(t.n)), R, l.ink, 270., A::L);
                    icon(u, Ic::Right, 326., y + 36., 26., l.ink, 2.6);
                    u.rect(20., y + 70., 320., 2., l.line);
                }
                y += 72.;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { None }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, w) = (u.h - u.bot, u.top, hex(0xFFFFFF));
        u.rect(0., 0., W, u.h, hex(N));
        bar(u, a, Act::Close, 12., t + 4., 200., 52., 18., a.say("Tutup pemutar", "Close player"), Some(N), 0xFFFFFF);
        let Some(s) = a.now.song.clone() else { return };
        let like = if a.now.loved { a.say("Disukai", "Liked") } else { a.say("Suka", "Like") };
        bar(u, a, Act::Love, 20., b - 72., 154., 60., 18., like, None, 0xFFFFFF);
        bar(u, a, Act::Queue, 186., b - 72., 154., 60., 18., a.say("Antrean", "Queue"), None, 0xFFFFFF);
        bar(u, a, Act::Prev, 20., b - 148., 154., 66., 18., a.say("Sebelum", "Back"), None, 0xFFFFFF);
        bar(u, a, Act::Next, 186., b - 148., 154., 66., 18., a.say("Lanjut", "Next"), None, 0xFFFFFF);
        let word = if a.now.playing { a.say("Jeda", "Pause") } else { a.say("Putar", "Play") };
        let big = (b - t - 560.).clamp(84., 116.);
        bar(u, a, Act::Toggle, 20., b - 160. - big, 320., big, 30., word, Some(Y), N);
        let y = b - 160. - big - 30.;
        let (now, rest) = (a.clock(u), format!("{} {}", a.say("sisa", "left"), a.rest(u)));
        u.clock(20., y, 22., &now, B, w, A::L);
        u.clock(340., y, 22., &rest, B, w, A::R);
        let y = y - 88.;
        a.scrub(u, 20., y, 320., 56., |x, _| (x - 20.) / 320.);
        let p = a.part_u(u);
        u.clip(20., y, 320. * p, 56., 0., |u| u.rr(20., y, 320., 56., 14., hex(Y)));
        u.frame(20., y, 320., 56., 14., 3., w);
        let e = a.fresh(u);
        u.fade(e, |u| {
            let space = y - 30. - (t + 60.);
            let n = ((space - 34.) / 44.).clamp(1., 3.).floor(); // a short phone has room for one line
            let (size, lines) = u.wrap(((space - 34.) / n / 1.04).clamp(28., 52.), 28., &s.title, B, 320., n as usize);
            let mut ty = t + 60. + (space - lines.len() as f32 * size * 1.04 - 34.).max(0.) * 0.45 + size * 0.85;
            for x in &lines { u.fit(20., ty, size, x, B, w, 320., A::L); ty += size * 1.04 }
            u.fit(20., ty + 2., 23., &s.artist, R, w, 320., A::L);
        });
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        u.rect(0., 0., W, bar, hex(N));
        let h = bar - u.bot;
        let x = u.spring_as(id("pill", 0), a.tab as f32, a.tab as f32, 0.3, 0.9);
        u.rr(8. + x * 87., 7., 83., h - 14., 12., hex(Y));
        tabs(u, a, self, [0, 1, 2, 3].map(|i| [8. + i as f32 * 87., 0., 83., bar]), |u, i, name, on, _| {
            let (cx, c) = (49.5 + i as f32 * 87., mix(hex(0xFFFFFF), hex(N), cl(on)));
            icon(u, [Ic::Home, Ic::Search, Ic::Lib, Ic::Down][i], cx, h / 2. - 12., 25., c, 2.5);
            u.fit(cx, h / 2. + 20., 14.5, name, B, c, 80., A::M);
        });
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
