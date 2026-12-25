// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl homes`: the homes of a building, their types, areas and sides (docs/LANGUAGE.md, Homes).

use crate::load;
use bimowl_core::json::Json;
use bimowl_core::model::{ElementData, Kind, Project};
use bimowl_draw::catalogue::Extra;
use bimowl_draw::colour::{By, home_svg};
use bimowl_geom::Geometry;
use bimowl_homes::{Group, Home, Size, groups, homes, in_net, measure, same};
use std::process::ExitCode;

/// `type A`, or the names: `flat-1, flat-3`.
fn title(x: &Group) -> String {
    if let Some(k) = x.kind {
        return format!("type {k}");
    }
    let mut v: Vec<&str> = Vec::new();
    for (h, _) in &x.all {
        if !v.contains(&h.name.as_str()) {
            v.push(&h.name);
        }
    }
    match v.len() {
        0..=6 => v.join(", "),
        n => format!("{} and {} more", v[..4].join(", "), n - 4),
    }
}

/// Every home with its size.
pub(crate) fn sized(p: &Project, g: &Geometry) -> Vec<(Home, Size)> {
    let all = homes(p, g);
    let sizes = measure(p, g, &all);
    all.into_iter().zip(sizes).collect()
}

/// `9.8`, or `9.8..12.1`.
fn range(v: impl Iterator<Item = f64>) -> String {
    let (lo, hi) = v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    match format!("{lo:.1}") == format!("{hi:.1}") {
        true => format!("{lo:.1}"),
        false => format!("{lo:.1}..{hi:.1}"),
    }
}

fn sides(s: &Size) -> String {
    let v: Vec<&str> = s.sides.iter().map(|x| x.0).collect();
    v.join("+")
}

