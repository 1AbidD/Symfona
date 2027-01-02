// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! A small immediate-mode toolkit over femtovg: shapes, text, springs, touch and scrolling.
//! Everything is in logical units; the screen is always 360 wide.

use femtovg::{Align, Canvas, Color, FillRule, FontId, ImageFlags, ImageId, LineCap, LineJoin, Paint, Path, PixelFormat, RenderTarget, imgref::Img, renderer::OpenGl, rgb::RGBA8};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::hash::{Hash, Hasher};

pub const W: f32 = 360.;

pub type C = Color;
pub const fn hex(v: u32) -> C {
    C { r: ((v >> 16) & 255) as f32 / 255., g: ((v >> 8) & 255) as f32 / 255., b: (v & 255) as f32 / 255., a: 1. }
}
pub const fn al(c: C, a: f32) -> C { C { a: c.a * a, ..c } }
pub fn mix(a: C, b: C, t: f32) -> C {
    let m = |x: f32, y: f32| x + (y - x) * t;
    C { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: m(a.a, b.a) }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn cl(x: f32) -> f32 { x.clamp(0., 1.) }
/// 0..1 eased, for progress through part of an animation.
pub fn smooth(x: f32) -> f32 { let x = cl(x); x * x * (3. - 2. * x) }
pub fn pol(cx: f32, cy: f32, r: f32, deg: f32) -> (f32, f32) { let a = deg * PI / 180.; (cx + r * a.cos(), cy + r * a.sin()) }

pub fn id(name: &str, i: impl Hash) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    name.hash(&mut h);
    i.hash(&mut h);
    h.finish()
}
/// A stable 0..1 value for a seed, for patterns that belong to one song or album.
pub fn rnd(seed: u64, i: u64) -> f32 {
    let mut x = seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

macro_rules! faces { ($($n:ident = $f:literal),* $(,)?) => {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] #[allow(clippy::upper_case_acronyms)] pub enum Face { $($n),* }
    const FACES: &[&[u8]] = &[$(include_bytes!(concat!("../fonts/", $f, ".ttf"))),*];
} }
faces! { Flex="RobotoFlex", Atk="Atkinson-400", AtkB="Atkinson-700", Outfit="Outfit", Archivo="Archivo", Crimson="CrimsonPro", CrimsonI="CrimsonProI",
    Public="PublicSans", Figtree="Figtree", Right="Righteous-400", Pop="Poppins-400", PopB="Poppins-600", Mega="LexendMega", Bodoni="LibreBodoni", BodoniI="LibreBodoniI",
    Rubik="Rubik", Lilita="Lilita-400", Nunito="NunitoSans", Over="Overpass", Grenze="Grenze", Marc="Marcellus-400", Mulish="Mulish", Josefin="JosefinSans", Baloo="Baloo2",
    Cous="Cousine-400", CousB="Cousine-700", Zen="ZenMaru-500", ZenB="ZenMaru-900", Big="BigShoulders", Sora="Sora" }

/// A typeface with its weight, width (percent) and letter spacing (em).
#[derive(Clone, Copy)]
pub struct F { pub face: Face, pub w: f32, pub wdth: f32, pub sp: f32 }
pub const fn f(face: Face, w: u32) -> F { F { face, w: w as f32, wdth: 0., sp: 0. } }
impl F {
    pub const fn wide(self, wdth: f32) -> F { F { wdth, ..self } }
    pub const fn sp(self, sp: f32) -> F { F { sp, ..self } }
}
#[derive(Clone, Copy, PartialEq)]
pub enum A { L, M, R }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch { Down(f32, f32), Move(f32, f32), Up(f32, f32), Cancel }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Tap, ScrollY, ScrollX, DragNow, DragX, DragY, DragDown, Block }

#[derive(Clone, Copy)]
struct Region { id: u64, x0: f32, y0: f32, x1: f32, y1: f32, kind: Kind }

#[derive(Clone, Copy, Default, Debug)]
pub struct Drag { pub on: bool, pub ended: bool, pub x: f32, pub y: f32, pub dx: f32, pub dy: f32, pub vx: f32, pub vy: f32 }

#[derive(Default)]
struct Scroll { off: f32, vel: f32, max: f32, aim: Option<f32>, seen: u64 }

struct Spring { x: f32, v: f32, seen: u64 }

pub struct Art { pub img: ImageId, pub tone: [C; 2], born: f64, seen: u64, bytes: usize }

/// What outlives a frame.
pub struct St {
    fonts: Vec<FontId>, fallback: Vec<FontId>,
    springs: HashMap<u64, Spring>, scrolls: HashMap<u64, Scroll>,
    paths: HashMap<u64, Path>, widths: HashMap<u64, f32>,
    tiles: HashMap<(u64, u32), (ImageId, u64)>,
    pub art: HashMap<(i64, bool), Art>, pub wanted: HashMap<(i64, bool), f64>,
    regions: Vec<Region>, last: Vec<Region>, pub labels: Vec<(u64, [f32; 4], String)>,
    press: Option<(u64, f64, bool)>, grab: Option<(u64, Kind)>, trail: Vec<(f64, f32, f32)>, start: (f32, f32), moved: bool,
    clicked: Option<u64>, longed: Option<u64>, ended: Option<(u64, Drag)>,
    pub frame: u64, pub time: f64,
}

pub struct Ui<'a> {
    pub cv: &'a mut Canvas<OpenGl>, pub st: &'a mut St,
    pub h: f32, pub top: f32, pub bot: f32, pub dt: f32, pub k: f32, pub calm: bool,
    /// Set while something moves: the next frame is drawn at once.
    pub busy: bool,
    /// Otherwise the next frame comes after this many seconds.
    pub wake: f32,
    /// Mixed into every id, so a miniature does not share state with the real screen.
    pub salt: u64, pub dead: bool, pub alpha: f32,
    /// Pixels left of the 360 units on a screen that is wider than a phone.
    pub gx: f32,
    xf: Vec<(f32, f32, f32)>, clips: Vec<[f32; 4]>,
}

