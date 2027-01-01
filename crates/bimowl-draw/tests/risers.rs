// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Riser diagrams say what `bimowl heat --pipes` says.

use bimowl_air::Sort;
use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};
use bimowl_draw::{Drawing, Paper, Shape, labels, risers};
use std::collections::BTreeMap;

fn load(model: &str) -> Project {
    let root = env!("CARGO_MANIFEST_DIR");
    let file = format!("{root}/../../{model}/main.bimowl");
    load_sources(&file, &FsLoader).project.expect("resolves")
}

fn texts(d: &Drawing) -> Vec<&str> {
    let all = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(_, _, t) => Some(t.as_str()),
        _ => None,
    });
    all.collect()
}

/// Metres by layer and size, as the pairs of texts at the pipes say, and how many there are.
fn told(d: &Drawing, times: f64, sums: &mut BTreeMap<(String, String), (f64, f64)>) {
    let pipes = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(_, _, t) if x.layer.starts_with("P-") || x.layer.starts_with("M-") => {
            Some((x.layer, t.as_str()))
        }
        _ => None,
    });
    let all: Vec<_> = pipes.collect();
    assert_eq!(all.len() % 2, 0);
    for w in all.chunks(2) {
        let m = w[1].1.strip_suffix(" m").expect("a length");
        let m: f64 = m.parse().expect("a number");
        let of = sums.entry((w[0].0.into(), w[0].1.into())).or_default();
        *of = (of.0 + times * m, of.1 + times);
    }
}

fn same(p: &Project, sums: &BTreeMap<(String, String), (f64, f64)>, but: &str) {
    let g = bimowl_geom::build(p);
    let mut real: BTreeMap<(String, String), f64> = BTreeMap::new();
    let (nets, water) = (bimowl_pipes::nets(p, &g), bimowl_pipes::water(p, &g));
    // stacks are told once, at their foot
    let all = nets.iter().chain(&water);
    for n in all.filter(|n| ![but, "stack"].contains(&n.medium.word())) {
        let layer = match n.medium.word() {
            "heating" => "M-HOTW-SUPP",
            "cold" => "P-DOMW-COLD",
            "hot" => "P-DOMW-HOTW",
            _ => "P-SANR-PIPE",
        };
        for (size, m) in n.metres(None) {
            let key = (layer.to_string(), n.medium.name(size));
            *real.entry(key).or_default() += m / n.medium.pipes();
        }
    }
    assert_eq!(
        sums.keys().collect::<Vec<_>>(),
        real.keys().collect::<Vec<_>>()
    );
    for (k, m) in &real {
        let (told, pieces) = sums[k];
        // each is rounded to 0.1 m
        assert!(
            (told - m).abs() <= 0.05 * pieces + 0.1,
            "{k:?}: {told} for {m}"
        );
    }
}

#[test]
fn the_villa_from_its_boiler_to_the_last_tap() {
    let p = load("examples/villa");
    let g = bimowl_geom::build(&p);
    let all = risers::sheets(&p, &g, &Paper::default());
    let names: Vec<&str> = all.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(names, ["heating", "water", "waste"]);
    let mut sums = BTreeMap::new();
    for (name, d) in &all {
        told(d, 1.0, &mut sums);
        assert_eq!(labels::collisions(d), Vec::<String>::new(), "{name}");
    }
    same(&p, &sums, "");
    for t in [
        "110x2.7 · 7.1 m · 8.2 DU",
        "110x2.7 · 6.7 m · 3.1 DU",
        "vent",
    ] {
        assert!(texts(&all[2].1).contains(&t), "{t}");
    }
    // every radiator with its own watts, not with those of the ones behind it
    let watts: f64 = texts(&all[0].1)
        .iter()
        .filter_map(|t| t.strip_suffix(" W"))
        .map(|t| t.parse::<f64>().unwrap())
        .sum();
    let nets = bimowl_pipes::nets(&p, &g);
    assert_eq!(watts, nets[0].watts);
}

/// flats-40 with stacks for waste: a shaft for each two homes, in the corner of a bath.
fn tower() -> Project {
    let mut src = include_str!("../../../tests/fixtures/flats-40/main.bimowl").to_string();
    for (n, at) in [
        (1, "C/2+(-450,-450) .. C/2+(-150,-150)"),
        (3, "G/2+(-450,-450) .. G/2+(-150,-150)"),
        (5, "C/3+(-450,150) .. C/3+(-150,450)"),
        (7, "G/3+(-450,150) .. G/3+(-150,450)"),
    ] {
        src += &format!("shaft wet-{n} within {at} levels B01..L39 for drain\n");
    }
    let of = MemLoader([("m.bimowl".to_string(), src)].into());
    load_sources("m.bimowl", &of).project.expect("resolves")
}

