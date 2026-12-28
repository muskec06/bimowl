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
    assert_eq!(missing(0.6, 0.4), 30.0);
    assert_eq!(missing(0.3, 0.4), 0.0);
}
