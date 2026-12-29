// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// Two rooms with a door between them, on two levels.
const TWO: &str = "building \"T\"
grid x A B C at 0 4000 8000
grid y 1 2 at 0 4000
levels L00..L01 from 0 step 3000
level RF at 6000
type wall W200 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type piece R shape radiator size 1000x100 height 600 watts 1500
override L00..L01
  slab S20 within A/1 .. C/2
  wall W200 from A/1 to C/1 to C/2 to A/2 to A/1 as w
  wall W200 along B from 1 to 2 as mid
  door D90 on B between 1 and 2 at 400 as d
  space living within A/1 .. B/2 as living
  space laundry within B/1 .. C/2 as laundry
  furnish living: R on west as radiator
";

fn of(more: &str) -> (Project, Geometry, Vec<Net>) {
    built(format!("{TWO}{more}\n"))
}

fn built(src: String) -> (Project, Geometry, Vec<Net>) {
    let of = MemLoader([("m.bimowl".to_string(), src)].into());
    let r = load_sources("m.bimowl", &of);
    let (p, d) = (r.project, r.diags);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let n = nets(&p, &g);
    (p, g, n)
}

const BOILER: &str = "override L00\n  furnish laundry: boiler on east";
/// Both storeys are one house.
const HOUSE: &str = "home living joins L00..L01\n";

#[test]
fn a_pipe_carries_what_water_holds() {
    // 12 mm inside, 0.5 m/s: 204 l/h, 10 degrees
    assert!(
        (carries(SIZES[0]) - 2367.0).abs() < 1.0,
        "{}",
        carries(SIZES[0])
    );
    assert_eq!(name(size(2300.0)), "16x2");
    assert_eq!(name(size(2400.0)), "20x2");
    assert_eq!(name(size(1e9)), "over 63x4.5");
    assert_eq!(name(size(5000.0)), "25x2.5");
}

#[test]
fn through_the_door_and_along_the_walls() {
    let (p, _, all) = of(BOILER);
    assert_eq!(all.len(), 1);
    let n = &all[0];
    let on = &n.levels[0];
    assert_eq!((on.level.as_str(), on.holes), ("L00", 0));
    assert!(n.lost.is_empty() && n.watts >= 1500.0);
    let legs = &on.branches[0].legs;
    // one after the other, square to the axes
    for w in legs.windows(2) {
        assert_eq!(w[0].b, w[1].a);
    }
    assert!(legs.iter().all(|l| l.a.x == l.b.x || l.a.y == l.b.y));
    // the wall is crossed in the door: 400 to 1300 from the axis
    let over = legs
        .iter()
        .find(|l| (l.a.x - 4000.0) * (l.b.x - 4000.0) < 0.0);
    let y = over.expect("goes to the other room").a.y;
    assert!((400.0..1500.0).contains(&y), "{y}");
    // as long as the way in the plan, flow and return
    let long: f64 = legs.iter().map(Leg::length).sum();
    assert!((n.metres(Some("L00")).values().sum::<f64>() - 2.0 * long / 1000.0).abs() < 1e-9);
    let far = n
        .fed
        .iter()
        .find(|x| p.elements[x.0].level == "L00")
        .unwrap();
    assert!((far.1 - long).abs() < 1.0);
}

#[test]
fn up_over_the_boiler_or_in_its_shaft() {
    let (_, _, all) = of(&format!("{HOUSE}{BOILER}"));
    let r = &all[0].risers;
    assert_eq!((r.len(), r[0].height, r[0].watts), (1, 3000.0, 1500.0));
    assert_eq!(all[0].fed.len(), 2);
    // the leg from the boiler carries what lies on its level only
    assert_eq!(all[0].levels[0].branches[0].legs[0].watts, 1500.0);
    let shaft = "shaft up within B/1 .. C/2 levels L00..L01 for heating\n";
    let (_, _, all) = of(&format!("{HOUSE}{shaft}{BOILER}"));
    assert_eq!(all[0].risers[0].at, Point2::new(6000.0, 2000.0));
}

#[test]
fn each_home_has_its_own() {
    // without a boiler no pipes; one in the first home feeds only that
    assert!(of("").2.is_empty());
    let flats = format!("{TWO}{BOILER}\n");
    let flats = flats
        .replace("as living", "as flat.living")
        .replace("as laundry", "as flat.laundry");
    let flats = flats.replace("furnish ", "furnish flat.");
    let (p, _, all) = built(flats);
    assert_eq!(all[0].fed.len(), 1);
    let on = |x: &(usize, Mm)| p.elements[x.0].level.clone();
    assert!(all[0].fed.iter().map(on).all(|l| l == "L00"));
}

#[test]
fn no_way_is_told() {
    // the room over the boiler is a terrace: no pipe goes there
    let src = TWO.replace("space laundry within B/1 .. C/2 as laundry\n", "");
    let more = "override L00\n  space laundry within B/1 .. C/2 as laundry\n  furnish laundry: boiler on east\noverride L01\n  space terrace within B/1 .. C/2 as terrace\nhome living joins L00..L01\n";
    let (p, g, _) = built(format!("{src}{more}"));
    let found = warnings(&p, &g, &[]);
    assert_eq!(found.len(), 2, "{found:?}");
    // nor is there a screed over them where they lie
    let floor = found[0].to_string();
    assert!(
        floor.contains("W0590") && floor.contains("slab S20 has no layer of 50 mm"),
        "{floor}"
    );
    let msg = found[1].to_string();
    assert!(
        msg.contains("W0589") && msg.contains("L01/piece/living.radiator"),
        "{msg}"
    );
}

#[test]
fn parts_have_the_metres_of_the_nets() {
    let (p, g, all) = of(&format!("{HOUSE}{BOILER}"));
    let parts = parts(&p, &g);
    let long: f64 = parts.iter().map(|x| x.length / 1000.0).sum();
    let told: f64 = all[0].metres(None).values().sum();
    assert!((long - told).abs() < 1e-9, "{long} {told}");
    let ids: BTreeSet<_> = parts.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids.len(), parts.len());
    assert!(ids.contains("L00/pipe/laundry.boiler.flow-16x2"), "{ids:?}");
    assert!(ids.contains("L00/pipe/laundry.boiler.riser-return-16x2"));
    // each line as long as the middle but for the corners
    for x in &parts {
        let drawn = |l: &Line| {
            let [(a, za), (b, zb)] = l;
            (a.x - b.x).abs() + (a.y - b.y).abs() + (za - zb).abs()
        };
        let drawn: f64 = x.lines.iter().map(drawn).sum();
        assert!(
            (drawn - x.length).abs() <= 8.0 * HALF,
            "{}: {drawn} {}",
            x.id,
            x.length
        );
    }
}

#[test]
fn a_floor_without_a_screed_is_told() {
    let (p, g, all) = of(BOILER);
    let found = bare(&p, &g, &all[0]);
    assert_eq!(found[0], ("L00".to_string(), "S20".to_string(), 50.0));
    let src = TWO.replace(
        "thickness 200 material concrete",
        "layers screed 60, concrete 200",
    );
    let (p, g, all) = built(format!("{src}{BOILER}\n"));
    assert!(bare(&p, &g, &all[0]).is_empty());
}
