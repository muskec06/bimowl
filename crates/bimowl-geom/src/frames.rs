// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What stands in the hole of a window or door: the frame around and between the panes, and
//! the panes (glass, or the leaves of a door); and what a curtain wall is made of.

use super::skylight::Skylight;
use super::{Part, Prism, Profile, dist};
use crate::leans::Tilt;
use bimowl_core::math::Exact;
use bimowl_core::model::{Blades, Curtain, Frame, Grid, Mm, Point2, Track, Turned, Types};

/// Depth of a frame, and thickness of a glass pane and of a door leaf.
pub(super) const DEPTH: Mm = 80.0;
pub const GLASS: Mm = 24.0;
const LEAF: Mm = 45.0;

/// A hole in the wall along `line`: its start on it, size, wall thickness, underside.
pub(super) struct Hole {
    pub line: Track,
    pub at: Mm,
    pub width: Mm,
    pub height: Mm,
    pub thickness: Mm,
    pub z: Mm,
}

/// A flat piece between two places of a wall: panes and leaves do not bend. On an arc it touches
/// the line in its middle from outside, so that the edge of a floor stays behind it.
fn flat(line: &Track, width: Mm, u0: Mm, u1: Mm) -> Profile {
    let out = line.arc.map_or(0.0, |arc| {
        let half = (u1 - u0) / 2.0 / arc.radius();
        arc.turn().signum() * arc.radius() * (1.0 - 1.0 / half.cosine().max(0.1))
    });
    let (a, b) = (line.at(u0, out).0, line.at(u1, out).0);
    Profile::poly(
        Track::line(a, b)
            .strip((-width / 2.0, width / 2.0), 0.0, dist(a, b))
            .0,
    )
}

/// Frame first, then the panes. `sill`: whether the frame also runs along the bottom.
pub(super) fn parts(h: &Hole, f: &Frame, sill: bool) -> Vec<Part> {
    let part = |depth: Mm, (u0, u1): (Mm, Mm), (z0, z1): (Mm, Mm)| Prism {
        profile: flat(&h.line, depth.min(h.thickness), h.at + u0, h.at + u1),
        z0: h.z + z0,
        z1: h.z + z1,
    };
    let own = |part: &mut Part, all| part.solids = all;
    if f.tracks {
        return sliding(h, f);
    }
    laid((h.width, h.height), f, sill, part, own)
}

/// How far a track lies from the middle of the frame, and how deep a sash on it is.
const TRACK: Mm = 25.0;
const SASH: Mm = 40.0;

/// Sashes on two tracks in a frame: every other one stands before the next, and their stiles meet.
fn sliding(h: &Hole, f: &Frame) -> Vec<Part> {
    let (n, w) = (f.panes.0, f.width);
    let piece = |off: Mm, depth: Mm, (u0, u1): (Mm, Mm), (z0, z1): (Mm, Mm)| {
        let a = h.line.at(h.at + u0, off).0;
        let b = h.line.at(h.at + u1, off).0;
        let strip = Track::line(a, b).strip((-depth / 2.0, depth / 2.0), 0.0, dist(a, b));
        Prism {
            profile: Profile::poly(strip.0),
            z0: h.z + z0,
            z1: h.z + z1,
        }
    };
    let deep = (2.0 * (TRACK + SASH / 2.0)).min(h.thickness);
    let (left, right, top) = (w, h.width - w, h.height - w);
    let wide = (right - left) / f64::from(n);
    if wide <= 2.0 * w || top <= 2.0 * w {
        return Vec::new();
    }
    let mut bars = vec![
        piece(0.0, deep, (0.0, left), (0.0, h.height)),
        piece(0.0, deep, (right, h.width), (0.0, h.height)),
        piece(0.0, deep, (left, right), (top, h.height)),
    ];
    let mut glass = Vec::new();
    for k in 0..n {
        let off = if k % 2 == 1 { TRACK } else { -TRACK };
        // the stiles of two neighbours cover each other
        let lap = |edge: bool| if edge { 0.0 } else { w / 2.0 };
        let a = left + wide * f64::from(k) - lap(k == 0);
        let b = left + wide * f64::from(k + 1) + lap(k + 1 == n);
        for (u, z) in [
            ((a, a + w), (0.0, top)),
            ((b - w, b), (0.0, top)),
            ((a + w, b - w), (0.0, w)),
            ((a + w, b - w), (top - w, top)),
        ] {
            bars.push(piece(off, SASH, u, z));
        }
        glass.push(piece(off, GLASS, (a + w, b - w), (w, top - w)));
    }
    let part = |pane: bool, material: &str, solids| Part {
        pane,
        glass: pane,
        own: false,
        material: material.to_string(),
        look: None,
        solids,
        faces: Vec::new(),
        rakes: Vec::new(),
    };
    vec![part(false, &f.material, bars), part(true, "glass", glass)]
}

