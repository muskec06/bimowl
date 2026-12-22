// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Price book parsing and the house cost by hand.

use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load};

fn mem(src: &str) -> (Book, Vec<Diagnostic>) {
    let l = MemLoader([("b.prices".to_string(), src.to_string())].into());
    parse("b.prices", &l)
}

#[test]
fn glob_and_money() {
    assert!(glob("W2*", "W20") && glob("*", "") && glob("L*0", "L10") && !glob("W2*", "W30"));
    assert!(glob("a*b*c", "aXbYc") && !glob("abc", "abcd"));
    assert_eq!(book::money_for_tests("4200.5"), Some(420050));
    assert_eq!(book::money_for_tests("12"), Some(1200));
    assert_eq!(book::money_for_tests("1.234"), None);
    assert_eq!(book::money_for_tests("-3"), None);
    assert_eq!(money(123456789), "1,234,567.89");
    assert_eq!(money(5), "0.05");
    assert_eq!(milli(1500), "1.500");
    assert_eq!(mul_div(1, 5, 10), 1); // 0.5 rounds away from zero
}

#[test]
fn book_errors_are_located() {
    let (_, d) = mem(concat!(
        "item A \"a\" unit m3 price 10\n",
        "item A \"again\" unit m3 price 10\n",
        "item B \"b\" unit m4 price 10\n",
        "map A wal measure volume\n",
        "map A wall measure count\n",
        "map C wall measure volume\n",
        "map A door measure count\n",
        "frobnicate\n",
    ));
    let got: Vec<String> = d
        .iter()
        .map(|d| format!("{}:{} {}", d.line, d.col, d.code))
        .collect();
    assert_eq!(
        got,
        [
            "2:6 E0202",
            "3:17 E0206",
            "4:7 E0204",
            "5:20 E0205",
            "8:1 E0201",
            "1:1 E0207",
            "6:5 E0203",
            "7:5 E0206"
        ]
    );
}

#[test]
fn house_cost_by_hand() {
    let path = format!("{}/../../examples", env!("CARGO_MANIFEST_DIR"));
    let (p, d) = load(&format!("{path}/house/main.bimowl"), &FsLoader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let (book, d) = parse(&format!("{path}/sample.prices"), &FsLoader);
    assert!(d.is_empty(), "{d:?}");
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let (c, d) = cost(&book, &t);
    let line = |code: &str| c.lines.iter().find(|l| l.code == code).unwrap();
    // 6 doors x 5,000; 9 F12 (1.2x1.4) + 2 F06 (0.6x0.6) = 15.84 m2 x 3,500; one stair
    assert_eq!(
        (line("DOOR").quantity, line("DOOR").amount),
        (6000, 3_000_000)
    );
    assert_eq!(line("WINDOW").amount, 5_544_000);
    assert_eq!(line("STAIR").amount, 6_000_000);
    // spaces 144 m2 x 700; slabs 42.452 m3 x 3,800
    assert_eq!(line("SCREED").amount, 10_080_000);
    assert_eq!(line("CONC-SLAB").amount, 16_131_760);
    assert_eq!(c.total, c.lines.iter().map(|l| l.amount).sum::<i64>());
    assert!(c.unpriced.is_empty());
    // the house has no concrete walls, curtain walls, columns, beams, railings or ramps
    assert_eq!(d.iter().filter(|d| d.code == "W0202").count(), 6);
}
