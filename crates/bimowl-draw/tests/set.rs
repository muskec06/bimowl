// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A set shares paper and scale, and its cover lists what is in it.

use bimowl_core::model::{Look, Project};
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::set::{Entry, View, cover, draw, together, words};
use bimowl_draw::{Paper, svg};
use bimowl_geom::Geometry;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn load(ex: &str) -> (Project, Geometry) {
    let p = load_sources(&format!("{}/examples/{ex}/main.bimowl", root()), &FsLoader)
        .project
        .expect("example resolves");
    let g = bimowl_geom::build(&p);
    (p, g)
}

#[test]
fn plans_share_the_scale_of_the_largest_and_fit_the_paper() {
    let (p, g) = load("tower-30");
    let names = ["B01", "L00", "RF"];
    let views = names.map(View::Plan);
    // alone, and together: never larger than one of them alone
    let paper = Paper::ALL[0];
    let own = views.map(|v| svg::scale(&draw(&p, &g, &v, &paper).unwrap()));
    let on_a3 = together(&p, &g, &views, &paper, 0.0);
    for d in on_a3.iter().flatten() {
        assert_eq!(svg::scale(d), own.iter().copied().fold(0.0, f64::max));
        assert_eq!(d.paper.name, "A3");
    }
    // A1 has room for 1:100; every view is on the sheet
    let on_a1 = together(&p, &g, &views, &Paper::ALL[2], 0.0);
    assert_eq!(on_a1.iter().flatten().count(), 3);
    for d in on_a1.iter().flatten() {
        let (n, b) = (svg::scale(d), d.bounds());
        assert_eq!((n, d.paper.name), (100.0, "A1"));
        assert!((b.2 - b.0) / n < d.paper.size.0 && (b.3 - b.1) / n < d.paper.size.1);
    }
    // sections and elevations no larger than the plans; a paper no larger than it must be
    let (p, g) = load("house");
    let sides = together(
        &p,
        &g,
        &[View::Elevation(Look::North)],
        &Paper::ALL[2],
        100.0,
    );
    let d = sides[0].as_ref().unwrap();
    assert_eq!((svg::scale(d), d.paper.name), (100.0, "A3"));
}

#[test]
fn a_cover_lists_every_drawing_and_invents_nothing() {
    let (mut p, g) = load("house");
    assert!(words(&p).is_empty());
    let d = draw(&p, &g, &View::Plan("L00"), &Paper::default()).unwrap();
    let e = Entry::of(&p, &d, "101");
    assert_eq!((e.title.as_str(), e.scale.as_str()), ("Plan L00", "1:100"));
    let rows = |n: usize| -> Vec<Entry> {
        (0..n)
            .map(|i| Entry::of(&p, &d, &(101 + i).to_string()))
            .collect()
    };
    let picture = ("image/svg+xml", b"<svg/>".as_slice());
    let stamp = svg::Stamp::default();
    for (n, pages) in [(1, 1), (42, 1), (43, 2), (131, 3)] {
        let all = cover(&p, picture, &rows(n), "m", &stamp);
        assert_eq!(all.len(), pages, "{n}");
        let text = all.concat();
        for i in 0..n {
            assert_eq!(text.matches(&format!(">{}<", 101 + i)).count(), 1, "{i}");
        }
        assert!(!text.contains(">client<") && !text.contains(">date<"));
    }
    p.title = vec![("client", "A & B".into()), ("date", "May".into())];
    p.office = Some(bimowl_core::model::Office {
        name: "North".into(),
        logo: None,
    });
    let said = words(&p);
    assert_eq!(
        said.iter().map(|w| w.0).collect::<Vec<_>>(),
        ["client", "by", "date"]
    );
    let stamp = svg::Stamp {
        number: "101".into(),
        words: said,
    };
    let sheet = svg::stamped(&d, "m", &stamp);
    for t in [">A &amp; B<", ">North<", ">May<", ">101<"] {
        assert!(sheet.contains(t), "{t}");
    }
}
