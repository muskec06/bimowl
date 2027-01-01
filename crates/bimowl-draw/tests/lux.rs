// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of light: curves with their numbers, and the mean under the name of a room.

use bimowl_core::resolve::{FsLoader, load};
use bimowl_draw::labels::text_box;
use bimowl_draw::set::{View, draw};
use bimowl_draw::{Paper, Shape, svg};

#[test]
fn curves_with_numbers_and_the_mean_of_a_room() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/lamps/main.bimowl"
    );
    let (p, d) = load(path, &FsLoader);
    let mut p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let d = draw(&p, &g, &View::Lux("L00"), &Paper::default()).unwrap();
    assert_eq!(d.title, "Lamps of files light L00");
    let curves = d.prims.iter().filter(|x| x.layer == "E-LITE-LUXX");
    let mut numbers = Vec::new();
    let mut lines = Vec::new();
    for x in curves {
        match &x.shape {
            Shape::Text(_, _, t) => numbers.push(t.as_str()),
            Shape::Line(a, b) => lines.push((*a, *b)),
            s => panic!("{s:?}"),
        }
    }
    for n in ["200", "300", "400", "500"] {
        assert!(numbers.contains(&n), "{n}: {numbers:?}");
    }
    assert!(lines.len() > 200, "{}", lines.len());
    // the mean stands under the name, and no curve runs through it
    let n = svg::scale(&d);
    let (at, high, text) = (d.prims.iter())
        .find_map(|x| match &x.shape {
            Shape::Text(c, h, t) if t.contains(" lx (") => Some((*c, *h, t.clone())),
            _ => None,
        })
        .unwrap();
    let b = text_box(at, high, &text, n);
    let mid = |l: &(bimowl_core::model::Point2, bimowl_core::model::Point2)| {
        let (x, y) = ((l.0.x + l.1.x) / 2.0, (l.0.y + l.1.y) / 2.0);
        x > b.0 && x < b.2 && y > b.1 && y < b.3
    };
    assert!(!lines.iter().any(mid));
    // no lamps on the roof
    assert!(draw(&p, &g, &View::Lux("RF"), &Paper::default()).is_none());
    p.language = "tr".into();
    let d = draw(&p, &g, &View::Lux("L00"), &Paper::default()).unwrap();
    assert!(d.title.ends_with("aydınlatma planı"), "{}", d.title);
}

/// By day: the curves stand where the net says so, the number under a name is that of `bimowl light --day`,
/// and a level without a window has no sheet.
#[test]
fn curves_of_daylight() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/villa/main.bimowl"
    );
    let (p, d) = load(path, &FsLoader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let d = draw(&p, &g, &View::Day("L00"), &Paper::default()).unwrap();
    assert_eq!(d.title, "Garden villa daylight L00");
    let curves = || d.prims.iter().filter(|x| x.layer == "A-LITE-DAYL");
    assert!(curves().any(|x| matches!(&x.shape, Shape::Text(_, _, t) if t == "7.5")));
    let lines = curves().filter(|x| matches!(x.shape, Shape::Line(..)));
    assert!(lines.count() > 200);
    let study = |e: &bimowl_core::model::Element| e.name.ends_with("study");
    let days = bimowl_day::days(&p, &g, |i| study(&p.elements[i]));
    let want = format!("{:.1} %", days[0].median());
    let said = |x: &bimowl_draw::Prim| matches!(&x.shape, Shape::Text(_, _, t) if *t == want);
    assert!(d.prims.iter().any(said), "{want}");
    assert!(draw(&p, &g, &View::Day("RF"), &Paper::default()).is_none());
}
