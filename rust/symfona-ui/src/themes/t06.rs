// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Menjelang Tidur: true black, no blue, and a moon that wanes with the sleep timer.
use super::*;
pub struct T;

const B: F = f(Face::Figtree, 700);
const M: F = f(Face::Figtree, 600);
const X: F = f(Face::Figtree, 420);
const O: u32 = 0xFFB224;

/// `k` is how much of the moon is lit.
fn moon(u: &mut Ui, x: f32, y: f32, r: f32, k: f32, grooves: bool) {
    u.circ(x, y, r, hex(0x3A2400));
    let mut pts = vec![];
    for i in 0..=48 { let q = pol(x, y, r, 90. + 180. * i as f32 / 48.); pts.push(q) } // the lit edge, on the left
    for i in 0..=48 { let a = (-90. + 180. * i as f32 / 48.).to_radians(); pts.push((x + r * (2. * k - 1.) * a.cos(), y + r * a.sin())) }
    u.shape(&pts, hex(O));
    if grooves { for g in [0.84, 0.68, 0.52] { let w = if k > 0.5 { 150. } else { 60. + 60. * k }; u.arc(x, y, r * g, 180. - w / 2., 180. + w / 2., 2., al(hex(0), 0.28), true) } }
}

impl T {
    fn timers(&self, u: &mut Ui, a: &mut App, y: f32) {
        let on = if a.now.timer > 0 { (a.now.timer_all / 60_000) as i32 } else if a.now.timer < 0 { -1 } else { 0 };
        let album = a.say("1 album", "1 album");
        let mut x = 20.;
        for (m, name, w) in [(15, "15", 64.), (30, "30", 64.), (45, "45", 64.), (-1, album, 104.)] {
            let p = a.btn(u, Act::Timer(if on == m { 0 } else { m }), x, y, w, 52.);
            let k = u.spring(id("tm", m), f32::from(on == m));
            grow(u, p, x, y, w, 52., |u| {
                u.rr(x, y, w, 52., 14., al(hex(O), k));
                u.frame(x, y, w, 52., 14., 1.5, al(hex(0x7A4E0C), 1. - k));
                u.text(x + w / 2., y + 32., 17., name, M, mix(hex(0xFFD48A), hex(0), k), A::M);
            });
            x += w + 8.;
        }
    }
    fn left(a: &App, u: &Ui) -> i64 { if a.now.timer > 0 { (a.now.timer - ((u.st.time - a.stamp) * 1000.) as i64).max(0) } else { 0 } }
}
impl Theme for T {
    fn name(&self) -> &'static str { "Menjelang Tidur" }
    fn look(&self) -> Look { Look { r: 18., line: hex(0x3A2400), mini: [hex(0x1B1000), hex(0xFFD48A)], ..look(0x000000, 0xFFD48A, 0xC98A2B, O, 0x000000, 0x241600, B, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(0x3A2400), hex(0xB97A1A), hex(0x7A4E0C), hex(O)] }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) { u.rect(20., y + 54., 320., 2., hex(0x7A4E0C)); let l = Look { surface: hex(0), ..self.look() }; icon(u, Ic::Search, 32., y + 28., 24., l.ink, 2.); field_words(u, a, [56., y, 240., 54.], value, hint, 21., M, l.ink, l.soft, l.bg); (y + 68., field_hits(u, a, &l, [20., y, 320., 56.], value)) }
    fn row_h(&self, _: &Row) -> f32 { 76. }
    fn row(&self, u: &mut Ui, _: &mut App, r: &Row) {
        let l = self.look();
        under(u, r, 76., hex(0x241600));
        let room = W - 20. - side_room(r);
        // a sliver of moon marks the song that plays
        let x = 20. + 24. * u.spring(id("on", r.id), f32::from(r.now));
        if r.now { moon(u, 29., 36., 9., 0.72, false) }
        u.fit(x, 34., 19., r.title, M, l.ink, room - x + 20., A::L);
        sub(u, r, x, 56., 15., X, l.soft, room - x + 20.);
        match r.side { Side::Get => icon(u, Ic::Down, W - 40., 38., 26., l.accent, 2.), Side::Busy(p) => { icon(u, Ic::X, W - 40., 38., 24., l.ink, 2.); u.rect(20., 72., 320. * p, 3., l.accent) } s => mark(u, s, W - 32., 38., l.ink, l.soft, 2.) }
        u.rect(20., 75., 320., 1., l.line);
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.para(20., t + 46., 32., 26., 1.15, a.say("Tidur sambil dengar apa?", "What to fall asleep to?"), B, l.ink, 272., 2, A::L);
            let y = t + 106.;
            let hit = u.tap(id("hero", 0), 20., y, 320., 150., a.say("Lanjut mendengarkan", "Keep listening"));
            if hit { a.act(Act::Resume) }
            let p = u.press(id("hero", 0));
            grow(u, p, 20., y, 320., 150., |u| {
                u.rr(20., y, 320., 150., 24., l.surface);
                if let Some(s) = a.song() { u.fit(40., y + 38., 21., &s.title, B, l.ink, 176., A::L); u.fit(40., y + 60., 15., &s.artist, X, l.soft, 176., A::L); }
                u.rr(40., y + 78., 118., 52., 26., l.accent);
                a.play_icon(u, 68., y + 104., 22., hex(0));
                u.text(86., y + 110., 17., if a.now.playing { a.say("Jeda", "Pause") } else { a.say("Lanjut", "Play") }, B, hex(0), A::L);
                moon(u, 274., y + 75., 44., if a.now.timer > 0 { cl(T::left(a, u) as f32 / a.now.timer_all.max(1) as f32) } else { 0.72 }, false);
            });
            let y = y + 186.;
            u.text(20., y, 19., a.say("Berhenti setelah (menit)", "Stop after (minutes)"), B, l.ink, A::L);
            self.timers(u, a, y + 16.);
            let mut y = y + 106.;
            u.text(20., y, 19., a.say("Pelan dan tenang", "Slow and calm"), B, l.ink, A::L);
            y += 8.;
            for (i, t) in tops.iter().enumerate().take(30) {
                if u.vis(y, 60.) {
                    let p = album_tap(u, a, &t.key, &t.title, 0., y, W, 60.);
                    u.rect(0., y, W, 60., al(l.surface, p));
                    let e = u.enter(id("h6", i), i);
                    u.fade(e, |u| { u.fit(20., y + 27., 18., &t.title, M, l.ink, 250., A::L); u.fit(20., y + 47., 14., &t.artist, X, l.soft, 250., A::L); u.clock(340., y + 36., 15., &mmss(t.ms), X, l.soft, A::R); });
                }
                y += 60.;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { None }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (l, b, t) = (self.look(), u.h - u.bot, u.top);
        u.rect(0., 0., W, u.h, hex(0));
        ctl(u, a, Act::Close, 32., t + 26., 26., l.soft, 2.);
        ctl(u, a, Act::Love, 288., t + 26., 24., l.soft, 2.);
        ctl(u, a, Act::Queue, 332., t + 26., 24., l.soft, 2.);
        let low = b - 348.;
        let r = ((low - t - 40.) / 2.).min(138.);
        let cy = t + 26. + (low - t - 26.) / 2.;
        let left = T::left(a, u);
        let goal = if a.now.timer > 0 { left as f32 / a.now.timer_all.max(1) as f32 } else { 0.72 };
        let k = u.spring_as(id("moon", 0), 0., goal, 0.9, 1.);
        moon(u, 180., cy, r, k, true);
        let Some(s) = a.now.song.clone() else { return };
        let mut y = low + 20.;
        let text = if a.now.timer > 0 { format!("{} {} {}", a.say("Berhenti", "Stops in"), (left + 59_999) / 60_000, a.say("menit lagi", "minutes")) } else if a.now.timer < 0 { a.say("Berhenti di akhir album", "Stops when the album ends").into() } else { a.say("Berhenti setelah (menit)", "Stop after (minutes)").to_owned() };
        if a.now.timer > 0 { u.wake_in(1.) }
        u.fit(180., y, 17., &text, M, l.accent, 320., A::M);
        self.timers(u, a, y + 14.);
        y += 108.;
        let e = a.fresh(u);
        u.fade(e, |u| { u.fit(180., y, 32., &s.title, B, l.ink, 320., A::M); u.fit(180., y + 26., 18., &s.artist, X, l.soft, 320., A::M); });
        seekbar(u, a, 24., y + 58., 312., 5., 2.5, hex(0x3A2400), l.accent, 7.);
        let (now, all) = (a.clock(u), a.total());
        u.clock(24., y + 84., 15., &now, X, l.soft, A::L);
        u.clock(336., y + 84., 15., &all, X, l.soft, A::R);
        let y = y + 142.;
        let p = a.btn_at(u, Act::Toggle, 180., y, 84.);
        u.circ(180., y, 42., al(l.accent, 0.25 * p));
        u.ring(180., y, 41., 2.5, l.accent);
        a.play_icon(u, 180., y, 36., l.ink);
        ctl(u, a, Act::Prev, 90., y, 30., l.ink, 2.);
        ctl(u, a, Act::Next, 270., y, 30., l.ink, 2.);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { let l = self.look(); nav_bar(u, a, self, bar, Nav { bg: hex(0), on: l.ink, off: hex(0xB97A1A), pill: None, icons: true, size: 13., font: M, font_on: B, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