/// Frame and panes in the upright box a file gives for a window or door; none in another shape.
pub fn in_box(body: &Prism, f: &Frame, sill: bool) -> Vec<Part> {
    let Profile::Polygon { outer, .. } = &body.profile else {
        return Vec::new();
    };
    let &[a, b, c, d] = outer.as_slice() else {
        return Vec::new();
    };
    let (along, across) = (dist(a, b), dist(b, c));
    if (dist(c, d) - along).abs() > 1.0 || (dist(d, a) - across).abs() > 1.0 {
        return Vec::new();
    }
    let mid = |a: Point2, b: Point2| Point2::new(f64::midpoint(a.x, b.x), f64::midpoint(a.y, b.y));
    let (from, to, thickness) = match along >= across {
        true => (mid(a, d), mid(b, c), across),
        false => (mid(a, b), mid(c, d), along),
    };
    let h = Hole {
        line: Track::line(from, to),
        at: 0.0,
        width: along.max(across),
        height: body.z1 - body.z0,
        thickness,
        z: body.z0,
    };
    parts(&h, f, sill)
}

/// The parts of a skylight.
pub(super) fn skylight(s: &Skylight, f: &Frame) -> Vec<Part> {
    let h = (s.width, s.height);
    let own = |part: &mut Part, all| part.faces = all;
    laid(h, f, true, |depth, u, v| s.piece(depth, u, v), own)
}

/// What stands in a hole of a leaning wall: `at` along it, `z` its foot.
pub(super) fn tilted(
    t: &Tilt,
    (at, z): (Mm, Mm),
    size: (Mm, Mm),
    f: &Frame,
    sill: bool,
) -> Vec<Part> {
    let up = |s: Mm| z + s / t.steep();
    let part =
        |depth, u: (Mm, Mm), s: (Mm, Mm)| t.piece(depth, (at + u.0, at + u.1), (up(s.0), up(s.1)));
    laid(size, f, sill, part, |x: &mut Part, all| x.rakes = all)
}

/// Lays out a frame and its panes in a hole of this width and height: pieces of so much depth
/// between two places across and two places up.
fn laid<T>(
    (width, height): (Mm, Mm),
    f: &Frame,
    sill: bool,
    part: impl Fn(Mm, (Mm, Mm), (Mm, Mm)) -> T,
    own: impl Fn(&mut Part, Vec<T>),
) -> Vec<Part> {
    let (cols, rows) = f.panes;
    let foot = if sill { f.width } else { 0.0 };
    let (pw, ph) = f.pane(width, height, sill);
    if pw <= 0.0 || ph <= 0.0 {
        return Vec::new();
    }
    let (mut frame, mut panes) = (Vec::new(), Vec::new());
    let left = |c: u32| f.width + f64::from(c) * (pw + f.width);
    let under = |r: u32| foot + f64::from(r) * (ph + f.width);
    if f.width > 0.0 {
        for c in 0..=cols {
            let u = left(c);
            frame.push(part(DEPTH, (u - f.width, u), (0.0, height)));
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
    for (pane, material, all) in [(false, &*f.material, frame), (true, fill, panes)] {
        if !all.is_empty() {
            let mut one = Part {
                pane,
                glass: pane && f.glass,
                own: false,
                material: material.to_string(),
                look: None,
                solids: Vec::new(),
                faces: Vec::new(),
                rakes: Vec::new(),
            };
            own(&mut one, all);
            out.push(one);
        }
    }
    out
}

/// Thickness of a spandrel panel.
pub const SPANDREL: Mm = 60.0;

/// A curtain wall along `line`: thickness, underside and top, the pieces of it that stand
/// (along the line) and the axes that cross it.
pub(super) struct Facade {
    pub line: Track,
    pub thickness: Mm,
    pub z: (Mm, Mm),
    pub pieces: Vec<(Mm, Mm)>,
    pub axes: Vec<Mm>,
    /// Storeys below, which move the row of panels on.
    pub storey: usize,
}

/// Where axes parallel to the wall's normal cross its line. On an arc no axis is: its panels are
/// all alike.
pub(super) fn crossings(grid: &Grid, line: &Track) -> Vec<Mm> {
    if line.arc.is_some() {
        return Vec::new();
    }
    let (a, b) = (line.a, line.b);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx.hypotenuse(dy);
    if let Some(t) = along(grid, line) {
        // seen from the turned axes the wall lies straight again
        let own = Grid {
            x: t.x.clone(),
            y: t.y.clone(),
            turned: Vec::new(),
        };
        return crossings(&own, &Track::line(t.local(a), t.local(b)));
    }
    let (axes, from, d) = if dx.abs() > dy.abs() {
        (&grid.x, a.x, dx)
    } else {
        (&grid.y, a.y, dy)
    };
    axes.iter().map(|x| (x.position - from) / d * len).collect()
}

/// The turned axes a wall runs along, if it runs along none of the building's.
fn along<'a>(grid: &'a Grid, line: &Track) -> Option<&'a Turned> {
    let (dx, dy) = (line.b.x - line.a.x, line.b.y - line.a.y);
    let len = dx.hypotenuse(dy).max(1e-9);
    let square = |u: Point2| {
        let (along, across) = (dx * u.x + dy * u.y, dy * u.x - dx * u.y);
        along.abs() < 1e-6 * len || across.abs() < 1e-6 * len
    };
    if square(Point2::new(1.0, 0.0)) {
        return None;
    }
    let mut turned = grid.turned.iter();
    turned.find(|t| square(t.turn(Point2::new(1.0, 0.0))))
}

