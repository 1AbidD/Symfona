// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! The 20 Symfona themes. The app hands over a surface, touches and what it knows as MessagePack;
//! everything on screen is drawn here, on a thread of its own, so pauses in the app never drop a frame.

pub mod app;
pub mod gl;
pub mod icons;
pub mod themes;
#[macro_use]
pub mod ui;

use app::{App, Msg};
use femtovg::{Canvas, Color, renderer::OpenGl};
use ui::{St, Touch, Ui, W};

/// Everything for one frame that does not depend on where the window comes from.
pub struct Stage { pub cv: Canvas<OpenGl>, pub st: St, pub app: App, pub size: (u32, u32), pub insets: (f32, f32), pub gutter: f32, pub k: f32 }

impl Stage {
    pub fn new(mut cv: Canvas<OpenGl>) -> Stage { let st = St::new(&mut cv); Stage { cv, st, app: App::new(), size: (1, 1), insets: (0., 0.), gutter: 0., k: 1. } }
    pub fn resize(&mut self, w: u32, h: u32, insets: (f32, f32)) {
        (self.size, self.insets) = ((w, h), insets);
        let (w, h) = (w as f32, h as f32);
        self.k = (w / W).min(h / 600.); // tablets and open foldables get a centred column
        self.gutter = ((w - W * self.k) / 2.).floor();
    }
    /// Draws one frame. Returns how long the next can wait, in seconds.
    pub fn frame(&mut self, touches: &[Touch], now: f64, dt: f32) -> f32 {
        let (w, h) = self.size;
        let k = self.k;
        self.st.time = now;
        let touches: Vec<Touch> = touches.iter().map(|t| { let m = |x: f32, y: f32| ((x - self.gutter) / k, y / k); match *t {
            Touch::Down(x, y) => { let p = m(x, y); Touch::Down(p.0, p.1) } Touch::Move(x, y) => { let p = m(x, y); Touch::Move(p.0, p.1) }
            Touch::Up(x, y) => { let p = m(x, y); Touch::Up(p.0, p.1) } Touch::Cancel => Touch::Cancel } }).collect();
        self.st.input(&touches, now);
        self.cv.set_size(w, h, 1.);
        self.cv.reset();
        self.cv.clear_rect(0, 0, w, h, Color::black());
        self.cv.translate(self.gutter, 0.);
        self.cv.scale(k, k);
        let calm = self.app.env.calm;
        let mut u = Ui::new(&mut self.cv, &mut self.st, h as f32 / k, (self.insets.0 / k, self.insets.1 / k), dt, k, calm);
        u.gx = self.gutter;
        if self.gutter > 0. { u.cv.intersect_scissor(0., 0., W, u.h) }
        self.app.draw(&mut u);
        let wait = if u.busy { 0. } else { u.wake };
        self.cv.flush();
        self.st.end();
        let asked: Vec<_> = self.st.wanted.iter().filter(|(_, t)| **t < 0.).map(|(k, _)| *k).collect();
        for k in asked { self.st.wanted.insert(k, now); self.app.out.push(format!("art\t{}\t{}", k.0, u8::from(k.1))) }
        wait
    }
    pub fn take(&mut self, m: Msg) {
        if matches!(m, Msg::Library(_)) { let art = &self.st.art; self.st.wanted.retain(|k, _| art.contains_key(k)) } // covers that were missing may be there now
        self.app.take(m, self.st.time);
    }
}

#[cfg(target_os = "android")]
mod host;
