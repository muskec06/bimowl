// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What room.py needs to know of a room to show its furniture softer than the blocks of the model,
//! and to put small things on it that belong to the picture only.

use crate::{list, text};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::shots::Camera;
use bimowl_geom::{Geometry, Profile, furniture};
use std::collections::BTreeSet;

/// Words of a style that room.py makes things of.
const MADE: [&str; 5] = ["clay", "cushion", "accent", "throw", "pottery"];
/// Pieces farther from the camera than this stay plain (mm).
const NEAR: Mm = 15_000.0;

fn metres(v: impl IntoIterator<Item = Mm>) -> String {
    list(v.into_iter().map(|v| v / 1000.0))
}

/// The part of the job about the room the camera of a still is in; `bare`: nothing on the
/// furniture that the model does not have.
pub(crate) fn room(p: &Project, g: &Geometry, c: &Camera, bare: bool) -> String {
    let mut pieces = Vec::new();
    for (i, f) in furniture::frames(p, &g.items) {
        let (e, it) = (&p.elements[i], &g.items[i]);
        let t = e.type_name().and_then(|n| p.types.piece(n));
        let (Ok(f), Some(t), ElementData::Piece(_)) = (f, t, &e.data) else {
            continue;
        };
        let z = p.level(&e.level).map_or(0.0, |l| l.elevation);
        // a product is shown as it is
        if e.type_name()
            .is_some_and(|n| crate::products::file(p, n).is_some())
        {
            continue;
        }
        let far = (f.back.x - c.eye[0]).hypotenuse(f.back.y - c.eye[1]) > NEAR;
        if far || c.eye[2] < z || c.eye[2] > z + 10_000.0 {
            continue;
        }
        // blocks along the axes of the piece
        let mut soft = BTreeSet::new();
        let mut blocks = Vec::new();
        for (part, s) in it
            .parts
            .iter()
            .flat_map(|x| x.solids.iter().map(move |s| (x, s)))
        {
            let ring = match &s.profile {
                Profile::Polygon { outer, .. } => outer.clone(),
                Profile::Circle { center: q, radius } => {
                    let r = f.right();
                    let at = |a: Mm, b: Mm| {
                        Point2::new(
                            q.x + (r.x * a + f.front.x * b) * radius,
                            q.y + (r.y * a + f.front.y * b) * radius,
                        )
                    };
                    vec![at(-1.0, 0.0), at(1.0, 0.0), at(0.0, -1.0), at(0.0, 1.0)]
                }
            };
            let (mut x, mut y) = ((Mm::MAX, Mm::MIN), (Mm::MAX, Mm::MIN));
            for q in &ring {
                let d = Point2::new(q.x - f.back.x, q.y - f.back.y);
                let u = d.x * f.right().x + d.y * f.right().y;
                let v = d.x * f.front.x + d.y * f.front.y;
                x = (x.0.min(u), x.1.max(u));
                y = (y.0.min(v), y.1.max(v));
            }
            // the GLB names them the same way
            let name = it.shown(part);
            let look = p.types.finish(name);
            if look.texture.is_none() && look.metal == 0.0 && look.rough > 0.35 {
                soft.insert(text(name));
            }
            let size = metres([x.0, x.1, y.0, y.1, s.z0 - z, s.z1 - z]);
            blocks.push(format!("[{},{}", text(name), &size[1..]));
        }
        let front = list([f.front.x, f.front.y]);
        pieces.push(format!(
            "{{\"name\":{},\"shape\":\"{}\",\"at\":{},\"front\":{front},\"size\":{},\
             \"soft\":[{}],\"blocks\":[{}]}}",
            text(it.id.as_str()),
            t.shape,
            metres([f.back.x, f.back.y, z]),
            metres([f.width, f.depth, t.height]),
            soft.into_iter().collect::<Vec<_>>().join(","),
            blocks.join(",")
        ));
    }
    let (mut boards, mut tiles) = (BTreeSet::new(), BTreeSet::new());
    for f in p.types.finishes.values().chain(p.types.rooms.values()) {
        if let Some(m) = &f.floor
            && p.types.finish(m).texture == Some("wood")
        {
            boards.insert(text(m));
        }
        for m in [&f.floor, &f.walls].into_iter().flatten() {
            if m.contains("tile") {
                tiles.insert(text(m));
            }
        }
    }
    // looks of the style for what room.py makes itself; the GLB may not have them
    let wear = p
        .types
        .style
        .iter()
        .filter(|(w, _)| MADE.contains(&w.as_str()));
    let wear = wear.map(|(w, look)| {
        let f = p.types.finish(look);
        let c = f.colour.map(|c| f64::from(c) / 255.0);
        let v = list(c.into_iter().chain([f.rough, f.metal]));
        format!("{}:[{},{}", text(w), text(look), &v[1..])
    });
    let wear: Vec<String> = wear.collect();
    let all = |s: BTreeSet<String>| s.into_iter().collect::<Vec<_>>().join(",");
    format!(
        "{{\"bare\":{bare},\"wear\":{{{}}},\"boards\":[{}],\"tiles\":[{}],\"pieces\":[{}]}}",
        wear.join(","),
        all(boards),
        all(tiles),
        pieces.join(",")
    )
}
