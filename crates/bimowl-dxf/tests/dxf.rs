// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! DXF of the house ground floor: structure, determinism and one entity per primitive.
//! `DXF_OUT=dir` also writes the house and tower files for an external audit.

use bimowl_core::math::Exact;
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::{CUT, plan};

fn drawing(ex: &str, level: &str) -> bimowl_draw::Drawing {
    let root = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let p = load_sources(&format!("{root}/examples/{ex}/main.bimowl"), &FsLoader)
        .project
        .expect("example resolves");
    let g = bimowl_geom::build(&p);
    plan(&p, &g, level, CUT).expect("level exists")
}

/// Group-code pairs of a DXF text.
fn pairs(s: &str) -> Vec<(i32, &str)> {
    let l: Vec<&str> = s.lines().collect();
    l.chunks(2)
        .map(|c| {
            (
                c[0].trim().parse().unwrap(),
                c.get(1).copied().unwrap_or(""),
            )
        })
        .collect()
}

#[test]
fn house_ground_floor_dxf() {
    let d = drawing("house", "L00");
    let s = bimowl_dxf::dxf(&d, "examples/house/main.bimowl");
    assert_eq!(s, bimowl_dxf::dxf(&d, "examples/house/main.bimowl"));
    let p = pairs(&s);
    assert_eq!(p.last(), Some(&(0, "EOF")));
    // handles are unique
    let mut hs: Vec<&str> = p
        .iter()
        .filter(|(c, _)| *c == 5 || *c == 105)
        .map(|(_, v)| *v)
        .collect();
    let n = hs.len();
    hs.sort();
    hs.dedup();
    assert_eq!(hs.len(), n, "duplicate handles");
    // one model-space entity per primitive: count entities between ENTITIES and ENDSEC
    let a = p.iter().position(|x| *x == (2, "ENTITIES")).unwrap();
    let b = a + p[a..].iter().position(|x| *x == (0, "ENDSEC")).unwrap();
    let ents = p[a..b].iter().filter(|(c, _)| *c == 0).count();
    assert_eq!(ents, d.prims.len());
    let dims = p[a..b].iter().filter(|x| **x == (0, "DIMENSION")).count();
    assert!(dims > 10, "{dims} dimensions");
    // the 300 mm wall ends have no room for their text: moved, and marked as moved (D-078)
    assert!(p[a..b].contains(&(70, "161")) && p[a..b].contains(&(70, "33")));
    assert!(s.contains("\n  8\nA-WALL\n") && s.contains("\n1000\nL00/wall/1.A-C\n"));
    if let Some(dir) = std::env::var_os("DXF_OUT") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("house-L00.dxf"), &s).unwrap();
        let t = drawing("tower-30", "L05");
        std::fs::write(dir.join("tower-L05.dxf"), bimowl_dxf::dxf(&t, "tower")).unwrap();
    }
}

/// The AutoLISP file is made from the DXF; scripts/lisp-check.py runs it.
#[test]
fn house_ground_floor_lisp() {
    let d = drawing("house", "L00");
    let s = bimowl_dxf::lisp(&d, "examples/house/main.bimowl", "house \"ş\"");
    assert_eq!(
        s,
        bimowl_dxf::lisp(&d, "examples/house/main.bimowl", "house \"ş\"")
    );
    assert!(s.is_ascii());
    // a backslash and a quote inside a string are marked, or the reader takes them
    assert!(s.contains(r#"(setq bimowl:key "house \"\\U+015F\"")"#));
    let data = s.split_once("(setq bimowl:data '(").unwrap().1;
    let ents = data.lines().filter(|l| l.starts_with("  (\"")).count();
    assert_eq!(ents, bimowl_draw::trimmed(&d).prims.len());
    // points are lists of reals, and the height of a text is not part of its point
    assert!(data.contains(" 0.0)(40 . 175.0)(1 . \"F12\")"));
    assert!(!data.contains("vla-") && !data.contains("*D"));
}

/// An arched edge is one bulge, not a run of chords.
#[test]
fn arcs_are_bulges() {
    let s = bimowl_dxf::dxf(&drawing("../tests/fixtures/round", "L01"), "round");
    let of = |code| {
        let v = pairs(&s).into_iter().filter(move |x| x.0 == code);
        v.map(|x| x.1.parse::<f64>().unwrap()).collect::<Vec<_>>()
    };
    let bulges = of(42);
    // the plate: tan(t/4) = 2 * rise / chord; quarters: four of the hole, eight of the rail around it
    let near = |want: f64| {
        bulges
            .iter()
            .filter(|b| (b.abs() - want).abs() < 1e-3)
            .count()
    };
    assert_eq!(near(6000.0 / 21000.0), 1, "{bulges:?}");
    assert_eq!(
        near((std::f64::consts::PI / 8.0).tangent()),
        12,
        "{bulges:?}"
    );
}

#[test]
fn a_sheet_has_its_title_block_and_letters_of_other_languages() {
    use bimowl_draw::svg::{Stamp, title_block};
    let mut d = drawing("house", "L00");
    let plain = bimowl_dxf::dxf(&d, "house");
    d.language = "tr".into();
    let stamp = Stamp {
        number: "101".into(),
        words: vec![("client", "Ayşe".into())],
        clouds: vec![vec![(50.0, 50.0), (55.0, 50.0), (52.0, 55.0)]],
    };
    let marks = title_block(&d, "house", &stamp);
    let s = bimowl_dxf::stamped(&d, "house", &marks);
    assert!(s.is_ascii() && !plain.contains("A-ANNO-TTLB"));
    let on = pairs(&s)
        .iter()
        .filter(|x| **x == (8, "A-ANNO-TTLB"))
        .count();
    // the cloud is on a layer of its own
    assert_eq!(on, marks.len() - 1);
    let bulges = pairs(&s)
        .iter()
        .filter(|x| **x == (42, "-0.536675"))
        .count();
    assert_eq!(bulges, 3);
    assert!(s.contains("A-ANNO-REVS") && !plain.contains("A-ANNO-REVS"));
    for t in ["Ay\\U+015Fe", "i\\U+015Fveren", "101", "arial.ttf"] {
        assert!(s.lines().any(|l| l == t), "{t}");
    }
    assert!(plain.lines().any(|l| l == "txt"));
}
