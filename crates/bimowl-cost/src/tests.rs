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
fn terraces_are_lines_of_their_own() {
    let (_, d) = mem(concat!(
        "currency TRY\nitem W \"w\" unit m3 price 10\n",
        "map W terrace measure volume\n",
        "map W terrace wall level L00 measure volume\n",
        "map W terrace guard measure volume\n",
        "map W terrace fill measure volume\n",
    ));
    let got: Vec<String> = d.iter().map(|d| format!("{} {}", d.line, d.code)).collect();
    assert_eq!(got, ["3 E0204", "4 E0201", "5 E0205"]);

    let (book, d) = mem(concat!(
        "currency TRY\nitem CON \"Concrete\" unit m3 price 100\nitem G \"Guard\" unit m price 10\n",
        "map CON wall material concrete measure volume\n",
        "map CON terrace wall material concrete measure volume\n",
        "map G terrace guard measure length\nmap G terrace drive measure length\n",
    ));
    assert!(d.is_empty(), "{d:?}");
    let root = env!("CARGO_MANIFEST_DIR");
    let (p, _) = load(
        &format!("{root}/../../tests/fixtures/slope/main.bimowl"),
        &FsLoader,
    );
    let p = p.unwrap();
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let (c, d) = cost(&book, &t);
    let site: Vec<_> = c.lines.iter().filter(|l| l.site).collect();
    // one item, twice: 10.373 + 9.629 + 8.348 m3 of walls that hold earth, to 0.001 each
    assert_eq!(c.lines.iter().filter(|l| l.code == "CON").count(), 2);
    assert!((site[0].quantity - 28_350).abs() < 10, "{site:?}");
    assert_eq!((site[1].quantity, site[1].amount), (24_600, 24_600));
    assert_eq!(c.site(), site[0].amount + site[1].amount);
    assert_eq!(c.total, c.site() + c.lines[0].amount);
    let said: Vec<&str> = d.iter().map(|d| d.message.as_str()).collect();
    for w in [
        "no price for terrace steps (2 parts)",
        "no price for terrace cut (3 parts)",
        "map G terrace drive matches no element",
    ] {
        assert!(said.contains(&w), "{w}: {said:?}");
    }
    // a building without terraces needs no price for one
    let none = Takeoff {
        site: Vec::new(),
        ..t
    };
    let (c, d) = cost(&book, &none);
    assert_eq!(c.site(), 0);
    assert!(d.iter().all(|d| !d.message.contains("terrace")), "{d:?}");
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
    // 6 doors x 5,000; 8 F12 (1.2x1.4) + 3 F06 (0.6x0.6) = 14.52 m2 x 3,500; one stair
    assert_eq!(
        (line("DOOR").quantity, line("DOOR").amount),
        (6000, 3_000_000)
    );
    assert_eq!(line("WINDOW").amount, 5_082_000);
    assert_eq!(line("STAIR").amount, 6_000_000);
    // spaces 144 m2 x 700; slabs 41.904 m3 x 3,800
    assert_eq!(line("SCREED").amount, 10_080_000);
    assert_eq!(line("CONC-SLAB").amount, 15_923_520);
    // strips 41.4 m x 0.6 x 0.3 x 3,600
    assert_eq!(line("CONC-FOOT").amount, 2_682_720);
    // beside the hole of the stair 3.24 m and 1 m, up its two flights 2.625 and 2.293 m on both sides, and
    // 3.88 m round its landing x 2,500
    assert_eq!(line("RAILING").amount, 4_489_000);
    assert_eq!(c.total, c.lines.iter().map(|l| l.amount).sum::<i64>());
    assert!(c.unpriced.is_empty());
    // the house has no concrete walls, curtain walls, columns, beams, ramps, lifts, lamps, ducts, pipes, trays or gutters
    let idle: Vec<_> = d.iter().filter(|d| d.code == "W0202").collect();
    assert!(
        idle.len() == 1 && idle[0].message.starts_with("11 map lines"),
        "{idle:?}"
    );
    assert!(idle[0].message.ends_with(", 5 more"), "{idle:?}");
}