/// A rectangle on the face of a wall: along it, and up.
type Rect = [(Mm, Mm); 2];

/// `r` without `hole`: what is left of it and right of it, below and above.
fn without(r: Rect, hole: Rect) -> Vec<Rect> {
    let [(u0, u1), (z0, z1)] = r;
    let [(h0, h1), (k0, k1)] = hole;
    if h1 <= u0 || h0 >= u1 || k1 <= z0 || k0 >= z1 {
        return vec![r];
    }
    let mid = (u0.max(h0), u1.min(h1));
    let all = [
        [(u0, h0), (z0, z1)],
        [(h1, u1), (z0, z1)],
        [mid, (z0, k0)],
        [mid, (k1, z1)],
    ];
    let some = |r: &Rect| r.iter().all(|s| s.1 - s.0 > 1.0);
    all.into_iter().filter(some).collect()
}

/// The holes of doors, windows and openings on the face of a wall along `line`.
fn holes(line: &Track, voids: &[Prism]) -> Vec<Rect> {
    let along = |p: &Point2| line.local(*p).0;
    let hole = |v: &Prism| match &v.profile {
        Profile::Polygon { outer, .. } => {
            let us = outer.iter().map(along);
            let span = us.fold((f64::MAX, f64::MIN), |s, u| (s.0.min(u), s.1.max(u)));
            Some([span, (v.z0, v.z1)])
        }
        Profile::Circle { .. } => None,
    };
    voids.iter().filter_map(hole).collect()
}

/// Longest level blade on an arc, which is made of straight ones.
const BLADE: Mm = 1500.0;

/// The blades of a screen, evenly from end to end of each piece, or from foot to head.
pub(super) fn screen(w: &Facade, c: &Curtain, blades: Blades, voids: &[Prism]) -> Vec<Prism> {
    let m = c.mullion;
    let (z0, z1) = w.z;
    let even = |(from, to): (Mm, Mm)| {
        let n = ((to - from - m) / c.every - 1e-6).ceil().max(1.0) as usize;
        let at = move |k: usize| from + (to - from - m) * k as f64 / n as f64;
        (0..=n).map(move |k| (at(k), at(k) + m))
    };
    let mut rects: Vec<Rect> = Vec::new();
    for &(from, to) in &w.pieces {
        match blades {
            Blades::Fins => rects.extend(even((from, to)).map(|u| [u, (z0, z1)])),
            Blades::Louvres => {
                let n = match w.line.arc {
                    Some(_) => ((to - from) / BLADE).ceil().max(1.0) as usize,
                    None => 1,
                };
                let at = |k: usize| from + (to - from) * k as f64 / n as f64;
                for z in even((z0, z1)) {
                    rects.extend((0..n).map(|k| [(at(k), at(k + 1)), z]));
                }
            }
        }
    }
    let holes = holes(&w.line, voids);
    let cut = holes.iter().fold(rects, |rs, h| {
        rs.into_iter().flat_map(|r| without(r, *h)).collect()
    });
    cut.into_iter()
        .map(|[u, z]| Prism {
            profile: flat(&w.line, w.thickness, u.0, u.1),
            z0: z.0,
            z1: z.1,
        })
        .collect()
}

