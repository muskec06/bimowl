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
    let all = rooms(&p, &g, &bimowl_qto::takeoff(&p, &g)).0;
    assert_eq!(all.len(), 2, "{all:?}");
    let ids = |x: &Pair| x.rooms.map(|r| p.elements[r].id().to_string());
    // the home listens, not the smaller stair: 5.77 x 4.9 m of floor between the walls and 2.8 m high
    assert_eq!(ids(&all[0]), ["L00/space/stair", "L00/space/flat-1.living"]);
    let door = 0.9 * 2.1;
    let wall = all[0].area() - door;
    let volume = all[0].volume;
    assert!((all[0].area() - 5.77 * 3.0).abs() < 0.01, "{wall}");
    assert!((volume - 5.77 * 4.9 * 2.8).abs() < 0.02, "{volume}");
    let ten = |x: f64| 10f64.powf(x);
    let r = -10.0 * ((wall * ten(-5.4) + door * ten(-3.2)) / (wall + door)).log10();
    let d = r - 10.0 * (3.1 * (wall + door) / all[0].volume).log10();
    assert!((all[0].direct(None).unwrap() - d).abs() < 1e-6, "{d}");
    let (part, share) = all[0].weakest().unwrap();
    assert!(part.type_name == "D90" && share > 0.9 && share < 1.0);
    // the door says C, and so does the wall
    assert!(all[0].direct(Some("C")).unwrap() < d - 1.5);
    // without a door the wall alone
    assert!((all[1].r(None).unwrap() - 54.0).abs() < 1e-9);
}