fn usage(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

/// `L01..L05`, `L01..L03, L05`.
fn storeys(p: &Project, all: &[(&Home, &Size)]) -> String {
    let mut v: Vec<&str> = Vec::new();
    for l in &p.levels {
        if all.iter().any(|(h, _)| h.levels.contains(&l.name)) {
            v.push(&l.name);
        }
    }
    p.level_ranges(&v)
}

fn csv(p: &Project, homes: &[Home], sizes: &[Size]) -> String {
    let mut out = String::from("home,levels,type,rooms,net_m2,gross_m2,balcony_m2,sides\n");
    for (h, s) in homes.iter().zip(sizes) {
        out += &format!(
            "{},{},{},{},{:.2},{:.2},{:.2},{}\n",
            h.name,
            p.level_ranges(&h.levels.iter().map(String::as_str).collect::<Vec<_>>()),
            h.kind.as_deref().unwrap_or(""),
            h.mix.map_or(String::new(), |_| h.plan()),
            s.net,
            s.gross,
            s.open,
            sides(s)
        );
    }
    out
}

fn quoted(s: &str) -> String {
    Json::str(s).to_string()
}

fn json(p: &Project, homes: &[Home], sizes: &[Size], floor: f64) -> String {
    let list = |v: Vec<String>| v.join(",");
    let one = |(h, s): (&Home, &Size)| {
        let rooms = h.rooms.iter().zip(&s.rooms).map(|(i, a)| {
            format!(
                "{{\"id\":{},\"use\":{},\"net_m2\":{a:.2},\"in_net\":{}}}",
                quoted(p.elements[*i].id().as_str()),
                quoted(usage(p, *i)),
                in_net(p, *i)
            )
        });
        let sides = s.sides.iter().map(|x| format!("\"{}\":{:.1}", x.0, x.1));
        format!(
            "{{\"id\":{},\"levels\":[{}],\"type\":{},\"rooms\":{},\"net_m2\":{:.2},\"gross_m2\":{:.2},\"balcony_m2\":{:.2},\"glass_m2\":{{{}}},\"spaces\":[{}]}}",
            quoted(&h.id()),
            list(h.levels.iter().map(|l| quoted(l)).collect()),
            h.kind.as_ref().map_or("null".into(), |k| quoted(k)),
            h.mix.map_or("null".into(), |_| quoted(&h.plan())),
            s.net,
            s.gross,
            s.open,
            list(sides.collect()),
            list(rooms.collect())
        )
    };
    let all = homes.iter().zip(sizes).map(one).collect();
    format!("{{\"homes\":[{}],\"floor_m2\":{floor:.2}}}", list(all))
}

pub(crate) fn run(path: &str, as_json: bool, to: Option<&str>) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let all = homes(p, &g);
    let sizes = measure(p, &g, &all);
    if let Some(to) = to {
        if let Err(e) = std::fs::write(to, csv(p, &all, &sizes)) {
            println!("bimowl homes: cannot write {to}: {e}");
            return ExitCode::from(1);
        }
        println!("wrote {to}: {} homes", all.len());
        return ExitCode::SUCCESS;
    }
    let floor = bimowl_qto::summary::summary(p, &g, &bimowl_qto::takeoff(p, &g)).gross;
    if as_json {
        println!("{}", json(p, &all, &sizes, floor));
        return ExitCode::SUCCESS;
    }
    if all.is_empty() {
        println!(
            "homes: none\n  hint: a home is rooms with one name before the dot, a living room among them: space living within … as flat-1.living"
        );
        return ExitCode::SUCCESS;
    }
    let sum = |f: fn(&Size) -> f64| sizes.iter().map(f).sum::<f64>();
    let (net, gross) = (sum(|s| s.net), sum(|s| s.gross));
    println!(
        "homes: {} on {}; net {net:.1} m2, gross {gross:.1} ({:.0} % net), balconies {:.1}{}",
        all.len(),
        storeys(p, &all.iter().zip(&sizes).collect::<Vec<_>>()),
        net / gross.max(0.1) * 100.0,
        sum(|s| s.open),
        // slabs that end at the axes are smaller than the house
        match gross < floor {
            true => format!(
                "; {:.0} % of the {floor:.0} m2 of floor",
                gross / floor * 100.0
            ),
            false => String::new(),
        }
    );
    for x in groups(p, &g, &all, &sizes) {
        let of = |f: fn(&Size) -> f64| range(x.all.iter().map(|h| f(h.1)));
        let (first, size) = x.all[0];
        let mut looks: Vec<String> = x.all.iter().map(|h| sides(h.1)).collect();
        looks.sort();
        looks.dedup();
        looks.retain(|s| !s.is_empty());
        let mirrored = x.all.iter().skip(1);
        let mirrored = mirrored.filter(|h| same(p, &g, x.all[0], **h) == Ok(true));
        let mirrored = match (first.mix, mirrored.count()) {
            (None, _) | (_, 0) => String::new(),
            (_, n) => format!(", {n} mirrored"),
        };
        println!(
            "{} {}: {} on {}{mirrored}; net {}, gross {}, balcony {}{}",
            title(&x),
            first.plan(),
            x.all.len(),
            storeys(p, &x.all),
            of(|s| s.net),
            of(|s| s.gross),
            of(|s| s.open),
            match looks.is_empty() {
                true => String::new(),
                false => format!("; looks {}", looks.join(" or ")),
            }
        );
        if first.mix.is_some() {
            let rooms = first.rooms.iter().zip(&size.rooms);
            let rooms: Vec<String> = rooms
                .map(|(i, a)| {
                    let aside = if in_net(p, *i) { "" } else { " (not in net)" };
                    format!("{} {a:.1}{aside}", usage(p, *i))
                })
                .collect();
            println!("  {}", rooms.join(", "));
        }
    }
    let mut mix: Vec<(String, usize)> = Vec::new();
    for h in &all {
        let k = match h.mix {
            Some(_) => h.plan(),
            None => "not divided".into(),
        };
        match mix.iter_mut().find(|m| m.0 == k) {
            Some(m) => m.1 += 1,
            None => mix.push((k, 1)),
        }
    }
    mix.sort();
    let mix = mix.iter().map(|(k, n)| {
        let part = *n as f64 / all.len() as f64 * 100.0;
        format!("{k} {n} ({part:.0} %)")
    });
    println!("mix: {}", mix.collect::<Vec<_>>().join(", "));
    ExitCode::SUCCESS
}

