// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! The C interface for the Android app. Calls only leave something in the inbox; the render thread does the work.

use crate::{Stage, app::Msg, gl::Gl, ui::{Touch, lum}};
use raw_window_handle::{AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::{collections::VecDeque, ffi::c_void, ptr::NonNull, sync::{Condvar, LazyLock, Mutex, MutexGuard}, time::{Duration, Instant}};

#[derive(Clone, Copy, PartialEq)]
struct Window { ptr: usize, w: u32, h: u32, top: f32, bot: f32, hz: f32 }
#[derive(Default)]
struct Inbox { window: Option<Window>, shown: Option<usize>, touches: Vec<Touch>, msgs: Vec<Msg>, art: Vec<(i64, bool, usize, usize, Vec<u8>)>, started: bool, labels: String }

static IN: LazyLock<(Mutex<Inbox>, Condvar)> = LazyLock::new(Default::default);
static OUT: LazyLock<(Mutex<VecDeque<String>>, Condvar)> = LazyLock::new(Default::default);

fn inbox() -> MutexGuard<'static, Inbox> { IN.0.lock().unwrap_or_else(|e| e.into_inner()) }
fn say(s: String) { OUT.0.lock().unwrap_or_else(|e| e.into_inner()).push_back(s); OUT.1.notify_all() }

fn run() {
    let (born, mut stage, mut gl) = (Instant::now(), None::<Stage>, None::<Gl>);
    let (mut have, mut last, mut told, mut wait, mut unseen) = (None::<Window>, 0f64, 0f64, 0f32, false);
    let (mut view, mut settle, mut dark) = (None, None::<f64>, None::<bool>);
    loop {
        let mut b = inbox();
        // sleep until something arrives or the next frame is due
        let due = last + f64::from(wait);
        loop {
            let now = born.elapsed().as_secs_f64();
            let news = b.window != have || (b.window.is_some() && (!b.touches.is_empty() || !b.msgs.is_empty() || !b.art.is_empty()));
            if news || (have.is_some() && now >= due) { break }
            let left = if have.is_some() { due - now } else { 3600. };
            b = IN.1.wait_timeout(b, Duration::from_secs_f64(left.clamp(0.0005, 3600.))).unwrap_or_else(|e| e.into_inner()).0;
        }
        let (window, touches, msgs, art) = (b.window, std::mem::take(&mut b.touches), std::mem::take(&mut b.msgs), std::mem::take(&mut b.art));
        drop(b);

        if window != have {
            let moved = window.map(|w| w.ptr) != have.map(|w| w.ptr);
            if moved && let Some(g) = &mut gl { g.drop_surface() }
            have = window;
            unseen |= moved;
            if let Some(w) = window {
                let dh = RawDisplayHandle::Android(AndroidDisplayHandle::new());
                let Some(p) = NonNull::new(w.ptr as *mut c_void) else { continue };
                let wh = RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(p));
                // SAFETY: sui_window keeps the surface alive until this thread has let go of it
                let ok = if let Some(g) = &mut gl { if moved { unsafe { g.set_surface(wh, w.w, w.h) } } else { g.resize(w.w, w.h); Ok(()) } } else {
                    // SAFETY: as above
                    unsafe { Gl::new(dh, wh, w.w, w.h) }.map(|(g, cv)| { gl = Some(g); stage = Some(Stage::new(cv)) })
                };
                if let Err(e) = ok { say(format!("broken\t{e}")); have = None; inbox().window = None }
                if let Some(s) = &mut stage { s.resize(w.w, w.h, (w.top, w.bot)) }
            }
            inbox().shown = have.map(|w| w.ptr);
            IN.1.notify_all();
        }
        let (Some(s), Some(g), Some(w)) = (&mut stage, &gl, have) else { continue };
        s.st.time = born.elapsed().as_secs_f64(); // the last frame may be long ago, and a song's place counts from now
        for m in msgs { s.take(m) }
        if !art.is_empty() { view = None } // a cover may colour the screen
        for (k, big, aw, ah, px) in art { s.st.put_art(&mut s.cv, (k, big), aw, ah, &px) }

        let now = born.elapsed().as_secs_f64();
        // a frame that ran on time counts as exactly one refresh, so movement is even
        let (tick, raw) = (1. / w.hz.max(30.), (now - last) as f32);
        let n = (raw / tick).round().max(1.);
        let dt = if wait > 0.1 { tick } else if (raw - n * tick).abs() < 0.35 * tick { n * tick } else { raw }.min(0.05);
        wait = s.frame(&touches, now, dt);
        last = now;
        // the phone's own buttons must stand out from what is drawn behind them: looked at once after each change of screen
        let a = &s.app;
        let seen = Some((a.env.theme, a.tab, a.open, a.pages.len(), a.now.song.as_ref().map(|s| s.id)));
        if seen != view || unseen { view = seen; settle = Some(now + 0.6) }
        if settle.is_some_and(|t| now >= t) {
            settle = None;
            let light = |x: u32| { let p = g.pixel((w.w * x / 4) as i32, (w.bot / 2.) as i32); lum(femtovg::Color::rgb(p[0], p[1], p[2])) };
            let is = Some((light(1) + light(2) + light(3)) / 3. < 0.3);
            if is != dark { dark = is; say(format!("nav\t{}", u8::from(is == Some(true)))) }
        } else if settle.is_some() { wait = wait.min(0.2) }
        for e in s.app.out.drain(..) { say(e) }
        if !g.swap() { s.app.out.push("lost".into()) } else if std::mem::take(&mut unseen) { say("shown".into()) }
        // a still screen at once, a moving one now and then
        if wait > 0.1 || last - told > 0.4 {
            told = last;
            let labels = s.st.labels.iter().map(|(id, r, t)| { let m = |x: f32| (s.gutter + x * s.k) as i32; let y = |v: f32| (v * s.k) as i32; format!("{id}\t{}\t{}\t{}\t{}\t{}", m(r[0]), y(r[1]), m(r[2]), y(r[3]), t.replace(['\t', '\n'], " ")) }).collect::<Vec<_>>().join("\n");
            inbox().labels = labels;
        }
    }
}