#[test]
fn layers_and_finishes_have_prices_of_their_own() {
    let model = "building \"L\"\ngrid x A..B every 6000\ngrid y 1..2 every 5000\n\
        level L00 at 0 use t\ntype wall W layers render 20, masonry 200, plaster 15\n\
        type slab S layers tile 10, concrete 200\n\
        finish bath walls tile\ntemplate t\n  slab S within A/1 .. B/2\n  wall W along *\n  \
        space bath within A/1 .. B/2\n";
    let l = bimowl_core::resolve::MemLoader([("m".to_string(), model.to_string())].into());
    let p = bimowl_core::resolve::load("m", &l).0.unwrap();
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let (book, d) = mem("currency TRY\n\
        item FLOOR \"f\" unit m2 price 100\nitem WALL \"w\" unit m2 price 200\n\
        item CONC \"c\" unit m3 price 10\nitem MAS \"m\" unit m3 price 1\n\
        item OUT \"o\" unit m2 price 3\n\
        map FLOOR layer on slab material tile measure area\n\
        map WALL layer on walls material tile measure area\n\
        map CONC slab material concrete measure volume\n\
        map MAS wall measure volume\nmap OUT layer material render measure area\n");
    assert!(d.is_empty(), "{d:?}");
    let (c, d) = cost(&book, &t);
    let amount = |code: &str| c.lines.iter().find(|l| l.code == code).unwrap().amount;
    // 30 m2 of floor tile at 100, 6 m3 of concrete at 10
    assert_eq!((amount("FLOOR"), amount("CONC")), (300_000, 6_000));
    // the room is priced by what it wears; only the plaster is left
    let said: Vec<String> = d.iter().map(|d| d.message.clone()).collect();
    assert_eq!(said, ["no price for plaster on wall in 4 elements"]);
    // the price of a square metre of tile is not one of a metre of it
    let row = t.layers.iter().find(|x| x.0 == Face::Walls).unwrap();
    let foot = |m: &str| {
        let text = format!("currency TRY\nitem F \"f\" unit {m} price 1\nmap F layer measure ");
        let (book, _) = mem(&(text + if m == "m" { "length\n" } else { "area\n" }));
        matches_layer(&book.maps[0], Face::Skirting, &row.1)
    };
    assert!(foot("m") && !foot("m2"));
}

#[test]
fn a_layer_map_says_what_it_takes() {
    let bad = |map: &str| {
        let (_, d) = mem(&format!(
            "currency TRY\nitem A \"a\" unit m2 price 1\n{map}\n"
        ));
        format!("{}", d[0])
    };
    assert!(bad("map A layer on roof measure area").contains("a layer is not on \"roof\""));
    assert!(bad("map A layer measure height").contains("measures: area, volume, length"));
    assert!(bad("map A wall on slab measure area").contains("unknown map clause \"on\""));
}

#[test]
fn homes_by_hand() {
    use sale::{Unit, sale};
    let (b, d) = mem(
        "currency TRY\nprice home 60000 gross\nprice home 80000 net type P*\n\
        price home 20000 balcony\nprice home +1.5% storey\nprice home +5% looks s*\n\
        price home -4% level L00 rooms 1+1\nprice home round 1000\n",
    );
    assert!(d.is_empty(), "{d:?}");
    let unit = |name: &str, kind: &str, storey: i64, looks: &str| Unit {
        name: name.into(),
        kind: kind.into(),
        rooms: "1+1".into(),
        levels: vec![format!("L0{storey}")],
        storey,
        gross: 100_000,
        net: 80_500,
        balcony: 5_250,
        looks: vec![looks.into()],
    };
    let units = [
        unit("a", "A", 0, "sw"),
        unit("b", "A", 2, "n"),
        unit("c", "PH", 3, "s"),
    ];
    let (s, d) = sale(&b, &units);
    assert!(d.is_empty(), "{d:?}");
    let got: Vec<i64> = s
        .offers
        .iter()
        .map(|o| o.as_ref().unwrap().price / 100)
        .collect();
    // 100 x 60,000 + 5.25 x 20,000 = 6,105,000: 1 % more, 3 % more;
    // 80.5 x 80,000 + 105,000 = 6,545,000: 9.5 % more; to the nearest thousand
    assert_eq!(got, [6_166_000, 6_288_000, 7_167_000]);
    assert_eq!(s.total, got.iter().sum::<i64>() * 100);

    let (b, d) = mem(
        "currency TRY\nprice home 80000 net type P\nprice home 2% looks s\n\
        price flat 3\nprice home 5000\nprice home +1% side s\nprice home round 0\n",
    );
    let d: Vec<String> = d
        .iter()
        .map(|d| format!("{}:{} {}", d.line, d.col, d.code))
        .collect();
    assert_eq!(
        d,
        [
            "3:12 E0201",
            "4:7 E0201",
            "5:16 E0201",
            "6:16 E0201",
            "7:18 E0201"
        ]
    );
    let (s, d) = sale(&b, &units);
    assert_eq!((s.total, d.len()), (0, 2));
    assert_eq!((d[0].code, d[1].code), ("W0204", "W0205"));
}

