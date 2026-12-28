// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl board`: the sheets that `board` lines of a model ask for.

use crate::homes::{logo, offer, read_picture, sized, usual};
use bimowl_core::model::{Board, OnBoard, Project};
use bimowl_draw::board::{Shown, floor, home, lines};
use bimowl_draw::colour::{By, Palette, called_in};
use bimowl_draw::offer::Offer;
use bimowl_geom::Geometry;
use bimowl_homes::{Home, Size};
use std::process::ExitCode;

pub(crate) fn run(
    path: &str,
    name: Option<&str>,
    flags: [Option<&str>; 4],
    more: (bool, Option<&str>),
) -> ExitCode {
    match boards(path, name, flags, more) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl board: {e}");
            ExitCode::from(1)
        }
    }
}

fn boards(
    path: &str,
    name: Option<&str>,
    [palette, by, pictures, out]: [Option<&str>; 4],
    more: (bool, Option<&str>),
) -> Result<(), String> {
    let pal = crate::palette(palette)?;
    let by = by.map(|b| crate::colours_by(Some(b))).transpose()?;
    let Some((p, g, loaded)) = crate::load::load_all(path, false) else {
        return Err("the model has errors".into());
    };
    let names: Vec<&str> = p.boards.iter().map(|b| b.name.as_str()).collect();
    if names.is_empty() {
        return Err(
            "the model has no board\n  hint: board sales modern A1: shot street, plan L00, figures"
                .into(),
        );
    }
    let asked: Vec<&Board> = (p.boards.iter())
        .filter(|b| name.is_none_or(|n| n == b.name))
        .collect();
    if asked.is_empty() {
        let hint = names.join(", ");
        let name = name.unwrap_or_default();
        return Err(format!("no board \"{name}\"\n  hint: boards: {hint}"));
    }
    let logo = logo(&p, path)?;
    let homes = sized(&p, &g);
    let offer = offer(&p, &g, &homes, more)?;
    let mut facts = facts(&p, &g, path, &loaded.origins, &homes);
    let every: Vec<usize> = (0..homes.len()).collect();
    facts.extend(offer.price(&every).map(|v| (called_in(&p, "@price"), v)));
    let stem = crate::default_out(path, "svg");
    let stem = stem.trim_end_matches(".svg");
    for b in &asked {
        let mut shown = Vec::new();
        for x in &b.shows {
            // the first shot is the large picture, whose place may be wider than the shot
            let large = !shown.iter().any(|s: &Shown| s.picture);
            shown.extend(one(
                &p,
                &g,
                x,
                (&pal, by),
                (pictures, large),
                (&homes, &offer),
            )?);
        }
        let figures = match b.shows.contains(&OnBoard::Figures) {
            true => &facts[..],
            false => &[],
        };
        let svg = bimowl_draw::board::board(&p, b, &pal, &shown, figures, logo.as_deref());
        let own = format!("{stem}-{}", b.name);
        // one file is named, several go into a folder
        let (pdf, file) = match out {
            Some(o) if asked.len() == 1 && one_file(o) => (o.ends_with(".pdf"), o.to_string()),
            Some(o) if one_file(o) => {
                return Err(format!(
                    "{} boards do not fit one file\n  hint: name one of {}, or give a folder",
                    asked.len(),
                    names.join(", ")
                ));
            }
            Some(dir) => {
                let own = std::path::Path::new(&own).file_name();
                let own = own.map_or("board".into(), |s| s.to_string_lossy());
                (false, format!("{}/{own}.svg", dir.trim_end_matches('/')))
            }
            None => (false, format!("{own}.svg")),
        };
        if pdf {
            crate::Pages(Some(vec![svg]), None).write(Some(&file), &own, &p.name)?;
            continue;
        }
        let Some(size) = crate::write_sheet(&file, &svg, bimowl_png::LONG) else {
            return Err(format!("{file} not written"));
        };
        println!(
            "wrote {file}: board {} {}, {} bytes",
            b.name,
            b.paper,
            bimowl_core::resolve::thousands(size)
        );
    }
    Ok(())
}

fn one_file(out: &str) -> bool {
    [".pdf", ".svg", ".png"].iter().any(|e| out.ends_with(e))
}

