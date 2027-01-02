// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Jalur Lagu: albums are train lines, songs are stations, and playing is riding.
use super::*;
pub struct T;

const H: F = f(Face::Over, 900);
const B: F = f(Face::Over, 700);
const X: F = f(Face::Over, 450);
const K: u32 = 0x15202B;
const LN: [u32; 6] = [0xE3342F, 0x1576C9, 0xF6A700, 0x15994F, 0x7B3FA0, 0xD9488B];
fn line_of(key: &str) -> u32 { LN[(seed(key) >> 9) as usize % 6] }
fn stop(u: &mut Ui, x: f32, y: f32, r: f32, c: C, t: f32) { u.circ(x, y, r, hex(0xFFFFFF)); u.ring(x, y, r, t, c) }

impl Theme for T {
    fn name(&self) -> &'static str { "Jalur Lagu" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Peta", "Map"), ("Cari", "Search"), ("Jalurku", "My lines"), ("Unduhan", "Downloads")] }
    fn get_words(&self) -> [(&'static str, &'static str); 2] { [("Berangkatkan", "Send"), ("Tiba", "Arrived")] }
    fn look(&self) -> Look { Look { r: 24., nav_h: 54., mini_h: 70., line: hex(0xC5D0D9), head: 32., mini: [hex(K), hex(0xFFFFFF)], ..look(0xF4F6F5, K, 0x43515E, 0x1576C9, 0xFFFFFF, 0xFFFFFF, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(LN[0]), hex(LN[1]), hex(LN[2]), hex(0xFFFFFF)] }
    fn player_top(&self, a: &App, _: &mut Ui) -> C { hex(line_now(a)) }
    fn blank(&self, u: &mut Ui, x: f32, y: f32, s: f32, sd: u64) {
        let (a, b) = (hex(LN[(sd % 6) as usize]), hex(LN[((sd % 6 + 1 + sd / 6 % 4) % 6) as usize]));
        u.at(x, y, s / 100., |u| {
            u.rect(0., 0., 100., 100., hex(0xFFFFFF));
            let m = 20. + 60. * rnd(sd, 1);
            u.poly(&[(-4., m), (40., m), (64., 100. - m), (104., 100. - m)], 13., a, true);
            u.poly(&[(50., -4.), (50., 104.)], 13., b, true);
            u.circ(50., 50., 11., hex(0xFFFFFF)); u.ring(50., 50., 11., 6., hex(K));
        });
    }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) { u.rr(20., y, 320., 56., 10., hex(0xFFFFFF)); u.frame(20., y, 320., 56., 10., 3., hex(K)); self.field_text(u, a, y, 56., value, hint, 19.) }
    fn row_h(&self, r: &Row) -> f32 { if matches!(r.side, Side::More | Side::Go) { 66. } else { 100. } }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        let (l, h) = (self.look(), self.row_h(r));
        under(u, r, h, hex(0xE3E9E8));
        if h < 80. {
            // songs sit on the line of whatever list they are in
            let c = if r.side == Side::Go { hex(LN[(r.seed >> 9) as usize % 6]) } else { hex(line_now(a)) };
            u.rect(31., if r.i == 0 { 33. } else { 0. }, 10., if r.i == 0 { 33.5 } else { 66.5 }, c);
            let on = u.spring_as(id("st", r.id), f32::from(r.now), f32::from(r.now), 0.35, 0.6);
            stop(u, 36., 33., 8. + 4. * on, hex(K), 4.);
            let room = W - 62. - side_room(r);
            u.fit(62., 30., 17.5 + 1.5 * on, r.title, if r.now { H } else { B }, l.ink, room, A::L);
            sub(u, r, 62., 50., 14., X, l.soft, room);
            mark(u, r.side, 342., 33., l.ink, l.soft, 2.);
            return;
        }
        u.fit(20., 30., 19., r.title, f(Face::Over, 800), l.ink, 176., A::L);
        u.fit(20., 51., 14.5, r.sub, X, l.soft, 176., A::L);
        let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
        if matches!(r.side, Side::Get | Side::Failed) { grow(u, p, 206., 12., 134., 46., |u| { u.rr(206., 12., 134., 46., 23., l.ink); inside(u, 206., 12., 134., 46., &word, None, B, 16., l.on, 2.) }) } else { u.fit(340., 38., 17., &word, f(Face::Over, 800), l.accent, 130., A::R); }
        let k = match r.side { Side::Busy(k) => k, Side::Have => 1., _ => 0. };
        u.poly(&[(28., 78.), (332., 78.)], 8., l.line, true);
        if k > 0. { u.poly(&[(28., 78.), (28. + 304. * k, 78.)], 8., l.accent, true) }
        stop(u, 28., 78., 7., l.accent, 5.);
        stop(u, 332., 78., 7., if k == 1. { l.accent } else { hex(0x8C9BA8) }, 5.);
        if k > 0. && k < 1. { u.rr(28. + 304. * k - 19., 66., 38., 24., 8., l.ink); u.rr(28. + 304. * k + 4., 71., 9., 9., 2., hex(0xF6A700)) }
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (l, foot, tops) = (self.look(), a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.fit(20., t + 48., 30., a.say("Mau naik jalur apa?", "Which line today?"), f(Face::Over, 800), l.ink, 272., A::L);
            // every album is a line; each crosses over to the next at an interchange
            let (mut y, n) = (t + 84., tops.len().min(24));
            for (i, t) in tops.iter().enumerate().take(24) {
                let h = 156.;
                if u.vis(y - 20., h + 40.) {
                    let (left, c) = (i % 2 == 0, hex(line_of(&t.key)));
                    let p = album_tap(u, a, &t.key, &t.title, 0., y, W, h - 8.);
                    let e = smooth(u.enter(id("h12", i), i));
                    let (x0, x1) = if left { (36., 324.) } else { (324., 36.) };
                    let d = if left { 1. } else { -1. };
                    let path = [(x0, y + 8.), (x0, y + 70.), (x0 + 40. * d, y + 110.), (x1 - 40. * d, y + 110.), (x1, y + 150.), (x1, y + h + 8.)];
                    draw_part(u, &path[..if i + 1 == n { 4 } else { 6 }], e, 12. + 4. * p, c);
                    let stops = t.n.min(5);
                    let stop_x = |s: usize| lerp(x0 + 62. * d, x1 - 52. * d, s as f32 / stops.max(2) as f32);
                    for s in 0..stops { u.fade(e * 2. - 1., |u| stop(u, stop_x(s), y + 110., 7., c, 5.)) }
                    u.circ(x0, y + 8., 13. * e, hex(0xFFFFFF));
                    u.ring(x0, y + 8., 13. * e, 4., l.ink);
                    let (tx, al_) = if left { (62., A::L) } else { (298., A::R) };
                    u.fade(e, |u| {
                        u.fit(tx, y + 32., 20., &t.title, f(Face::Over, 800), l.ink, 236., al_);
                        u.fit(tx, y + 53., 14.5, &t.artist, X, l.soft, 236., al_);
                        u.fit(tx, y + 72., 14.5, &format!("{}, {}", if a.env.indonesian { format!("{} stasiun", t.n) } else { format!("{} stations", t.n) }, mmss(t.ms)), X, l.soft, 200., al_);
                    });
                    if i + 1 == n { u.fade(e * 2. - 1., |u| stop(u, path[3].0, y + 110., 7., c, 5.)) }
                    // the train leaves the song's station when it starts and reaches the next one when it ends
                    if let Some(at) = a.now.song.as_ref().and_then(|s| { let al = a.lib.albums.iter().find(|al| al.key == t.key)?; al.songs.iter().position(|&i| a.lib.songs.get(i as usize).is_some_and(|x| x.id == s.id)) }) {
                        let from = leg(at, t.n, stops);
                        let mut way = vec![(stop_x(from), y + 110.)];
                        if from + 1 < stops { way.push((stop_x(from + 1), y + 110.)) } else { way.extend(&path[3..if i + 1 == n { 4 } else { 6 }]) }
                        let (x, y, deg) = ride(&way, a.part_u(u));
                        u.turn(x, y, deg, |u| { u.rr(x - 20., y - 13., 40., 26., 8., l.ink); u.rr(x + 4., y - 5., 11., 10., 2., hex(0xF6A700)) });
                    }
                }
                y += h;
            }
            y + foot
        });
    }
    fn seek_at(&self) -> Option<(f32, f32)> { Some((150., 26.)) }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t, w, c) = (u.h - u.bot, u.top, hex(0xFFFFFF), hex(line_now(a)));
        u.rect(0., 0., W, u.h, c);
        let Some(s) = a.now.song.clone() else { return };
        let low = b - 128.;
        let (top, mid) = (t + 50., t + 50. + (low - t - 50.) * 0.5);
        let q = &a.now.queue;
        let at = |i: i32| usize::try_from(a.now.index + i).ok().and_then(|i| q.get(i)).cloned();
        let (back2, back, next, next2) = (at(-2), at(-1), at(1), at(2));
        // a new station rolls in from below
        let e = a.fresh(u);
        let roll = (1. - e) * 130. * a.step;
        let (gap, above) = (((mid - top) / 2.35).min(96.), mid - 30.);
        u.rect(67., 0., 18., low, w);
        u.rect(67., 0., 18., mid, mix(c, hex(0), 0.45));
        let part = a.part_u(u);
        u.clip(0., t + 44., W, low - t - 44., 0., |u| u.at(0., roll, 1., |u| {
            for (k, s) in [(1., back), (2., back2)] { if let Some(s) = s { let y = above - gap * (k - 0.1) - 20.; stop(u, 76., y, 13., w, 6.); u.circ(76., y, 10., c); u.fit(116., y + 6., 19., &s.title, f(Face::Over, 600), al(w, 0.92), 220., A::L); } }
            let (z, lines) = u.wrap(44., 26., &s.title, H, 226., 2);
            let mut y = mid - 14. - (lines.len() as f32 - 1.) * z * 0.5;
            for x in &lines { u.fit(112., y, z, x, H, w, 232., A::L); y += z }
            u.fit(112., y - z + 30., 18., &s.artist, X, w, 226., A::L);
            let rest = a.rest(u);
            u.fit(112., y - z + 56., 17., &format!("{}, {} {}", a.clock(u), a.say("tiba dalam", "arriving in"), rest), B, w, 232., A::L);
            let y0 = mid + ((low - mid) * 0.48).max(96.);
            if let Some(s) = &next {
                let hit = u.tap(id("nx", 0), 100., y0 - 30., 250., 52., &s.title);
                if hit { a.act(Act::Next) }
                stop(u, 76., y0, 14., hex(K), 6.);
                u.fit(116., y0 - 2., 19., &s.title, B, w, 220., A::L);
                u.fit(116., y0 + 19., 15., &if next2.is_some() { format!("{}, {}", mmss(s.ms), a.say("stasiun berikutnya", "next station")) } else { format!("{}, {}", mmss(s.ms), a.say("stasiun akhir", "last station")) }, X, w, 220., A::L);
            } else { stop(u, 76., y0, 14., hex(K), 6.); u.fit(116., y0 + 6., 18., a.say("Stasiun akhir", "Last station"), B, w, 220., A::L); }
            if let Some(s) = next2 && y0 + 74. < low - 16. { stop(u, 76., y0 + 74., 11., hex(K), 5.); u.fit(116., y0 + 80., 17., &s.title, X, al(w, 0.9), 220., A::L); }
        }));
        // the train shakes on the rails while it moves
        let live = u.spring_as(id("live", 0), 0., f32::from(a.now.playing), 0.8, 1.);
        let dx = if u.calm { 0. } else { (a.turns * 21.).sin() * 0.7 * live };
        u.flow(a.now.playing);
        u.rr(51. + dx, mid - 46., 50., 92., 16., hex(K));
        u.rr(60. + dx, mid + 16., 32., 18., 5., hex(0xF6A700));
        u.rr(60. + dx, mid - 32., 32., 38., 4., hex(0x4A5968));
        ctl(u, a, Act::Close, 32., t + 26., 26., w, 2.4);
        ctl(u, a, Act::Love, 244., t + 26., 24., w, 2.4);
        ctl(u, a, Act::Queue, 288., t + 26., 24., w, 2.4);
        ctl(u, a, Act::More, 332., t + 26., 24., w, 2.4);
        u.rect(0., low, W, u.h - low, hex(K));
        a.scrub(u, 0., low - 14., W, 34., |x, _| x / W);
        u.rect(0., low, W, 6., hex(0x3A4856));
        u.rect(0., low, W * part, 6., hex(0xF6A700));
        let k = u.spring_as(id("knob", 0), 0., f32::from(a.scrubbing()), 0.25, 0.8);
        u.circ((W * part).clamp(8., 352.), low + 3., 7. + 5. * k, hex(0xF6A700));
        round_trio(u, a, low + 72., 38., 94., w, w, hex(K));
    }
    fn mini(&self, u: &mut Ui, a: &mut App, y: f32) {
        u.rect(0., y, W, 70., hex(K));
        mini_words(u, a, self, y + 4., 66., 12., 22., hex(0xFFFFFF), B, X, 2.);
        let p = a.part_u(u);
        u.rect(0., y, W, 5., hex(0x3A4856));
        u.rect(0., y, W * p, 5., hex(line_now(a)));
        u.rr((W * p - 11.).clamp(2., 336.), y - 4., 22., 12., 4., hex(0xF6A700));
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) { nav_bar(u, a, self, bar, Nav { bg: hex(K), on: hex(0xF6A700), off: hex(0xB8C4CE), pill: None, icons: false, size: 15.5, font: f(Face::Over, 550), font_on: f(Face::Over, 850), rule: 0. }) }
    fn as_dyn(&self) -> &dyn Theme { self }
}
fn line_now(a: &App) -> u32 { a.now.song.as_ref().map_or(LN[1], |s| line_of(if s.album.is_empty() { &s.artist } else { &s.album })) }
/// The first part of a bent line, 0..1 of its length.
pub fn draw_part(u: &mut Ui, pts: &[(f32, f32)], k: f32, t: f32, c: C) {
    let len: Vec<f32> = pts.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).collect();
    let mut left = len.iter().sum::<f32>() * k;
    let mut out = vec![pts[0]];
    for (p, l) in pts.windows(2).zip(&len) { let f = (left / l).min(1.); if f <= 0. { break } out.push((lerp(p[0].0, p[1].0, f), lerp(p[0].1, p[1].1, f))); left -= l }
    if out.len() > 1 { u.poly(&out, t, c, true) }
}
/// Which of the `stops` drawn stations song `at` of `n` leaves from: the first two and the last two are themselves, the others share the middle.
fn leg(at: usize, n: usize, stops: usize) -> usize { at.min(2).max((at + stops).saturating_sub(n)) }
/// A place `k` (0..1) along a bent line, and the way a train there points.
fn ride(pts: &[(f32, f32)], k: f32) -> (f32, f32, f32) {
    let len: Vec<f32> = pts.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).collect();
    let all: f32 = len.iter().sum();
    let at = |d: f32| {
        let mut d = d.clamp(0., all);
        for (p, l) in pts.windows(2).zip(&len) { if d <= *l && *l > 0. { return (lerp(p[0].0, p[1].0, d / l), lerp(p[0].1, p[1].1, d / l)) } d -= l }
        pts[pts.len() - 1]
    };
    let ((x, y), a, b) = (at(all * k), at(all * k - 14.), at(all * k + 14.)); // both ends of the train, so it leans into a bend
    (x, y, (b.1 - a.1).atan2(b.0 - a.0).to_degrees())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_song_has_a_station() {
        for (n, want) in [(1, vec![0]), (3, vec![0, 1, 2]), (5, vec![0, 1, 2, 3, 4]), (8, vec![0, 1, 2, 2, 2, 2, 3, 4])] { assert_eq!((0..n).map(|i| leg(i, n, n.min(5))).collect::<Vec<_>>(), want) }
    }
    #[test]
    fn the_train_arrives_when_the_song_ends() {
        let way = [(0., 0.), (100., 0.), (140., 40.), (140., 60.)];
        assert_eq!(ride(&way, 0.), (0., 0., 0.));
        let (x, y, deg) = ride(&way, 1.);
        assert!((x - 140.).abs() < 0.01 && (y - 60.).abs() < 0.01 && (deg - 90.).abs() < 0.1);
    }
}
