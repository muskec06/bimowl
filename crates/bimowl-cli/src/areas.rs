// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl heat --areas`: what who makes a certificate of energy asks of a building, as far as the model says
//! it, and what is left to tell (docs/HEAT.md).

use crate::load;
use bimowl_core::model::{Kind, Layer, Project};
use bimowl_heat::{Areas, From, Part, Stuff, areas, assumed, envelope, known, u};
use bimowl_homes::{homes, nets};
use std::collections::BTreeSet;
use std::process::ExitCode;

/// One entry, as a row of the table: `what` of `name`, `looks` where it looks or a number of its own.
struct Entry {
    what: &'static str,
    name: String,
    looks: String,
    value: String,
    unit: &'static str,
    from: &'static str,
}

/// What no model of bimowl says.
const NEVER: &str = "the plot (ada, parsel) and its address, the year of the permit, boiler and fuel, hot water, cooling, \
panels and heat pumps, cold bridges, shade of neighbours and trees";

fn layers(p: &Project, part: Part, name: &str) -> Vec<Layer> {
    let (own, material, thickness) = match part.kind() {
        Kind::Wall => match p.types.wall.get(name) {
            Some(t) => (&t.layers, &t.material, t.thickness),
            None => return Vec::new(),
        },
        Kind::Slab => match p.types.slab.get(name) {
            Some(t) => (&t.layers, &t.material, t.thickness),
            None => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    match own.is_empty() {
        false => own.clone(),
        true => vec![Layer {
            material: material.clone(),
            thickness,
            count: 1,
            fill: None,
            studs: None,
        }],
    }
}

/// The types of the envelope, each once.
fn types(a: &Areas) -> Vec<(Part, &str)> {
    let all: BTreeSet<(Part, &str)> = a
        .sides
        .iter()
        .map(|s| (s.part, s.type_name.as_str()))
        .collect();
    all.into_iter().collect()
}

fn lets(p: &Project, part: Part, name: &str) -> (f64, &'static str) {
    match p.types.passes.get(&(part.kind(), name.to_string())) {
        Some(g) => (*g, "its type"),
        None => (assumed::PASSES, "assumed"),
    }
}

fn entries(p: &Project, a: &Areas, homes: usize) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut row = |what, name: &str, looks: &str, value: String, unit, from| {
        out.push(Entry {
            what,
            name: name.to_string(),
            looks: looks.to_string(),
            value,
            unit,
            from,
        });
    };
    if let Some(x) = &p.site.place {
        row(
            "place",
            "latitude",
            "",
            format!("{}", x.latitude),
            "degrees",
            "site",
        );
        row(
            "place",
            "longitude",
            "",
            format!("{}", x.longitude),
            "degrees",
            "site",
        );
        row(
            "place",
            "north",
            "",
            format!("{}", x.north),
            "degrees",
            "site",
        );
    }
    if let Some(z) = p.site.climate {
        row("place", "climate", "", format!("{z}"), "", "site");
    }
    row("building", "homes", "", homes.to_string(), "", "rooms");
    row(
        "building",
        "heated area",
        "",
        format!("{:.2}", a.heated),
        "m2",
        "between walls",
    );
    row(
        "building",
        "heated volume",
        "",
        format!("{:.2}", a.volume),
        "m3",
        "over all",
    );
    row(
        "building",
        "envelope",
        "",
        format!("{:.2}", a.envelope()),
        "m2",
        "outer faces",
    );
    for (l, h) in &a.storeys {
        row("storey", l, "", format!("{:.3}", h / 1000.0), "m", "levels");
    }
    for s in &a.sides {
        let name = format!("{} {}", s.part.name(), s.type_name);
        row(
            "area",
            &name,
            s.looks,
            format!("{:.2}", s.area),
            "m2",
            "outer faces",
        );
        if s.glass > 0.0 {
            row(
                "glass",
                &name,
                s.looks,
                format!("{:.2}", s.glass),
                "m2",
                "panes",
            );
        }
    }
    for (part, t) in types(a) {
        let name = format!("{} {t}", part.name());
        match u(p, part, t) {
            Ok((v, from)) => {
                let from = match from {
                    From::Own => "its type",
                    From::Layers => "layers",
                    From::Usual => "usual",
                };
                row("U", &name, "", format!("{v:.3}"), "W/m2K", from);
            }
            Err(_) => row("U", &name, "", String::new(), "W/m2K", "not known"),
        }
        if a.sides
            .iter()
            .any(|s| s.part == part && s.type_name == t && s.glass > 0.0)
        {
            let (g, from) = lets(p, part, t);
            row("g", &name, "", format!("{g}"), "", from);
        }
        for (i, l) in layers(p, part, t).iter().enumerate() {
            let word = l.fill.as_deref().unwrap_or(&l.material);
            let name = format!("{name}: {word}");
            let at = (i + 1).to_string();
            row(
                "layer",
                &name,
                &at,
                format!("{}", l.total()),
                "mm",
                "from outside or above",
            );
            match known(p, word) {
                Some(Stuff::Conducts(v)) => {
                    row(
                        "conducts",
                        &name,
                        &at,
                        format!("{v}"),
                        "W/mK",
                        "`conducts` or usual",
                    );
                }
                Some(Stuff::Resists(r)) => {
                    row("resists", &name, &at, format!("{r}"), "m2K/W", "usual")
                }
                None => row("conducts", &name, &at, String::new(), "W/mK", "not known"),
            }
        }
    }
    out
}

/// What the model could say and does not.
fn lacks(p: &Project, a: &Areas) -> Vec<String> {
    let mut out = Vec::new();
    if p.site.place.is_none() {
        out.push("where it stands: site latitude 39.93 longitude 32.85 zone 3".to_string());
    }
    if p.site.climate.is_none() {
        out.push("the climate zone: site climate 3".into());
    }
    let all = types(a);
    let glass = |x: &&(Part, &str)| {
        a.sides
            .iter()
            .any(|s| (s.part, s.type_name.as_str()) == **x && s.glass > 0.0)
    };
    let names = |v: Vec<&(Part, &str)>| {
        let v: BTreeSet<String> = v
            .iter()
            .map(|x| format!("{} {}", x.0.name(), x.1))
            .collect();
        v.into_iter().collect::<Vec<_>>().join(", ")
    };
    let no_u = |x: &&(Part, &str)| !matches!(u(p, x.0, x.1), Ok((_, From::Own | From::Layers)));
    let without = names(all.iter().filter(no_u).collect());
    if !without.is_empty() {
        out.push(format!(
            "the U-value of {without}: `u 1.1` on the type, as its maker says"
        ));
    }
    let no_g = |x: &&(Part, &str)| lets(p, x.0, x.1).1 == "assumed";
    let without = names(all.iter().filter(glass).filter(no_g).collect());
    if !without.is_empty() {
        out.push(format!(
            "how much sun the glass of {without} lets in: `g 0.55` on the type"
        ));
    }
    out
}

pub fn run(path: &str, as_json: bool, to: Option<&str>) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let t = bimowl_qto::takeoff(p, &g);
    let net = nets(p, &g, None);
    let of = |i: usize| net.get(&i).copied().unwrap_or(0.0);
    let a = areas(p, &g, &t, &envelope(p, &g), of);
    if a.heated <= 0.0 {
        eprintln!(
            "bimowl heat: no room to heat\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    }
    let homes = homes(p, &g).len();
    let all = entries(p, &a, homes);
    if let Some(to) = to {
        let mut text = String::from("entry,of,looks,value,unit,from\n");
        for e in &all {
            text += &format!(
                "{},{},{},{},{},{}\n",
                e.what, e.name, e.looks, e.value, e.unit, e.from
            );
        }
        if let Err(e) = std::fs::write(to, text) {
            eprintln!("bimowl heat: cannot write {to}: {e}");
            return ExitCode::from(2);
        }
        println!("{to}: {} entries", all.len());
        return ExitCode::SUCCESS;
    }
    if as_json {
        let one = |e: &Entry| {
            let value = if e.value.is_empty() { "null" } else { &e.value };
            format!(
                "{{\"entry\":\"{}\",\"of\":\"{}\",\"looks\":\"{}\",\"value\":{value},\"unit\":\"{}\",\"from\":\"{}\"}}",
                e.what, e.name, e.looks, e.unit, e.from
            )
        };
        println!("[{}]", all.iter().map(one).collect::<Vec<_>>().join(","));
        return ExitCode::SUCCESS;
    }
    println!(
        "{}: what a certificate of energy asks, as far as the model says it; no certificate",
        p.name
    );
    let heights: BTreeSet<String> = a
        .storeys
        .iter()
        .map(|s| format!("{:.2}", s.1 / 1000.0))
        .collect();
    println!(
        "  storeys with heated rooms: {}, {} m high; homes: {homes}",
        a.storeys.len(),
        heights.into_iter().collect::<Vec<_>>().join(", ")
    );
    println!(
        "  heated: {:.1} m2 between walls, about {:.0} m3 over all",
        a.heated, a.volume
    );
    println!(
        "  envelope: {:.1} m2, {:.2} for each m3 over all (A/V)",
        a.envelope(),
        a.envelope() / a.volume.max(1e-9)
    );
    println!(
        "  {:<18}{:<12}{:>6}{:>10}{:>10}{:>9}{:>7}",
        "", "type", "looks", "m2", "glass m2", "U W/m2K", "g"
    );
    for s in &a.sides {
        let v = match u(p, s.part, &s.type_name) {
            Ok((v, _)) => format!("{v:.2}"),
            Err(_) => "?".into(),
        };
        let (glass, g) = match s.glass > 0.0 {
            true => (
                format!("{:.1}", s.glass),
                format!("{}", lets(p, s.part, &s.type_name).0),
            ),
            false => Default::default(),
        };
        let line = format!(
            "  {:<18}{:<12}{:>6}{:>10.1}{glass:>10}{v:>9}{g:>7}",
            s.part.name(),
            s.type_name,
            s.looks,
            s.area
        );
        println!("{}", line.trim_end());
    }
    let lacks = lacks(p, &a);
    if !lacks.is_empty() {
        println!("  the model could say, and does not:");
        for l in lacks {
            println!("    {l}");
        }
    }
    println!("  not in a model: {NEVER}");
    println!("note: --csv areas.csv has each entry with where it comes from, layers too");
    ExitCode::SUCCESS
}