/// An opening leaves nothing to tell, a type that says nothing too.
#[test]
fn open_rooms_and_silent_types_are_not_reckoned() {
    let of = |src: &str| {
        let p = model(src);
        let g = bimowl_geom::build(&p);
        rooms(&p, &g, &bimowl_qto::takeoff(&p, &g)).0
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

const BLOCK: (f64, f64) = (49.0, 238.0);
const FLOOR: (f64, f64) = (53.0, 345.0);

/// Examples 2.4.1 and 2.4.2 of RR-331 (2nd edition, 2016): 47 and 51 dB.
#[test]
fn ways_round_as_the_guide_has_them() {
    let edge = |length, meet, x| Edge {
        length,
        meet,
        sides: [Some(x), Some(x)],
    };
    let r = |own: (f64, f64), area: f64, edges: &[Edge]| {
        let all: f64 = edges.iter().map(|e| round(own, e)).sum();
        (
            level_of(all / area),
            level_of(all / area + crate::rooms::share(own.0)),
        )
    };
    // beside each other: floor and ceiling run through, block walls on both ends
    let (over, end) = (edge(5.0, Meet::Cross, FLOOR), edge(2.5, Meet::Tee, BLOCK));
    let (round, all) = r(BLOCK, 12.5, &[over, end, over, end]);
    assert!(
        (round - 52.0).abs() < 0.6 && (all - 47.0).abs() < 0.6,
        "{round} {all}"
    );
    // over each other
    let long = edge(5.0, Meet::Cross, BLOCK);
    let (tee, short) = (edge(4.0, Meet::Tee, BLOCK), edge(4.0, Meet::Cross, BLOCK));
    let (round, all) = r(FLOOR, 20.0, &[long, tee, long, short]);
    assert!(
        (round - 55.0).abs() < 0.6 && (all - 51.0).abs() < 0.6,
        "{round} {all}"
    );
}

fn level_of(share: f64) -> f64 {
    -10.0 * bimowl_core::math::Exact::decades(share)
}

/// Path by path, as the same two examples print them (whole dB).
#[test]
fn single_ways_as_the_guide_has_them() {
    let one = |own: (f64, f64), x: (f64, f64), meet, length: f64, area: f64| {
        let of = |sides| {
            round(
                own,
                &Edge {
                    length,
                    meet,
                    sides,
                },
            )
        };
        let (all, bent) = (of([Some(x), Some(x)]), of([Some(x), None]));
        [all - 2.0 * bent, bent].map(|v| level_of(v / area).round())
    };
    assert_eq!(one(BLOCK, FLOOR, Meet::Cross, 5.0, 12.5), [63.0, 64.0]);
    assert_eq!(one(BLOCK, BLOCK, Meet::Tee, 2.5, 12.5), [62.0, 62.0]);
    assert_eq!(one(FLOOR, BLOCK, Meet::Cross, 5.0, 20.0), [67.0, 66.0]);
    assert_eq!(one(FLOOR, BLOCK, Meet::Tee, 4.0, 20.0), [64.0, 64.0]);
    assert_eq!(one(FLOOR, BLOCK, Meet::Cross, 4.0, 20.0), [68.0, 67.0]);
}

const STACK: &str = r#"
building "Guide"
grid x A B C D E at 0 5190 10380 15570 20760
grid y 1 2 3 at 0 4190 8380
level L00 at 0 use low
level L01 at 2650 use mid
level L02 at 5300 use mid
level RF at 7950 use roof
type wall W thickness 190 material masonry density 1252.6 sound Rw 49
type slab S thickness 150 material concrete density 2300 sound Rw 53
template low
  slab S within A/1 .. E/3
  wall W along A, B, C, D, E
  wall W along 1, 2, 3
  space office within B/1 .. C/2 as one
  space office within C/1 .. D/2 as two
template mid
  slab S within A/1 .. E/3
  wall W along A, B, C, D, E
  wall W along 1, 2, 3
  space office within B/1 .. C/2 as one
  space office within C/1 .. D/2 as two
template roof
  slab S within A/1 .. E/3
"#;

/// The rooms of the guide as a model: 5 x 4 x 2.5 m, block walls and floors that run through.
#[test]
fn a_model_gives_what_its_edges_give() {
    let p = model(STACK);
    let g = bimowl_geom::build(&p);
    let all = rooms(&p, &g, &bimowl_qto::takeoff(&p, &g)).0;
    let find = |a: &str, b: &str| {
        let ids = |x: &Pair| x.rooms.map(|r| p.elements[r].id().to_string());
        let hit = |x: &&Pair| ids(x).contains(&a.to_string()) && ids(x).contains(&b.to_string());
        all.iter().find(hit).unwrap()
    };
    // 4 m of wall under and over which floors cross; a facade at one end, a wall that goes on at the other
    let x = find("L01/space/one", "L01/space/two");
    let side = |length, meet, x| Edge {
        length,
        meet,
        sides: [Some(x), Some(x)],
    };
    let edges = [
        side(4.0, Meet::Cross, FLOOR),
        side(4.0, Meet::Cross, FLOOR),
        side(2.5, Meet::Tee, BLOCK),
        side(2.5, Meet::Cross, BLOCK),
    ];
    let want: f64 = edges.iter().map(|e| round(BLOCK, e)).sum();
    assert!(
        (x.round[0] / want - 1.0).abs() < 0.07 && x.left.is_empty(),
        "{x:?} {want}"
    );
    // the floor between two: a facade along 5 m
    let x = find("L01/space/one", "L02/space/one");
    let edges = [
        side(5.0, Meet::Tee, BLOCK),
        side(5.0, Meet::Cross, BLOCK),
        side(4.0, Meet::Cross, BLOCK),
        side(4.0, Meet::Cross, BLOCK),
    ];
    let want: f64 = edges.iter().map(|e| round(FLOOR, e)).sum();
    assert!(
        (x.round[0] / want - 1.0).abs() < 0.07 && x.left.is_empty(),
        "{x:?} {want}"
    );
    // ways by light walls are named, not reckoned
    let p = model(&STACK.replace("material masonry density 1252.6", "material gypsum"));
    let g = bimowl_geom::build(&p);
    let all = rooms(&p, &g, &bimowl_qto::takeoff(&p, &g)).0;
    assert!(
        all.iter()
            .all(|x| x.left == ["wall W"] && x.round[0] == 0.0)
    );
}

/// What the corner keeps back, as the guide prints it to a tenth of a dB.
#[test]
fn corners_as_the_guide_has_them() {
    let k = |own: f64, x: f64, meet| {
        let of = |sides| {
            round(
                (0.0, own),
                &Edge {
                    length: 1.0,
                    meet,
                    sides,
                },
            )
        };
        let (all, bent) = (of([Some((0.0, x)); 2]), of([Some((0.0, x)), None]));
        [all - 2.0 * bent, bent].map(level_of)
    };
    let near = |a: [f64; 2], b: [f64; 2]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.06);
    let (block, floor) = (238.0, 345.0);
    assert!(near(k(block, floor, Meet::Cross), [6.1, 8.8]));
    assert!(near(k(floor, block, Meet::Cross), [11.6, 8.8]));
    assert!(near(k(block, block, Meet::Tee), [5.7, 5.7]));
    assert!(near(k(floor, block, Meet::Tee), [8.1, 5.8]));
    assert!(near(k(block, floor, Meet::Tee), [3.6, 5.8]));
}

/// The floor of 7.2.3 in the book of the brick makers: 70 dB bare, 29 dB for the screed, walls of
/// 203 kg/m2 on the mean, 43 dB below.
#[test]
fn steps_as_the_book_has_them() {
    assert!((by_walls(480.0, 203.0) - 2.0).abs() < 0.7);
    assert!((70.2 - 29.0 + by_walls(480.0, 203.0) - 43.2).abs() < 0.7);
    // corners of its table 4.1
    let of = |a, b| by_walls(a, b).round();
    assert_eq!(
        [
            of(500.0, 100.0),
            of(300.0, 100.0),
            of(150.0, 150.0),
            of(100.0, 150.0)
        ],
        [4.0, 3.0, 1.0, 0.0]
    );
    // a room of 31 m3 hears what the floor says
    assert!((heard(50.0, 31.25) - 50.0).abs() < 1e-9);
}

/// What lies on a floor is asked of the room above; of two only the better counts.
#[test]
fn a_covering_takes_steps_away() {
    let src = STACK.replace("sound Rw 53", "sound Rw 53 Lnw 75");
    let one = |src: &str| {
        let p = model(src);
        let g = bimowl_geom::build(&p);
        let (_, all) = rooms(&p, &g, &bimowl_qto::takeoff(&p, &g));
        let id = |i: usize| p.elements[i].id().to_string();
        let find = |s: &&Step| s.rooms.map(id) == ["L02/space/one", "L01/space/one"];
        all.iter().find(find).unwrap().clone()
    };
    let bare = one(&src);
    // block walls under the floor, 50 m3 of air
    let want = 75.0 + by_walls(345.0, 238.0) - 10.0 * bimowl_core::math::Exact::decades(1.6);
    assert!(
        (bare.level().unwrap() - want).abs() < 0.1 && bare.takes.is_none(),
        "{bare:?} {want}"
    );
    let less = |src: &str| (bare.level().unwrap() - one(src).level().unwrap()).round();
    let carpet = format!("{src}finish office floor carpet dLw 20\n");
    assert!(less(&carpet) == 20.0);
    let both = |n| carpet.replace("Lnw 75", &format!("Lnw 75 dLw {n}"));
    assert_eq!([less(&both(25)), less(&both(15))], [25.0, 20.0]);
    // only on one storey
    let there = format!("{carpet}finish office levels L02 floor tile\n");
    assert!(less(&there) == 0.0);
}

const BY: &str = r#"
building "Loud"
grid x A B C D at 0 5000 8000 13000
grid y 1 2 3 at 0 5000 9000
level L00 at 0 use low
level L01 at 3000 use low
level RF at 6000 use roof
type wall W thickness 200 material masonry
type slab S thickness 200 material concrete
shaft pipes within B/1+(100,2000) .. B/1+(900,3000) levels L00..RF for water, drain
template low
  slab S within A/1 .. D/3
  wall W along A, B, C, D from 1 to 3
  wall W along 1, 2, 3
  space bedroom within A/1 .. B/2 as flat-1.bedroom
  space corridor within B/1 .. C/2 as hall
  space living within C/1 .. D/2 as flat-2.living
  space living within A/2 .. B/3 as flat-1.living
  space bath within B/2 .. C/3 as flat-1.bath
  space bedroom within C/2 .. D/3 as flat-2.bedroom
template roof
  slab S within A/1 .. D/3
"#;

/// A riser at the wall of a bedroom, the bath of another home at that of the other; one's own is none.
#[test]
fn loud_rooms_by_quiet_ones() {
    let told = |src: &str| -> Vec<String> {
        let p = model(src);
        let at = vec![("m.bimowl".into(), 1, 1); p.elements.len()];
        let all = beside(&p, &bimowl_geom::build(&p), &at);
        all.into_iter().map(|d| d.message).collect()
    };
    assert_eq!(
        told(BY),
        [
            "loud by quiet: bath L00/space/flat-1.bath beside L00/space/flat-2.bedroom, wall W between (and 1 more bedroom)",
            "loud by quiet: riser pipes beside L00/space/flat-1.bedroom, wall W between (and 1 more bedroom)",
        ]
    );
    // a type that says its dB answers for the bath, not for the riser
    let said = told(&BY.replace("200 material masonry", "200 material masonry sound Rw 55"));
    assert!(said.len() == 1 && said[0].contains("riser"), "{said:?}");
    assert!(told(&format!("{BY}rule quiet none\n")).is_empty());
    let living = told(&format!("{BY}rule quiet living from corridor\n"));
    assert!(
        living.len() == 1
            && living[0].contains("corridor L00/space/hall beside L00/space/flat-2.living"),
        "{living:?}"
    );
    // a lift in the same place
    let car = "within B/1+(100,2000) .. B/1+(1900,4100) levels L00..L01 cars P8 doors east";
    let lift = BY.replace(
        "within B/1+(100,2000) .. B/1+(900,3000) levels L00..RF for water, drain",
        car,
    );
    let lift = lift.replace(
        "shaft pipes",
        "type door D90 size 900x2100\ntype lift P8 size 1100x1400 door D90 persons 8 speed 1.0\nshaft pipes",
    );
    let said = told(&lift);
    assert!(
        said[1].starts_with(
            "loud by quiet: lift shaft pipes beside L00/space/flat-1.bedroom, wall W between"
        ),
        "{said:?}"
    );
    // plant over a bedroom
    let plant = BY.replace(
        "template roof\n",
        "template roof\n  space plant within A/1 .. B/2 as plant\n",
    );
    let plant = plant.replace(
        "level RF at 6000 use roof",
        "level RF at 6000 use roof\nlevel TOP at 9000",
    );
    assert!(
        told(&plant)
            .iter()
            .any(|m| m.contains("plant RF/space/plant over L01/space/flat-1.bedroom, slab S")),
        "{:?}",
        told(&plant)
    );
}

/// What `rule room sound` and `rule room steps` find in a model with more lines.
fn heard_in(src: &str) -> Vec<String> {
    let p = model(src);
    let at = vec![("m.bimowl".into(), 1, 1); p.elements.len()];
    let all = judged(&p, &bimowl_geom::build(&p), &at);
    all.into_iter().map(|d| d.message).collect()
}

/// Two flats by a stair: 52 dB with C through the wall, 41 where the door is.
#[test]
fn rooms_are_held_against_what_is_asked_between_them() {
    let with = |rule: &str| heard_in(&format!("{FLATS}{rule}\n"));
    let said =
        with("rule room sound min DnT 55 with C door 40 between home and others by \"a book\"");
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0]
            .starts_with("sound between home and others (a book): 52 dB (min 55), wall W20 lets ")
            && said[0].ends_with("L00/space/stair | L00/space/flat-2.living"),
        "{said:?}"
    );
    // without a word for doors the door is asked as much, and it is the worst
    let said = with("rule room sound min DnT 49 with C between home and others");
    assert!(
        said[0].contains("41 dB (min 49 with a door), door D90 lets "),
        "{said:?}"
    );
    assert!(with("rule room sound min DnT 49 with C door 39 between home and others").is_empty());
    // of two lines the one that asks more
    let both = "rule room sound min DnT 40 door 30\nrule room sound min DnT 54 door 30 between living and stairwell";
    assert!(with(both)[0].contains("(min 54)"), "{:?}", with(both));
    // a type without dB, and a wall that ends under the slab
    let silent = FLATS.replace(
        "type door D90 size 900x2100 sound Rw 32 C -2",
        "type door D90 size 900x2100",
    );
    let said = heard_in(&format!("{silent}rule room sound min DnT 30\n"));
    assert!(
        said[0].contains("cannot be told, no Rw of door D90: "),
        "{said:?}"
    );
    let low = FLATS.replace("wall W20 along B, C", "wall W20 along B, C height 2400");
    let said = heard_in(&format!("{low}rule room sound min DnT 30\n"));
    assert!(
        said[0].contains("they stand open to each other: "),
        "{said:?}"
    );
}

