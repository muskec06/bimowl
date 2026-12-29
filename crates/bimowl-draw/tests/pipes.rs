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
    assert!(net.lost.is_empty() && net.fed.len() == 14);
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
        let told: f64 = net.metres(Some(level)).values().sum();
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