/// `draw --home flat-1`: the sales plan of a home, a sheet for each of its levels.
pub(crate) fn drawn(path: &str, flags: [Option<&str>; 4], pages: crate::Pages) -> ExitCode {
    match sales(path, flags, pages) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl draw: {e}");
            ExitCode::from(1)
        }
    }
}

/// The homes a name can mean: `flat-1`, `L02/flat-1`.
fn called<'a>(all: &'a [(Home, Size)], name: &str) -> Result<&'a (Home, Size), String> {
    let is = |h: &Home| {
        let on = |l: &String| format!("{l}/{}", h.name) == name;
        h.name == name || h.id() == name || h.levels.iter().any(on)
    };
    let found: Vec<&(Home, Size)> = all.iter().filter(|x| is(&x.0)).collect();
    let list = |v: &mut dyn Iterator<Item = String>| {
        let v: Vec<String> = v.collect();
        match v.len() {
            0..=8 => v.join(", "),
            n => format!("{} and {} more", v[..6].join(", "), n - 6),
        }
    };
    match found[..] {
        [one] => Ok(one),
        [] if all.is_empty() => Err(
            "no homes in this model\n  hint: name rooms by their home: space living within … as flat-1.living"
                .into(),
        ),
        [] => {
            let known = list(&mut all.iter().map(|x| x.0.id()));
            Err(format!("no home \"{name}\"\n  hint: homes: {known}"))
        }
        _ => {
            let known = list(&mut found.iter().map(|x| x.0.id()));
            Err(format!("{name} is on several levels\n  hint: one of {known}"))
        }
    }
}

/// Floors as they are finished, if anybody said so for one of the rooms.
pub(crate) fn usual(p: &Project, home: &Home) -> By {
    let finished = |i: &usize| {
        let f = p.types.finishes.get(usage(p, *i));
        f.is_some_and(|f| f.floor.is_some())
    };
    match home.rooms.iter().any(finished) {
        true => By::Finish,
        false => By::Use,
    }
}

/// The text of the mark of the office.
pub(crate) fn logo(p: &Project, path: &str) -> Result<Option<String>, String> {
    let Some(file) = p.office.as_ref().and_then(|o| o.logo.as_ref()) else {
        return Ok(None);
    };
    let at = std::path::Path::new(path);
    let dir = match at.is_dir() {
        true => at,
        false => at.parent().unwrap_or(at),
    };
    let text = std::fs::read_to_string(dir.join(file));
    text.map(Some).map_err(|e| format!("logo {file}: {e}"))
}

/// The kind and the bytes of a picture that a sheet can take as it is.
pub(crate) fn read_picture(file: &str) -> Result<(&'static str, Vec<u8>), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    if bimowl_pdf::picture::picture(&bytes).is_none() {
        return Err(format!(
            "{file}: not a JPEG or a PNG of 8 bit without transparency\n  hint: save it as JPEG"
        ));
    }
    let kind = match bytes.starts_with(&[0xff, 0xd8]) {
        true => "image/jpeg",
        false => "image/png",
    };
    Ok((kind, bytes))
}

/// `bimowl catalogue`: a cover, a page for each type of home, a table of all.
pub(crate) fn catalogue(path: &str, flags: [Option<&str>; 4]) -> ExitCode {
    match book(path, flags) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl catalogue: {e}");
            ExitCode::from(1)
        }
    }
}

