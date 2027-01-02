// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Kelir: a shadow puppet screen whose lamp moves from left to right with the song.
use super::*;
pub struct T;

const H: F = f(Face::Grenze, 700);
const M: F = f(Face::Grenze, 600);
const X: F = f(Face::Grenze, 450);
const K: u32 = 0x1C0B06;
const P: u32 = 0xFFE2AC;
const O: u32 = 0xF7A83B;

/// The mountain that opens and closes every play; the pattern inside belongs to the album.
fn gunungan(u: &mut Ui, x: f32, y: f32, s: f32, c: C, cut: C, sd: u64) {
    u.at(x, y, s, |u| {
        u.path("M0 -150C10 -118 42 -96 56 -50C70 -4 62 40 40 62L46 92H-46L-40 62C-62 40 -70 -4 -56 -50C-42 -96 -10 -118 0 -150z", c);
        if c.a < 0.5 { return }
        u.stroke(["M0 60V-96M0 20C-14 8 -30 10 -36 -6M0 20C14 8 30 10 36 -6M0 -14C-14 -24 -28 -20 -38 -38M0 -14C14 -24 28 -20 38 -38M0 -48C-10 -56 -20 -54 -28 -68M0 -48C10 -56 20 -54 28 -68",
            "M0 60V-100M0 34C-20 30 -34 14 -30 -8M0 34C20 30 34 14 30 -8M0 -6C-18 -10 -32 -26 -26 -46M0 -6C18 -10 32 -26 26 -46M0 -50C-10 -54 -18 -66 -14 -80M0 -50C10 -54 18 -66 14 -80",
            "M0 60V-92M-34 30C-14 30 -8 14 0 4M34 30C14 30 8 14 0 4M-40 -10C-18 -8 -8 -22 0 -32M40 -10C18 -8 8 -22 0 -32M-32 -50C-14 -48 -6 -58 0 -68M32 -50C14 -48 6 -58 0 -68"][(sd % 3) as usize], 3.5, cut);
        let n = 5 + (sd >> 4) % 4;
        for i in 0..n { let k = i as f32 / n as f32; for side in [-1., 1.] { let (px, py) = (side * (41. - 30. * k * k), -8. - 92. * k + 6. * rnd(sd, i)); u.at(px, py, 1., |u| u.path("M0 -8q8 8 0 16q-8 -8 0 -16z", cut)) } }
        u.path("M0 -112q8 8 0 16q-8 -8 0 -16z", cut);
        u.path("M-28 84V64L0 46 28 64V84H10V70H-10V84z", cut);
    });
}
fn glow(u: &mut Ui, x: f32, y: f32, r: f32, w: f32, h: f32, cols: [(f32, u32); 4]) {
    u.rrp(0., 0., w, h, 0., &Paint::radial_gradient_stops(x, y, 0., r, cols.map(|(s, c)| (s, hex(c)))));
}

