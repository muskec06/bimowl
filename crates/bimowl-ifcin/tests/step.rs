// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The STEP reader on our own IFC output, on a fixture with every token kind, and on
//! malformed files (one located error each).

use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_ifcin::{Value, parse};

fn example_ifc(ex: &str) -> (String, usize) {
    let root = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let p = load_sources(&format!("{root}/examples/{ex}/main.bimowl"), &FsLoader)
        .project
        .expect("example resolves");
    bimowl_ifc::write_counted(&p, &format!("{ex}.ifc"))
}

#[test]
fn reads_our_examples() {
    for ex in [
        "courtyard",
        "house",
        "bend",
        "villa",
        "timber-house",
        "podium-tower",
        "residential-6",
        "round-tower",
        "school",
        "tower-30",
    ] {
        let (text, n) = example_ifc(ex);
        let t = std::time::Instant::now();
        let f = parse(ex, &text).unwrap_or_else(|d| panic!("{d}"));
        let ms = t.elapsed().as_millis();
        assert_eq!(f.entities.len(), n, "{ex}");
        assert_eq!(f.schema(), ["IFC4"], "{ex}");
        assert_eq!(f.of_type("IFCPROJECT").count(), 1, "{ex}");
        assert!(f.of_type("IFCBUILDINGSTOREY").count() >= 3, "{ex}");
        // the target is under 1 s in a release build; debug builds get room
        let limit = if cfg!(debug_assertions) {
            20_000
        } else {
            1_000
        };
        assert!(ms < limit, "{ex}: {ms} ms");
        if std::env::var_os("STEP_TIMES").is_some() {
            eprintln!(
                "{ex}: {} entities, {} bytes, {ms} ms",
                f.entities.len(),
                text.len()
            );
        }
        let wall = f.of_type("IFCWALL").next().expect("walls");
        assert_eq!(wall.arg(0).as_str().map(str::len), Some(22), "GlobalId");
        let place = f.follow(wall.arg(5)).expect("placement");
        assert_eq!(place.name, "IFCLOCALPLACEMENT");
    }
}

const TOKENS: &str = r#"ISO-10303-21;
HEADER;
/* a comment */
FILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');
FILE_NAME('t.ifc','2026-01-01T00:00:00',('A'),('B'),'x','y','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,-1.5E3,2));
#2 = IFCDIRECTION ( ( 0. , 0. , 1. ) ) ;
#3=IFCPROPERTYSINGLEVALUE('It''s','\X2\00C700F6\X0\ \X\E9 \S\a \\',IFCLABEL('x'),$);
#4=IFCWALL('2O2Fr$t4X7Zf8NOew3FLOH',*,'W',$,$,#1,$,'t',.STANDARD.);
#5=IFCRELAGGREGATES('id',$,$,$,#4,(#1,#2));
#6=IFCPIXELTEXTURE(.T.,.F.,$,$,$,1,1,1,("0FF"));
ENDSEC;
END-ISO-10303-21;
"#;

#[test]
fn reads_every_token_kind() {
    let f = parse("t.ifc", TOKENS).unwrap_or_else(|d| panic!("{d}"));
    assert_eq!(f.entities.len(), 6);
    let p = f.get(1).unwrap();
    assert_eq!(
        p.arg(0),
        &Value::List(vec![Value::Real(0.0), Value::Real(-1500.0), Value::Int(2)])
    );
    assert_eq!(f.get(2).unwrap().name, "IFCDIRECTION");
    let s = f.get(3).unwrap();
    assert_eq!(s.arg(0).as_str(), Some("It's"));
    assert_eq!(s.arg(1).as_str(), Some("Çö é á \\"));
    assert_eq!(
        s.arg(2),
        &Value::Typed("IFCLABEL".into(), Box::new(Value::Str("x".into())))
    );
    let w = f.get(4).unwrap();
    assert_eq!(w.arg(1), &Value::Derived);
    assert_eq!(w.arg(8).as_enum(), Some("STANDARD"));
    assert_eq!(f.follow(w.arg(5)).unwrap().id, 1);
    assert_eq!(f.get(5).unwrap().arg(5).as_list().unwrap().len(), 2);
    assert_eq!(
        f.get(6).unwrap().arg(8),
        &Value::List(vec![Value::Binary("0FF".into())])
    );
    assert_eq!(f.counts().len(), 6);
}

#[test]
fn malformed_files_give_one_located_error() {
    let cases = [
        ("not a step file", "1:1 error E0604"),
        (&TOKENS.replace("#2 = IFC", "#1 = IFC"), "10:1 error E0602"),
        (
            &TOKENS.replace("#4,(#1,#2)", "#4,(#1,#9)"),
            "13:1 error E0603",
        ),
        (
            &TOKENS.replace("0.,-1.5E3,2)", "0.,-1.5E3,2"),
            "9:35 error E0601",
        ),
        (&TOKENS.replace("'W'", "'W"), "error E0601"),
        (&TOKENS.replace("END-ISO-10303-21;", ""), "error E0604"),
    ];
    for (text, want) in cases {
        let d = parse("t.ifc", text).expect_err(want).to_string();
        assert!(d.contains(want), "{d} — wanted {want}");
        assert!(d.starts_with("t.ifc:"), "{d}");
    }
}