const OVER: &str = r#"building "B"
grid x A B C D at 0 5000 10000 15000
grid y 1 2 at 0 5000
level L00 at 0 use low
level L01 at 3000 use high
level RF at 6000 use roof
type wall W thickness 200 material masonry sound Rw 54 C -1
type slab S thickness 200 material concrete sound Rw 60 C -1 Lnw 71
type door D90 size 900x2100 sound Rw 32 C -1
template low
  slab S within A/1 .. C/2
  wall W along A, B, C, 1, 2
  space living within A/1 .. B/2 as flat-1.living
  space living within B/1 .. C/2 as flat-2.living
template high
  slab S within A/1 .. D/2
  wall W along A, B, C, D, 1, 2
  door D90 on B between 1 and 2 as d
  space office within A/1 .. B/2 as flat-3.office
  space hall within B/1 .. C/2 as flat-3.hall
  space living within C/1 .. D/2 as flat-3.living
template roof
  slab S within A/1 .. D/2
"#;

/// Steps from above, softer with a screed; what a pack asks of offices is not asked within a home.
#[test]
fn steps_are_held_against_what_is_asked_below() {
    let steps = "rule room steps max 54 of home over home\n";
    let said = heard_in(&format!("{OVER}{steps}"));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("steps of home over home: ")
            && said[0].contains("dB (max 54), slab S, nothing on it says dLw: L01/space/flat-3.")
            && said[0].ends_with(" (and 1 more)"),
        "{said:?}"
    );
    let soft = OVER.replace("Lnw 71", "Lnw 71 dLw 25");
    assert!(heard_in(&format!("{soft}{steps}")).is_empty());
    let mute = OVER.replace(" Lnw 71", "");
    let said = heard_in(&format!("{mute}{steps}"));
    assert!(
        said[0].contains("cannot be told, no Lnw of slab S: "),
        "{said:?}"
    );
    // the one above is named first
    assert!(
        heard_in(&format!(
            "{OVER}rule room steps max 30 of living over hall\n"
        ))
        .is_empty()
    );
    let pack = heard_in(&format!("{soft}rules tr\n"));
    assert!(pack.iter().all(|m| !m.contains("office")), "{pack:?}");
    let own = "rule room sound min DnT 49 between office and hall\n";
    assert!(heard_in(&format!("{soft}{own}"))[0].contains("with a door"));
    // a pack is silent until a type says a dB
    let mute = OVER
        .replace(" sound Rw 54 C -1", "")
        .replace(" sound Rw 60 C -1 Lnw 71", "")
        .replace(" sound Rw 32 C -1", "");
    let p = model(&format!("{mute}rules tr\n"));
    assert!(note(&p).is_some() && judged(&p, &bimowl_geom::build(&p), &[]).is_empty());
}
