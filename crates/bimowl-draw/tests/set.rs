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
        ..Default::default()
    };
    let sheet = svg::stamped(&d, "m", &stamp);
    for t in [">A &amp; B<", ">North<", ">May<", ">101<"] {
        assert!(sheet.contains(t), "{t}");
    }
}

/// Clouds are where one sees a difference: a line of the same place is none, another way round it neither.
#[test]
fn clouds_go_round_what_is_different() {
    use bimowl_core::model::Point2;
    use bimowl_draw::revised::revised;
    use bimowl_draw::{Prim, Shape};
    let load = |which: &str| {
        let file = format!("{}/tests/golden/changes/{which}.bimowl", root());
        let p = load_sources(&file, &FsLoader).project.expect("resolves");
        let g = bimowl_geom::build(&p);
        (p, g)
    };
    let ((p, g), (q, h)) = (load("old"), load("new"));
    let paper = Paper::default();
    let plan = |p: &Project, g: &Geometry, l: &str| draw(p, g, &View::Plan(l), &paper).unwrap();
    let (old, new) = (plan(&p, &g, "L01"), plan(&q, &h, "L01"));
    // one room of L01 is for something else; that is all
    let r = revised(&old, &new, &new);
    assert_eq!((r.places, r.clouds.len(), r.gone), (1, 1, 0));
    // wall with its door, two windows, two rooms
    let (old, new) = (plan(&p, &g, "L00"), plan(&q, &h, "L00"));
    assert_eq!(revised(&old, &new, &new).places, 5);
    assert!(revised(&new, &new, &new).is_same());

    // the lines of the walls the other way round and in other pieces
    let mut other = new.clone();
    let halves: Vec<Prim> = (new.prims.iter())
        .flat_map(|x| match &x.shape {
            Shape::Line(a, b) => {
                let m = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                [(*b, m), (m, *a)]
                    .map(|(a, b)| Prim {
                        shape: Shape::Line(a, b),
                        ..x.clone()
                    })
                    .to_vec()
            }
            _ => vec![x.clone()],
        })
        .collect();
    other.prims = halves;
    assert!(revised(&other, &new, &new).is_same());

    // on the paper, clear of the title block, and all the way round each place
    let (w, height) = paper.size;
    for c in revised(&old, &new, &new).clouds {
        assert!(c.len() >= 6);
        assert!(c.iter().all(|q| q.0 > 10.0 && q.0 < w - 10.0));
        assert!(c.iter().all(|q| q.1 > 10.0 && q.1 < height - 10.0));
    }
}
