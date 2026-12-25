// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Three storeys of 60 m2, days counted by hand.

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

const MODEL: &str = r#"building "Bars"
grid x A B at 0 10000
grid y 1 2 at 0 6000
type slab S20 thickness 200 material concrete
type column C40 section 400x400 material concrete
levels L00..L02 from 0 step 3000 use typical
level RF at 9000 use roof
template typical
  slab S20 within A/1 .. B/2
  column C40 at A..B/1..2
  space office within A/1 .. B/2
template roof
  slab S20 within A/1 .. B/2
"#;

const BOOK: &str = r#"currency TRY
item SLAB "Slabs" unit m3 price 1000.01
item COL "Columns" unit pcs price 50
item FLOOR "Floors" unit m2 price 10
map SLAB slab measure volume
map COL column measure count
map FLOOR space measure area
"#;

fn run(works: &str) -> Result<(Schedule, Vec<Diagnostic>), Vec<Diagnostic>> {
    let model = MemLoader([("m.bimowl".to_string(), MODEL.to_string())].into());
    let p = load_sources("m.bimowl", &model).project.expect("a model");
    let book = MemLoader([("b.prices".to_string(), format!("{BOOK}{works}"))].into());
    let (book, diags) = bimowl_cost::parse("b.prices", &book);
    if !diags.is_empty() {
        return Err(diags);
    }
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let out = schedule(&p, &book, &t)?;
    let whole = bimowl_cost::cost(&book, &t).0.total;
    let planned: i64 = out.0.tasks.iter().map(|t| t.amount).sum();
    assert_eq!(planned + out.0.left, whole);
    assert_eq!(out.0.money().iter().sum::<i64>(), planned);
    Ok(out)
}

fn days(s: &Schedule, work: usize) -> Vec<(&str, usize, usize)> {
    let of = s.tasks.iter().filter(|t| t.work == work);
    of.map(|t| (t.level.as_str(), t.start, t.end)).collect()
}

#[test]
fn crews_go_up_by_hand() {
    // a slab of 12 m3 is 2 days, four columns 1; the roof has the slab alone
    let works = "work frame SLAB 6, COL 4\nwork floors FLOOR 30 after frame gap 1\n";
    let (s, d) = run(works).unwrap();
    assert!(d.is_empty(), "{d:?}");
    let frame = [("L00", 0, 3), ("L01", 3, 6), ("L02", 6, 9), ("RF", 9, 11)];
    assert_eq!(days(&s, 0), frame);
    // two days a floor, once the storey above stands
    assert_eq!(
        days(&s, 1),
        [("L00", 6, 8), ("L01", 9, 11), ("L02", 11, 13)]
    );
    assert_eq!((s.days(), s.week, s.weeks()), (13, 5, 3));
    assert_eq!(s.week_of(4), 1);
    assert_eq!(s.week_of(5), 2);
    // by the end of week 1 one storey stands and the slab of the next does not
    assert!(s.stands("L00/column/A-1", 1));
    assert!(!s.stands("L01/column/A-1", 1) && s.stands("L01/column/A-1", 2));
}

#[test]
fn a_work_waits_through_one_that_has_nothing_there() {
    // columns are not on the roof, so what waits for them there waits for the frame
    let works = "week 6\nwork frame SLAB 6\nwork posts COL 4 after frame all\nwork floors FLOOR 60 after posts\n";
    let (s, _) = run(works).unwrap();
    assert_eq!(days(&s, 0).last(), Some(&("RF", 6, 8)));
    assert_eq!(
        days(&s, 1),
        [("L00", 8, 9), ("L01", 9, 10), ("L02", 10, 11)]
    );
    assert_eq!(
        days(&s, 2),
        [("L00", 9, 10), ("L01", 10, 11), ("L02", 11, 12)]
    );
    let works = "work posts SLAB 6\nwork walls FLOOR 60 after posts all\n";
    assert_eq!(days(&run(works).unwrap().0, 1)[0], ("L00", 8, 9));
}

#[test]
fn what_no_work_does_is_said() {
    let (s, d) = run("work frame SLAB 6\n").unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].message, "no work does COL, FLOOR");
    // 12 columns, 180 m2
    assert_eq!(s.left, 12 * 5000 + 180 * 1000);
}

#[test]
fn errors_say_what_to_write() {
    let code = |works: &str| run(works).unwrap_err()[0].code;
    assert_eq!(code(""), "E0209");
    assert_eq!(code("work frame ROOF 6\n"), "E0203");
    assert_eq!(code("work a SLAB 6 after b\n"), "E0203");
    assert_eq!(code("work a SLAB\n"), "E0201");
    assert_eq!(code("work a SLAB 6\nwork b SLAB 3\n"), "E0202");
    assert_eq!(code("week 9\n"), "E0201");
}
