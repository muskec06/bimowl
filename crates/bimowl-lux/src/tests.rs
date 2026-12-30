// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::math::Exact;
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

/// What an even rectangle `a` by `b` that gives off 1 lumen a m² sends to a point `h` straight below its
/// corner, by the integral over it that every book on heat or light has.
fn corner(a: f64, b: f64, h: f64) -> f64 {
    let half = |a: f64, b: f64| {
        let r = (a * a + h * h).sqrt();
        a / r * b.arctangent2(r)
    };
    (half(a, b) + half(b, a)) / (2.0 * PI)
}

/// A bright rectangle of 1.2 x 0.6 m, 1.8 m over the table, as pieces of a tenth of its height and less.
#[test]
fn a_bright_rectangle() {
    let ring = square(6000.0);
    let room = Closed::new(&ring, 2000.0, [0.0; 3], &[]);
    let lumens = 3000.0;
    let (n, m) = (8, 4);
    let pieces = (0..n).flat_map(|i| (0..m).map(move |k| (i, k)));
    let l: Vec<Lamp> = pieces
        .map(|(i, k)| {
            let x = 3000.0 + (f64::from(i) + 0.5) * 1200.0 / f64::from(n);
            let y = 3000.0 + (f64::from(k) + 0.5) * 600.0 / f64::from(m);
            lamp(x, y, 1800.0, lumens / f64::from(n * m))
        })
        .collect();
    let gives = lumens / 0.72;
    let under = room.straight(&up(3000.0, 3000.0), &l);
    let want = gives * corner(1.2, 0.6, 1.8);
    assert!((under / want - 1.0).abs() < 0.005, "{under} {want}");
    // below its middle: four of a quarter
    let under = room.straight(&up(3600.0, 3300.0), &l);
    let want = gives * 4.0 * corner(0.6, 0.3, 1.8);
    assert!((under / want - 1.0).abs() < 0.005, "{under} {want}");
}

/// A bright ceiling between black walls: what the patches give to a point agrees with the same integral.
#[test]
fn a_bright_ceiling() {
    for (side, high) in [(3000.0, 3000.0), (6000.0, 2000.0), (9000.0, 2000.0)] {
        let ring = square(side);
        let mut room = Closed::new(&ring, high, [0.8, 0.0, 0.0], &[]);
        room.light(&[], 10_000.0);
        let (a, h) = (side / 1000.0, high / 1000.0);
        let gives = 0.8 * 10_000.0 / (a * a);
        let mid = room.thrown(&up(side / 2.0, side / 2.0));
        let want = gives * 4.0 * corner(a / 2.0, a / 2.0, h);
        assert!((mid / want - 1.0).abs() < 0.02, "{side}: {mid} {want}");
        // half a metre from two walls
        let near = room.thrown(&up(500.0, 500.0));
        let (s, l) = (0.5, a - 0.5);
        let want = gives * (corner(s, s, h) + 2.0 * corner(s, l, h) + corner(l, l, h));
        assert!((near / want - 1.0).abs() < 0.03, "{side}: {near} {want}");
    }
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

/// Lamps that all have a file: `bimowl light` and `check` say what the places say; a guess among them, and
/// they count by lumens again.
#[test]
fn rooms_say_what_their_places_say() {
    let main = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/lamps/main.bimowl"
    );
    let l = load(main, &FsLoader);
    let p = l.0.unwrap_or_else(|| panic!("{:?}", l.1));
    let g = bimowl_geom::build(&p);
    let all = rooms(&p, &g);
    let places = fields(&p, &g, |_| true);
    assert_eq!(all.len(), places.len());
    for (r, f) in all.iter().zip(&places) {
        assert_eq!((r.room, r.seen), (f.room, Some(f.mean())));
        assert_eq!(r.lux(), f.mean());
    }
    let p = model("DISC x4");
    let g = bimowl_geom::build(&p);
    assert_eq!(rooms(&p, &g), bimowl_light::rooms(&p, &g));
}