fn font_files() -> Vec<std::path::PathBuf> {
    let (dir, names): (&str, &[&str]) = if cfg!(target_os = "android") {
        ("/system/fonts", &["Roboto-Regular.ttf", "NotoSansCJK-Regular.ttc", "NotoSansArabic-Regular.ttf", "NotoNaskhArabic-Regular.ttf", "NotoSansThai-Regular.ttf", "NotoSansDevanagari-VF.ttf", "NotoSansHebrew-Regular.ttf", "NotoSansJavanese-Regular.otf", "NotoSansSymbols-Regular-Subsetted.ttf"])
    } else { ("C:/Windows/Fonts", &["segoeui.ttf", "msgothic.ttc", "seguisym.ttf"]) };
    names.iter().map(|n| std::path::Path::new(dir).join(n)).collect()
}

impl St {
    pub fn new(cv: &mut Canvas<OpenGl>) -> St {
        let fonts = FACES.iter().map(|b| cv.add_font_mem(b).expect("bundled font")).collect();
        let fallback = font_files().iter().filter_map(|p| cv.add_font(p).ok()).collect();
        St { fonts, fallback, springs: HashMap::new(), scrolls: HashMap::new(), paths: HashMap::new(), widths: HashMap::new(), tiles: HashMap::new(), art: HashMap::new(), wanted: HashMap::new(),
            regions: vec![], last: vec![], labels: vec![], press: None, grab: None, trail: vec![], start: (0., 0.), moved: false, clicked: None, longed: None, ended: None, frame: 0, time: 0. }
    }

    /// The pointer state for this frame, from the regions drawn in the last one.
    pub fn input(&mut self, events: &[Touch], now: f64) {
        (self.clicked, self.longed, self.ended) = (None, None, None);
        for e in events {
            match *e {
                Touch::Down(x, y) => {
                    self.trail = vec![(now, x, y)];
                    self.start = (x, y);
                    self.moved = false;
                    (self.press, self.grab) = (None, None);
                    for r in self.hits(x, y) {
                        match r.kind {
                            Kind::Tap if self.press.is_none() => self.press = Some((r.id, now, false)),
                            Kind::DragNow if self.press.is_none() && self.grab.is_none() => self.grab = Some((r.id, r.kind)),
                            Kind::ScrollY | Kind::ScrollX => if let Some(s) = self.scrolls.get_mut(&r.id) {
                                if s.vel.abs() > 40. { self.moved = true; self.press = None; self.grab = Some((r.id, r.kind)) } // a touch stops a fling instead of opening what is under it
                                (s.vel, s.aim) = (0., None);
                            },
                            _ => {}
                        }
                    }
                }
                Touch::Move(x, y) => {
                    let Some(&(_, px, py)) = self.trail.last() else { continue };
                    self.trail.push((now, x, y));
                    if self.trail.len() > 24 { self.trail.remove(0); }
                    let (tx, ty) = (x - self.start.0, y - self.start.1);
                    if !self.moved && tx.hypot(ty) > 7. {
                        self.moved = true;
                        let side = tx.abs() > ty.abs();
                        if self.grab.is_none() {
                            let own = self.hits(self.start.0, self.start.1).into_iter().find(|r| match r.kind {
                                Kind::ScrollY | Kind::DragY => !side,
                                Kind::ScrollX | Kind::DragX => side,
                                // pulls a sheet down only when the list under the finger is at its top
                                Kind::DragDown => !side && ty > 0. && !self.hits(self.start.0, self.start.1).iter().any(|s| s.kind == Kind::ScrollY && self.scrolls.get(&s.id).is_some_and(|s| s.off > 1.)),
                                _ => false,
                            });
                            if let Some(r) = own { (self.grab, self.press) = (Some((r.id, r.kind)), None) }
                        }
                        if tx.hypot(ty) > 14. && self.grab.is_none() { self.press = None }
                    }
                    if let Some((id, k @ (Kind::ScrollX | Kind::ScrollY))) = self.grab
                        && let Some(s) = self.scrolls.get_mut(&id) {
                        let d = if k == Kind::ScrollY { py - y } else { px - x };
                        let over = if s.off < 0. { -s.off } else { (s.off - s.max).max(0.) };
                        s.off += d / (1. + over / 60.);
                    }
                }
                Touch::Up(x, y) => {
                    let (vx, vy) = self.velocity(now);
                    if let Some((id, _, longed)) = self.press.take()
                        && !longed && self.hits(x, y).iter().any(|r| r.id == id) { self.clicked = Some(id) }
                    if let Some((id, k)) = self.grab.take() {
                        if let Some(s) = self.scrolls.get_mut(&id) { s.vel = if k == Kind::ScrollY { -vy } else { -vx }; if s.vel.abs() < 30. { s.vel = 0. } }
                        self.ended = Some((id, Drag { on: false, ended: true, x, y, dx: x - self.start.0, dy: y - self.start.1, vx, vy }));
                    }
                    self.trail.clear();
                }
                Touch::Cancel => {
                    if let Some((id, _)) = self.grab.take() { self.ended = Some((id, Drag { ended: true, ..Default::default() })) }
                    self.press = None;
                    self.trail.clear();
                }
            }
        }
        if let Some((id, t, longed)) = &mut self.press
            && !*longed && now - *t > 0.45 && !self.moved { *longed = true; self.longed = Some(*id) }
    }

    fn hits(&self, x: f32, y: f32) -> Vec<Region> {
        let mut out = vec![];
        for r in self.last.iter().rev() {
            if x < r.x0 || x > r.x1 || y < r.y0 || y > r.y1 { continue }
            if r.kind == Kind::Block { break }
            out.push(*r);
        }
        out
    }

