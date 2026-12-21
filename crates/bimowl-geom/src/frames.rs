// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What stands in the hole of a window or door: the frame around and between the panes, and
//! the panes (glass, or the leaves of a door).

use super::{Part, Prism, Profile, band};
use bimowl_core::model::{Frame, Mm, Point2};

/// Depth of a frame, and thickness of a glass pane and of a door leaf.
const DEPTH: Mm = 80.0;
const GLASS: Mm = 24.0;
const LEAF: Mm = 45.0;

/// A hole in the wall from `a` to `b`: its start on that line, size, wall thickness, underside.
pub(super) struct Hole {
    pub a: Point2,
    pub b: Point2,
    pub at: Mm,
    pub width: Mm,
    pub height: Mm,
    pub thickness: Mm,
    pub z: Mm,
}

/// Frame first, then the panes. `sill`: whether the frame also runs along the bottom.
pub(super) fn parts(h: &Hole, f: &Frame, sill: bool) -> Vec<Part> {
    let part = |depth: Mm, (u0, u1): (Mm, Mm), (z0, z1): (Mm, Mm)| Prism {
        profile: Profile::poly(band(h.a, h.b, depth.min(h.thickness), h.at + u0, h.at + u1)),
        z0: h.z + z0,
        z1: h.z + z1,
    };
    let (cols, rows) = f.panes;
    let foot = if sill { f.width } else { 0.0 };
    let (pw, ph) = f.pane(h.width, h.height, sill);
    if pw <= 0.0 || ph <= 0.0 {
        return Vec::new();
    }
    let (mut frame, mut panes) = (Vec::new(), Vec::new());
    let left = |c: u32| f.width + f64::from(c) * (pw + f.width);
    let under = |r: u32| foot + f64::from(r) * (ph + f.width);
    if f.width > 0.0 {
        for c in 0..=cols {
            let u = left(c);
            frame.push(part(DEPTH, (u - f.width, u), (0.0, h.height)));
        }
    }
    for c in 0..cols {
        let u = (left(c), left(c) + pw);
        if foot > 0.0 {
            frame.push(part(DEPTH, u, (0.0, foot)));
        }
        for r in 0..rows {
            let z = under(r);
            let thick = if f.glass { GLASS } else { LEAF };
            panes.push(part(thick, u, (z, z + ph)));
            if f.width > 0.0 {
                frame.push(part(DEPTH, u, (z + ph, z + ph + f.width)));
            }
        }
    }
    let fill = if f.glass { "glass" } else { &f.material };
    let mut out = Vec::new();
    for (pane, material, solids) in [(false, &*f.material, frame), (true, fill, panes)] {
        if !solids.is_empty() {
            out.push(Part {
                pane,
                material: material.to_string(),
                solids,
            });
        }
    }
    out
}