impl Theme for T {
    fn name(&self) -> &'static str { "Kelir" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Lakon", "Plays"), ("Cari", "Search"), ("Simpanan", "Library"), ("Unduhan", "Downloads")] }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Undang", "Invite"), ("Sudah tampil", "On stage")] }
    fn look(&self) -> Look { Look { r: 26., nav_h: 58., line: hex(0x5A2A18), head: 42., mini: [hex(0x5E270E), hex(P)], ..look(0x3A180D, P, 0xE3B98F, O, K, 0x54260F, H, M, X) } }
    fn pal(&self) -> [C; 4] { [hex(O), hex(K), hex(0x8A3B12), hex(P)] }
    fn top(&self, a: &App, u: &mut Ui) -> C { if a.tab == 0 && a.pages.is_empty() && u.offset(id("home", 0)) < 420. { hex(0xE8973B) } else { hex(0x3A180D) } }
    fn player_top(&self, _: &App, _: &mut Ui) -> C { hex(O) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, sd: u64) {
        u.rrp(x, y, s, s, 0., &Paint::radial_gradient_stops(x + s * 0.5, y + s * 0.3, 0., s * 0.85, [(0., hex(0xFFE9BC)), (0.45, hex(0xF7B04A)), (1., hex(0x8A3B12))]));
        gunungan(u, x + s * 0.5, y + s * 0.6, s / 270., hex(K), hex(0xF0A544), sd);
    }
    fn row_h(&self, _: &Row) -> f32 { 88. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        if r.i % 2 == 0 { u.rect(0., 0., W, 88., hex(0x441D10)) }
        under(u, r, 88., hex(0x5E270E));
        // the shadow comes alive as the song arrives
        let k = match r.side { Side::Busy(k) => k, Side::Have => 1., _ if r.now => 1., _ => 0. };
        gunungan(u, 50., 52., 0.29, hex(0x7A4226), hex(0x441D10), r.seed);
        if k > 0. { u.clip(0., 80. - 72. * k, 100., 72. * k, 0., |u| gunungan(u, 50., 52., 0.29, hex(O), hex(0x3A180D), r.seed)) }
        let song = matches!(r.side, Side::More | Side::Go);
        let room = W - 90. - if song { side_room(r) } else { 130. };
        u.fit(90., 40., 24., r.title, H, if r.now { hex(O) } else { hex(P) }, room, A::L);
        sub(u, r, 90., 63., 16.5, X, hex(0xE3B98F), room);
        if song { mark(u, r.side, 342., 46., hex(P), hex(0xE3B98F), 2.); return }
        let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
        if matches!(r.side, Side::Get | Side::Failed) { grow(u, p, 242., 20., 98., 48., |u| { u.rr(242., 20., 98., 48., 24., hex(O)); inside(u, 242., 20., 98., 48., &word, None, H, 19., hex(K), 2.) }) } else { u.fit(340., 51., 18., &word, M, hex(0xFFC35A), 112., A::R); }
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        let Some(_) = tops.first() else { return };
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            let stage = ((u.h - foot) * 0.62).clamp(380., 470.);
            let breath = if u.calm { 0. } else { (u.t() * 1.3).sin() * 0.5 + (u.t() * 3.1).sin() * 0.2 };
            u.rect(0., -400., W, 401., hex(0xE8973B));
            glow(u, 180., stage * 0.3, stage * (0.95 + 0.02 * breath), W, stage, [(0., 0xFFE9BC), (0.45, 0xF7B04A), (0.999, 0x8A3B12), (1., 0x8A3B12)]);
            u.fit(180., t + 48., 36., a.say("Lakon malam ini", "Tonight's plays"), H, hex(K), 232., A::M);
            let wide = 250.;
            let key = id("stage", 0);
            let n = tops.len().min(20);
            u.strip(key, 0., t + 60., W, stage - t - 60., wide, |u| {
                let off = u.offset(key);
                for (i, al_) in tops.iter().enumerate().take(n) {
                    let x = 180. + wide * i as f32;
                    let d = ((x - off - 180.) / wide).clamp(-2., 2.);
                    if d.abs() >= 1.9 { continue }
                    let z = lerp(1.14, 0.62, cl(d.abs()));
                    let c = mix(hex(K), hex(0x7A3311), cl(d.abs()));
                    let p = album_tap(u, a, &al_.key, &al_.title, x - 80., 0., 160., stage - t - 90.);
                    let foot_y = stage - t - 60. - 20.;
                    let sway = if u.calm { 0. } else { breath * 0.8 * (1. - cl(d.abs())) };
                    u.turn(x, foot_y, sway, |u| gunungan(u, x, foot_y - 92. * z * (1. + 0.03 * p), z * (1. + 0.03 * p), c, hex(0xF2AA48), al_.seed));
                }
                wide * (n as f32 - 1.) + W
            });
            u.wake_in(0.033);
            u.rect(0., stage, W, 26., hex(0x3F5A2A));
            u.rect(0., stage + 11., W, 2., hex(0x324A20));
            let at = ((u.offset(key) / wide).round().max(0.) as usize).min(n - 1);
            let h = tops[at].clone();
            let e = u.spring_as(id("play-name", at), 0., 1., 0.4, 1.);
            let y = stage + 26.;
            u.rect(0., y, W, 400., hex(0x3A180D));
            u.fade(e, |u| { u.fit(180., y + 42., 31., &h.title, H, hex(P), 320., A::M); let n = if a.env.indonesian { format!("{} babak", h.n) } else { format!("{} acts", h.n) }; u.fit(180., y + 67., 18., &format!("{}, {}, {}", h.artist, n, mmss(h.ms)), X, hex(P), 320., A::M); });
            if self.button(u, id("hplay", 1), 76., y + 88., 208., a.say("Mulai lakon", "Begin the play"), Some(Ic::Play), true) { let s = a.lib.albums.iter().find(|x| x.key == h.key).map(|x| x.songs.clone()).unwrap_or_default(); a.play_lib(&s, 0); a.open = true }
            u.fit(180., y + 172., 16.5, a.say("Geser untuk ganti lakon", "Swipe for another play"), X, hex(0xE3B98F), 320., A::M);
            y + 190. + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { Some((150., 24.)) }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 214.;
        let y = t + 62.;
        a.scrub(u, 20., t + 34., 320., 110., |x, _| (x - 30.) / 300.);
        let p = a.part_u(u);
        let x = 30. + 300. * p;
        let flick = if u.calm || !a.now.playing { 0. } else { (a.turns * 7.).sin() * 0.5 + (a.turns * 17.3).sin() * 0.5 };
        u.flow(a.now.playing);
        u.rect(0., 0., W, u.h, hex(0x2A120A));
        glow(u, x, y + 58., low * 0.82 * (1. + 0.006 * flick), W, low, [(0., 0xFFF3D2), (0.3, 0xF9BE5E), (0.75, 0xC46A1E), (1., 0x6E2C0E)]);
        // the further the lamp, the longer and softer the shadow leans away from it
        let e = a.fresh(u);
        let (gy, z) = (low - 92. * 1.5 - 4., ((low - y - 90.) / 250.).clamp(0.9, 1.6));
        let sd = seed(if s.album.is_empty() { &s.title } else { &s.album });
        let lean = (192. - x) * 0.05;
        let gy = gy + 92. * (1.5 - z);
        u.turn(192., low, lean * 0.25, |u| gunungan(u, 192. + lean * 1.8, gy - 14., z * 1.12, al(hex(K), 0.2), hex(0), sd));
        u.turn(192., low, (1. - e) * 60. * a.step + lean * 0.06, |u| gunungan(u, 192., gy, z, hex(K), hex(0xF0A544), sd));
        u.rect(0., low - 40., W, 40., hex(0x4C6B32));
        u.rect(0., low - 29., W, 2., hex(0x3A5426));
        u.rect(0., low - 13., W, 2., hex(0x3A5426));
        u.rect(30., y, 300., 3., hex(K));
        u.rect(x - 1.5, y, 3., 22., hex(K));
        u.at(x, y + 22., 1., |u| u.path("M-24 0h48q-4 26 -24 26t-24 -26z", hex(K)));
        u.at(x, y + 46., 1. + 0.05 * flick, |u| u.path("M0 0q16 18 0 34q-16 -16 0 -34z", hex(0xFFFDF2)));
        let (now, all) = (a.clock(u), a.total());
        u.clock(62., y - 14., 17., &now, H, hex(K), A::L);
        u.clock(330., y - 14., 17., &all, H, hex(K), A::R);
        ctl(u, a, Act::Close, 32., t + 24., 26., hex(K), 2.4);
        u.rect(0., low, W, u.h - low, hex(0x2A120A));
        u.fade(e, |u| { u.fit(180., low + 48., 40., &s.title, H, hex(P), 320., A::M); let act = if a.now.queue.is_empty() { s.artist.clone() } else { format!("{}, {} {} {} {}", s.artist, a.say("babak", "act"), a.now.index + 1, a.say("dari", "of"), a.now.queue.len()) }; u.fit(180., low + 76., 19., &act, X, hex(P), 320., A::M); });
        round_trio(u, a, low + 142., 38., 84., hex(P), hex(O), hex(K));
        ctl(u, a, Act::Love, 36., low + 142., 26., hex(P), 2.);
        ctl(u, a, Act::Queue, 324., low + 142., 26., hex(P), 2.);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(0x2A120A), on: hex(0xFFC35A), off: hex(0xD9A987), pill: None, icons: false, size: 18., font: X, font_on: H, rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
