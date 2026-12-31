// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The lists of doors, windows and rooms count what `qto` counts, and stay on their paper.

use bimowl_core::model::Kind;
use bimowl_core::resolve::{FsLoader, MemLoader, load};
use bimowl_draw::lists::{List, lists};
use bimowl_draw::{Drawing, Shape, svg};
use bimowl_qto::Measure;

type Loaded = (bimowl_core::model::Project, bimowl_geom::Geometry);

fn read(path: &str) -> Loaded {
    let root = env!("CARGO_MANIFEST_DIR");
    let p = load(&format!("{root}/../../{path}/main.bimowl"), &FsLoader);
    let p = p.0.unwrap();
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn column(l: &List, name: &str) -> Vec<String> {
    let mut lines = l.csv.lines();
    let at = lines.next().unwrap().split(',').position(|w| w == name);
    let at = at.unwrap_or_else(|| panic!("no {name}"));
    lines
        .map(|x| x.split(',').nth(at).unwrap().to_string())
        .collect()
}

fn texts(d: &Drawing) -> Vec<&str> {
    let of = |x: &'_ bimowl_draw::Prim| matches!(x.shape, Shape::Text(..));
    let all = d.prims.iter().filter(|x| of(x));
    all.filter_map(|x| match &x.shape {
        Shape::Text(_, _, t) => Some(t.as_str()),
        _ => None,
    })
    .collect()
}

#[test]
fn numbers_are_those_of_the_takeoff() {
    for path in [
        "examples/villa",
        "examples/residential-6",
        "examples/office",
        "examples/tower-30",
        "tests/fixtures/savoye",
        "tests/fixtures/skylights",
    ] {
        let (p, g) = read(path);
        let t = bimowl_qto::takeoff(&p, &g);
        for l in lists(&p, &g) {
            let kind = match l.name.as_str() {
                "doors" => Kind::Door,
                "windows" => Kind::Window,
                _ => Kind::Space,
            };
            let rows: Vec<_> = t.rows.iter().filter(|r| r.kind == kind).collect();
            if kind == Kind::Space {
                assert_eq!(l.csv.lines().count() - 1, rows.len(), "{path}");
                let sum = |v: Vec<String>| v.iter().map(|x| x.parse::<f64>().unwrap()).sum();
                let own: f64 = sum(column(&l, "net_area_m2"));
                let all: f64 = rows.iter().filter_map(|r| r.get(Measure::NetArea)).sum();
                assert!((own - all).abs() < 1e-3 * rows.len() as f64, "{path}");
            } else {
                let each = column(&l, "type").into_iter().zip(column(&l, "count"));
                let mut all = 0;
                for (name, n) in each {
                    let n: usize = n.parse().unwrap();
                    let of = rows.iter().filter(|r| r.type_name == name);
                    assert_eq!(of.count(), n, "{path} {name}");
                    all += n;
                    // once, in all of the sheets
                    let shown = l.sheets.iter().flat_map(texts).filter(|t| *t == name);
                    assert_eq!(shown.count(), 1, "{path} {name}");
                }
                assert_eq!(all, rows.len(), "{path} {}", l.name);
            }
        }
    }
}

#[test]
fn sheets_stay_on_their_paper() {
    for path in [
        "examples/bend",
        "examples/tower-30",
        "tests/fixtures/savoye",
        "tests/fixtures/skylights",
    ] {
        let (p, g) = read(path);
        for d in lists(&p, &g).iter().flat_map(|l| &l.sheets) {
            let (n, b) = (svg::scale(d), d.bounds());
            assert!((b.2 - b.0) / n <= 390.0 && (b.3 - b.1) / n <= 243.0);
        }
    }
    // a ribbon of 19 m does not fit at 1:50
    let (p, g) = read("tests/fixtures/savoye");
    let all = lists(&p, &g);
    let windows = all.iter().find(|l| l.name == "windows").unwrap();
    let scales: Vec<f64> = windows.sheets.iter().map(svg::scale).collect();
    assert_eq!(scales, [50.0, 100.0]);
}

#[test]
fn a_window_says_how_it_opens() {
    let src = |opens: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L00 at 0\nlevel RF at 3000\n\
             type wall W thickness 200 material masonry\n\
             type window F size 1200x1300 sill 900 panes 2x1{opens}\n\
             override L00\n  wall W along 1 as south\n  window F in south at 500 as a\n  window F in south at 3000 sill 1100 as b\n"
        )
    };
    let of = |opens: &str| {
        let l = MemLoader([("m.bimowl".into(), src(opens))].into_iter().collect());
        let (p, d) = load("m.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        lists(&p, &bimowl_geom::build(&p))
    };
    let lines = |l: &List| {
        let all = l.sheets[0].prims.iter();
        all.filter(|x| x.layer == "A-OPNG").count()
    };
    let l = MemLoader(
        [("m.bimowl".into(), src(" opens up"))]
            .into_iter()
            .collect(),
    );
    let hint = load("m.bimowl", &l).1.into_iter().find_map(|d| d.hint);
    assert_eq!(
        hint.as_deref(),
        Some("opens: turn, tilt, tilt-turn, slide, fixed")
    );
    // two lines for each pane and way; none if the model does not say, or says it stays shut
    for (opens, word, n) in [
        ("", "-", 0),
        (" opens fixed", "fixed", 0),
        (" opens tilt", "tilt", 4),
        (" opens turn", "turn", 4),
        (" opens tilt-turn", "tilt-turn", 8),
    ] {
        let all = of(opens);
        assert_eq!(all.len(), 1);
        assert_eq!(lines(&all[0]), n, "{opens}");
        assert!(texts(&all[0].sheets[0]).contains(&word));
        assert!(
            texts(&all[0].sheets[0]).contains(&"900, 1100"),
            "both sills"
        );
    }
}
