// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::model::Sound;
use bimowl_core::resolve::{MemLoader, load};

const FLATS: &str = include_str!("../../../tests/fixtures/sound/main.bimowl");

fn told(src: &str) -> Vec<String> {
    let (p, d) = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src.to_string())].into()),
    );
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let at = vec![("m.bimowl".into(), 1, 1); p.elements.len()];
    let g = bimowl_geom::build(&p);
    warnings(&p, &g, &at)
        .into_iter()
        .map(|d| d.message)
        .collect()
}

/// By what a part lies between, with C and Ctr as its test says them.
#[test]
fn types_are_judged_where_they_stand() {
    let said = told(FLATS);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with(
        "wall EW between outside and living has Rw 50 and says no Ctr, dB of the part alone (min Rw 45 with Ctr): "
    ), "{said:?}");
    assert_eq!(
        said[1],
        "door D90 between home and stairwell has Rw 32, dB of the part alone (min Rw 34 (x)): L00/door/d1 (L00/space/flat-1.living | L00/space/stair)"
    );
    // 54 dB, 53 with C, 49 with Ctr
    for (rule, faulty) in [
        ("Rw 54", false),
        ("Rw 53 with C", false),
        ("Rw 54 with C", true),
        ("Rw 50 with Ctr", true),
    ] {
        let src = FLATS.replace(
            "rule wall sound min Rw 52 with C",
            &format!("rule wall sound min {rule}"),
        );
        assert_eq!(
            told(&src).iter().any(|m| m.contains("wall W20")),
            faulty,
            "{rule}"
        );
    }
}

#[test]
fn a_type_without_a_test_is_told() {
    let said = told(&FLATS.replace(" sound Rw 54 C -1 Ctr -5 by \"a test\"", ""));
    assert!(
        said[0].starts_with("wall W20 between home and others says no sound"),
        "{said:?}"
    );
}

/// What other programs write; a number alone or one measured in a building is not guessed at.
#[test]
fn properties_of_an_ifc_are_read() {
    let read = |t| Sound::read(t).map(|x| x.to_string());
    for t in [
        "Rw 52 C -2 Ctr -6",
        "Rw 52 (-2;-6) dB",
        "Rw (C;Ctr) = 52 (-2; -6) dB",
        "Rw=52dB (-2,-6)",
    ] {
        assert_eq!(read(t).as_deref(), Some("Rw 52 C -2 Ctr -6"), "{t}");
    }
    assert_eq!(read("Rw 55 Ln,w 76").as_deref(), Some("Rw 55 Lnw 76"));
    for t in ["52 dB", "R'w 52", "DnT,w 52", "STC 50", "", "Rw", "Rw 520"] {
        assert_eq!(read(t), None, "{t}");
    }
}
