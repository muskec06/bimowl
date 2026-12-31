// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::model::Sound;
use bimowl_core::resolve::{MemLoader, load};

const FLATS: &str = include_str!("../../../tests/fixtures/sound/main.bimowl");

fn model(src: &str) -> Project {
    let (p, d) = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src.to_string())].into()),
    );
    p.unwrap_or_else(|| panic!("{d:?}"))
}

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

/// 8 m² of 50 dB with 2 m² of 30 dB in it: 8e-5 + 2e-3 of 10 m² pass, 36.8 dB.
#[test]
fn parts_add_up_by_what_they_let_through() {
    assert!((through([(8.0, 50.0), (2.0, 30.0)].into_iter()) - 36.82).abs() < 0.01);
    assert!((through([(3.0, 41.0), (9.0, 41.0)].into_iter()) - 41.0).abs() < 1e-9);
    // 31 m³ behind 10 m²: as much as the wall itself
    assert!((level(50.0, 10.0, 31.0) - 50.0).abs() < 1e-9);
}

/// A wall of 5.77 x 3 m with a door of 0.9 x 2.1 m, worked out by hand.
#[test]
#[allow(clippy::disallowed_methods)] // against the library, not our own
fn a_wall_with_its_door_from_room_to_room() {
    let p = model(FLATS);
    let g = bimowl_geom::build(&p);
    let all = pairs(&p, &g, &bimowl_qto::takeoff(&p, &g));
    assert_eq!(all.len(), 2, "{all:?}");
    let ids = |x: &Pair| x.rooms.map(|r| p.elements[r].id().to_string());
    // the stair is the smaller one, 5.77 x 2.8 m of floor between the walls and 2.8 m high
    assert_eq!(ids(&all[0]), ["L00/space/flat-1.living", "L00/space/stair"]);
    let door = 0.9 * 2.1;
    let wall = all[0].area() - door;
    let volume = all[0].volume;
    assert!((all[0].area() - 5.77 * 3.0).abs() < 0.01, "{wall}");
    assert!((volume - 5.77 * 2.8 * 2.8).abs() < 0.02, "{volume}");
    let ten = |x: f64| 10f64.powf(x);
    let r = -10.0 * ((wall * ten(-5.4) + door * ten(-3.2)) / (wall + door)).log10();
    let d = r - 10.0 * (3.1 * (wall + door) / all[0].volume).log10();
    assert!((all[0].dnt(None).unwrap() - d).abs() < 1e-6, "{d}");
    let (part, share) = all[0].weakest().unwrap();
    assert!(part.type_name == "D90" && share > 0.9 && share < 1.0);
    // the door says C, and so does the wall
    assert!(all[0].dnt(Some("C")).unwrap() < d - 1.5);
    // without a door the wall alone
    assert!((all[1].r(None).unwrap() - 54.0).abs() < 1e-9);
}

/// An opening leaves nothing to tell, a type that says nothing too.
#[test]
fn open_rooms_and_silent_types_are_not_reckoned() {
    let of = |src: &str| {
        let p = model(src);
        let g = bimowl_geom::build(&p);
        pairs(&p, &g, &bimowl_qto::takeoff(&p, &g))
    };
    let open = of(&FLATS.replace(
        "door D90 on B between 1 and 2 as d1",
        "opening on B between 1 and 2 size 900x2100 sill 0",
    ));
    assert!(open[0].open.is_some() && open[0].dnt(None).is_none() && open[1].dnt(None).is_some());
    let silent = of(&FLATS.replace("sound Rw 32 C -2", ""));
    assert!(
        silent[0].open.is_none() && silent[0].dnt(None).is_none() && silent[0].weakest().is_none()
    );
}