    fn velocity(&self, now: f64) -> (f32, f32) {
        let recent: Vec<_> = self.trail.iter().filter(|p| now - p.0 < 0.1).collect();
        let (Some(a), Some(b)) = (recent.first(), recent.last()) else { return (0., 0.) };
        let t = (b.0 - a.0) as f32;
        if t < 0.004 { return (0., 0.) }
        (((b.1 - a.1) / t).clamp(-6000., 6000.), ((b.2 - a.2) / t).clamp(-6000., 6000.))
    }

    pub fn touching(&self) -> bool { self.press.is_some() || self.grab.is_some() }

    /// Keeps an image that arrived, with its two main colours.
    pub fn put_art(&mut self, cv: &mut Canvas<OpenGl>, key: (i64, bool), w: usize, h: usize, px: &[u8]) {
        if w == 0 || h == 0 || px.len() != w * h * 4 { return }
        let rgba: Vec<RGBA8> = px.chunks_exact(4).map(|p| RGBA8::new(p[0], p[1], p[2], 255)).collect();
        let Ok(img) = cv.create_image(Img::new(&rgba[..], w, h), ImageFlags::GENERATE_MIPMAPS) else { return };
        if let Some(old) = self.art.insert(key, Art { img, tone: tones(&rgba), born: self.time, seen: self.frame, bytes: w * h * 4 }) { cv.delete_image(old.img) }
        let mut total: usize = self.art.values().map(|a| a.bytes).sum();
        while total > 48 << 20 {
            let Some((&k, _)) = self.art.iter().filter(|(_, a)| a.seen + 2 < self.frame).min_by_key(|(_, a)| a.seen) else { break };
            let a = self.art.remove(&k).expect("just found");
            total -= a.bytes;
            self.wanted.remove(&k);
            cv.delete_image(a.img);
        }
    }

    pub fn end(&mut self) {
        self.last = std::mem::take(&mut self.regions);
        if self.frame.is_multiple_of(600) {
            let old = self.frame.saturating_sub(600);
            self.springs.retain(|_, s| s.seen >= old);
            self.scrolls.retain(|_, s| s.seen + 20_000 >= old);
            if self.widths.len() > 4000 { self.widths.clear() }
            if self.paths.len() > 3000 { self.paths.clear() }
        }
        self.frame += 1;
    }
    /// A list starts at its top again.
    pub fn rewind(&mut self, id: u64) { self.scrolls.remove(&id); }
}

// the average of the saturated pixels, and a dark or light partner that text can be read on
fn tones(px: &[RGBA8]) -> [C; 2] {
    let (mut s, mut n) = ([0f32; 3], 0.0001f32);
    for p in px.iter().step_by((px.len() / 1500).max(1)) {
        let (r, g, b) = (f32::from(p.r) / 255., f32::from(p.g) / 255., f32::from(p.b) / 255.);
        let w = 0.02 + (r.max(g).max(b) - r.min(g).min(b)).powi(2);
        s[0] += r * w; s[1] += g * w; s[2] += b * w; n += w;
    }
    let c = C { r: s[0] / n, g: s[1] / n, b: s[2] / n, a: 1. };
    [c, if lum(c) > 0.3 { mix(c, hex(0x000000), 0.78) } else { mix(c, hex(0xffffff), 0.86) }]
}
pub fn lum(c: C) -> f32 { 0.2126 * c.r * c.r + 0.7152 * c.g * c.g + 0.0722 * c.b * c.b }

/// Chinese and Japanese characters: lines may end after any of them.
pub fn cjk(c: char) -> bool { matches!(c, '\u{2E80}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}') }
/// The parts a line can be broken between, each with what stands before it when it is not.
pub fn words(s: &str) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = vec![];
    for (i, w) in s.split_whitespace().enumerate() {
        let (mut glue, mut part, mut before) = (if i > 0 { " " } else { "" }, String::new(), None::<char>);
        for c in w.chars() {
            // an opening bracket stays with what follows, closing marks and long vowels with what came before
            let stays = matches!(c, '」' | '』' | '】' | '）' | '》' | '〉' | '、' | '。' | '！' | '？' | 'ー' | '々' | '・' | '：' | '～' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | ')' | ']' | '!' | '?');
            if before.is_some_and(|b| (cjk(b) || cjk(c)) && !matches!(b, '「' | '『' | '【' | '（' | '《' | '〈' | '(' | '[')) && !stays {
                out.push((glue, std::mem::take(&mut part)));
                glue = "";
            }
            part.push(c);
            before = Some(c);
        }
        out.push((glue, part));
    }
    out
}

