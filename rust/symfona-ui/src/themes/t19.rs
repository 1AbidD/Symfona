// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Huruf Raksasa: nothing but letters, as large as they go. The title fills with colour as the song plays.
use super::*;
pub struct T;

const H: F = f(Face::Big, 900);
const B: F = f(Face::Big, 750);
const X: F = f(Face::Big, 600);
const V: u32 = 0x3B0A57;
const O: u32 = 0xFF5A36;
const L: u32 = 0xD7FF3E;
const P: u32 = 0xFFC2E2;
/// Paper, ink, and the ink before it is filled in.
const INK: [(u32, u32, u32); 4] = [(O, V, 0xFF8F74), (P, V, 0xFFDDF0), (L, V, 0xEAFF9A), (V, P, 0x6A3C86)];

/// Cuts a title into a few short lines, and long words between two consonants.
fn stack(s: &str, most: usize) -> Vec<String> {
    let vowel = |c: char| "AEIOUY".contains(c);
    let all: Vec<char> = s.trim().chars().collect();
    if all.len() > 7 && all.iter().any(|&c| cjk(c)) {
        let n = all.len().div_ceil(7).min(most + 2);
        return all.chunks(all.len().div_ceil(n)).map(|c| c.iter().collect::<String>().trim().to_uppercase()).collect();
    }
    let mut parts: Vec<String> = vec![];
    for w in s.to_uppercase().split_whitespace() {
        let c: Vec<char> = w.chars().collect();
        let cut = if c.len() > 6 { (2..c.len() - 2).filter(|&i| !vowel(c[i - 1]) && !vowel(c[i]) && c[i].is_ascii_alphabetic() && c[i - 1].is_ascii_alphabetic()).min_by_key(|&i| (i as i32 * 2 - c.len() as i32).abs()) } else { None };
        match cut { Some(i) => { parts.push(c[..i].iter().collect()); parts.push(c[i..].iter().collect()) } None => parts.push(w.to_owned()) }
    }
    if parts.len() > most {
        // too many: join whole words into even lines instead
        let words: Vec<String> = s.to_uppercase().split_whitespace().map(str::to_owned).collect();
        let goal = (s.chars().count() / most).max(4);
        parts = vec![String::new()];
        for w in words {
            let last = parts.len();
            let line = parts.last_mut().expect("never empty");
            if line.is_empty() { *line = w } else if line.chars().count() + w.chars().count() / 2 <= goal || last == most { *line += " "; *line += &w } else { parts.push(w) }
        }
    }
    parts
}
/// Room for what hangs below the last line.
fn hang(lines: &[String]) -> f32 { if lines.last().is_some_and(|l| l.chars().any(|c| "()[],;QJ".contains(c) || cjk(c))) { 12. } else { 0. } }
/// A poster line: `w` wide and up to `h` tall, never pulled out of shape too far.
fn poster(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, s: &str, c: C) {
    let one = u.width(1., s, H);
    let natural = h / CAP * one;
    if natural < w * 0.42 { u.big(x, y, natural * 1.7, h, s, H, c) } else if natural > w * 3.6 { u.fit(x, y, (w / one).max(30.), s, H, c, w, A::L); } else { u.big(x, y, w, h, s, H, c) }
}
fn word(u: &mut Ui, a: &mut App, act: Act, x: f32, y: f32, size: f32, s: &str, c: C, al_: A) {
    let w = u.width(size, s, H);
    let x0 = match al_ { A::L => x, A::M => x - w / 2., A::R => x - w };
    let p = a.btn(u, act, x0 - 8., y - size * 0.36 - 27., w + 16., 54.);
    u.text(x, y + 3. * p, size, s, H, al(c, 1. - 0.35 * p), al_);
}