fn book(path: &str, [palette, by, cover, out]: [Option<&str>; 4]) -> Result<(), String> {
    let pal = crate::palette(palette)?;
    let asked = by.map(|b| crate::colours_by(Some(b))).transpose()?;
    if asked == Some(By::Home) {
        return Err("a page shows one home\n  hint: --by use or --by finish".into());
    }
    let Some((p, g)) = crate::load_ok(path, false) else {
        return Err("the model has errors".into());
    };
    let logo = logo(&p, path)?;
    let picture = match cover {
        Some(file) => read_picture(file)
            .map_err(|e| format!("cover {e}; bimowl shots {path} lists the views to render; without --cover the building is drawn"))?,
        None => {
            // the building as it stands: what is in the ground stays there
            let mut seen = g.clone();
            for (e, it) in p.elements.iter().zip(&mut seen.items) {
                if e.kind() == Kind::Footing {
                    *it = bimowl_geom::Item::empty(e.id(), e.kind());
                }
            }
            let drawn = bimowl_glb::svg::write_geometry(&p, &seen, None, false);
            ("image/svg+xml", drawn.svg.into_bytes())
        }
    };
    let extra = Extra {
        logo: logo.as_deref(),
        cover: (picture.0, &picture.1),
        by: &|h| asked.unwrap_or_else(|| usual(&p, h)),
    };
    let sheets = bimowl_draw::catalogue::catalogue(&p, &g, &pal, &extra);
    if sheets.is_empty() {
        return Err(
            "no homes in this model\n  hint: name rooms by their home: space living within … as flat-1.living"
                .into(),
        );
    }
    let stem = crate::default_out(path, "svg");
    let stem = format!("{}-catalogue", stem.trim_end_matches(".svg"));
    // a folder: a drawing for each page
    if let Some(dir) = out.filter(|o| !o.ends_with(".pdf")) {
        let name = std::path::Path::new(&stem).file_name();
        let name = name.map_or("catalogue".into(), |s| s.to_string_lossy());
        for (k, (page, svg)) in sheets.iter().enumerate() {
            let file = format!(
                "{}/{name}-{:02}-{page}.svg",
                dir.trim_end_matches('/'),
                k + 1
            );
            if !crate::write_out(&file, svg.as_bytes()) {
                return Err(format!("{file} not written"));
            }
        }
        println!(
            "wrote {} pages to {dir}: {name}-01-cover.svg …",
            sheets.len()
        );
        return Ok(());
    }
    let sheets = sheets.into_iter().map(|x| x.1).collect();
    crate::Pages(Some(sheets)).write(out, &stem, &p.name)
}

fn sales(
    path: &str,
    [home, palette, by, out]: [Option<&str>; 4],
    mut pages: crate::Pages,
) -> Result<(), String> {
    let pal = crate::palette(palette)?;
    let asked = by.map(|b| crate::colours_by(Some(b))).transpose()?;
    if asked == Some(By::Home) {
        return Err(
            "--by home is for a whole floor\n  hint: --level L00 --colour warm --by home".into(),
        );
    }
    let Some((p, g)) = crate::load_ok(path, false) else {
        return Err("the model has errors".into());
    };
    let all = sized(&p, &g);
    let name = home.filter(|h| !h.starts_with('-')).unwrap_or_default();
    let one = called(&all, name)?;
    let usual = usual(&p, &one.0);
    let logo = logo(&p, path)?;
    let by = asked.unwrap_or(usual);
    let sheets = home_svg(&p, &g, (&one.0, &one.1), &pal, by, logo.as_deref());
    let stem = crate::default_out(path, "svg");
    let stem = stem.trim_end_matches(".svg");
    let many = sheets.len() > 1;
    for (level, svg) in sheets {
        let Some(svg) = pages.keep(svg) else {
            continue;
        };
        let file = match (out, many) {
            (Some(o), false) => o.to_string(),
            (Some(o), true) => format!("{}-{level}.svg", o.trim_end_matches(".svg")),
            (None, _) => format!("{stem}-{level}-{}.svg", one.0.name),
        };
        if !crate::write_out(&file, svg.as_bytes()) {
            return Err(format!("{file} not written"));
        }
        println!(
            "wrote {file}: {} palette {}, {} bytes",
            one.0.id(),
            pal.name,
            svg.len()
        );
    }
    let name = format!("{stem}-{}", one.0.id().replace('/', "-"));
    pages.write(out, &name, &p.name)
}