/// Height of a capital in the display face, as a part of its size.
pub const CAP: f32 = 0.8;
impl<'a> Ui<'a> {
    pub fn new(cv: &'a mut Canvas<OpenGl>, st: &'a mut St, h: f32, insets: (f32, f32), dt: f32, k: f32, calm: bool) -> Ui<'a> {
        st.labels.clear();
        let held = st.touching();
        Ui { cv, st, h, top: insets.0, bot: insets.1, dt, k, calm, busy: held, wake: 60., salt: 0, dead: false, alpha: 1., gx: 0., xf: vec![(0., 0., 1.)], clips: vec![[0., 0., W, h]] }
    }
    pub fn t(&self) -> f32 { self.st.time as f32 }
    fn key(&self, id: u64) -> u64 { id ^ self.salt }

    // ---- layers ----
    pub fn at<R>(&mut self, x: f32, y: f32, s: f32, go: impl FnOnce(&mut Self) -> R) -> R {
        let (ox, oy, os) = *self.xf.last().expect("base");
        self.xf.push((ox + x * os, oy + y * os, os * s));
        self.cv.save();
        self.cv.translate(x, y);
        self.cv.scale(s, s);
        let r = go(self);
        self.cv.restore();
        self.xf.pop();
        r
    }
    /// Drawing only: touch regions inside are not turned.
    pub fn turn<R>(&mut self, x: f32, y: f32, deg: f32, go: impl FnOnce(&mut Self) -> R) -> R {
        self.cv.save();
        self.cv.translate(x, y);
        self.cv.rotate(deg * PI / 180.);
        self.cv.translate(-x, -y);
        let r = go(self);
        self.cv.restore();
        r
    }
    pub fn fade<R>(&mut self, a: f32, go: impl FnOnce(&mut Self) -> R) -> R {
        let old = self.alpha;
        self.alpha = old * cl(a);
        self.cv.set_global_alpha(self.alpha);
        let r = go(self);
        self.alpha = old;
        self.cv.set_global_alpha(old);
        r
    }
    fn screen(&self, x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
        let (ox, oy, s) = *self.xf.last().expect("base");
        [ox + x * s, oy + y * s, ox + (x + w) * s, oy + (y + h) * s]
    }
    fn clipped(&self, r: [f32; 4]) -> [f32; 4] {
        let c = self.clips.last().expect("base");
        [r[0].max(c[0]), r[1].max(c[1]), r[2].min(c[2]), r[3].min(c[3])]
    }
    pub fn clip<R>(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, go: impl FnOnce(&mut Self) -> R) -> R {
        let c = self.clipped(self.screen(x, y, w, h));
        self.clips.push(c);
        self.cv.save();
        if r > 0.5 { self.cv.intersect_rounded_scissor(x, y, w, h, r) } else { self.cv.intersect_scissor(x, y, w, h) }
        let out = go(self);
        self.cv.restore();
        self.clips.pop();
        out
    }
    /// Whether any of this can be seen; lists skip the rest.
    pub fn vis(&self, y: f32, h: f32) -> bool {
        let c = self.clipped(self.screen(0., y, W, h));
        c[3] > c[1] && c[2] > c[0]
    }

    // ---- motion ----
    pub fn spring(&mut self, id: u64, to: f32) -> f32 { self.spring_as(id, to, to, 0.32, 1.) }
    /// `from` is where it starts the first time it is seen; `resp` is the period in seconds and `damp` 1 for no overshoot.
    pub fn spring_as(&mut self, id: u64, from: f32, to: f32, resp: f32, damp: f32) -> f32 {
        let (key, frame, dt, calm) = (self.key(id), self.st.frame, self.dt, self.calm);
        let s = self.st.springs.entry(key).or_insert(Spring { x: from, v: 0., seen: frame });
        if calm { (s.x, s.v) = (to, 0.) }
        let w = 2. * PI / resp;
        if s.seen != frame || s.v != 0. || s.x != to {
            let n = (dt / 0.004).ceil().max(1.);
            for _ in 0..n as usize {
                s.v += (w * w * (to - s.x) - 2. * damp * w * s.v) * dt / n;
                s.x += s.v * dt / n;
            }
        }
        s.seen = frame;
        let scale = to.abs().max(1.);
        if (s.x - to).abs() < 0.0006 * scale && s.v.abs() < 0.01 * scale { (s.x, s.v) = (to, 0.) } else { self.busy = true }
        s.x
    }
    pub fn kick(&mut self, id: u64, x: f32, v: f32) {
        let (key, seen) = (self.key(id), self.st.frame);
        self.st.springs.insert(key, Spring { x, v, seen });
        self.busy = true;
    }
    /// Comes in after `i` others have started, for lists that arrive one by one.
    pub fn enter(&mut self, id: u64, i: usize) -> f32 {
        let p = self.spring_as(id, 0., 1., 0.55 + 0.045 * i.min(10) as f32, 1.);
        cl(p)
    }
    /// Something turns or flows all the time while this is true.
    pub fn flow(&mut self, on: bool) { if on && !self.calm { self.wake_in(0.0155) } } // 60 a second is smooth for slow movement and saves battery
    pub fn wake_in(&mut self, s: f32) { self.wake = self.wake.min(s) }

    // ---- touch ----
    fn region(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32, kind: Kind) -> bool {
        if self.dead { return false }
        let c = self.clipped(self.screen(x, y, w, h));
        if c[2] <= c[0] || c[3] <= c[1] { return false }
        self.st.regions.push(Region { id, x0: c[0], y0: c[1], x1: c[2], y1: c[3], kind });
        true
    }
    /// Nothing below this rectangle can be touched.
    pub fn block(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if !self.region(0, x, y, w, h, Kind::Block) { return }
        let r = self.st.regions.last().expect("just added");
        let (x0, y0, x1, y1) = (r.x0, r.y0, r.x1, r.y1);
        // screen readers press the middle of what they read, so that must not lie under the block
        self.st.labels.retain_mut(|(_, b, _)| {
            if b[0] < x0 || b[2] > x1 { return true }
            if b[3] > y0 && b[3] <= y1 { b[3] = y0 } else if b[1] >= y0 && b[1] < y1 { b[1] = y1 }
            b[3] - b[1] > 4.
        });
    }
    /// Grows a small target to 48 and reads `label` out to screen readers.
    pub fn tap(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32, label: &str) -> bool {
        let (gx, gy) = ((48. - w).max(0.) / 2., (48. - h).max(0.) / 2.);
        if self.region(id, x - gx, y - gy, w + gx * 2., h + gy * 2., Kind::Tap) {
            let r = self.st.regions.last().expect("just added");
            let b = [r.x0, r.y0, r.x1, r.y1];
            self.st.labels.push((id, b, label.to_owned()));
        }
        let hit = !self.dead && self.st.clicked == Some(id);
        if hit { self.busy = true } // what it changes shows in the next frame, also when nothing else moves
        hit
    }
    pub fn long(&self, id: u64) -> bool { !self.dead && self.st.longed == Some(id) }
    /// 0..1 while a finger is on it.
    pub fn press(&mut self, id: u64) -> f32 {
        let on = !self.dead && self.st.press.is_some_and(|p| p.0 == id) && !self.st.moved;
        self.spring_as(id ^ 0x5052, 0., f32::from(on), if on { 0.12 } else { 0.38 }, if on { 1. } else { 0.62 })
    }
    pub fn drag(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32, kind: Kind) -> Drag {
        self.region(id, x, y, w, h, kind);
        if self.dead { return Drag::default() }
        let (ox, oy, s) = *self.xf.last().expect("base");
        let local = |d: Drag| Drag { x: (d.x - ox) / s, y: (d.y - oy) / s, dx: d.dx / s, dy: d.dy / s, ..d };
        if let Some((e, d)) = self.st.ended && e == id { return local(d) }
        if self.st.grab.is_some_and(|g| g.0 == id) && let Some(&(_, px, py)) = self.st.trail.last() {
            let (vx, vy) = self.st.velocity(self.st.time);
            return local(Drag { on: true, ended: false, x: px, y: py, dx: px - self.st.start.0, dy: py - self.st.start.1, vx, vy });
        }
        Drag::default()
    }

    /// A list that flings and springs back at its ends. `go` draws from y 0 and returns the height of it all.
    pub fn scroll(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32, go: impl FnOnce(&mut Self) -> f32) -> f32 { self.scroller(id, [x, y, w, h], false, 0., go) }
    /// Sideways; `snap` is the distance between resting places, 0 for none.
    pub fn strip(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32, snap: f32, go: impl FnOnce(&mut Self) -> f32) -> f32 { self.scroller(id, [x, y, w, h], true, snap, go) }

    fn scroller(&mut self, id: u64, [x, y, w, h]: [f32; 4], side: bool, snap: f32, go: impl FnOnce(&mut Self) -> f32) -> f32 {
        let id = self.key(id);
        self.region(id, x, y, w, h, if side { Kind::ScrollX } else { Kind::ScrollY });
        let (dt, frame, held) = (self.dt, self.st.frame, self.st.grab.is_some_and(|g| g.0 == id));
        let s = self.st.scrolls.entry(id).or_default();
        s.seen = frame;
        if !held {
            if snap > 0. && s.vel != 0. && s.aim.is_none() { s.aim = Some((((s.off + s.vel * 0.22) / snap).round() * snap).clamp(0., s.max)) }
            let bound = s.aim.or(if s.off < 0. { Some(0.) } else if s.off > s.max { Some(s.max) } else { None });
            if let Some(b) = bound {
                let (w0, n) = (2. * PI / 0.42, (dt / 0.004).ceil().max(1.));
                for _ in 0..n as usize { s.vel += (w0 * w0 * (b - s.off) - 2. * w0 * s.vel) * dt / n; s.off += s.vel * dt / n }
                if (s.off - b).abs() < 0.2 && s.vel.abs() < 8. { (s.off, s.vel, s.aim) = (b, 0., None) } else { self.busy = true }
            } else if s.vel != 0. {
                s.off += s.vel * dt;
                s.vel *= (-2.05 * dt).exp();
                if s.vel.abs() < 6. { s.vel = 0. }
                self.busy = true;
            }
        }
        let off = (self.st.scrolls[&id].off * self.k).round() / self.k; // whole pixels keep text from shimmering
        let size = self.clip(x, y, w, h, 0., |u| if side { u.at(x - off, y, 1., go) } else { u.at(x, y - off, 1., go) });
        let s = self.st.scrolls.get_mut(&id).expect("made above");
        s.max = (size - if side { w } else { h }).max(0.);
        off
    }
    pub fn offset(&self, id: u64) -> f32 { self.st.scrolls.get(&self.key(id)).map_or(0., |s| s.off) }
    pub fn scroll_to(&mut self, id: u64, off: f32) { let id = self.key(id); if let Some(s) = self.st.scrolls.get_mut(&id) { s.aim = Some(off.clamp(0., s.max)); self.busy = true } }

    // ---- shapes ----
    fn fill(&mut self, p: &Path, c: C) { self.cv.fill_path(p, &Paint::color(c)) }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: C) { self.rr(x, y, w, h, 0., c) }
    pub fn rr(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: C) { self.rrp(x, y, w, h, r, &Paint::color(c)) }
    pub fn rrp(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, paint: &Paint) {
        if w <= 0. || h <= 0. { return }
        let mut p = Path::new();
        if r > 0. { p.rounded_rect(x, y, w, h, r.min(w / 2.).min(h / 2.)) } else { p.rect(x, y, w, h) }
        self.cv.fill_path(&p, paint);
    }
    /// An outline inside the rectangle.
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, c: C) {
        let mut p = Path::new();
        let (i, r) = (t / 2., (r - t / 2.).max(0.));
        if r > 0. { p.rounded_rect(x + i, y + i, w - t, h - t, r.min((w - t) / 2.).min((h - t) / 2.)) } else { p.rect(x + i, y + i, w - t, h - t) }
        self.cv.stroke_path(&p, &Paint::color(c).with_line_width(t).with_line_join(LineJoin::Miter));
    }
    pub fn circ(&mut self, x: f32, y: f32, r: f32, c: C) { if r > 0. { let mut p = Path::new(); p.circle(x, y, r); self.fill(&p, c) } }
    pub fn circp(&mut self, x: f32, y: f32, r: f32, paint: &Paint) { let mut p = Path::new(); p.circle(x, y, r); self.cv.fill_path(&p, paint) }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: C) { let mut p = Path::new(); p.ellipse(x, y, rx, ry); self.fill(&p, c) }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, t: f32, c: C) { if r > 0. { let mut p = Path::new(); p.circle(x, y, r); self.cv.stroke_path(&p, &Paint::color(c).with_line_width(t)) } }
    /// Degrees, clockwise, 0 at three o'clock.
    pub fn arc(&mut self, x: f32, y: f32, r: f32, a: f32, b: f32, t: f32, c: C, round: bool) {
        if b - a < 0.05 { return }
        let (mut p, n) = (Path::new(), ((b - a) / 6.).ceil().max(2.) as usize);
        for i in 0..=n { let q = pol(x, y, r, lerp(a, b, i as f32 / n as f32)); if i == 0 { p.move_to(q.0, q.1) } else { p.line_to(q.0, q.1) } }
        self.cv.stroke_path(&p, &Paint::color(c).with_line_width(t).with_line_cap(if round { LineCap::Round } else { LineCap::Butt }).with_line_join(LineJoin::Round));
    }
    /// A slice of a ring, between two radii.
    pub fn sector(&mut self, x: f32, y: f32, r1: f32, r2: f32, a: f32, b: f32, c: C) {
        if b - a < 0.05 { return }
        let (mut p, n) = (Path::new(), ((b - a) / 4.).ceil().max(2.) as usize);
        for i in 0..=n { let q = pol(x, y, r2, lerp(a, b, i as f32 / n as f32)); if i == 0 { p.move_to(q.0, q.1) } else { p.line_to(q.0, q.1) } }
        for i in (0..=n).rev() { let q = pol(x, y, r1, lerp(a, b, i as f32 / n as f32)); p.line_to(q.0, q.1) }
        p.close();
        self.fill(&p, c);
    }
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: C) { self.poly(&[(x1, y1), (x2, y2)], t, c, false) }
    pub fn poly(&mut self, pts: &[(f32, f32)], t: f32, c: C, round: bool) {
        let mut p = Path::new();
        for (i, q) in pts.iter().enumerate() { if i == 0 { p.move_to(q.0, q.1) } else { p.line_to(q.0, q.1) } }
        self.cv.stroke_path(&p, &Paint::color(c).with_line_width(t).with_line_cap(if round { LineCap::Round } else { LineCap::Butt }).with_line_join(if round { LineJoin::Round } else { LineJoin::Miter }));
    }
    pub fn dashes(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, on: f32, off: f32, c: C) {
        let mut p = Path::new();
        p.move_to(x1, y1);
        p.line_to(x2, y2);
        self.cv.stroke_path(&p, &Paint::color(c).with_line_width(t).with_line_dash(&[on, off]));
    }
    pub fn shape(&mut self, pts: &[(f32, f32)], c: C) {
        let mut p = Path::new();
        for (i, q) in pts.iter().enumerate() { if i == 0 { p.move_to(q.0, q.1) } else { p.line_to(q.0, q.1) } }
        p.close();
        self.fill(&p, c);
    }
    fn svg<R>(&mut self, d: &str, go: impl FnOnce(&mut Canvas<OpenGl>, &Path) -> R) -> R {
        let key = id(d, 0);
        let path = self.st.paths.entry(key).or_insert_with(|| parse(d));
        go(self.cv, path)
    }
    /// A path in units of one, moved and scaled.
    pub fn path_at(&mut self, d: &str, x: f32, y: f32, s: f32, c: C) { self.at(x, y, s, |u| u.path(d, c)) }
    /// An SVG path, as in the designs.
    pub fn path(&mut self, d: &str, c: C) { self.svg(d, |cv, p| cv.fill_path(p, &Paint::color(c).with_fill_rule(FillRule::NonZero))) }
    pub fn pathp(&mut self, d: &str, paint: &Paint) { self.svg(d, |cv, p| cv.fill_path(p, paint)) }
    pub fn stroke(&mut self, d: &str, t: f32, c: C) { self.svg(d, |cv, p| cv.stroke_path(p, &Paint::color(c).with_line_width(t).with_line_cap(LineCap::Round).with_line_join(LineJoin::Round))) }
    pub fn stroke_sq(&mut self, d: &str, t: f32, c: C) { self.svg(d, |cv, p| cv.stroke_path(p, &Paint::color(c).with_line_width(t).with_line_cap(LineCap::Square).with_line_join(LineJoin::Miter))) }

    // ---- text ----
    fn paint(&self, size: f32, font: F, c: C, a: A) -> Paint {
        let mut ids = vec![self.st.fonts[font.face as usize]];
        ids.extend(&self.st.fallback[..self.st.fallback.len().min(7)]);
        let mut p = Paint::color(c).with_font(&ids).with_font_size(size).with_font_weight(font.w).with_letter_spacing(font.sp * size)
            .with_text_align(match a { A::L => Align::Left, A::M => Align::Center, A::R => Align::Right });
        if font.wdth > 0. { p.set_font_variation(b"wdth", font.wdth) }
        p
    }
    /// `y` is the baseline.
    pub fn text(&mut self, x: f32, y: f32, size: f32, s: &str, font: F, c: C, a: A) {
        if s.is_empty() || !self.vis(y - size * 1.2, size * 1.7) { return }
        let p = self.paint(size, font, c, a);
        let _ = self.cv.fill_text(x, y, s, &p);
    }
    pub fn width(&mut self, size: f32, s: &str, font: F) -> f32 {
        let key = id(s, (font.face, font.w as u32, font.wdth as u32, (font.sp * 1000.) as i32));
        let unit = if let Some(w) = self.st.widths.get(&key) { *w } else {
            // measured large and without the screen's transform, so one result serves every size
            self.cv.save();
            self.cv.reset_transform();
            let p = self.paint(100., font, hex(0), A::L);
            let w = self.cv.measure_text(0., 0., s, &p).map_or(0., |m| m.width()) / 100.;
            self.cv.restore();
            self.st.widths.insert(key, w);
            w
        };
        unit * size
    }
    /// Cut with an ellipsis when wider than `max`. Returns the width drawn.
    pub fn fit(&mut self, x: f32, y: f32, size: f32, s: &str, font: F, c: C, max: f32, a: A) -> f32 {
        let w = self.width(size, s, font);
        if w <= max { self.text(x, y, size, s, font, c, a); return w }
        // headlines get smaller before they are cut
        if size >= 28. { let z = (size * max / w * 0.995).max(size * 0.62); return if z * w / size <= max { self.text(x, y, z, s, font, c, a); max } else { self.fit(x, y, z.min(27.9), s, font, c, max, a) } }
        if !self.vis(y - size * 1.2, size * 1.7) { return max }
        let chars: Vec<char> = s.chars().collect();
        let (mut lo, mut hi) = (0, chars.len());
        while lo < hi { // the most characters that fit
            let m = (lo + hi).div_ceil(2);
            let t: String = chars[..m].iter().collect::<String>().trim_end().to_owned() + "…";
            if self.width(size, &t, font) <= max { lo = m } else { hi = m - 1 }
        }
        let t: String = chars[..lo].iter().collect::<String>().trim_end().to_owned() + "…";
        self.text(x, y, size, &t, font, c, a);
        max
    }
    /// Up to `lines` lines, shrunk down to `min` first when a word is too wide. Returns the size used and the lines.
    pub fn wrap(&mut self, size: f32, min: f32, s: &str, font: F, max: f32, lines: usize) -> (f32, Vec<String>) {
        let mut size = size;
        loop {
            let mut out: Vec<String> = vec![];
            for (glue, word) in words(s) {
                if let Some(last) = out.last_mut() {
                    let t = format!("{last}{glue}{word}");
                    if self.width(size, &t, font) <= max { *last = t; continue }
                }
                out.push(word);
            }
            if out.is_empty() { out.push(String::new()) }
            let wide = out.iter().any(|l| self.width(size, l, font) > max);
            if (out.len() <= lines && !wide) || size <= min {
                if out.len() > lines { let rest = out.split_off(lines - 1).join(" "); out.push(rest) }
                return (size, out);
            }
            size = (size * 0.92).max(min);
        }
    }
    /// Several lines from `wrap`, `y` the first baseline. Returns the baseline after the last.
    pub fn para(&mut self, x: f32, y: f32, size: f32, min: f32, lead: f32, s: &str, font: F, c: C, max: f32, lines: usize, a: A) -> f32 {
        let (size, out) = self.wrap(size, min, s, font, max, lines);
        let mut y = y;
        for l in &out { self.fit(x, y, size, l, font, c, max, a); y += size * lead }
        y
    }
    /// Digits that do not jump as they change.
    pub fn clock(&mut self, x: f32, y: f32, size: f32, s: &str, font: F, c: C, a: A) -> f32 {
        let d = (0..10).map(|n| self.width(size, &n.to_string(), font)).fold(0., f32::max);
        let adv: Vec<f32> = s.chars().map(|ch| if ch.is_ascii_digit() { d } else { self.width(size, &ch.to_string(), font) }).collect();
        let w: f32 = adv.iter().sum();
        let mut px = match a { A::L => x, A::M => x - w / 2., A::R => x - w };
        for (ch, w) in s.chars().zip(adv) { self.text(px + w / 2., y, size, &ch.to_string(), font, c, A::M); px += w }
        w
    }

    // ---- covers ----
    fn find_art(&mut self, key: i64, big: bool) -> Option<(ImageId, f32)> {
        if key == 0 { return None }
        let (frame, time) = (self.st.frame, self.st.time);
        if !self.st.art.contains_key(&(key, big)) { self.st.wanted.entry((key, big)).or_insert(-1.); }
        let pick = if self.st.art.contains_key(&(key, big)) { big } else { !big };
        let a = self.st.art.get_mut(&(key, pick))?;
        a.seen = frame;
        let age = ((time - a.born) / 0.25) as f32;
        if age < 1. { self.busy = true }
        Some((a.img, if self.calm { 1. } else { cl(age) }))
    }
    pub fn tone(&self, key: i64) -> Option<[C; 2]> { self.st.art.get(&(key, false)).or_else(|| self.st.art.get(&(key, true))).map(|a| a.tone) }
    /// The song's cover, or `none` while there is no picture.
    pub fn art(&mut self, key: i64, x: f32, y: f32, s: f32, r: f32, none: impl FnOnce(&mut Self, f32, f32, f32)) {
        if !self.vis(y, s) { return }
        let found = self.find_art(key, s > 130.);
        if found.is_none_or(|f| f.1 < 1.) { self.clip(x, y, s, s, r, |u| none(u, x, y, s)) }
        if let Some((img, a)) = found { self.rrp(x, y, s, s, r, &Paint::image(img, x, y, s, s, 0., a * self.alpha)) }
    }
    /// Fills a rectangle with a repeated square of side `size`. It is drawn once and kept, so a cloth of a hundred motifs costs one rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn tile(&mut self, key: u64, size: f32, x: f32, y: f32, w: f32, h: f32, draw: impl FnOnce(&mut Self)) {
        let px = ((size * self.k * self.xf.last().expect("base").2).ceil() as u32).clamp(8, 512).next_power_of_two(); // OpenGL ES 2 repeats no other sizes
        let frame = self.st.frame;
        let img = if let Some(t) = self.st.tiles.get_mut(&(key, px)) { t.1 = frame; t.0 } else {
            if self.st.tiles.len() > 60 {
                let cv = &mut *self.cv;
                self.st.tiles.retain(|_, t| { let keep = t.1 + 120 > frame; if !keep { cv.delete_image(t.0) } keep });
            }
            let flags = ImageFlags::REPEAT_X | ImageFlags::REPEAT_Y | ImageFlags::PREMULTIPLIED | ImageFlags::FLIP_Y;
            let Ok(img) = self.cv.create_image_empty(px as usize, px as usize, PixelFormat::Rgba8, flags) else { return };
            self.cv.save();
            self.cv.reset();
            self.cv.set_render_target(RenderTarget::Image(img));
            self.cv.clear_rect(0, 0, px, px, Color::rgba(0, 0, 0, 0));
            self.cv.scale(px as f32 / size, px as f32 / size);
            self.cv.set_global_alpha(1.);
            self.xf.push((0., 0., px as f32 / size / self.k));
            self.clips.push([0., 0., px as f32, px as f32]);
            draw(self);
            self.clips.pop();
            self.xf.pop();
            self.cv.set_render_target(RenderTarget::Screen);
            self.cv.restore();
            self.st.tiles.insert((key, px), (img, frame));
            img
        };
        self.rrp(x, y, w, h, 0., &Paint::image(img, x, y, size, size, 0., self.alpha));
    }
    /// Text pressed or pulled to exactly `w` by `h`, `y` being its bottom. For letters as large as the screen.
    #[allow(clippy::too_many_arguments)]
    pub fn big(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: F, c: C) {
        let size = (h / CAP).clamp(20., 90.);
        let full = self.width(size, s, font).max(1.);
        self.cv.save();
        self.cv.translate(x, y);
        self.cv.scale(w / full, h / CAP / size);
        let (ox, oy, os) = *self.xf.last().expect("base");
        self.xf.push((ox + x * os, oy + y * os, os));
        self.text(0., 0., size, s, font, c, A::L);
        self.xf.pop();
        self.cv.restore();
    }
    pub fn art_circ(&mut self, key: i64, cx: f32, cy: f32, r: f32, none: impl FnOnce(&mut Self)) {
        let found = self.find_art(key, r > 65.);
        if found.is_none_or(|f| f.1 < 1.) { none(self) }
        if let Some((img, a)) = found { self.circp(cx, cy, r, &Paint::image(img, cx - r, cy - r, r * 2., r * 2., 0., a * self.alpha)) }
    }
}