/// What stands for a word of the line.
fn one(
    p: &Project,
    g: &Geometry,
    x: &OnBoard,
    (pal, by): (&Palette, Option<By>),
    (pictures, large): (Option<&str>, bool),
    (all, offer): (&[(Home, Size)], &Offer),
) -> Result<Vec<Shown>, String> {
    let one = match x {
        OnBoard::Figures => None,
        OnBoard::Shot(name) => Some(shot(p, g, name, pictures, large)?),
        OnBoard::Plan(level) => floor(p, g, level, pal, by.unwrap_or(By::Use)),
        OnBoard::Home(name) => {
            let found = all.iter().enumerate().find(|h| h.1.0.name == *name);
            let Some((k, (h, size))) = found else {
                return Err(format!(
                    "{name} is no home\n  hint: bimowl homes lists them"
                ));
            };
            let by = by.unwrap_or_else(|| usual(p, h));
            return Ok(home(p, g, (h, size), pal, by, (None, &offer.line(p, k))));
        }
        OnBoard::Section(name) => bimowl_draw::section::section(p, g, name)
            .and_then(|d| lines(&d, pal, format!("{} {name}", called_in(p, "@section")))),
        OnBoard::View(look) => {
            let paper = format!("#{}", pal.sheet("paper"));
            bimowl_glb::svg::write_side(p, g, *look, &paper).map(|(seen, (w, h))| Shown {
                picture: false,
                kind: "image/svg+xml",
                bytes: seen.svg.into_bytes(),
                size: (w / 100.0, h / 100.0),
                scale: Some(100.0),
                caption: called_in(p, &format!("@{}", look.name())),
                below: String::new(),
                ground: true,
            })
        }
    };
    Ok(one.into_iter().collect())
}

/// The picture of a shot: the file somebody rendered, else what the camera sees, drawn.
fn shot(
    p: &Project,
    g: &Geometry,
    name: &str,
    pictures: Option<&str>,
    large: bool,
) -> Result<Shown, String> {
    let file = pictures.and_then(|dir| {
        // `street.jpg`, or as `render` names it, `bend-street.png`
        let mut all: Vec<_> = std::fs::read_dir(dir)
            .ok()?
            .filter_map(|f| Some(f.ok()?.path()))
            .filter(|f| {
                let is = |e: &str| f.extension().is_some_and(|x| x == e);
                let stem = f.file_stem().map(|s| s.to_string_lossy().into_owned());
                let own = |s: String| s == name || s.ends_with(&format!("-{name}"));
                (is("jpg") || is("jpeg") || is("png")) && stem.is_some_and(own)
            })
            .collect();
        all.sort();
        all.into_iter().next()
    });
    if let Some(f) = file {
        let (kind, bytes) = read_picture(&f.to_string_lossy())?;
        let size = bimowl_pdf::picture::picture(&bytes)
            .map_or((16.0, 9.0), |x| (f64::from(x.size.0), f64::from(x.size.1)));
        return Ok(Shown {
            picture: true,
            kind,
            bytes,
            size,
            scale: None,
            caption: name.to_string(),
            below: String::new(),
            ground: false,
        });
    }
    if let Some(dir) = pictures {
        println!("note: no {name}.jpg or {name}.png in {dir}: the shot is drawn");
    }
    let found = p.shots.iter().find(|s| s.name == name);
    let camera = found.and_then(|s| bimowl_geom::shots::camera(p, g, s));
    let mut camera = camera.ok_or_else(|| format!("shot {name} has nothing to look at"))?;
    let (w, h) = camera.size;
    if large {
        // more to the left and right at the same scale: a wide place takes that, instead of cutting roof and ground
        camera.size.0 = w * 2;
        camera.focal /= 2.0;
        camera.shift /= 2.0;
    }
    Ok(Shown {
        picture: true,
        kind: "image/svg+xml",
        bytes: bimowl_glb::svg::write_shot(p, g, &camera).svg.into_bytes(),
        size: (f64::from(w), f64::from(h)),
        scale: None,
        caption: name.to_string(),
        below: String::new(),
        ground: false,
    })
}

/// Key figures: those of `qto`, `homes` and `test`.
fn facts(
    p: &Project,
    g: &Geometry,
    path: &str,
    origins: &[(String, u32, u32)],
    homes: &[(Home, Size)],
) -> Vec<(String, String)> {
    let t = bimowl_qto::takeoff(p, g);
    let sum = bimowl_qto::summary::summary(p, g, &t);
    let whole = |v: f64| format!("{} m²", bimowl_core::resolve::thousands(v.round() as usize));
    // a roof is no storey
    let lived = |l: &&bimowl_core::model::Level| {
        let mut all = p.elements_on(&l.name);
        all.any(|e| e.kind() == bimowl_core::model::Kind::Space)
    };
    let storeys = p.levels.iter().filter(lived).count();
    let mut out = vec![
        ("@storeys", storeys.to_string()),
        ("@floors", whole(sum.gross)),
        ("@facade", whole(sum.facade)),
    ];
    if !homes.is_empty() {
        out.push(("@homes", homes.len().to_string()));
        let net = homes.iter().map(|h| h.1.net);
        let (a, b) = net.fold((f64::MAX, f64::MIN), |s, x| (s.0.min(x), s.1.max(x)));
        let net = match b - a < 0.5 {
            true => format!("{a:.0} m²"),
            false => format!("{a:.0} – {b:.0} m²"),
        };
        out.push(("@net", net));
    }
    if let Some((met, all)) = crate::brief_met(p, g, path, &t, origins, homes.to_vec()) {
        out.push(("@brief", format!("{met} / {all}")));
    }
    let named = out.into_iter().map(|(w, v)| (called_in(p, w), v));
    named.collect()
}
