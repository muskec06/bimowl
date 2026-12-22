// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Finding and running converters, with stand-ins for the real ones (scripts/dwg-check.py runs
//! LibreDWG itself).
#![cfg(unix)]

use bimowl_dwg::{Converter, Kind, version};
use std::ffi::OsString;

fn dirs(names: &[&str]) -> OsString {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/stand-ins");
    let v: Vec<String> = names.iter().map(|n| format!("{root}/{n}")).collect();
    v.join(":").into()
}

const DXF: &str = "0\nSECTION\n0\nEOF\n";

#[test]
fn the_first_known_converter_is_found_and_run() {
    let c = Converter::find(None, &dirs(&["nowhere", "libre"])).unwrap();
    assert_eq!(c.kind, Kind::LibreDwg);
    // an error code with a good file is no failure
    assert_eq!(version(&c.convert(DXF).unwrap()), Some("R2000"));
    let c = Converter::find(None, &dirs(&["libre", "oda"])).unwrap();
    assert_eq!(c.kind, Kind::Oda);
    assert_eq!(version(&c.convert(DXF).unwrap()), Some("R2018"));
    // named by the user: on the path, or by its place
    let all = dirs(&["libre", "oda"]);
    let c = Converter::find(Some("dxf2dwg"), &all).unwrap();
    assert_eq!(c.name(), "LibreDWG");
    let place = c.program.to_str().unwrap().to_string();
    assert_eq!(Converter::find(Some(&place), &OsString::new()), Ok(c));
}

#[test]
fn a_missing_converter_is_one_line() {
    let e = Converter::find(None, &dirs(&["nowhere"])).unwrap_err();
    assert_eq!(e, "no DWG converter on this computer");
    let e = Converter::find(Some("/nowhere/x"), &dirs(&["libre"])).unwrap_err();
    assert_eq!(e, "no converter /nowhere/x");
}

#[test]
fn a_converter_that_fails_says_why() {
    let c = Converter::find(None, &dirs(&["broken"])).unwrap();
    let e = c.convert(DXF).unwrap_err();
    assert_eq!(e, "LibreDWG wrote no DWG: ERROR: cannot read it");
}
