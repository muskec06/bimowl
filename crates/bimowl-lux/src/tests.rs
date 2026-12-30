// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load};
use std::f64::consts::PI;

fn q(x: Mm, y: Mm) -> Point2 {
    Point2::new(x, y)
}

fn up(x: Mm, y: Mm) -> Spot {
    Spot {
        at: [x, y, 0.0],
        looks: [0.0, 0.0, 1.0],
    }
}

fn lamp(x: Mm, y: Mm, z: Mm, lumens: f64) -> Lamp<'static> {
    Lamp {
        at: [x, y, z],
        way: q(1.0, 0.0),
        lumens,
        shine: Shine::Even,
        opens: [0.0; 2],
    }
}

fn square(a: Mm) -> Vec<Point2> {
    vec![q(0.0, 0.0), q(a, 0.0), q(a, a), q(0.0, a)]
}

/// I cos / r2 by hand, under the lamp and 1.5 m beside it.
#[test]
fn one_lamp_over_a_point() {
    let ring = square(6000.0);
    let room = Closed::new(&ring, 2000.0, [0.0; 3], &[]);
    let l = [lamp(3000.0, 3000.0, 2000.0, 1000.0)];
    let under = room.straight(&up(3000.0, 3000.0), &l);
    assert!((under / (1000.0 / PI / 4.0) - 1.0).abs() < 1e-9, "{under}");
    // 2.5 m away, by the cosine 0.8 at the lamp and again on the table
    let beside = room.straight(&up(4500.0, 3000.0), &l);
    assert!(
        (beside / (1000.0 / PI * 0.8 * 0.8 / 6.25) - 1.0).abs() < 1e-9,
        "{beside}"
    );
}

/// In a closed box that gives back the same everywhere, F lumens make F / (A (1 - r)) lux on the mean.
#[test]
fn a_box_keeps_its_light() {
    let ring = square(3000.0);
    for back in [0.2, 0.5, 0.8] {
        let mut room = Closed::new(&ring, 3000.0, [back; 3], &[]);
        room.light(&[lamp(1500.0, 1500.0, 1500.0, 5400.0)], 0.0);
        let all = room.fallen();
        let lumens: f64 = all.iter().map(|x| x.0 * x.1).sum();
        let area: f64 = all.iter().map(|x| x.1).sum();
        let want = 5400.0 / (54.0 * (1.0 - back));
        assert!((area - 54.0).abs() < 1e-6, "{area}");
        assert!(
            (lumens / area / want - 1.0).abs() < 0.02,
            "{back}: {} {want}",
            lumens / area
        );
    }
    // light thrown up alone, in a box of white: as bright everywhere as what is left of it says
    let mut room = Closed::new(&ring, 3000.0, [0.9; 3], &[]);
    room.light(&[], 5400.0);
    let on = room.thrown(&up(1500.0, 1500.0));
    assert!((on / 1000.0 - 1.0).abs() < 0.1, "{on}");
}

/// Light comes neither round a corner nor through a column.
#[test]
fn what_stands_in_the_way() {
    // an L, its corner at (3000, 3000)
    let ring = vec![
        q(0.0, 0.0),
        q(6000.0, 0.0),
        q(6000.0, 3000.0),
        q(3000.0, 3000.0),
        q(3000.0, 6000.0),
        q(0.0, 6000.0),
    ];
    let room = Closed::new(&ring, 2000.0, [0.5; 3], &[]);
    let l = [lamp(1000.0, 5500.0, 2000.0, 1000.0)];
    assert!(room.straight(&up(1000.0, 1000.0), &l) > 0.0);
    assert_eq!(room.straight(&up(5500.0, 2500.0), &l), 0.0);
    let ring = square(6000.0);
    let post = vec![vec![
        q(2900.0, 2900.0),
        q(3100.0, 2900.0),
        q(3100.0, 3100.0),
        q(2900.0, 3100.0),
    ]];
    let room = Closed::new(&ring, 2000.0, [0.5; 3], &post);
    let l = [lamp(1000.0, 3000.0, 2000.0, 1000.0)];
    assert_eq!(room.straight(&up(5000.0, 3000.0), &l), 0.0);
    assert!(room.straight(&up(5000.0, 5000.0), &l) > 0.0);
}

fn model(points: &str) -> Project {
    let src = format!(
        "building \"Lux\"\ngrid x A B at 0 8200\ngrid y 1 2 at 0 6200\nlevel L00 at 0\nlevel RF at 3200\n\
         type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
         type lamp DISC lumens 1000 watts 9 shape ring size 200\nrule room light even 0.5 for office\n\
         override L00\n  slab S20 within A/1 .. B/2\n  wall W20 loop A/1 .. B/2 as w\n  space office within A/1 .. B/2 as desks\n\
         override RF\n  slab S20 within A/1 .. B/2\npoints desks: {points}\n"
    );
    let l = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src)].into()),
    );
    l.0.unwrap_or_else(|| panic!("{:?}", l.1))
}

/// Many even lamps: the mean of the net is that of `bimowl light`, which knows no places.
#[test]
fn the_mean_agrees_with_the_room_as_a_whole() {
    let p = model("DISC x24");
    let g = bimowl_geom::build(&p);
    let whole = bimowl_light::rooms(&p, &g)[0].lux();
    let f = &fields(&p, &g, |_| true)[0];
    // the points keep from the walls, where it is darker
    let mean = f.mean();
    assert!(mean > whole * 0.98 && mean < whole * 1.12, "{mean} {whole}");
    assert!(f.even() > 0.7 && f.even() < 1.0, "{}", f.even());
    assert_eq!((f.lamps, f.plain), (24, 24));
    assert!(warnings(&p, &g, &vec![("m.bimowl".into(), 1, 1); p.elements.len()]).is_empty());
    // one lamp in a corner
    let p = model("DISC on west from south 500 height 2600");
    let g = bimowl_geom::build(&p);
    let d = warnings(&p, &g, &vec![("m.bimowl".into(), 1, 1); p.elements.len()]);
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0].code == "W0607" && d[0].message.starts_with("light in L00/space/desks is 0."),
        "{d:?}"
    );
}

/// The files of the fixture: under a narrow spot it is brighter than under the same lumens by the cosine.
#[test]
fn a_file_says_where_light_goes() {
    let path = format!(
        "{}/../../tests/fixtures/lamps/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let (p, d) = load(&path, &FsLoader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let hall = |p: &Project| {
        let all = fields(p, &g, |i| p.elements[i].name == "hall");
        assert_eq!(all.len(), 1);
        all[0].clone()
    };
    let (file, mut even) = (hall(&p), p.clone());
    even.types.photos.clear();
    let even = hall(&even);
    assert_eq!((file.plain, even.plain), (0, 6));
    assert!(
        file.most() > 1.2 * even.most() && file.even() < even.even(),
        "{} {}",
        file.most(),
        even.most()
    );
}
