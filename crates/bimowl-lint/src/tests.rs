// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Every rule on one small model, and the examples lint clean.

use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};

const BAD: &str = r#"building "Lint"
grid x A B C at 0 5000 10000
grid y 1 2 at 0 5000
level L00 at 0 use g
level L01 at 3000 use u
type wall W20 thickness 200 material concrete
type column C40 section 400x400 material concrete
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
template g
  wall W20 along 1 from A to C
  wall W20 along 1 from B to C as dup
  wall W20 along A from 1 to 2
  door D90 in A.1-2 at 0 as d
  space room within A/1 .. B/2 as small
  space room within A/1 .. C/2 as big
  stair width 1000 from A/1+(1000,1000) to A/1+(3000,1000) as st
  column C40 at C/2+(3000,0) as far
template u
  slab S20 within A/1 .. C/2
  column C40 at B/2 as top
"#;

fn run(src: &str) -> Vec<Diagnostic> {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    lint(&p, &bimowl_geom::build(&p), &loaded.origins)
}

#[test]
fn every_rule_fires_on_its_line() {
    let d = run(BAD);
    let got: Vec<String> = d.iter().map(|d| format!("{} {}", d.line, d.code)).collect();
    for want in [
        "12 W0501", // dup overlaps 1.A-C
        "13 W0502", // A.1-2 ends at A/2 on nothing
        "14 W0503", // door at 0 on A.1-2, which is trimmed at A/1
        "16 W0505", // big overlaps small
        "17 W0506", // no slab opening on L01
        "18 W0507", // 3 m east of axis C
        "21 W0504", // nothing below B/2
    ] {
        assert!(got.iter().any(|g| g == want), "{want} missing in {got:?}");
    }
}

#[test]
fn examples_lint_clean() {
    for ex in ["house", "residential-6", "tower-30"] {
        let path = format!(
            "{}/../../examples/{ex}/main.bimowl",
            env!("CARGO_MANIFEST_DIR")
        );
        let loaded = load_sources(&path, &FsLoader);
        let p = loaded.project.unwrap();
        let d = lint(&p, &bimowl_geom::build(&p), &loaded.origins);
        assert!(d.is_empty(), "{ex}: {d:?}");
    }
}