/// The parts of SVG path syntax the designs use.
pub fn parse(d: &str) -> Path {
    let mut p = Path::new();
    let b = d.as_bytes();
    let mut i = 0;
    let (mut cx, mut cy, mut sx, mut sy, mut lx, mut ly) = (0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
    let (mut cmd, mut prev) = (b'M', b'M');
    fn num(b: &[u8], i: &mut usize) -> Option<f32> {
        while *i < b.len() && matches!(b[*i], b' ' | b',' | b'\n') { *i += 1 }
        let s = *i;
        if *i < b.len() && matches!(b[*i], b'-' | b'+') { *i += 1 }
        let mut dot = false;
        while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !dot)) { dot |= b[*i] == b'.'; *i += 1 }
        std::str::from_utf8(&b[s..*i]).ok()?.parse().ok()
    }
    loop {
        while i < b.len() && matches!(b[i], b' ' | b',' | b'\n') { i += 1 }
        if i >= b.len() { break }
        if b[i].is_ascii_alphabetic() { cmd = b[i]; i += 1 }
        let (rel, up) = (cmd.is_ascii_lowercase(), cmd.to_ascii_uppercase());
        let (ox, oy) = if rel { (cx, cy) } else { (0., 0.) };
        let mut n = || num(b, &mut i);
        match up {
            b'Z' => { p.close(); (cx, cy) = (sx, sy) }
            b'M' => {
                let (Some(x), Some(y)) = (n(), n()) else { break };
                (cx, cy) = (ox + x, oy + y);
                (sx, sy) = (cx, cy);
                p.move_to(cx, cy);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => { let (Some(x), Some(y)) = (n(), n()) else { break }; (cx, cy) = (ox + x, oy + y); p.line_to(cx, cy) }
            b'H' => { let Some(x) = n() else { break }; cx = ox + x; p.line_to(cx, cy) }
            b'V' => { let Some(y) = n() else { break }; cy = oy + y; p.line_to(cx, cy) }
            b'C' | b'S' => {
                let (ax, ay) = if up == b'C' { let (Some(x), Some(y)) = (n(), n()) else { break }; (ox + x, oy + y) } else if matches!(prev, b'C' | b'S') { (2. * cx - lx, 2. * cy - ly) } else { (cx, cy) };
                let (Some(x2), Some(y2), Some(x), Some(y)) = (n(), n(), n(), n()) else { break };
                (lx, ly) = (ox + x2, oy + y2);
                (cx, cy) = (ox + x, oy + y);
                p.bezier_to(ax, ay, lx, ly, cx, cy);
            }
            b'Q' | b'T' => {
                (lx, ly) = if up == b'Q' { let (Some(x), Some(y)) = (n(), n()) else { break }; (ox + x, oy + y) } else if matches!(prev, b'Q' | b'T') { (2. * cx - lx, 2. * cy - ly) } else { (cx, cy) };
                let (Some(x), Some(y)) = (n(), n()) else { break };
                (cx, cy) = (ox + x, oy + y);
                p.quad_to(lx, ly, cx, cy);
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(rot), Some(big), Some(sweep), Some(x), Some(y)) = (n(), n(), n(), n(), n(), n(), n()) else { break };
                (cx, cy) = (ox + x, oy + y);
                p.svg_arc_to(rx, ry, rot, big != 0., sweep != 0., cx, cy);
            }
            _ => break,
        }
        prev = up;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn japanese_breaks_without_spaces() {
        let w = |s| words(s).into_iter().map(|(g, w)| format!("{g}{w}")).collect::<Vec<_>>().join("|");
        assert_eq!(w("Night Bus"), "Night| Bus");
        assert_eq!(w("TVアニメ「時々」 OP"), "TV|ア|ニ|メ|「時々」| OP");
    }
    #[test]
    fn svg_paths() {
        use femtovg::Verb;
        let v: Vec<_> = parse("M5 5v14l10-7zM16 5h3").verbs().collect();
        assert!(matches!(v[1], Verb::LineTo(x, y) if x == 5. && y == 19.));
        assert!(matches!(v[2], Verb::LineTo(x, y) if x == 15. && y == 12.));
        assert!(matches!(v.last(), Some(Verb::LineTo(x, y)) if *x == 19. && *y == 5.));
    }
}
