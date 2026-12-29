// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Riser diagrams say what `bimowl heat --pipes` says.

use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, load_sources};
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

fn same(p: &Project, sums: &BTreeMap<(String, String), (f64, f64)>) {
    let g = bimowl_geom::build(p);
    let mut real: BTreeMap<(String, String), f64> = BTreeMap::new();
    let nets = bimowl_pipes::nets(p, &g);
    for n in nets.iter().chain(&bimowl_pipes::water(p, &g)) {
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
    same(&p, &sums);
    // every radiator with its own watts, not with those of the ones behind it
    let watts: f64 = texts(&all[0].1)
        .iter()
        .filter_map(|t| t.strip_suffix(" W"))
        .map(|t| t.parse::<f64>().unwrap())
        .sum();
    let nets = bimowl_pipes::nets(&p, &g);
    assert_eq!(watts, nets[0].watts);
}

/// Forty storeys on two sheets: those alike are drawn once.
#[test]
fn a_tower_of_flats() {
    let p = load("tests/fixtures/flats-40");
    let g = bimowl_geom::build(&p);
    let all = risers::sheets(&p, &g, &Paper::default());
    let mut sums = BTreeMap::new();
    let mut levels = 0.0;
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
    same(&p, &sums);
}

#[test]
fn no_pipes_no_diagram() {
    let p = load("examples/school");
    let g = bimowl_geom::build(&p);
    assert!(risers::sheets(&p, &g, &Paper::default()).is_empty());
}
