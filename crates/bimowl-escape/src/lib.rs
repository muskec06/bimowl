// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! People on their way out for [JuPedSim](https://www.jupedsim.org) (LGPL), which walks them one by one:
//! a file with each level (where one can walk, exits, rooms with their persons) and a script that runs
//! it. Nothing of JuPedSim is in bimowl; the script needs `pip install jupedsim`.

use bimowl_core::model::{Point2, Project};
use bimowl_geom::{Geometry, Profile};
use bimowl_lint::flow;
use std::fmt::Write;

/// What runs a file of [`levels`]: `python escape.py escape.json`.
pub const SCRIPT: &str = include_str!("../../../assets/escape.py");

/// `text` as JSON has it.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn ring(points: &[Point2]) -> String {
    let all = points.iter().map(|q| format!("[{:.0},{:.0}]", q.x, q.y));
    format!("[{}]", all.collect::<Vec<_>>().join(","))
}

/// Levels with people and an exit as JSON in mm, and how many; the persons of a room are whole.
pub fn levels(p: &Project, g: &Geometry) -> (String, usize) {
    let mut all: Vec<String> = Vec::new();
    for f in flow::floors(p, g) {
        if f.persons <= 0.0 || f.outs.is_empty() {
            continue;
        }
        let Some(plan) = flow::plan(p, g, &f) else {
            continue;
        };
        let exits = f.outs.iter().zip(&plan.outs).map(|(o, at)| {
            format!(
                "\n  {{\"id\":{},\"width\":{:.0},\"takes\":{:.1},\"outline\":{}}}",
                quoted(&p.elements[o.element].id().to_string()),
                o.width,
                o.takes,
                ring(at)
            )
        });
        let exits: Vec<String> = exits.collect();
        let rooms = f.paths.iter().filter_map(|w| {
            let n = w.persons.filter(|n| *n > 0.0)?.ceil();
            let solids = g.items[w.room].solids.iter();
            let outlines = solids.filter_map(|s| match &s.profile {
                Profile::Polygon { outer, .. } => Some(ring(outer)),
                _ => None,
            });
            Some(format!(
                "\n  {{\"id\":{},\"persons\":{n},\"way\":{:.0},\"outlines\":[{}]}}",
                quoted(&p.elements[w.room].id().to_string()),
                w.far,
                outlines.collect::<Vec<_>>().join(",")
            ))
        });
        let rooms: Vec<String> = rooms.collect();
        let mut open = String::new();
        for (k, r) in plan.open.iter().enumerate() {
            let sep = if k == 0 { "" } else { "," };
            let _ = write!(
                open,
                "{sep}[{:.0},{:.0},{:.0},{:.0}]",
                r[0], r[1], r[2], r[3]
            );
        }
        all.push(format!(
            "{{\"level\":{},\"exits\":[{}],\n \"rooms\":[{}],\n \"open\":[{open}]}}",
            quoted(&f.level),
            exits.join(","),
            rooms.join(",")
        ));
    }
    let n = all.len();
    let text = format!(
        "{{\"model\":{},\"unit\":\"mm\",\"levels\":[\n{}\n]}}\n",
        quoted(&p.name),
        all.join(",\n")
    );
    (text, n)
}

#[cfg(test)]
mod tests {
    use bimowl_core::resolve::MemLoader;

    /// A hall of 20 by 10 m with 40 people and a door out: they, the floor and the door are in the file.
    #[test]
    fn a_hall_with_its_people() {
        let src = "building \"Hall\"
grid x A B at 0 20000
grid y 1 2 at 0 10000
level L00 at 0 use low
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D200 size 2000x2200
people 5 m2 for hall
template low
  slab S20 within A/1 .. B/2
  wall W20 along 1, 2, A, B
  door D200 on A between 1 and 2 at 4000 into outside as out
  space hall within A/1 .. B/2 as hall
";
        let loader = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
        let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let (text, n) = super::levels(&p, &bimowl_geom::build(&p));
        assert_eq!(n, 1);
        assert!(
            text.contains("\"id\":\"L00/door/out\",\"width\":2000,"),
            "{text}"
        );
        // from the middle of the wall to 900 mm past its outside
        assert!(text.contains("[-1000,"), "{text}");
        let persons = text.split("\"persons\":").nth(1).unwrap();
        assert!(persons.starts_with("40,"), "{text}");
        let open = text.split("\"open\":[").nth(1).unwrap();
        assert!(open.starts_with("[100,100,"), "{text}");
    }

    #[test]
    fn names_are_quoted() {
        assert_eq!(super::quoted("a \"b\" \\ c"), r#""a \"b\" \\ c""#);
    }
}
