// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of the heating shows what `heat --pipes` tells.

use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::{Shape, services};

#[test]
fn the_plan_is_as_long_as_the_pipes() {
    let at = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/villa/main.bimowl"
    );
    let p = load_sources(at, &FsLoader).project.expect("resolves");
    let g = bimowl_geom::build(&p);
    let net = &bimowl_pipes::nets(&p, &g)[0];
    assert!(net.lost.is_empty() && net.fed.len() == 13);
    for level in ["L00", "L01"] {
        let d = services(&p, &g, level).expect("has pipes");
        let long = |layer: &str| -> f64 {
            let of = d.prims.iter().filter(|x| x.layer == layer);
            of.filter_map(|x| match &x.shape {
                Shape::Line(a, b) => Some((a.x - b.x).abs() + (a.y - b.y).abs()),
                _ => None,
            })
            .sum()
        };
        // loops of warm floors too, and the way to them once
        let floors = bimowl_pipes::floors::floors(&p, &g);
        let under = bimowl_pipes::floors::parts(&p, &floors);
        let under = under
            .iter()
            .filter(|x| x.level == level)
            .flat_map(|x| &x.lines);
        let under: f64 = under
            .map(|[(a, _), (b, _)]| (a.x - b.x).abs() + (a.y - b.y).abs())
            .sum();
        let told: f64 = net.metres(Some(level)).values().sum::<f64>() + under / 1000.0;
        let drawn = (long("M-HOTW-SUPP") + long("M-HOTW-RETN")) / 1000.0;
        // flow is as much shorter in a corner as return is longer
        assert!(
            (drawn - told).abs() < 0.002 * told,
            "{level}: {drawn} {told}"
        );
        let says = |t: &str| {
            let mut all = d.prims.iter();
            all.any(|x| matches!(&x.shape, Shape::Text(_, _, s) if s.contains(t)))
        };
        assert!(says("16x2") && says("kW"));
    }
    assert!(services(&p, &g, "RF").is_none());
}

/// Water and waste are drawn as long as they lie; what goes up to a tap is a dot.
#[test]
fn water_and_waste_are_on_the_plan() {
    use bimowl_pipes::Medium;
    let at = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/villa/main.bimowl"
    );
    let p = load_sources(at, &FsLoader).project.expect("resolves");
    let g = bimowl_geom::build(&p);
    let all = bimowl_pipes::water(&p, &g);
    let d = services(&p, &g, "L01").expect("has pipes");
    for (medium, layer) in [
        (Medium::Cold, "P-DOMW-COLD"),
        (Medium::Hot, "P-DOMW-HOTW"),
        (Medium::Waste, "P-SANR-PIPE"),
    ] {
        let nets = all.iter().filter(|n| n.medium == medium);
        let levels = nets.flat_map(|n| n.levels.iter().filter(|l| l.level == "L01"));
        let legs = levels.flat_map(|l| l.branches.iter().flat_map(|b| &b.legs));
        let told: f64 = legs.map(|x| x.length()).sum();
        let of = d.prims.iter().filter(|x| x.layer == layer);
        let drawn: f64 = of
            .filter_map(|x| match &x.shape {
                Shape::Line(a, b) => Some((a.x - b.x).abs() + (a.y - b.y).abs()),
                _ => None,
            })
            .sum();
        assert!(
            told > 1000.0 && (drawn - told).abs() < 1.0,
            "{layer}: {drawn} {told}"
        );
    }
}
