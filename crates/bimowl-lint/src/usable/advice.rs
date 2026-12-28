// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where a piece that is in the way would do: the nearest place by a wall that all checks of the
//! room pass, in the words of a `furnish` line.

use super::{Mm, Trial};
use bimowl_core::model::{ElementData, Kind, Look, Piece, PiecePlace, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_geom::furniture::{Frame, wall};

/// Steps along a wall and off it (mm).
const STEP: Mm = 100.0;
/// Places looked at closely for one piece.
const TRIES: usize = 400;
/// What it costs to go to another wall, as a way (mm).
const OTHER_WALL: Mm = 1500.0;

/// A piece by its number, and where it would do.
pub(super) type Advice = Vec<(usize, String)>;

fn ends(side: Look) -> [Look; 2] {
    match side {
        Look::North | Look::South => [Look::West, Look::East],
        Look::East | Look::West => [Look::South, Look::North],
    }
}

fn middle(f: &Frame) -> Point2 {
    f.at(0.0, f.depth / 2.0)
}

fn words(x: &Piece) -> String {
    let mut s = x.piece_type.clone();
    if let PiecePlace::On { side, from } = &x.place {
        s += &format!(" on {}", side.name());
        if let Some((end, d)) = from {
            s += &format!(" from {} {d:.0}", end.name());
        }
    }
    if let Some(g) = x.gap {
        s += &format!(" gap {g:.0}");
    }
    s
}

/// `told`: pieces the warnings of this room name. Empty unless moving some of them clears the
/// whole room.
pub(super) fn advice(p: &Project, g: &Geometry, room: usize, told: &[usize]) -> Advice {
    let e = &p.elements[room];
    let own = p.elements.iter().enumerate().filter_map(|(i, x)| {
        let ElementData::Piece(y) = &x.data else {
            return None;
        };
        (x.level == e.level && y.room == e.name).then(|| (i, x.name.clone(), y.clone()))
    });
    let own: Vec<(usize, String, Piece)> = own.collect();
    let mut all: Vec<(String, Piece)> = own.iter().map(|x| (x.1.clone(), x.2.clone())).collect();
    // what goes by another piece moves with that one
    let root = |i: usize| {
        let mut k = own.iter().position(|x| x.0 == i)?;
        while let Some(of) = own[k].2.place.of() {
            k = own[..k].iter().position(|x| x.1 == of)?;
        }
        Some(k)
    };
    let mut roots: Vec<usize> = Vec::new();
    for k in told.iter().filter_map(|i| root(*i)) {
        if !roots.contains(&k) {
            roots.push(k);
        }
    }
    // what hangs on pipes is moved last
    let fixed = |k: &usize| {
        let t = p.types.piece(&own[*k].2.piece_type);
        t.is_some_and(|t| t.fitted() || t.sanitary())
    };
    roots.sort_by_key(fixed);
    let mut t = Trial::new(p, g, room);
    let ring = t.clear();
    let Some(mut left) = t.wrong(&all) else {
        return Advice::new();
    };
    let mut out = Advice::new();
    for k in roots {
        if left == 0 {
            break;
        }
        let Some((place, now)) = better(&mut t, &ring, &all, k, left) else {
            continue;
        };
        all[k].1 = place;
        left = now;
        out.push((own[k].0, words(&all[k].1)));
    }
    if left > 0 {
        out.clear();
    }
    out
}

/// The nearest place for piece `k` that leaves nothing wrong, or the least.
fn better(
    t: &mut Trial,
    ring: &[Point2],
    all: &[(String, Piece)],
    k: usize,
    left: usize,
) -> Option<(Piece, usize)> {
    let was = &all[k].1;
    let side = match &was.place {
        PiecePlace::On { side, .. } => Some(*side),
        PiecePlace::Centre { .. } => None,
        _ => return None,
    };
    let kind = t.piece_type(&was.piece_type)?;
    let here = middle(&t.put(all)?.get(k)?.0);
    let mut places: Vec<(Mm, Piece)> = Vec::new();
    for s in Look::ALL {
        let Some((_, _, long)) = wall(ring, s) else {
            continue;
        };
        let mut gaps = vec![was.gap];
        if kind.table() {
            gaps.push(None);
            gaps.extend((4..=25).map(|n| Some(f64::from(n) * STEP)));
        }
        let steps = ((long - kind.width) / STEP).floor().max(-1.0) as i64;
        let from = match &was.place {
            PiecePlace::On {
                side: a,
                from: Some((end, _)),
            } if *a == s => *end,
            _ => ends(s)[0],
        };
        for d in 0..=steps {
            for gap in &gaps {
                let mut x = was.clone();
                x.gap = *gap;
                x.place = PiecePlace::On {
                    side: s,
                    from: Some((from, d as f64 * STEP)),
                };
                let mut tried = all.to_vec();
                tried[k].1 = x.clone();
                let Some(f) = t.put(&tried).map(|v| v[k].0) else {
                    continue;
                };
                let m = middle(&f);
                let far = (m.x - here.x).abs() + (m.y - here.y).abs();
                let wall = if side == Some(s) { 0.0 } else { OTHER_WALL };
                places.push((far + wall, x));
            }
        }
    }
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<(Piece, usize)> = None;
    let mut tried = all.to_vec();
    for (_, x) in places.into_iter().take(TRIES) {
        tried[k].1 = x.clone();
        let Some(n) = t.wrong(&tried) else {
            continue;
        };
        if t.dark(k) {
            continue;
        }
        if n < best.as_ref().map_or(left, |b| b.1) {
            best = Some((x, n));
            if n == 0 {
                break;
            }
        }
    }
    best
}

/// The pieces a warning names, by their ids.
pub(super) fn named(p: &Project, of: usize, msg: &str) -> Vec<usize> {
    let level = &p.elements[of].level;
    let words: Vec<&str> = msg.split(' ').map(|w| w.trim_end_matches(':')).collect();
    let here = p.numbered_on(level).filter(|x| x.1.kind() == Kind::Piece);
    let mut v: Vec<usize> = here
        .filter(|x| words.contains(&x.1.id().to_string().as_str()))
        .map(|x| x.0)
        .collect();
    if p.elements[of].kind() == Kind::Piece && !v.contains(&of) {
        v.push(of);
    }
    v
}
