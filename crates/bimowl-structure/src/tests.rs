// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A sound frame, then the same frame with one thing missing at a time.

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

const FRAME: &str = r#"building "Frame"
grid x A..C every 6000
grid y 1..3 every 6000
level L00 at 0 use low
levels L01..L02 from 3000 step 3000 use typ
level RF at 9000 use top
type wall W20 thickness 200 material concrete
type wall M20 thickness 200 material masonry
type column C40 section 400x400 material concrete
type slab S20 thickness 200 material concrete
type beam B30 section 300x500 material concrete
template low
  slab S20 within A/1 .. C/3
  column C40 at */*
template typ
  slab S20 within A/1 .. C/3
  beam B30 along *
  column C40 at */*
template top
  slab S20 within A/1 .. C/3
  beam B30 along *
"#;

fn read(src: &str) -> (Project, Path, Vec<String>) {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    let path = path(&p, &bimowl_geom::build(&p));
    let found = findings(&p, &path, &loaded.origins)
        .iter()
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    (p, path, found)
}

fn gaps(more: &str) -> Vec<String> {
    read(&format!("{FRAME}{more}")).2
}

#[test]
fn a_sound_frame_has_no_gaps() {
    let (p, path, found) = read(FRAME);
    assert_eq!(found, Vec::<String>::new());
    let on = |id: &str| {
        let i = p.elements.iter().position(|e| e.id().to_string() == id);
        let hit = path.columns.iter().find(|c| Some(c.0) == i).unwrap();
        hit.1.clone()
    };
    assert_eq!(on("L00/column/B-2"), [On::Ground]);
    let On::Element(below) = on("L02/column/B-2")[0] else {
        panic!("on the ground");
    };
    assert_eq!(p.elements[below].id().to_string(), "L01/column/B-2");
}

#[test]
fn a_missing_column_is_one_finding() {
    // the column above and the four beams there miss the same one
    assert_eq!(
        gaps("override L01\n  remove column at B/2\n"),
        ["W0504 column L02/column/B-2 stands on no column or bearing wall; 4 beams end there too"]
    );
    // nothing stands above it, so only the beams are left
    let roof = gaps("override L02\n  remove column at A/1\n");
    assert_eq!(roof.len(), 1, "{roof:?}");
    assert!(
        roof[0].starts_with("W0515 beam RF/beam/")
            && roof[0].ends_with("at A/1 (and 1 more there)"),
        "{roof:?}"
    );
}

#[test]
fn a_wall_carries_if_it_bears() {
    let both = "override L00..L01\n  remove column at B/2\n  wall W20 along B from 1 to 3\n";
    assert_eq!(gaps(both), Vec::<String>::new());
    // masonry in a storey with columns is infill: the columns of two levels are missed
    assert_eq!(gaps(&both.replace("W20", "M20")).len(), 2);
    let floating = "override L01\n  wall W20 from A/1+(3000,1000) to A/1+(3000,5000) as w\n";
    assert_eq!(
        gaps(floating),
        ["W0517 bearing wall L01/wall/w stands on no wall or column"]
    );
}

#[test]
fn slab_sides_may_be_free_for_a_bay() {
    let flat = FRAME.replace("  beam B30 along *\n", "");
    assert_eq!(read(&flat).2, Vec::<String>::new());
    // without the corner column 12 m between B/1 and A/2 are free, less 1.5 m beside each
    let corner = read(&format!("{flat}override L02\n  remove column at A/1\n")).2;
    assert_eq!(corner.len(), 1, "{corner:?}");
    assert!(
        corner[0].starts_with("W0516 slab RF/slab/A-1.C-3 is free along 8."),
        "{corner:?}"
    );
}

#[test]
fn beams_may_rest_on_beams_and_overhang() {
    let sec = "override L01\n  beam B30 from A/1+(3000,0) to A/2+(3000,0) as sec\n";
    assert_eq!(gaps(sec), Vec::<String>::new());
    let loose = "override L01\n  beam B30 from A/1+(3000,0) to A/1+(3000,2500) as sec\n";
    assert_eq!(
        gaps(loose),
        ["W0515 beam L01/beam/sec ends on nothing at A/1"]
    );
    let over =
        "override L01\n  beam B30 from A/2 to C/2+(1500,0) as out\n  remove beam 2.A-B, 2.B-C\n";
    assert_eq!(gaps(over), Vec::<String>::new());
}

#[test]
fn nothing_standing_yet_is_no_mistake() {
    let slabs = FRAME
        .replace("  column C40 at */*\n", "")
        .replace("  beam B30 along *\n", "");
    let (_, path, found) = read(&slabs);
    assert_eq!((path, found.len()), (Path::default(), 0));
}
