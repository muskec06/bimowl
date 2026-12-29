// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Sheets for the electrician: every light and socket has its sign and its circuit, no text lies on another.

use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::labels::text_box;
use bimowl_draw::set::{View, draw};
use bimowl_draw::{Drawing, Paper, Shape, power, svg};

fn villa(language: &str) -> Project {
    let root = env!("CARGO_MANIFEST_DIR");
    let file = format!("{root}/../../examples/villa/main.bimowl");
    let mut p = load_sources(&file, &FsLoader).project.expect("resolves");
    p.language = language.into();
    p
}

fn words(d: &Drawing) -> Vec<&str> {
    let all = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(_, _, t) => Some(t.as_str()),
        _ => None,
    });
    all.collect()
}

/// Texts that lie on another one.
fn on_another(d: &Drawing) -> Vec<String> {
    let n = svg::scale(d);
    let all = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(c, h, t) => Some((t, text_box(*c, *h, t, n))),
        _ => None,
    });
    let all: Vec<_> = all.collect();
    let mut out = Vec::new();
    for (i, a) in all.iter().enumerate() {
        let under = all[i + 1..].iter().filter(|b| a.1.meets(&b.1));
        out.extend(under.map(|b| format!("{} on {}", a.0, b.0)));
    }
    out
}

#[test]
fn a_plan_names_the_circuit_of_every_light_and_socket() {
    for language in ["", "tr"] {
        let p = villa(language);
        let g = bimowl_geom::build(&p);
        assert_eq!(power::levels(&p, &g), ["L00", "L01"]);
        let f = bimowl_power::circuits(&p, &g);
        for level in ["L00", "L01"] {
            let d = draw(&p, &g, &View::Power(level), &Paper::default()).expect("a sheet");
            assert_eq!(on_another(&d), Vec::<String>::new());
            let said = words(&d);
            for c in f.boards.iter().flat_map(|b| &b.circuits) {
                let here = |i: &usize| p.elements[f.points[*i].room].level == level;
                let points = c.points.iter().filter(|i| here(i)).count();
                let names = said.iter().filter(|t| **t == c.name).count();
                // switches say it as well
                assert!(names >= points, "{level} {}: {names} of {points}", c.name);
            }
            assert!(d.prims.iter().any(|x| x.layer == "E-LITE-SWCH"));
            assert!(power::told(&p, &g, level).len() <= 15);
        }
        assert!(draw(&p, &g, &View::Power("RF"), &Paper::default()).is_none());
    }
}

#[test]
fn a_board_is_a_diagram_of_one_line() {
    let p = villa("");
    let g = bimowl_geom::build(&p);
    let all = power::boards(&p, &g, &Paper::default());
    assert_eq!(all.len(), 1);
    let (name, d) = &all[0];
    assert_eq!((name.as_str(), d.free), ("boards", true));
    assert_eq!(on_another(d), Vec::<String>::new());
    let said = words(d);
    let f = bimowl_power::circuits(&p, &g);
    for c in &f.boards[0].circuits {
        assert_eq!(said.iter().filter(|t| **t == c.name).count(), 1);
    }
    assert!(said.contains(&"hob: kitchen"), "{said:?}");
    let metres = said.iter().filter(|t| t.contains(" m of cable, farthest "));
    assert_eq!(metres.count(), f.boards[0].circuits.len());
}
