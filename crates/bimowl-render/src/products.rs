// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Products of real makers in a picture: the user's own file in place of the plain piece.

use crate::{list, text};
use bimowl_core::model::{ElementData, Mm, Product, Project};
use bimowl_geom::{Item, furniture};
use std::path::Path;

/// The file of a piece, if it can be shown.
pub(crate) fn file(p: &Project, piece: &str) -> Option<String> {
    let model = p.types.products.get(piece)?.model.as_deref()?;
    // Blender runs in a folder of its own
    let whole = std::fs::canonicalize(Path::new(model)).ok()?;
    whole
        .is_file()
        .then(|| whole.to_string_lossy().into_owned())
}

/// What render.py reads: every file once, with the pieces it stands for.
pub(crate) fn products(p: &Project) -> String {
    let shown = |x: &(&String, &Product)| file(p, x.0).is_some();
    if !p.types.products.iter().any(|x| shown(&x)) {
        return String::new();
    }
    let items: Vec<Item> = bimowl_geom::build(p).items;
    let frames = furniture::frames(p, &items);
    let mut out = Vec::new();
    for (name, x) in p.types.products.iter().filter(shown) {
        let (Some(file), Some(t)) = (file(p, name), p.types.piece(name)) else {
            continue;
        };
        let at = frames.iter().filter_map(|(i, f)| {
            let (it, f) = (&items[*i], f.as_ref().ok()?);
            let ElementData::Piece(e) = &p.elements[*i].data else {
                return None;
            };
            // the whole of it as a box
            let body = it.solids.first().filter(|_| e.piece_type == *name)?;
            let metres = |v: [Mm; 3]| list(v.map(|v| v / 1000.0));
            Some(format!(
                "{{\"name\":{},\"at\":{},\"front\":{}}}",
                text(it.id.as_str()),
                metres([f.back.x, f.back.y, body.z0]),
                list([f.front.x, f.front.y])
            ))
        });
        let at: Vec<String> = at.collect();
        if !at.is_empty() {
            out.push(format!(
                "{{\"file\":{},\"turn\":{},\"scale\":{},\"top\":{},\"pieces\":[{}]}}",
                text(&file),
                x.turn,
                x.scale,
                // a basin hangs on its wall
                if t.shape == "basin" {
                    t.height / 1000.0
                } else {
                    0.0
                },
                at.join(",")
            ));
        }
    }
    out.join(",")
}
