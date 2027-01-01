// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A coloured plan as a picture: one level cut at the height of the plan, seen from straight above,
//! under the names, doors and legend of the drawn sheet (bimowl-draw).

use crate::{Quality, SCRIPT, Scratch, Things, blender, job, list, scene, text, things, untitled};
use bimowl_core::model::{Point2, Project};
use bimowl_draw::colour::{Mark, Picture};
use std::path::Path;

/// Runs after render.py, with the model loaded and no picture asked for.
const PLAN: &str = include_str!("plan.py");
/// A3 in mm.
const SHEET: (u32, u32) = (420, 297);

/// Pixels to a mm of paper.
fn sharp(q: Quality) -> u32 {
    match q {
        Quality::Full => 8,
        _ => 3,
    }
}

/// Pixels of the whole sheet.
pub fn size(q: Quality) -> (u32, u32) {
    (SHEET.0 * sharp(q), SHEET.1 * sharp(q))
}

/// `rrggbb` as linear light.
fn colour(hex: &str) -> String {
    let part = |i: usize| {
        let v = hex
            .get(i..i + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        bimowl_glb::glb::linear(v.unwrap_or(0))
    };
    list([0, 2, 4].map(part))
}

fn all(v: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", v.into_iter().collect::<Vec<_>>().join(","))
}

/// Metres from millimetres.
fn ring(r: &[Point2]) -> String {
    all(r.iter().map(|q| list([q.x / 1000.0, q.y / 1000.0])))
}

fn mark(m: &Mark) -> String {
    let points = |v: &[(f64, f64)]| all(v.iter().map(|(x, y)| list([*x, *y])));
    match m {
        Mark::Area {
            ring,
            colour: c,
            cover,
            edge,
        } => {
            let edge = edge.as_ref().map_or("null".to_string(), |(c, w)| {
                format!("{{\"colour\":{},\"width\":{w}}}", colour(c))
            });
            format!(
                "{{\"area\":{},\"colour\":{},\"cover\":{cover},\"edge\":{edge}}}",
                points(ring),
                colour(c)
            )
        }
        Mark::Line {
            points: v,
            colour: c,
            width,
        } => format!(
            "{{\"line\":{},\"colour\":{},\"width\":{width}}}",
            points(v),
            colour(c)
        ),
        Mark::Text {
            text: t,
            at,
            side,
            height,
            bold,
            turn,
            colour: c,
        } => format!(
            "{{\"text\":{},\"at\":{},\"side\":{side},\"height\":{height:.4},\"bold\":{bold},\"turn\":{turn},\"colour\":{}}}",
            text(t),
            list([at.0, at.1]),
            colour(c)
        ),
    }
}

/// What plan.py reads beside the job of render.py.
fn plan(x: &Picture, q: Quality, png: &str, sheet: Option<&str>, again: bool) -> String {
    let floors = x.floors.iter().map(|f| {
        let stuff = f.stuff.as_deref().map_or("null".into(), text);
        format!(
            "{{\"ring\":{},\"holes\":{},\"colour\":{},\"stuff\":{stuff},\"above\":{}}}",
            ring(&f.ring),
            all(f.holes.iter().map(|h| ring(h))),
            colour(&f.colour),
            f.above / 1000.0
        )
    });
    let tops =
        (x.tops.iter()).map(|(r, c)| format!("{{\"ring\":{},\"colour\":{}}}", ring(r), colour(c)));
    let (a, b) = x.corners;
    format!(
        "{{\"again\":{again},\"out\":{},\"sheet\":{},\"paper\":{},\"sharp\":{},\"size\":[{},{}],\"place\":{},\
         \"corners\":{},\"floor\":{},\"cut\":{},\"floors\":{},\"tops\":{},\"marks\":{}}}",
        text(png),
        sheet.map_or("null".into(), text),
        colour(&x.paper),
        sharp(q),
        SHEET.0,
        SHEET.1,
        list(x.place.map(f64::from)),
        list([a.x, a.y, b.x, b.y].map(|v| v / 1000.0)),
        x.floor / 1000.0,
        x.cut / 1000.0,
        all(floors),
        all(tops),
        all(x.marks.iter().map(mark))
    )
}

/// The level itself, without the names, and what stands where in it.
pub struct Seen {
    pub picture: Vec<u8>,
    pub things: Things,
}

/// Renders a level to `out`: the sheet as a PNG, or as an SVG with the picture in it when the name
/// ends in `.svg`. The error is one line for the user.
pub fn render(
    p: &Project,
    level: &str,
    x: &Picture,
    q: Quality,
    program: &Path,
    out: &Path,
) -> Result<(), String> {
    make(p, level, x, q, program, out, None, false).map(|_| ())
}

/// The same, and gives what [`again`] needs.
pub fn take(
    p: &Project,
    level: &str,
    x: &Picture,
    q: Quality,
    program: &Path,
    out: &Path,
) -> Result<Seen, String> {
    make(p, level, x, q, program, out, None, true)?.ok_or("Blender wrote no picture".into())
}

/// The sheet with another picture of the level under its names.
pub fn again(
    p: &Project,
    level: &str,
    x: &Picture,
    q: Quality,
    program: &Path,
    out: &Path,
    picture: &[u8],
) -> Result<(), String> {
    make(p, level, x, q, program, out, Some(picture), false).map(|_| ())
}

#[expect(clippy::too_many_arguments, reason = "the three above in one")]
fn make(
    p: &Project,
    level: &str,
    x: &Picture,
    q: Quality,
    program: &Path,
    out: &Path,
    given: Option<&[u8]>,
    keep: bool,
) -> Result<Option<Seen>, String> {
    let vector = out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let write = |b: &[u8]| {
        std::fs::write(out, b).map_err(|e| format!("cannot write {}: {e}", out.display()))
    };
    if let (true, Some(b)) = (vector, given) {
        write(x.svg(b).as_bytes())?;
        return Ok(None);
    }
    let tmp = Scratch::new("plan")?;
    let glb = tmp.write("model.glb", &bimowl_glb::glb::write(p, Some(level)))?;
    let (seen, whole) = (tmp.name("seen.png"), tmp.name("sheet.png"));
    if let Some(b) = given {
        tmp.write("seen.png", b)?;
    }
    let sheet = (!vector).then_some(whole.as_str());
    let base = job(p, &[], (1, 1), q, &glb, &scene(None, None, ""), &[]);
    let base = base.strip_suffix('}').unwrap_or(&base);
    let mut job = format!(
        "{base},\"plan\":{}}}",
        plan(x, q, &seen, sheet, given.is_some())
    );
    let map = tmp.name("things");
    if keep {
        job = things::ask(&job, &map, false);
    }
    let job = tmp.write("job.json", job.as_bytes())?;
    let script = format!("{SCRIPT}\n{PLAN}");
    blender(program, &tmp.write("plan.py", script.as_bytes())?, &job)?;
    let read = |f: &str| std::fs::read(f).map_err(|e| format!("Blender wrote no picture: {e}"));
    let picture = untitled(&read(&seen)?);
    match vector {
        true => write(x.svg(&picture).as_bytes())?,
        false => write(&untitled(&read(&whole)?))?,
    }
    Ok(match keep {
        true => Some(Seen {
            picture,
            things: Things::read(&read(&map)?)?,
        }),
        false => None,
    })
}
