// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// A house of one room of 6 x 5 m to the axes, 3 m high, with `more` lines.
fn house(more: &str) -> (Project, Envelope) {
    let src = format!(
        "building \"H\"
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L0 at 0 use t
level RF at 3000 use r
type wall EW layers plaster 20, wool 100, masonry 190, plaster 15
type slab GF layers screed 50, xps 80, concrete 150
type slab RD layers membrane 5, eps 160, concrete 200
type window F size 2000x1500 sill 900 u 1.1
type door D size 1000x2100
{more}
template t
  slab GF within A/1 .. B/2
  wall EW along *
  window F on 1 between A and B at 2000
  door D on 2 between A and B at 500
  space living within A/1 .. B/2
template r
  slab RD within A/1 .. B/2
"
    );
    let of = MemLoader([("h.bimowl".to_string(), src)].into());
    let l = load_sources("h.bimowl", &of);
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let e = envelope(&p, &g);
    (p, e)
}

fn line(e: &Envelope, part: Part) -> &Line {
    let mut all = e.lines.iter().filter(|l| l.part == part);
    let one = all.next();
    one.filter(|_| all.next().is_none())
        .unwrap_or_else(|| panic!("{part:?}: {:?}", e.lines))
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.0005, "{a} is not {b}");
}

#[test]
fn a_wall_a_roof_and_a_floor_by_hand() {
    let (_, e) = house("");
    // 0.13 + 0.020/0.51 + 0.100/0.040 + 0.190/0.81 + 0.015/0.51 + 0.04 = 2.9732 m2K/W
    let wall = line(&e, Part::Wall);
    close(wall.u.as_ref().unwrap().0, 0.3363);
    // 0.10 + 0.005/0.23 + 0.160/0.040 + 0.200/2.3 + 0.04 = 4.2487
    let roof = line(&e, Part::Roof);
    close(roof.u.as_ref().unwrap().0, 0.2354);
    // 0.17 + 0.050/1.4 + 0.080/0.035 + 0.150/2.3 = 2.5566
    let floor = line(&e, Part::Floor);
    close(floor.u.as_ref().unwrap().0, 0.3911);
    close(roof.area, 30.0);
    close(floor.area, 30.0);
    // the window says it itself, of the door only what is usual is known
    let window = line(&e, Part::Window);
    assert_eq!(window.u, Ok((1.1, From::Own)));
    close(window.area, 3.0);
    assert_eq!(line(&e, Part::Door).u, Ok((3.0, From::Usual)));
    let (area, loss) = e.sums();
    let mean = e.mean().unwrap();
    close(mean, loss / area);
    let by_hand = 30.0 * (0.23536 + 0.39114) + wall.area * 0.33634 + 3.0 * 1.1 + 2.1 * 3.0;
    assert!((loss - by_hand).abs() < 0.05, "{loss} is not {by_hand}");
    assert!(e.lines.windows(2).all(|w| w[0].loss() >= w[1].loss()));
}

#[test]
fn a_model_knows_its_materials_better() {
    // 0.17 + 0.0686 + 2.5 + 0.190/0.33 = 3.3144
    let (_, e) = house("conducts masonry 0.33");
    close(line(&e, Part::Wall).u.as_ref().unwrap().0, 0.3017);
}

#[test]
fn what_nobody_knows_is_not_in_the_sum() {
    let (p, e) = house("type slab X layers straw 200, concrete 100");
    assert_eq!(u(&p, Part::Roof, "X"), Err("straw".to_string()));
    let all: f64 = e.lines.iter().map(|l| l.area).sum();
    close(all, e.sums().0);
}

#[test]
fn insulation_that_is_missing() {
    // from 0.60 to 0.40 by 0.833 m2K/W of 0.035
    assert_eq!(missing(0.6, 0.4, 0.035), 30.0);
    assert_eq!(missing(0.3, 0.4, 0.035), 0.0);
}

fn said(more: &str) -> Vec<String> {
    let (p, _) = house(more);
    let g = bimowl_geom::build(&p);
    let all = warnings(&p, &g, &[]);
    all.iter().map(|d| d.to_string()).collect()
}

/// The zone of the site chooses the lines; what stands in the model goes before them.
#[test]
fn limits_go_by_the_climate() {
    assert!(said("rules tr").is_empty());
    assert!(said("rules tr\nsite climate 1").is_empty());
    let cold = said("rules tr\nsite climate 6").join("\n");
    assert_eq!(cold.matches("W0578").count(), 3, "{cold}");
    // 1 / 0.25 - 1 / 0.3363 = 1.0268 m2K/W, of 0.040: 41 mm
    assert!(
        cold.contains("wall EW lets too much warmth through: U 0.34 W/m2K, max 0.25"),
        "{cold}"
    );
    assert!(cold.contains("wool 150 instead of 100"), "{cold}");
    assert!(
        cold.contains("(TS 825:2024, recommended, rules tr)"),
        "{cold}"
    );
    let own = said("rules tr\nsite climate 6\nrule heat wall max 0.4").join("\n");
    assert_eq!(own.matches("W0578").count(), 2, "{own}");
    let one = said("rule heat window max 1.0 for F").join("\n");
    assert!(one.contains("`u 1` or less"), "{one}");
}

/// Two rooms over one, drawn up to the wall between them: what lies under that wall is no roof.
#[test]
fn a_wall_between_rooms_above_is_no_roof() {
    let src = |gap: u32| {
        format!(
            "building \"H\"
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L0 at 0
level L1 at 3000
level RF at 6000
type wall EW thickness 200 material masonry
type slab S thickness 200 material concrete
region west within A/1 .. B/2 west 2900
region east within A/1 .. B/2 east {gap}
override L0..L1
  slab S within A/1 .. B/2 as plate
  wall EW along *
override L0
  space living within A/1 .. B/2
override L1
  space study within west as west
  space bedroom within east as east
override RF
  slab S within A/1 .. B/2
"
        )
    };
    let roof = |gap| {
        let of = MemLoader([("h.bimowl".to_string(), src(gap))].into());
        let l = load_sources("h.bimowl", &of);
        let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
        line(&envelope(&p, &bimowl_geom::build(&p)), Part::Roof).area
    };
    // the wall between is no roof of the room below
    close(roof(2950), (2.9 + 2.95) * 5.0);
    // a terrace of 1.1 m is one
    close(roof(2000), 30.0);
}

#[test]
fn what_is_counted_is_said() {
    let (p, e) = house("conducts masonry 0.33");
    let all = counted(&p, &e);
    assert!(all.contains(&"masonry 0.33 (yours)".to_string()), "{all:?}");
    assert!(all.contains(&"xps 0.035".to_string()), "{all:?}");
}

/// How well a material keeps warmth is no part of its layer; the error says where it is written.
#[test]
fn a_layer_with_a_value_names_the_line() {
    for layer in [
        "masonry 190 lambda 0.33",
        "masonry 190 (0.33)",
        "masonry 190 = 0.33",
        "masonry 0.33 190",
    ] {
        let src = format!("building \"H\"\ntype wall W layers wool 90, {layer}, plaster 10\n");
        let l = load_sources(
            "h.bimowl",
            &MemLoader([("h.bimowl".to_string(), src)].into()),
        );
        let said: Vec<String> = l.diags.iter().map(ToString::to_string).collect();
        let said = said.join("\n");
        assert!(said.contains("conducts masonry 0.33"), "{layer}: {said}");
    }
}
