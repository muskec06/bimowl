// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pictures of where the pipes are: the building seen through, its pipes and radiators in the colours
//! of the plans, no site and no sky.

use crate::{Quality, Scratch, blender, list, size, text, untitled};
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Project, Shot, Stand};
use bimowl_geom::{
    Geometry,
    shots::{Camera, camera},
};
use std::path::Path;

const SCRIPT: &str = include_str!("pipes.py");
/// How much is left of a face one looks at, and of one one looks along.
const GHOST: [f64; 2] = [0.012, 0.2];
/// No larger than this: light goes through every face of the building, which takes long.
const LARGE: f64 = 1600.0;
/// The least a pipe has from its middle, as a part of the width of the picture where the building is.
const THIN: f64 = 1.0 / 1100.0;

/// Pixels of such a picture.
pub fn pixels(c: &Camera, q: Quality) -> (u32, u32) {
    let (w, h) = size(c, q);
    let k = (LARGE / f64::from(w.max(h))).min(1.0);
    let part = |v: u32| (f64::from(v) * k).round().max(1.0) as u32;
    (part(w), part(h))
}

/// How thick a pipe has to be to be seen from there.
fn thin(p: &Project, g: &Geometry, c: &Camera) -> Mm {
    let floors = bimowl_pipes::parts(p, g);
    let ends = floors.iter().flat_map(|x| &x.lines).flatten();
    let (mut far, mut n) = (0.0, 0.0);
    for (at, _) in ends {
        far += (at.x - c.eye[0]).hypotenuse(at.y - c.eye[1]);
        n += 1.0;
    }
    far / f64::max(n, 1.0) * 36.0 / c.focal * THIN
}

/// Renders the pipes from where `shot` stands to the PNG `out`; the error is one line for the user.
pub fn render(
    p: &Project,
    g: &Geometry,
    shot: &Shot,
    q: Quality,
    program: &Path,
    out: &Path,
) -> Result<(), String> {
    if !matches!(shot.stand, Stand::Around { .. }) {
        return Err(format!(
            "shot \"{}\" stands in a room\n  hint: --services looks through the building from outside: shot street from sw",
            shot.name
        ));
    }
    if bimowl_pipes::parts(p, g).is_empty() && bimowl_air::parts(p, g).is_empty() {
        return Err(
            "nothing feeds radiators or taps\n  hint: `bimowl heat <file|dir> --pipes` says what is missing".into(),
        );
    }
    let c = camera(p, g, shot).ok_or("the model has nothing to look at")?;
    let tmp = Scratch::new("pipes")?;
    let glb = tmp.write(
        "model.glb",
        &bimowl_glb::services::write_thick(p, g, thin(p, g, &c)),
    )?;
    let png = tmp.name("shot.png");
    let looks = bimowl_glb::services::LOOKS.map(|(name, colour)| {
        let colour = list(colour.map(bimowl_glb::glb::linear));
        format!("{{\"name\":{},\"colour\":{colour}}}", text(name))
    });
    let (w, h) = pixels(&c, q);
    let (samples, noise) = match q {
        Quality::Full => (16, 0.05),
        _ => (8, 0.1),
    };
    let job = format!(
        "{{\"glb\":{},\"out\":{},\"size\":[{w},{h}],\"samples\":{samples},\"noise\":{noise},\"ghost\":{},\"pipes\":[{}],\
         \"camera\":{{\"eye\":{},\"forward\":{},\"up\":{},\"right\":{},\"focal\":{:.3},\"shift\":{:.6}}}}}",
        text(&glb),
        text(&png),
        list(GHOST),
        looks.join(","),
        list(c.eye.map(|v| v / 1000.0)),
        list(c.forward),
        list(c.up),
        list(c.right()),
        c.focal,
        c.shift,
    );
    let job = tmp.write("job.json", job.as_bytes())?;
    blender(program, &tmp.write("render.py", SCRIPT.as_bytes())?, &job)?;
    let made = std::fs::read(&png).map_err(|e| format!("Blender wrote no picture: {e}"))?;
    std::fs::write(out, untitled(&made)).map_err(|e| format!("cannot write {}: {e}", out.display()))
}