/// Items may have a price, kg of CO2 or both; what no value covers is told.
#[test]
fn carbon_by_hand() {
    let (b, d) = mem(concat!(
        "item C \"Concrete\" unit m3 carbon 250.5 from \"EPD 1\"\n",
        "item W \"Wood\" unit m3 carbon -700\n",
        "item P \"Plaster\" unit m2\n",
        "item Q \"Paint\" unit m2 carbon x\n",
        "item R \"Tiles\" unit m2 carbon 5 from\n",
    ));
    let codes: Vec<String> = d
        .iter()
        .map(|d| format!("{}:{} {}", d.line, d.col, d.code))
        .collect();
    assert_eq!(codes, ["3:1 E0201", "4:31 E0201", "5:1 E0201"]);
    assert_eq!(
        (b.items[0].carbon, b.items[1].carbon),
        (Some(25050), Some(-70000))
    );
    assert_eq!(b.items[0].from.as_deref(), Some("EPD 1"));
    let src = "building \"T\"\ngrid x A B at 0 5000\ngrid y 1 2 at 0 5000\nlevel L at 0 use t\nlevel R at 3000\n\
               type wall W20 thickness 200 material concrete\ntype door D size 1000x2000\n\
               template t\n  wall W20 along 1\n  door D on 1 between A and B\n";
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let (p, d) = load("m.bimowl", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let (b, d) = mem(concat!(
        "currency TRY\n",
        "item C \"Concrete\" unit m3 carbon 250\n",
        "item F \"Formwork\" unit m2 price 300\n",
        "map C wall measure volume\n",
        "map F wall measure net_side_area\n",
    ));
    assert!(d.is_empty(), "{d:?}");
    let c = carbon::carbon(&b, &t);
    // 5.0 x 3.0 m less the door of 1.0 x 2.0, 0.2 m thick: 2.6 m3
    assert_eq!((c.of.total, c.of.lines.len()), (65_000, 1));
    assert_eq!(c.silent, [("F".into(), "Formwork".into(), 13_000, "m2")]);
    assert!(
        matches!(&c.of.unpriced[..], [(Kind::Door, _, 1)]),
        "{:?}",
        c.of.unpriced
    );
    // the same book as prices: the other item, and what it lacks is told
    let (c, d) = cost(&b, &t);
    assert_eq!(c.total, 390_000);
    assert!(d.iter().any(|d| d.code == "W0207" && d.line == 2), "{d:?}");
}

#[test]
fn energy_lines() {
    let (b, d) = mem(concat!(
        "energy heat carbon 0.201 from \"gas\"\n",
        "energy power carbon 0.4\n",
        "energy heat carbon 0.3\n",
        "energy wind carbon 0.3\n",
        "energy power carbon -1\n",
        "energy power 0.4\n",
    ));
    let codes: Vec<String> = d
        .iter()
        .map(|d| format!("{}:{} {}", d.line, d.col, d.code))
        .collect();
    assert_eq!(codes, ["3:8 E0202", "4:8 E0201", "5:21 E0201", "6:1 E0201"]);
    assert_eq!(b.energy.len(), 2);
    assert!(b.energy[0].carbon == 0.201 && b.energy[0].from.as_deref() == Some("gas"));
}

#[test]
fn wood_is_timber() {
    let pat = |w: &str| Some(w.to_string());
    assert!(of_material(&pat("timber"), "wood") && of_material(&pat("wood"), "timber"));
    assert!(of_material(&None, "wood") && !of_material(&pat("timber"), "masonry"));
}
