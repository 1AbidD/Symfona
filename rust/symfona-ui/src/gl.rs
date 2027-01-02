// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

//! An OpenGL context on a window that can come and go while the textures stay.

use femtovg::{Canvas, renderer::OpenGl};
use glutin::{config::{Config, ConfigTemplateBuilder}, context::{ContextApi, ContextAttributesBuilder, GlProfile, PossiblyCurrentContext, Version}, display::{Display, DisplayApiPreference}, prelude::*,
    surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface}};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::num::NonZeroU32;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub struct Gl { display: Display, config: Config, context: Option<PossiblyCurrentContext>, surface: Option<Surface<WindowSurface>>, read: Option<ReadPixels> }
type ReadPixels = unsafe extern "system" fn(i32, i32, i32, i32, u32, u32, *mut std::ffi::c_void);

fn size(w: u32, h: u32) -> (NonZeroU32, NonZeroU32) { (NonZeroU32::new(w).unwrap_or(NonZeroU32::MIN), NonZeroU32::new(h).unwrap_or(NonZeroU32::MIN)) }

impl Gl {
    /// # Safety
    /// Both handles must be valid, and the window must outlive the surface (see [`Gl::drop_surface`]).
    pub unsafe fn new(dh: RawDisplayHandle, wh: RawWindowHandle, w: u32, h: u32) -> Res<(Gl, Canvas<OpenGl>)> {
        #[cfg(windows)]
        let pref = DisplayApiPreference::Wgl(Some(wh));
        #[cfg(not(windows))]
        let pref = DisplayApiPreference::Egl;
        // SAFETY: the caller promises valid handles
        let display = unsafe { Display::new(dh, pref)? };
        let template = ConfigTemplateBuilder::new().with_alpha_size(0).with_stencil_size(8).with_depth_size(0).compatible_with_native_window(wh).build();
        // SAFETY: as above
        let config = unsafe { display.find_configs(template)? }.min_by_key(|c| (c.num_samples(), c.alpha_size(), c.depth_size())).ok_or("no usable GL config")?;
        let api = if cfg!(target_os = "android") { ContextAttributesBuilder::new().with_context_api(ContextApi::Gles(Some(Version::new(2, 0)))) } else { ContextAttributesBuilder::new().with_profile(GlProfile::Compatibility) };
        // SAFETY: as above
        let context = unsafe { display.create_context(&config, &api.build(Some(wh)))? };
        let mut gl = Gl { display, config, context: Some(context.treat_as_possibly_current()), surface: None, read: None };
        // SAFETY: as above
        unsafe { gl.set_surface(wh, w, h)? };
        // SAFETY: the context is current, so its functions can be loaded
        let renderer = unsafe { OpenGl::new_from_function_cstr(|s| gl.display.get_proc_address(s))? };
        let read = gl.display.get_proc_address(c"glReadPixels");
        // SAFETY: that is the signature of glReadPixels; a missing function is a null pointer, which is None
        gl.read = unsafe { std::mem::transmute::<*const std::ffi::c_void, Option<ReadPixels>>(read) };
        Ok((gl, Canvas::new(renderer)?))
    }
    /// # Safety
    /// The window must stay valid until [`Gl::drop_surface`].
    pub unsafe fn set_surface(&mut self, wh: RawWindowHandle, w: u32, h: u32) -> Res<()> {
        self.drop_surface();
        let (w, h) = size(w, h);
        // SAFETY: the caller promises a valid window
        let surface = unsafe { self.display.create_window_surface(&self.config, &SurfaceAttributesBuilder::<WindowSurface>::new().build(wh, w, h))? };
        let context = self.context.as_ref().ok_or("no context")?;
        context.make_current(&surface)?;
        let _ = surface.set_swap_interval(context, SwapInterval::Wait(NonZeroU32::MIN));
        self.surface = Some(surface);
        Ok(())
    }
    pub fn drop_surface(&mut self) {
        if self.surface.is_none() { return }
        if let Some(c) = self.context.take() {
            match c.make_not_current() { Ok(c) => self.context = Some(c.treat_as_possibly_current()), Err(_) => return }
        }
        self.surface = None;
    }
    pub fn resize(&self, w: u32, h: u32) { if let (Some(s), Some(c)) = (&self.surface, &self.context) { let (w, h) = size(w, h); s.resize(c, w, h) } }
    /// A pixel of the finished frame, counted from the bottom left. Makes the GPU finish first, so not for every frame.
    pub fn pixel(&self, x: i32, y: i32) -> [u8; 4] {
        let mut p = [0u8; 4];
        // SAFETY: the context is current on this thread and one RGBA pixel fits the buffer
        if let Some(read) = self.read { unsafe { read(x, y, 1, 1, 0x1908, 0x1401, p.as_mut_ptr().cast()) } }
        p
    }
    pub fn swap(&self) -> bool { matches!((&self.surface, &self.context), (Some(s), Some(c)) if s.swap_buffers(c).is_ok()) }
}