impl Theme for T {
    fn name(&self) -> &'static str { "Huruf Raksasa" }
    fn words(&self) -> [(&'static str, &'static str); 4] { [("Rumah", "Home"), ("Cari", "Search"), ("Koleksi", "Library"), ("Unduhan", "Downloads")] }
    fn look(&self) -> Look { Look { r: 0., nav_h: 64., mini_h: 52., head: 54., line: hex(V), mini: [hex(V), hex(L)], ..look(P, V, 0x5E2F78, V, L, 0xFFA9D5, H, B, X) } }
    fn pal(&self) -> [C; 4] { [hex(V), hex(O), hex(L), hex(P)] }
    fn top(&self, a: &App, _: &mut Ui) -> C { if a.tab == 0 && a.pages.is_empty() { hex(V) } else { hex(P) } }
    fn player_top(&self, a: &App, _: &mut Ui) -> C { hex(a.now.song.as_ref().map_or(O, |s| INK[(seed(&s.title) >> 4) as usize % 4].0)) }
    fn title(&self, u: &mut Ui, _: &App, text: &str, back: bool) -> f32 { let t = u.top; if back { u.fit(20., t + 52., 50., &text.to_uppercase(), H, hex(V), 320., A::L); } else { u.big(14., t + 62., 332., 50., &text.to_uppercase(), H, hex(V)) } t + 78. }
    fn field(&self, u: &mut Ui, a: &mut App, y: f32, value: &str, hint: &str) -> (f32, u8) {
        let l = self.look();
        u.rect(0., y, W, 72., l.ink);
        let l = Look { ink: hex(L), soft: hex(0xB79CC6), bg: hex(V), ..l };
        field_words(u, a, [14., y, 280., 72.], &value.to_uppercase(), hint, 44., H, l.ink, l.soft, l.bg);
        (y + 82., field_hits(u, a, &l, [0., y, 352., 72.], value))
    }
    fn chips(&self, u: &mut Ui, _: &mut App, y: f32, id_: &str, names: &[&str], on: usize) -> (f32, Option<usize>) { underlined(u, y, id_, names, on, H, 23., al(hex(V), 0.62), hex(V), hex(V), 4.) }
    fn row_h(&self, _: &Row) -> f32 { 86. }
    fn row(&self, u: &mut Ui, a: &mut App, r: &Row) {
        under(u, r, 86., hex(0xFFA9D5));
        if let Side::Busy(k) = r.side { u.rect(0., 0., W * k, 86., hex(O)) }
        if r.now { u.rect(0., 0., W, 86., hex(L)) }
        let song = matches!(r.side, Side::More | Side::Go);
        // bigger files are set in bigger type
        let size = if r.mb > 0. { (30. + r.mb * 0.4).min(50.) } else { 40. };
        let room = if song { 296. } else { 332. };
        let t = r.title.to_uppercase();
        let w = u.width(size, &t, H);
        u.fit(14., 47., size * (room / w).clamp(0.62, 1.), &t, H, hex(V), room, A::L);
        u.fit(14., 73., 17., r.sub, B, hex(V), if song { 250. } else { 210. }, A::L);
        if song { u.clock(346., 73., 17., r.right, B, hex(V), A::R); mark(u, r.side, 342., 34., hex(V), hex(V), 2.6) } else {
            let (word, p) = (side_word(self, a, r.side), u.press(id("get", r.id)));
            let w = u.width(21., &word, H);
            u.text(346., 73. + 2. * p, 21., &word, H, hex(V), A::R);
            if matches!(r.side, Side::Get | Side::Failed) { u.rect(346. - w, 77., w * (1. - p), 2.5, hex(V)) }
        }
        u.rect(0., 83., W, 3., hex(V));
    }
    fn home(&self, u: &mut Ui, a: &mut App) {
        let (foot, tops) = (a.foot(u), a.tops.clone());
        u.scroll(id("home", 0), 0., 0., W, u.h, |u| {
            let t = u.top;
            u.rect(0., -600., W, 601. + t, hex(V));
            let mut y = 0.;
            for (i, al_) in tops.iter().enumerate().take(40) {
                let (bg, ink) = [(V, P), (O, V), (P, V), (L, V)][i % 4];
                let lines = stack(&al_.title, if i == 0 { 2 } else { 1 });
                let (lines, each) = if i == 0 { (lines, 78.) } else { (vec![al_.title.to_uppercase()], 72. - 9. * (i % 3) as f32) };
                let pad = if i == 0 { t + 52. } else { 14. };
                let h = pad + lines.len() as f32 * (each + 10.) + 34. + hang(&lines);
                if u.vis(y, h) {
                    let p = album_tap(u, a, &al_.key, &al_.title, 0., y, W, h);
                    u.rect(0., y, W, h + 1., hex(bg));
                    let e = u.enter(id("h19", i), i);
                    // letters stand up from the baseline
                    for (j, x) in lines.iter().enumerate() { let base = y + pad + (each + 10.) * (j + 1) as f32 - 6.; u.fade(e, |u| poster(u, 10. + 8. * p, base, 340. - 8. * p, each * lerp(0.3, 1., e), x, hex(ink))) }
                    u.fit(12., y + h - 13., 18., &format!("{}, {}", al_.artist, mmss(al_.ms)), B, hex(ink), 336., A::L);
                }
                y += h;
            }
            y + foot - 20.
        });
    }
    fn player(&self, u: &mut Ui, a: &mut App) {
        let (b, t) = (u.h - u.bot, u.top);
        let Some(s) = a.now.song.clone() else { return };
        let (bg, ink, pale) = INK[(seed(&s.title) >> 4) as usize % 4];
        let (bg, ink, pale) = (hex(bg), hex(ink), hex(pale));
        u.rect(0., 0., W, u.h, bg);
        let (top, low) = (t + 56., b - 152.);
        a.scrub(u, 0., top, W, low - top, |_, y| (low - y) / (low - top));
        let (p, e) = (a.part_u(u), a.fresh(u));
        let lines = stack(&s.title, 4);
        let down = hang(&lines);
        let each = (low - down - top) / lines.len() as f32;
        let tall = (each - 12.).min(250.);
        let draw = |u: &mut Ui, c: C| for (i, x) in lines.iter().enumerate() { let base = low - down - (lines.len() - 1 - i) as f32 * (tall + 12.) - 2.; poster(u, 10., base, 340., tall * lerp(0.2, 1., smooth(e * 1.5 - i as f32 * 0.12)), x, c) };
        draw(u, pale);
        let y = low - (low - top) * p;
        u.clip(0., y, W, low - y + 20., 0., |u| draw(u, ink));
        let hold = u.spring_as(id("knob", 0), 0., f32::from(a.scrubbing()), 0.25, 0.8);
        u.rect(0., y - 2., W, 4. + 3. * hold, if bg == hex(L) { hex(O) } else { hex(L) });
        let ty = (y - 32. - 8. * hold).max(top);
        u.rect(276. - 16. * hold, ty, 84. + 16. * hold, 32. + 8. * hold, if bg == hex(L) { hex(O) } else { hex(L) });
        let now = a.clock(u);
        u.clock(318. - 8. * hold, ty + 24. + 6. * hold, 23. + 6. * hold, &now, H, hex(V), A::M);
        let say = |i: &'static str, e: &'static str| a.say(i, e);
        let (close, queue, like, prev, play, next, total) = (say("TUTUP", "CLOSE"), say("ANTREAN", "QUEUE"), if a.now.loved { say("DISUKAI", "LIKED") } else { say("SUKA", "LIKE") }, say("MUNDUR", "BACK"), if a.now.playing { say("JEDA", "PAUSE") } else { say("PUTAR", "PLAY") }, say("LANJUT", "NEXT"), a.total());
        word(u, a, Act::Close, 14., t + 36., 23., close, ink, A::L);
        word(u, a, Act::Love, 190., t + 36., 23., like, ink, A::M);
        word(u, a, Act::Queue, 346., t + 36., 23., queue, ink, A::R);
        u.fit(14., low + 38., 26., &s.artist, B, ink, 250., A::L);
        u.clock(346., low + 38., 26., &total, B, ink, A::R);
        word(u, a, Act::Prev, 14., low + 110., 38., prev, ink, A::L);
        word(u, a, Act::Next, 346., low + 110., 38., next, ink, A::R);
        let c = if bg == hex(V) { hex(L) } else { hex(0xFFFFFF) };
        let c = if lum(bg) > 0.5 { hex(0xC4210A) } else { c };
        let mid = 180. + (u.width(38., prev, H) - u.width(38., next, H)) / 2.;
        word(u, a, Act::Toggle, mid, low + 110., 38., play, c, A::M);
    }
    fn mini(&self, u: &mut Ui, a: &mut App, y: f32) {
        u.rect(0., y, W, 52., hex(V));
        let Some(s) = a.now.song.clone() else { return };
        let p = a.part_u(u);
        // the bar itself fills with colour
        let text = |u: &mut Ui, c: C| { u.fit(14., y + 36., 27., &s.title.to_uppercase(), H, c, 236., A::L); };
        text(u, hex(L));
        u.rect(0., y, W * p, 52., hex(L));
        u.clip(0., y, W * p, 52., 0., |u| text(u, hex(V)));
        u.rect(256., y, 104., 52., hex(V));
        ctl(u, a, Act::Toggle, 284., y + 26., 30., hex(L), 2.6);
        ctl(u, a, Act::Next, 332., y + 26., 27., hex(L), 2.6);
    }
    fn nav(&self, u: &mut Ui, a: &mut App, bar: f32) {
        u.rect(0., 0., W, bar, hex(V));
        u.rect(0., 0., W, 2., hex(0x6A3C86));
        let names = [0, 1, 2, 3].map(|i| self.word(i, a));
        let w = names.map(|n| u.width(25., n, H));
        let gap = (332. - w.iter().sum::<f32>()) / 3.;
        let mut x = 14.;
        let at = w.map(|w| { let p = x; x += w + gap; [p - gap / 2., 0., w + gap, bar] });
        let mid = (bar - u.bot) / 2. + 9.;
        tabs(u, a, self, at, |u, i, name, on, p| u.text(at[i][0] + gap / 2., mid + 2. * p, 25., name, if on > 0.5 { H } else { X }, mix(hex(0xE4C7F2), hex(L), cl(on)), A::L));
    }
    fn as_dyn(&self) -> &dyn Theme { self }
}