/// Mullions on the axes and between them, transoms at foot, head and spandrel; glass, and
/// spandrel panels at the head. `voids` are the holes of doors, windows and openings.
pub(super) fn curtain(w: &Facade, c: &Curtain, voids: &[Prism], types: &Types) -> Vec<Part> {
    let m = c.mullion;
    let len = w.line.length();
    let holes = holes(&w.line, voids);
    let (z0, z1) = w.z;
    // the glass ends at the transom under the spandrel
    let split = if c.spandrel > 0.0 {
        (z1 - c.spandrel).max(z0 + 2.0 * m)
    } else {
        z1
    };
    let (mut frame, mut head): (Vec<Rect>, Vec<Rect>) = Default::default();
    // the panels by what they are of, in the order they come
    let mut row: Vec<(&str, Vec<Rect>)> = Vec::new();
    let mut at = c.shift * w.storey;
    for &(from, to) in &w.pieces {
        // no axis closer to an end than half a panel is a mullion of its own
        let near = c.every / 4.0;
        let mut stops = vec![from + m / 2.0];
        let mut axes = w.axes.clone();
        axes.sort_by(f64::total_cmp);
        stops.extend(
            axes.into_iter()
                .filter(|u| *u > from + near && *u < to - near),
        );
        stops.push(to - m / 2.0);
        let mut lines = vec![stops[0]];
        for s in stops.windows(2) {
            // the bit a wall is longer at a corner does not count: end bays divide as the others
            let bay = s[1].min(len) - s[0].max(0.0);
            let n = (bay / c.every - 1e-6).ceil().max(1.0);
            lines.extend((1..=n as usize).map(|k| s[0] + (s[1] - s[0]) * k as f64 / n));
        }
        frame.extend(lines.iter().map(|u| [(u - m / 2.0, u + m / 2.0), (z0, z1)]));
        for l in lines.windows(2) {
            let u = (l[0] + m / 2.0, l[1] - m / 2.0);
            frame.push([u, (z0, z0 + m)]);
            frame.push([u, (z1 - m, z1)]);
            if split < z1 {
                frame.push([u, (split - m, split)]);
                head.push([u, (split, z1 - m)]);
            }
            let word = match c.panels.len() {
                0 => "glass",
                n => &c.panels[at % n],
            };
            at += 1;
            let rect = [u, (z0 + m, split - m)];
            match row.iter_mut().find(|r| r.0 == word) {
                Some(r) => r.1.push(rect),
                None => row.push((word, vec![rect])),
            }
        }
    }
    let part = |(pane, own): (bool, bool), rects: Vec<Rect>, material: &str| {
        let glass = pane && types.glass(material);
        let depth = match (pane, glass) {
            (false, _) => w.thickness,
            (_, true) => GLASS,
            _ => SPANDREL,
        };
        let cut = holes.iter().fold(rects, |rs, h| {
            rs.into_iter().flat_map(|r| without(r, *h)).collect()
        });
        let solids = cut
            .into_iter()
            .filter(|r| r[0].1 > r[0].0 && r[1].1 > r[1].0);
        Part {
            pane,
            glass,
            own,
            material: material.to_string(),
            look: None,
            solids: solids
                .map(|[u, z]| Prism {
                    profile: flat(&w.line, depth.min(w.thickness), u.0, u.1),
                    z0: z.0,
                    z1: z.1,
                })
                .collect(),
            faces: Vec::new(),
            rakes: Vec::new(),
        }
    };
    let mut out = vec![part((false, false), frame, "aluminium")];
    out.extend(row.into_iter().map(|(w, r)| part((true, true), r, w)));
    out.push(match &c.head {
        Some(word) => part((true, true), head, word),
        None => part((true, false), head, "aluminium"),
    });
    out.retain(|p| !p.solids.is_empty());
    out
}
