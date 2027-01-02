// Copyright (c) 2027 Symfona contributors
// SPDX-License-Identifier: GPL-3.0-only

use crate::ui::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ic { Home, Search, Lib, Down, Shuffle, Repeat, Heart, HeartOn, Check, X, List, Moon, User, Chevron, Plus, Back, Dots, Play, Next, Prev, Right, Gear }

/// Centred on a point; `t` is the line width at 24.
pub fn icon(u: &mut Ui, n: Ic, x: f32, y: f32, s: f32, c: C, t: f32) {
    let (d, full) = match n {
        Ic::Home => ("M4 11l8-7 8 7v9h-5v-6H9v6H4z", false),
        Ic::Search => ("M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5L21 21", false),
        Ic::Lib => ("M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 10a2 2 0 1 0 0 4 2 2 0 0 0 0-4z", false),
        Ic::Down => ("M12 4v11M7 11l5 5 5-5M5 20h14", false),
        Ic::Shuffle => ("M3 7h4l10 10h4M18 14l3 3-3 3M3 17h4l3-3M14 10l3-3h4M18 4l3 3-3 3", false),
        Ic::Repeat => ("M4 11V9a3 3 0 0 1 3-3h12M16 3l3 3-3 3M20 13v2a3 3 0 0 1-3 3H5M8 21l-3-3 3-3", false),
        Ic::Heart => ("M12 20S4 15 4 9a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 6-8 11-8 11z", false),
        Ic::HeartOn => ("M12 20S4 15 4 9a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 6-8 11-8 11z", true),
        Ic::Check => ("M5 12l5 5 9-10", false),
        Ic::X => ("M6 6l12 12M18 6L6 18", false),
        Ic::List => ("M4 7h16M4 12h16M4 17h10", false),
        Ic::Moon => ("M20 14A8 8 0 1 1 10 4a7 7 0 0 0 10 10z", false),
        Ic::User => ("M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21a8 8 0 0 1 16 0", false),
        Ic::Chevron => ("M6 9l6 6 6-6", false),
        Ic::Gear => ("M12 5.2a6.8 6.8 0 1 0 0 13.6 6.8 6.8 0 0 0 0-13.6zM12 9.4a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2zM12 2v3.2M12 18.8v3.2M2 12h3.2M18.8 12h3.2M4.9 4.9l2.3 2.3M16.8 16.8l2.3 2.3M19.1 4.9l-2.3 2.3M7.2 16.8l-2.3 2.3", false),
        Ic::Right => ("M9 6l6 6-6 6", false),
        Ic::Plus => ("M12 5v14M5 12h14", false),
        Ic::Back => ("M20 12H5M11 5l-7 7 7 7", false),
        Ic::Dots => ("M12 4.2a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 0 0 0-3.6zM12 10.2a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 0 0 0-3.6zM12 16.2a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 0 0 0-3.6z", true),
        Ic::Play => ("M7 4v16l13-8z", true),
        Ic::Next => ("M5 5v14l10-7zM16 5h3v14h-3z", true),
        Ic::Prev => ("M19 5v14L9 12zM5 5h3v14H5z", true),
    };
    u.at(x - s / 2., y - s / 2., s / 24., |u| if full { u.path(d, c) } else { u.stroke(d, t, c) });
}