/// `window` is an `ANativeWindow`, or null when the surface is about to go: then this returns once it is let go of.
#[unsafe(no_mangle)]
pub extern "C" fn sui_window(window: *mut c_void, w: i32, h: i32, top: f32, bot: f32, hz: f32) {
    let mut b = inbox();
    b.window = (!window.is_null()).then_some(Window { ptr: window as usize, w: w.max(1) as u32, h: h.max(1) as u32, top, bot, hz });
    if !b.started {
        b.started = true;
        std::thread::Builder::new().name("symfona-ui".into()).spawn(|| if std::panic::catch_unwind(run).is_err() {
            // the app goes back to its own screens; nobody may wait for this thread any more
            inbox().shown = None;
            IN.1.notify_all();
            say("broken\tpanic".into());
        }).ok();
    }
    IN.1.notify_all();
    if window.is_null() {
        let end = Instant::now() + Duration::from_secs(2);
        while b.shown.is_some() && Instant::now() < end { b = IN.1.wait_timeout(b, Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0 }
    }
}
/// `kind`: 0 down, 1 move, 2 up, 3 cancelled.
#[unsafe(no_mangle)]
pub extern "C" fn sui_touch(kind: i32, x: f32, y: f32) {
    let mut b = inbox();
    b.touches.push(match kind { 0 => Touch::Down(x, y), 1 => Touch::Move(x, y), 2 => Touch::Up(x, y), _ => Touch::Cancel });
    IN.1.notify_all();
}
/// Returns 0 when the message could not be read.
/// # Safety
/// `p` must point to `n` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sui_msg(p: *const u8, n: i32) -> i32 {
    if p.is_null() || n <= 0 { return 0 }
    // SAFETY: the caller promises n readable bytes
    match rmp_serde::from_slice::<Msg>(unsafe { std::slice::from_raw_parts(p, n as usize) }) {
        Ok(m) => { inbox().msgs.push(m); IN.1.notify_all(); 1 }
        Err(e) => { say(format!("bad\t{e}")); 0 }
    }
}
/// RGBA pixels for a cover.
/// # Safety
/// `p` must point to `w * h * 4` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sui_art(key: i64, big: i32, w: i32, h: i32, p: *const u8) {
    if p.is_null() || w <= 0 || h <= 0 { return }
    let n = w as usize * h as usize * 4;
    // SAFETY: the caller promises that many bytes
    let px = unsafe { std::slice::from_raw_parts(p, n) }.to_vec();
    inbox().art.push((key, big != 0, w as usize, h as usize, px));
    IN.1.notify_all();
}
/// Waits for the next thing the user did and writes it as UTF-8. Returns its length, or the length needed when negative.
/// # Safety
/// `p` must point to `n` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sui_wait(p: *mut u8, n: i32) -> i32 {
    let mut q = OUT.0.lock().unwrap_or_else(|e| e.into_inner());
    while q.is_empty() { q = OUT.1.wait(q).unwrap_or_else(|e| e.into_inner()) }
    let len = q.front().map_or(0, String::len);
    if p.is_null() || len > n.max(0) as usize { return -(len as i32) }
    let s = q.pop_front().unwrap_or_default();
    // SAFETY: the caller promises n writable bytes and len <= n
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, len) };
    len as i32
}
/// What can be tapped now, for screen readers: id, left, top, right, bottom and words, a line each. Same result rule as [`sui_wait`].
/// # Safety
/// `p` must point to `n` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sui_labels(p: *mut u8, n: i32) -> i32 {
    let b = inbox();
    let len = b.labels.len();
    if p.is_null() || len > n.max(0) as usize { return -(len as i32) }
    // SAFETY: as in sui_wait
    unsafe { std::ptr::copy_nonoverlapping(b.labels.as_ptr(), p, len) };
    len as i32
}
