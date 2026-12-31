// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{FsLoader, load_sources};

/// Every tap of the villa, all of its water and all metres of pipe are in the file; every pipe hangs on what is there.
#[test]
fn nothing_is_lost_on_the_way() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/villa/main.bimowl"
    );
    let p = load_sources(path, &FsLoader).project.unwrap();
    let g = bimowl_geom::build(&p);
    let all = bimowl_pipes::water(&p, &g);
    for medium in [Medium::Cold, Medium::Hot] {
        let own: Vec<&Net> = all.iter().filter(|n| n.medium == medium).collect();
        assert_eq!(own.len(), 1);
        let n = own[0];
        let net = graph(&p, n);
        let near = |a: f64, b: f64| assert!((a - b).abs() < 0.01 * b, "{a} {b}");
        near(net.nodes.iter().map(|x| x.takes).sum(), n.watts);
        let ours: f64 = n.metres(None).values().sum();
        near(net.pipes.iter().map(|x| x.mm / 1000.0).sum(), ours);
        let taps = net.nodes.iter().filter(|x| x.tap.is_some()).count();
        assert_eq!(taps, n.fed.len());
        // a tree: one pipe less than nodes
        assert_eq!((net.roots.len(), net.pipes.len()), (1, net.nodes.len() - 1));
        let (text, taps) = file(&p, &all, medium).unwrap();
        assert_eq!(taps, n.fed.len());
        assert!(text.contains("\n[RESERVOIRS]") && text.ends_with("[END]\n"));
    }
    assert!(file(&p, &all, Medium::Waste).is_none());
}