/// Forty storeys on two sheets: those alike are drawn once.
#[test]
fn a_tower_of_flats() {
    let p = tower();
    let g = bimowl_geom::build(&p);
    let all = risers::sheets(&p, &g, &Paper::default());
    let mut sums = BTreeMap::new();
    let mut levels = 0.0;
    let (waste, all): (Vec<_>, Vec<_>) = all.into_iter().partition(|s| s.0.starts_with("waste"));
    for (name, d) in &all {
        let of = |t: &&str| {
            let (a, b) = t.strip_prefix('L')?.split_once("..L")?;
            Some(b.parse::<f64>().ok()? - a.parse::<f64>().ok()? + 1.0)
        };
        let times: Vec<f64> = texts(d).iter().filter_map(of).collect();
        assert_eq!(times.len(), 1, "{name}");
        levels += times[0];
        told(d, times[0], &mut sums);
        assert_eq!(labels::collisions(d), Vec::<String>::new(), "{name}");
    }
    assert_eq!((all.len(), levels), (2, 39.0));
    same(&p, &sums, "waste");
    let waste: Vec<&Drawing> = waste.iter().map(|s| &s.1).collect();
    assert_eq!(waste.len(), 2);
    for d in waste {
        assert_eq!(labels::collisions(d), Vec::<String>::new());
        assert!(texts(d).contains(&"200x4.9 · 129.5 m · 366.6 DU"));
    }
}

#[test]
fn no_pipes_no_diagram() {
    let p = load("examples/school");
    let g = bimowl_geom::build(&p);
    assert!(risers::sheets(&p, &g, &Paper::default()).is_empty());
}

/// Sizes of pipes lie on no other text of a plan of services.
#[test]
fn sizes_of_pipes_lie_on_no_name() {
    for model in ["examples/villa", "evals/tasks/refit-pipes/start"] {
        let p = load(model);
        let g = bimowl_geom::build(&p);
        for l in &p.levels {
            let Some(d) = bimowl_draw::services(&p, &g, &l.name) else {
                continue;
            };
            let all = labels::collisions(&d);
            // a line names both texts, each with its layer or element
            let on = all.iter().filter(|c| c.matches('[').count() == 2);
            let own = ["P-DOMW", "P-SANR", "M-HOTW"];
            let on: Vec<_> = on.filter(|c| own.iter().any(|w| c.contains(w))).collect();
            assert!(on.is_empty(), "{model} {}: {on:?}", l.name);
        }
    }
}

/// The shafts for air of residential-6: one sheet, 60 m³/h more on every storey, each size once.
#[test]
fn extract_has_a_sheet_of_its_own() {
    let p = load("examples/residential-6");
    let g = bimowl_geom::build(&p);
    let all = risers::sheets(&p, &g, Paper::ALL.last().unwrap());
    let names: Vec<&str> = all.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(names, ["air"]);
    let t = texts(&all[0].1);
    let count = |what: &str| t.iter().filter(|x| **x == what).count();
    // two shafts; L04 and L05 are alike and drawn once, with what leaves the upper one
    assert_eq!(count("flat-1.bath 60 m3/h"), 4);
    assert_eq!(count("flat-3.bath 60 m3/h"), 4);
    assert_eq!(count("L04..L05"), 1);
    for (flow, size) in [("60", 1), ("120", 1), ("180", 1), ("300", 1), ("240", 0)] {
        assert_eq!(count(&format!("{flow} m3/h")), 2 * size, "{flow}: {t:?}");
    }
    // as long together as the parts are
    let long: f64 = bimowl_air::parts(&p, &g)
        .iter()
        .map(|x| x.length / 1000.0)
        .sum();
    let note = t.iter().find(|x| x.starts_with("extract air: ")).unwrap();
    let said = note.trim_start_matches("extract air: ").split("; ");
    let said: f64 = said
        .map(|x| x.split(' ').next().unwrap().parse::<f64>().unwrap())
        .sum();
    assert!((said - long).abs() < 0.2, "{said} {long}");
}

/// What a unit brings and what wcs give stand in one shaft: three columns, the unit at its own level, no arrow
/// over the roof for it, and its name beside what goes through it.
#[test]
fn supply_has_a_column_of_its_own() {
    let p = load("tests/fixtures/supply");
    let g = bimowl_geom::build(&p);
    let all = risers::sheets(&p, &g, Paper::ALL.last().unwrap());
    let (name, d) = &all[0];
    assert_eq!(name, "air");
    let t = texts(d);
    assert!(t.contains(&"plant.ahu 2074 m3/h"), "{t:?}");
    assert_eq!(t.iter().filter(|x| **x == "riser").count(), 3);
    let long = |sort: Sort| {
        let all = bimowl_air::parts(&p, &g).into_iter();
        all.filter(|x| x.sort == sort)
            .map(|x| x.length)
            .sum::<f64>()
            / 1000.0
    };
    for (word, sort) in [
        ("extract air: ", Sort::Extract),
        ("supply air: ", Sort::Supply),
        ("return air: ", Sort::Back),
    ] {
        let note = t.iter().find_map(|x| x.strip_prefix(word)).unwrap();
        let sum = note
            .split("; ")
            .map(|x| x.split(' ').next().unwrap().parse::<f64>().unwrap());
        let sum: f64 = sum.sum();
        assert!((sum - long(sort)).abs() < 0.4, "{word}{sum} {}", long(sort));
    }
    let on = |layer: &str| d.prims.iter().filter(|x| x.layer == layer).count();
    assert!(on("M-HVAC-SPLY") > 0 && on("M-HVAC-EXHS") > 0);
}
