// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! End-to-end tests that run the built `bimowl` binary.

use std::process::{Command, Output};

fn bimowl(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .output()
        .expect("bimowl binary runs")
}

#[test]
fn a_closed_pipe_ends_quietly() {
    let house = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/house");
    for args in [["check", house], ["show", house], ["stats", house]] {
        // closed before the program starts, so that nothing depends on who is faster
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .args((args[0] == "show").then_some("*"))
            .stdout(writer)
            .output()
            .expect("bimowl binary runs");
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{args:?}");
        assert_eq!(out.status.code(), Some(141), "{args:?}");
    }
}

/// Blender gets the building faint and the pipes in the colours of the plans, or one line says why not.
#[test]
fn render_looks_through_the_building_at_its_pipes() {
    let villa = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/villa");
    let run = |shot: &str, more: &[&str], blender: &str| {
        let args = [
            "render",
            villa,
            "--shot",
            shot,
            "--services",
            "--blender",
            blender,
        ];
        let out = bimowl(&[&args, more].concat());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let none = run("living", &[], "/nonexistent/b");
    assert!(none.starts_with("bimowl render: shot \"living\" stands in a room\n  hint: "));
    let two = run("garden", &["--finish", "fast"], "/nonexistent/b");
    assert!(
        two.contains("--finish is for a shot without --services"),
        "{two}"
    );
    let gone = run("garden", &[], "/nonexistent/b");
    assert!(
        gone.starts_with("bimowl render: cannot run /nonexistent/b: "),
        "{gone}"
    );
}

#[test]
fn render_says_what_is_missing() {
    let house = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/house");
    let said = |args: &[&str]| {
        let out = bimowl(&[&["render", house], args].concat());
        assert_eq!(out.status.code(), Some(1));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert_eq!(
        said(&["--shot", "nope"]),
        "bimowl render: unknown shot \"nope\"\n  hint: shots: garden, evening, living\n"
    );
    assert_eq!(
        said(&["--path", "nope"]),
        "bimowl render: unknown path \"nope\"\n  hint: paths: tour\n"
    );
    let bad = said(&[
        "--path",
        "tour",
        "--draft",
        "--frames",
        "9..200",
        "--blender",
        "b",
    ]);
    assert_eq!(
        bad,
        "bimowl render: bad --frames 9..200\n  hint: --frames 1..144\n"
    );
    let none = said(&["--draft", "--shot", "garden", "--blender", "/nonexistent/b"]);
    assert!(none.starts_with("bimowl render: cannot run /nonexistent/b: "));
}

#[test]
fn draw_as_dwg_needs_a_converter() {
    let house = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/house");
    let out = bimowl(&[
        "draw",
        house,
        "--level",
        "L00",
        "--dwg",
        "--converter",
        "/nowhere/x",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        said.starts_with(
            "bimowl draw: no converter /nowhere/x\n  hint: install ODA File Converter"
        ),
        "{said}"
    );
    assert_eq!(said.lines().count(), 2, "{said}");
}

#[test]
fn assets_lists_licences_and_what_is_there() {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .arg("assets")
        .env("XDG_CACHE_HOME", "/nonexistent")
        .output()
        .expect("bimowl binary runs");
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.starts_with("brick Bricks085 CC0-1.0 not fetched\n"),
        "{said}"
    );
    assert!(said.lines().all(|l| l.contains(" CC0-1.0 ")), "{said}");
}

#[test]
fn version_prints_workspace_version() {
    let out = bimowl(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("bimowl {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn no_arguments_prints_help() {
    let out = bimowl(&[]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("bimowl — "));
}

#[test]
fn unknown_command_exits_2_with_hint() {
    let out = bimowl(&["frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown command \"frobnicate\""));
    assert!(err.contains("hint:"));
}

fn golden(rel: &str) -> String {
    format!("{}/../../tests/golden/{rel}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn check_ok_prints_summary_and_exits_0() {
    let out = bimowl(&["check", &golden("resolve/multi")]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "ok: 2 levels, 2 slabs, 8 columns\n"
    );
}

#[test]
fn check_broken_file_prints_located_diagnostics_and_exits_1() {
    let out = bimowl(&["check", &golden("resolve/err-names.bimowl")]);
    assert_eq!(out.status.code(), Some(1));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("err-names.bimowl:14:17 error E0101 unknown axis \"D\""),
        "{s}"
    );
    assert!(s.trim_end().ends_with("13 errors"), "{s}");
}

#[test]
fn check_without_path_exits_2() {
    let out = bimowl(&["check"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("hint:"));
}

#[test]
fn build_writes_ifc_and_reports_counts() {
    let out_path = std::env::temp_dir().join("bimowl-cli-test-house.ifc");
    let out_s = out_path.to_str().unwrap();
    let out = bimowl(&["build", &golden("../../examples/house"), "-o", out_s]);
    assert!(out.status.success(), "{out:?}");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.starts_with(&format!("wrote {out_s}: ")), "{s}");
    assert!(s.contains(" 60 elements, "), "{s}");
    let ifc = std::fs::read_to_string(&out_path).unwrap();
    assert!(ifc.starts_with("ISO-10303-21;") && ifc.contains("IFCWALL("));
    let _ = std::fs::remove_file(&out_path);
}

#[test]
fn preview_writes_svg_for_one_level() {
    let out_path = std::env::temp_dir().join("bimowl-cli-test-house-l00.svg");
    let out_s = out_path.to_str().unwrap();
    let out = bimowl(&[
        "preview",
        &golden("../../examples/house"),
        "--level",
        "L00",
        "-o",
        out_s,
    ]);
    assert!(out.status.success(), "{out:?}");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.starts_with(&format!("wrote {out_s}: ")), "{s}");
    let svg = std::fs::read_to_string(&out_path).unwrap();
    assert!(svg.contains("data-id=\"L00/") && !svg.contains("data-id=\"L01/"));
    let _ = std::fs::remove_file(&out_path);
}

#[test]
fn test_reports_failures_on_the_brief() {
    let brief = golden("test/tower-fail.req");
    let out = bimowl(&[
        "test",
        &golden("../../examples/tower-30"),
        "--brief",
        &brief,
    ]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let got = String::from_utf8_lossy(&out.stdout).replace(&brief, "tower-fail.req");
    let path = std::path::Path::new(&golden("test/tower-fail.out")).to_path_buf();
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), got);
    let ok = bimowl(&["test", &golden("../../examples/house")]);
    assert!(ok.status.success(), "{ok:?}");
}

#[test]
fn massing_is_judged_before_there_are_walls() {
    let (model, brief) = (golden("test/massing.bimowl"), golden("test/massing.req"));
    let run = |args: &[&str]| {
        let out = bimowl(args);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        (out.status.code(), text)
    };
    let mut got = String::new();
    for args in [
        &["check", &model][..],
        &["test", &model, "--brief", &brief],
        &["test", &model, "--brief", &brief, "--json"],
        &["qto", &model, "--by", "use"],
    ] {
        let (code, text) = run(args);
        assert_eq!(code, Some(0), "{args:?}: {text}");
        got += &text.replace(&brief, "massing.req");
    }
    let (code, _) = run(&["test", &model, "--brief", &brief, "--final"]);
    assert_eq!(code, Some(1), "open requirements fail a finished design");
    let path = golden("test/massing.out");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), got);
}

/// `show` and `where` on the tower, as a golden (paths made relative to the repo).
#[test]
fn show_and_where_on_the_tower() {
    let tower = golden("../../examples/tower-30");
    let mut got = String::new();
    for args in [
        vec!["show", &tower, "L05/column/B-2"],
        vec!["show", &tower, "RF/wall/*"],
        vec!["where", &tower, "main.bimowl:72"],
        vec!["where", &tower, "main.bimowl:113"],
    ] {
        let out = bimowl(&args);
        assert!(out.status.success(), "{out:?}");
        got += &format!("$ bimowl {}\n", args.join(" "));
        got += &String::from_utf8_lossy(&out.stdout);
    }
    let got = got.replace(&tower, "examples/tower-30");
    let path = std::path::Path::new(&golden("lookup/tower.out")).to_path_buf();
    if std::env::var_os("BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), got);
    // the typical floor's column line makes 48 columns on each of 29 levels
    assert!(got.contains("L01..L29      48 each"), "{got}");
    assert!(got.contains("(template typical)"));
}

#[test]
fn edit_replaces_one_line_and_checks() {
    let dir = std::env::temp_dir().join(format!("bimowl-edit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.bimowl");
    let src = std::fs::read_to_string(golden("../../examples/house/main.bimowl")).unwrap();
    std::fs::write(&file, &src).unwrap();
    let f = file.to_str().unwrap();
    let ok = bimowl(&[
        "edit",
        f,
        "--line",
        "35",
        "--old",
        "  wall W30 along 1, 3",
        "--new",
        "  wall W20 along 1, 3",
        "--check",
        f,
    ]);
    let text = String::from_utf8_lossy(&ok.stdout);
    assert!(
        ok.status.success() && text.contains("replaced") && text.contains("ok: "),
        "{text}"
    );
    let after = std::fs::read_to_string(&file).unwrap();
    assert_eq!(after.lines().nth(34), Some("  wall W20 along 1, 3"));
    assert_eq!(after.lines().count(), src.lines().count());
    // a stale edit changes nothing
    let stale = bimowl(&[
        "edit",
        f,
        "--line",
        "34",
        "--old",
        "  wall W30 along 1, 3",
        "--new",
        "x",
    ]);
    assert_eq!(stale.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&stale.stdout).contains("E0903"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), after);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn draw_plans_as_svg() {
    let dir = std::env::temp_dir().join(format!("bimowl-draw-{}", std::process::id()));
    let house = dir.join("house.svg");
    let out = bimowl(&[
        "draw",
        &golden("../../examples/house"),
        "--level",
        "L00",
        "-o",
        house.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{out:?}");
    let svg = std::fs::read_to_string(&house).unwrap().replace(
        &golden("../../examples/house/main.bimowl"),
        "examples/house/main.bimowl",
    );
    let path = std::path::Path::new(&golden("draw/house-L00.svg")).to_path_buf();
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &svg).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), svg);
    let all = bimowl(&[
        "draw",
        &golden("../../examples/tower-30"),
        "--all",
        "-o",
        dir.to_str().unwrap(),
    ]);
    let text = String::from_utf8_lossy(&all.stdout);
    // 32 level plans, the plot, the foundations, the declared section, four elevations, doors, rooms, cover
    assert!(all.status.success() && text.lines().count() == 42, "{text}");
    let plans: Vec<&str> = text.lines().filter(|l| l.contains("-30-L")).collect();
    assert!(plans.iter().all(|l| l.contains(" 1:200,")), "{plans:?}");
    let sheet = |n: &str| std::fs::read_to_string(dir.join(format!("tower-30-{n}.svg"))).unwrap();
    for (name, number) in [
        ("site", "001"),
        ("B01", "101"),
        ("RF", "132"),
        ("west", "504"),
    ] {
        let number = format!(">{number}<");
        assert!(
            sheet(name).contains(&number) && sheet("cover").contains(&number),
            "{name}"
        );
    }
    let no = bimowl(&[
        "draw",
        &golden("../../examples/house"),
        "--all",
        "--paper",
        "B2",
    ]);
    assert_eq!(no.status.code(), Some(2));
    assert!(dir.join("tower-30-north.svg").exists());
    assert!(dir.join("tower-30-site.svg").exists());
    let none = bimowl(&["draw", &golden("../fixtures/catalogue"), "--site"]);
    let text = String::from_utf8_lossy(&none.stdout);
    assert!(
        !none.status.success() && text.contains("has no site"),
        "{text}"
    );
    assert!(dir.join("tower-30-S1.svg").exists());
    let l05 = std::fs::metadata(dir.join("tower-30-L05.svg"))
        .unwrap()
        .len();
    assert!(l05 < 300_000, "tower plan {l05} bytes");
    let bad = bimowl(&["draw", &golden("../../examples/house"), "--level", "L9"]);
    assert_eq!(bad.status.code(), Some(1));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn import_summarises_a_foreign_ifc() {
    let ifc = golden("ifcin/foreign.ifc");
    let out = bimowl(&["import", &ifc, "--stats"]);
    let text = String::from_utf8_lossy(&out.stdout).replace(&ifc, "foreign.ifc");
    assert!(out.status.success(), "{text}");
    let path = golden("ifcin/foreign.out");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text);
    let short = bimowl(&["import", &ifc]);
    assert_eq!(
        String::from_utf8_lossy(&short.stdout).lines().count(),
        2,
        "one warning and the summary"
    );
    let bad = bimowl(&["import", &golden("../../examples/house/main.bimowl")]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stdout).contains("E0604"));
}

/// Our house written as IFC and read back gives the same answers through every reading command.
#[test]
fn reading_commands_accept_ifc() {
    let dir = std::env::temp_dir().join(format!("bimowl-ifcin-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let house = golden("../../examples/house");
    let ifc = dir.join("house.IFC").to_str().unwrap().to_string();
    assert!(bimowl(&["build", &house, "-o", &ifc]).status.success());
    let run = |args: &[&str]| {
        let o = bimowl(args);
        assert!(o.status.success(), "{args:?}: {o:?}");
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let prices = golden("../../examples/sample.prices");
    for args in [
        vec!["check"],
        vec!["qto", "--by", "element", "--json"],
        vec!["cost", "--prices", &prices],
    ] {
        let with = |path: &str| {
            let mut a = vec![args[0], path];
            a.extend(&args[1..]);
            // the IFC lists doors after their walls, our model in source order
            let mut l: Vec<String> = run(&a)
                .lines()
                .map(|l| l.trim_end_matches(',').to_string())
                .collect();
            l.sort();
            l
        };
        assert_eq!(with(&ifc), with(&house), "{args:?}");
    }
    assert!(run(&["clash", &ifc]).contains("60 elements, 0 clashes"));
    // a rule of the model is not in the IFC
    let ours = run(&["structure", &house]);
    let ours = ours.replace(
        "kN/m2, rule 0..150",
        "kN/m2; say what the soil takes: rule footing pressure max 200",
    );
    assert_eq!(run(&["structure", &ifc]), ours);
    assert!(
        run(&["structure", &ifc]).contains("bearing walls     14: 5 on the ground, 9 on walls")
    );
    assert!(run(&["stats", &ifc]).contains("wall"));
    assert!(run(&["show", &ifc, "L00/wall/1.*"]).contains("house.IFC:"));
    let svg = dir.join("p.svg");
    for view in [["--level", "L00"], ["--elevation", "north"]] {
        run(&["draw", &ifc, view[0], view[1], "-o", svg.to_str().unwrap()]);
    }
    run(&["preview", &ifc, "-o", svg.to_str().unwrap()]);
    for refused in [
        vec!["build", ifc.as_str()],
        vec!["edit", &ifc, "--line", "1", "--old", "a", "--new", "b"],
    ] {
        let o = bimowl(&refused);
        assert_eq!(o.status.code(), Some(1), "{refused:?}");
        assert!(String::from_utf8_lossy(&o.stdout).contains("only reads"));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn set_changes_a_parameter_for_one_run() {
    let tower = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/tower-30");
    for bay in ["7500", "8.4m"] {
        let o = bimowl(&["check", tower, "--set", &format!("bay={bay}")]);
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        assert!(o.status.success(), "{bay}: {text}");
        assert!(text.contains("ok: 32 levels"), "{text}");
    }
    let area = |args: &[&str]| {
        let o = bimowl(args);
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let base = area(&["qto", tower]);
    assert_eq!(base, area(&["qto", tower, "--set", "bay=1,bay=8100"]));
    assert_ne!(base, area(&["qto", tower, "--set", "bay=9000"]));

    let o = bimowl(&["check", tower, "--set", "bax=9000"]);
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text.contains("E0027 --set bax: the model has no `let bax`\n  hint: did you mean bay?"),
        "{text}"
    );
    for bad in [
        &["check", tower, "--set"][..],
        &["check", tower, "--set", "bay"],
    ] {
        assert_eq!(bimowl(bad).status.code(), Some(2));
    }
}

#[test]
fn compare_puts_options_side_by_side() {
    let (model, brief) = (golden("compare/options.bimowl"), golden("compare/ok.req"));
    let tower = golden("../../examples/tower-30");
    let dir = std::env::temp_dir().join(format!("bimowl-compare-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ifc = dir.join("wide.ifc");
    let ifc = ifc.to_str().unwrap();
    assert!(
        bimowl(&["build", &model, "--option", "wide", "-o", ifc])
            .status
            .success()
    );
    let mut got = String::new();
    for args in [
        &["compare", &tower][..],
        &["check", &tower],
        &["check", &model],
        &["check", &model, "--option", "same"],
        &["check", &model, "--option", "slim"],
        &["compare", &model],
        &[
            "compare",
            &model,
            "--options",
            "wide,taller",
            "--brief",
            &brief,
        ],
        &[
            "compare",
            &model,
            "--options",
            "taller",
            "--option",
            "wide",
            "--json",
        ],
        &["compare", &model, "--options", "wide", "--set", "deep=6000"],
        &["compare", &model, ifc],
        &["compare", &golden("../../examples/house")],
    ] {
        let out = bimowl(args);
        got += &format!("$ {}\n", args.join(" "));
        got += &String::from_utf8_lossy(&out.stdout);
        got += &format!("exit {}\n\n", out.status.code().unwrap_or(-1));
    }
    let got = got
        .replace(ifc, "wide.ifc")
        .replace(&golden("../../"), "")
        .replace(&golden(""), "");
    let path = golden("compare/session.out");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), got);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn changes_lists_what_the_new_state_has() {
    let (old, new) = (golden("changes/old.bimowl"), golden("changes/new.bimowl"));
    let book = golden("../../examples/sample.prices");
    let mut got = String::new();
    for args in [
        &["changes", &old, &new, "--prices", &book][..],
        &["changes", &old, &old],
        &["changes", &new, &old, "--json"],
        &["changes", &old, "away.bimowl"],
        &["changes", &old, "issue.ifc"],
        &["changes", &old],
    ] {
        let out = bimowl(args);
        got += &format!("$ {}\n", args.join(" "));
        got += &String::from_utf8_lossy(&out.stdout);
        got += &String::from_utf8_lossy(&out.stderr);
        got += &format!("exit {}\n\n", out.status.code().unwrap_or(-1));
    }
    // the words of the system for a file that is not there
    let windows = "The system cannot find the file specified.";
    let got = got
        .replace(windows, "No such file or directory")
        .replace(&golden("../../"), "")
        .replace(&golden(""), "");
    let path = golden("changes/session.out");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), got);
}

#[test]
fn build_writes_the_glb_alone() {
    let dir = std::env::temp_dir().join(format!("bimowl-glb-alone-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .current_dir(&dir)
            .args(["build", &golden("../fixtures/refit")])
            .args(args)
            .status()
            .expect("run bimowl")
            .code()
    };
    let left = || {
        let all = std::fs::read_dir(&dir).expect("temp dir").flatten();
        let mut all: Vec<_> = all.map(|f| f.file_name()).collect();
        all.sort();
        all
    };
    assert_eq!(run(&["--no-ifc"]), Some(2), "nothing to write");
    assert_eq!(run(&["--no-ifc", "--glb", "a.glb"]), Some(0));
    assert_eq!(left(), ["a.glb"]);
    assert_eq!(run(&["-o", "a.ifc", "--glb", "b.glb"]), Some(0));
    let read = |name: &str| std::fs::read(dir.join(name)).expect("glb");
    assert_eq!(read("a.glb"), read("b.glb"));
    std::fs::remove_dir_all(&dir).expect("temp dir");
}

#[test]
fn works_tells_what_comes_down_and_what_is_new() {
    let model = golden("../fixtures/refit");
    let book = golden("../fixtures/refit/refit.prices");
    let plain = golden("changes/old.bimowl");
    let twice = golden("resolve/err-works.bimowl");
    let before = golden("resolve/err-works-before.bimowl");
    let mut got = String::new();
    for args in [
        &["works", &model, "--prices", &book][..],
        &["works", &model, "--before", "--json"],
        &["cost", &model, "--prices", &book],
        &["check", &model, "--before"],
        &["works", &plain],
        &["check", &plain, "--before"],
        &["check", &twice],
        &["check", &before],
        &["works"],
    ] {
        let out = bimowl(args);
        got += &format!("$ {}\n", args.join(" "));
        got += &String::from_utf8_lossy(&out.stdout);
        got += &String::from_utf8_lossy(&out.stderr);
        got += &format!("exit {}\n\n", out.status.code().unwrap_or(-1));
    }
    let got = got
        .replace(&golden("../"), "tests/")
        .replace(&golden(""), "");
    let path = golden("changes/works.out");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), got);
}

#[test]
fn edit_puts_several_lines_for_one() {
    let dir = std::env::temp_dir().join(format!("bimowl-edit-lines-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("m.bimowl");
    let f = file.to_str().unwrap();
    std::fs::write(&file, "a\r\nb\r\nc\r\n").unwrap();
    let edit = |line: &str, old: &str, new: &str| {
        let o = bimowl(&["edit", f, "--line", line, "--old", old, "--new", new]);
        assert!(o.status.success(), "{o:?}");
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    assert!(edit("2", "b", "x\ny\n").contains("later lines moved down by 1"));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "a\r\nx\r\ny\r\nc\r\n"
    );
    edit("4", "c", "");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "a\r\nx\r\ny\r\n\r\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn edit_takes_many_places_and_finds_lines_that_moved() {
    let dir = std::env::temp_dir().join(format!("bimowl-edit-many-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("m.bimowl");
    let f = file.to_str().unwrap();
    let edit = |args: &[&str]| {
        let o = bimowl(&[&["edit", f], args].concat());
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    };
    let now = || std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, "a\nb\nc\nb\nd\ne").unwrap();
    // lines count as before the call: the first edit adds one, the second still finds its line 4
    let (ok, said) = edit(&[
        "--line", "1", "--old", "a", "--new", "a1\na2", "--line", "4", "--old", "b", "--new", "B",
        "--old", "d\ne", "--new", "D",
    ]);
    assert!(ok, "{said}");
    assert_eq!(now(), "a1\na2\nb\nc\nB\nD");
    assert!(said.contains("later lines moved up by 1"), "{said}");
    // the line has moved, the text stands there once
    let (ok, said) = edit(&["--line", "2", "--old", "c", "--new", "C"]);
    assert!(ok && said.contains(":4 replaced (not at 2"), "{said}");
    // a line past the end of the file: where the text stands is told
    let (ok, said) = edit(&["--line", "99", "--old", "C", "--new", "C"]);
    let hint = "E0902 no line 99 (file has 6 lines)\n  hint: line 4 reads so: --line 4";
    assert!(!ok && said.contains(hint), "{said}");
    // one of two does not fit: nothing changes
    let before = now();
    let (ok, said) = edit(&["--old", "C", "--new", "x", "--old", "q", "--new", "y"]);
    assert!(
        !ok && said.contains("E0903") && said.contains("nothing replaced"),
        "{said}"
    );
    std::fs::write(&file, "b\nb\n").unwrap();
    let (ok, said) = edit(&["--old", "b", "--new", "x"]);
    assert!(!ok && said.contains("stands on lines 1, 2"), "{said}");
    let (ok, said) = edit(&[
        "--line", "1", "--old", "b", "--new", "x", "--old", "b\nb", "--new", "y",
    ]);
    assert!(!ok && said.contains("two edits of one line"), "{said}");
    assert_ne!(before, now());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `test --final` is the one verdict: a brief that is met is not enough while `check` or
/// `clash` finds something.
#[test]
fn final_test_needs_check_and_clash_too() {
    let dir = std::env::temp_dir().join("bimowl-cli-final");
    std::fs::create_dir_all(&dir).unwrap();
    let brief = dir.join("brief.req");
    std::fs::write(&brief, "brief \"T\"\nrequire levels = 2\n").unwrap();
    let base = "building \"T\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 6000\nlevel L00 at 0 use typ\n\
                level L01 at 3000\ntype wall W20 thickness 200 material concrete\n\
                type column C40 section 400x400 material concrete\n";
    let on = "template typ\n  wall W20 along 1\n";
    let clash = "  column C40 at A/1+(3000,150)\n  column C40 at A/1+(3000,250) as twin\n";
    let run = |name: &str, text: &str, more: &[&str]| {
        let f = dir.join(format!("{name}.bimowl"));
        std::fs::write(&f, text).unwrap();
        let mut a = vec![
            "test",
            f.to_str().unwrap(),
            "--brief",
            brief.to_str().unwrap(),
        ];
        a.extend(more);
        let out = bimowl(&a);
        let s = String::from_utf8_lossy(&out.stdout).into_owned();
        (out.status.code(), s)
    };
    let last = |s: &str| s.lines().last().unwrap_or_default().to_string();

    let good = format!("{base}{on}");
    let (code, s) = run("good", &good, &["--final"]);
    assert_eq!(code, Some(0), "{s}");
    assert!(
        last(&s).starts_with("done: ") && last(&s).contains("all 1 requirements"),
        "{s}"
    );
    // plain `test` says what it always said
    assert!(!run("good", &good, &[]).1.contains("done"));

    // only `check` fails: an option that does not resolve
    let option = format!("{base}option bad\n  level L01 at 4000 use nothing\n{on}");
    assert_eq!(run("option", &option, &[]).0, Some(0));
    let (code, s) = run("option", &option, &["--final"]);
    assert_eq!(code, Some(1), "{s}");
    assert_eq!(
        last(&s).split(',').nth(1),
        Some(" left: 1 check error"),
        "{s}"
    );
    assert!(s.contains(" error E"), "{s}");

    // only `clash` fails
    let twin = format!("{base}{on}{clash}");
    assert_eq!(run("twin", &twin, &[]).0, Some(0));
    let (code, s) = run("twin", &twin, &["--final"]);
    assert_eq!(code, Some(1), "{s}");
    assert!(
        last(&s).starts_with("not done, left: ") && last(&s).contains("clash"),
        "{s}"
    );
    assert!(s.contains("C0001"), "{s}");
    let (code, s) = run("twin", &twin, &["--final", "--json"]);
    assert_eq!(code, Some(1), "{s}");
    assert!(
        s.contains("\"done\":false") && s.contains("\"left\":[\""),
        "{s}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// What makes an element no plain box is one more line of `show`.
#[test]
fn show_names_curves_leans_and_falls() {
    for (model, glob, want) in [
        (
            "round",
            "L00/wall/front",
            "  curved, bows 3000 mm south, radius 19875 mm",
        ),
        ("raking", "L00/column/front.1", "  leans 1500 mm south"),
        ("roofs", "RF/slab/house", "  falls 60 % north south"),
    ] {
        let model = golden(&format!("../fixtures/{model}"));
        let out = bimowl(&["show", &model, glob]);
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(s.lines().any(|l| l == want), "{s}");
    }
}

/// A brief that asks for more bays than fit is told what stands in the way.
#[test]
fn short_of_bays_says_why() {
    let dir = std::env::temp_dir().join(format!("bimowl-bays-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("main.bimowl"),
        "building \"P\"\ngrid x A..D every 8000\ngrid y 1..3 every 9000\nlevel B1 at -3000\n\
         level L00 at 0\ntype slab S20 thickness 200 material concrete\n\
         type column C60 section 600x600 material concrete\noverride B1\n  \
         slab S20 within A/1 .. D/3\n  column C60 at */1\n  parking along 1 from A to D aisle north as front\n",
    )
    .unwrap();
    std::fs::write(dir.join("brief.req"), "brief \"P\"\nrequire parking >= 9\n").unwrap();
    let out = bimowl(&["test", dir.to_str().unwrap()]);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("parking count is 6, required >= 9"), "{s}");
    assert!(
        s.contains("B1/parking/front has 6 of 9 bays, the rest taken by column B-1, column C-1"),
        "{s}"
    );
    assert!(s.contains("is 7400 mm, 3 bays need 7500"), "{s}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two known buildings that agents wrote from memory stay readable (docs/reports).
#[test]
fn famous_buildings_still_resolve() {
    for (model, clashes) in [
        ("savoye", "125 elements, 0 clashes"),
        ("guggenheim", "758 elements"),
    ] {
        let model = golden(&format!("../fixtures/{model}"));
        let out = bimowl(&["check", &model]);
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(s.contains("ok with "), "{s}");
        let out = bimowl(&["clash", &model]);
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(s.contains(clashes), "{s}");
    }
}

/// Floors half a storey apart: walls end at walls of the other half, stairs go from half to half, and a
/// plan shows both.
#[test]
fn half_storeys_know_each_other() {
    let model = golden("../fixtures/split");
    let run = |a: &[&str]| String::from_utf8_lossy(&bimowl(a).stdout).to_string();
    let s = run(&["check", &model]);
    assert!(s.starts_with("ok: 7 levels, "), "{s}");
    let s = run(&["clash", &model]);
    assert!(s.contains("82 elements, 0 clashes"), "{s}");
    let svg = std::env::temp_dir().join(format!("bimowl-split-{}.svg", std::process::id()));
    let out = svg.to_str().unwrap();
    run(&["draw", &model, "--level", "L00", "-o", out]);
    let s = std::fs::read_to_string(&svg).unwrap();
    let _ = std::fs::remove_file(&svg);
    assert!(s.contains("E01 +1.500"), "the half beside is named");
}

/// Over the budget, `test` sets the floor of the model against the rooms the brief asks for.
#[test]
fn too_much_floor_is_said_with_the_cost() {
    let dir = std::env::temp_dir().join(format!("bimowl-size-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write(
        "main.bimowl",
        "building \"Large\"\ngrid x A B C at 0 10000 20000\ngrid y 1 2 at 0 10000\nlevel L00 at 0 use t\n\
         type slab S20 thickness 200 material concrete\ntemplate t\n  slab S20 within A/1 .. C/2\n\
         \x20 space office within A/1 .. B/2\n  space store within B/1 .. C/2\n",
    );
    write(
        "own.prices",
        "currency TRY\nitem S \"Slabs\" unit m3 price 1000\nmap S slab measure volume\n",
    );
    // 200 m2 of floor, 40 m3 of concrete
    let run = |most: u32, rooms: &str| {
        let text =
            format!("brief \"Small\"\nprices \"own.prices\"\n{rooms}require cost <= {most}\n");
        write("brief.req", &text);
        let out = bimowl(&["test", dir.to_str().unwrap()]);
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let rooms = "require space type office area >= 40 m2\nrequire space type store area >= 90 m2\n";
    let hint = "hint: 200 m2 of floor for 130 m2 of rooms asked for; office has 100 of 40\n";
    let out = run(30000, rooms);
    assert!(out.contains(hint), "{out}");
    // nothing to say inside the budget, or to a brief that asks for no rooms
    assert!(!run(50000, rooms).contains("of floor for"));
    assert!(!run(30000, "").contains("of floor for"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A plant room of 5 m2 on a floor of 100 m2, and a bath 3 m from its shaft.
#[test]
fn services_and_a_share_of_the_gross_area() {
    let dir = std::env::temp_dir().join(format!("bimowl-services-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("main.bimowl");
    let text = "building \"Plant\"\ngrid x A B at 0 10000\ngrid y 1 2 at 0 10000\n\
        type slab S20 thickness 200 material concrete\nlevel L00 at 0 use t\nlevel L01 at 3000 use u\n\
        shaft riser within A/1 .. A/1+(1000,1000) levels L00..L01 for drain\nneeds bath drain\n\
        rule room shaft max 2000\ntemplate t\n  slab S20 within A/1 .. B/2\n\
        \x20 space plant within A/2+(0,-1000) .. A/2+(5000,0)\n\
        \x20 space bath within A/1+(4000,0) .. A/1+(6000,2000) as bath\ntemplate u\n  slab S20 within A/1 .. B/2\n";
    std::fs::write(&model, text).unwrap();
    let brief = dir.join("brief.req");
    let req = "brief \"Plant\"\nrequire space type plant area >= 5 % of gross\n\
        require space type plant area >= 6 % of gross\n";
    std::fs::write(&brief, req).unwrap();
    let run = |args: &[&str]| {
        let out = bimowl(args);
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
        )
    };
    let path = dir.to_str().unwrap();
    let (code, out) = run(&["test", path]);
    assert_eq!(code, Some(1));
    assert!(
        out.contains(":3:1 error T0001 space type plant area is 5 % (5 m2 of 100 m2), required >= 6 % of gross"),
        "{out}"
    );
    assert!(out.contains("1 passed, 1 failed"), "{out}");
    let (code, out) = run(&["services", path]);
    assert_eq!(code, Some(1));
    for want in [
        "    riser: 1 room on L00, farthest 3000 mm (L00/space/bath)",
        "W0530 L00/space/bath is 3000 mm from riser, the nearest shaft for drain (max 2000)",
        "services: 1 warning\n",
    ] {
        assert!(out.contains(want), "{out}");
    }
    let (_, out) = run(&["services", path, "--json"]);
    assert!(
        out.contains("\"shaft\":\"riser\",\"distance_mm\":3000,\"max_mm\":2000"),
        "{out}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Each mistake with a run gives one located message, and `clash` agrees.
#[test]
fn check_says_whether_runs_fit() {
    let base = "building \"Void\"\ngrid x A B M C at 0 6000 9000 12000\ngrid y 1 2 at 0 6000\n\
        type slab S20 thickness 200 material concrete\n\
        type wall C20 thickness 200 material concrete\ntype wall W10 thickness 100 material gypsum\n\
        type door D90 size 900x2100\n\
        type beam B60 section 300x600 material concrete\ntype column C30 section 300x300 material concrete\n\
        type duct SUP section 400x200 medium air\n\
        level L00 at 0 use low\nlevel L01 at 3500 use up\n\
        finish hall ceiling board drop 500\n\
        template up\n  slab S20 within A/1 .. C/2\n  beam B60 along M\n\
        template low\n  column C30 at */*\n  slab S20 within A/1 .. C/2\n\
        \x20 space hall within A/1 .. B/2 as a\n  space store within B/1 .. C/2 as b\n";
    let run = |name: &str, more: &str| {
        let dir = std::env::temp_dir().join(format!("bimowl-void-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("m.bimowl");
        std::fs::write(&file, format!("{base}{more}")).unwrap();
        let said = |cmd: &str| {
            let out = bimowl(&[cmd, file.to_str().unwrap()]);
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            // thick columns and a wall with free ends are not the point here
            let ours =
                |l: &&str| l.contains(" warning ") && !l.contains("W0519") && !l.contains("W0502");
            let warned = text.lines().filter(ours);
            let short = |l: &str| l.split_once("m.bimowl:").unwrap().1.to_string();
            warned.map(short).collect::<Vec<_>>()
        };
        let all = (said("check"), said("clash"));
        std::fs::remove_dir_all(&dir).unwrap();
        all
    };
    let (none, no) = (Vec::<String>::new(), Vec::<String>::new());
    assert_eq!(
        run(
            "clean",
            "  duct SUP along 1 from A to B offset 3000 under slab\n"
        ),
        (none, no)
    );
    // 200 deep under a slab of 200: 3050 to 3250, the beam goes down to 2900
    let hit = "22:3 warning C0001 L00/duct/d clashes with L01/beam/M.1-2 (0.024 m3)".to_string();
    let deep = "  duct SUP along 1 offset 3000 under slab as d\n";
    assert_eq!(run("beam", deep), (vec![hit.clone()], vec![hit]));
    // the ceiling is 2800 to 2812.5, the duct hangs down to 2600
    let low = "  duct SUP along 1 from A to B offset 3000 under slab gap 500 as d\n";
    let said = "22:3 warning W0533 L00/duct/d reaches 213 mm below the top of the ceiling of \
        L00/space/a";
    assert_eq!(run("ceiling", low).0, [said]);
    // 2600 is what is left there
    let (said, _) = run(
        "height",
        &format!("{low}rule room height min 2700 for hall\n"),
    );
    let two = "20:3 warning W0534 L00/space/a has 2600 mm clear under L00/duct/d (min 2700)";
    assert!(said.len() == 2 && said.iter().any(|x| x == two), "{said:?}");
    // a core wall, a partition beside it, and the core wall with an opening
    let through = |wall: &str| {
        let way = "  duct SUP along 1 from A to B offset 3000 under slab as d\n";
        run(
            "wall",
            &format!("{way}  wall {wall} from A/1+(3000,1000) to A/2+(3000,-1000) as w\n"),
        )
    };
    let said = "22:3 warning W0535 L00/duct/d goes through bearing wall L00/wall/w";
    assert_eq!(through("C20").0, [said]);
    assert!(through("W10").0.is_empty() && through("W10").1.is_empty());
    // along a partition is no way through it
    let inside = "  duct SUP along 1 from A to B offset 3000 under slab as d\n  \
        wall W10 along 1 from A to B offset 3000 as w\n";
    let said = run("inside", inside);
    assert!(said.0.len() == 1 && said.0[0].contains("C0001"), "{said:?}");
    assert_eq!(said.0, said.1);
    let hole = "  duct SUP along 1 from A to B offset 3000 under slab as d\n  \
        wall C20 from A/1+(3000,1000) to A/2+(3000,-1000) as w\n  \
        opening in w at 1700 size 600x300 sill 3000\n";
    assert_eq!(run("hole", hole).0, Vec::<String>::new());
    // two that cross: the hint names a `gap` for either, and that one does it
    let cross = |gap: &str| {
        let way = "  duct SUP along 1 from A to B offset 3000 under slab as d\n";
        format!("{way}  duct SUP along A from 1 to 2 offset 3000 under slab{gap} as e\n")
    };
    let said = run("cross", &cross("")).0;
    assert!(
        said.len() == 1 && said[0].contains("C0001 L00/duct/d clashes with L00/duct/e"),
        "{said:?}"
    );
    let dir = std::env::temp_dir().join(format!("bimowl-apart-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.bimowl"), format!("{base}{}", cross(""))).unwrap();
    let out = bimowl(&["check", dir.to_str().unwrap()]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    std::fs::remove_dir_all(&dir).unwrap();
    // 50 as it is, 200 of duct, 20 between them
    let hint = "hint: `gap 270` on d or `gap 270` on e clears the other";
    assert!(text.contains(hint), "{text}");
    assert_eq!(run("apart", &cross(" gap 270")).0, Vec::<String>::new());
}

/// `furnish` writes lines after their block, and only once; what it writes is clean.
#[test]
fn rooms_are_furnished_by_a_command() {
    let bare = std::fs::read_to_string(format!("{}/main.bimowl", golden("../fixtures/flat")));
    let bare = bare.unwrap();
    let keep = |l: &&str| !l.trim_start().starts_with("furnish");
    let bare: Vec<&str> = bare.lines().filter(keep).collect();
    let dir = std::env::temp_dir().join(format!("bimowl-furnish-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("flat.bimowl").to_str().unwrap().to_string();
    // no line end after the last line
    std::fs::write(&file, bare.join("\n")).unwrap();
    let run = |args: &[&str], code: i32| {
        let o = bimowl(&[&["furnish", &file], args].concat());
        let out = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(code), "{args:?}: {out}");
        out.to_string()
    };
    let s = run(&["living", "--for", "2"], 0);
    assert!(
        s.contains("(living for 2): SOFA2") && s.contains("not written"),
        "{s}"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), bare.join("\n"));
    assert!(run(&["hall"], 2).contains("no room \"hall\"; rooms include bath"));
    assert!(run(&["living", "--as", "pool"], 2).contains("no set \"pool\""));
    assert!(run(&["--for", "3"], 2).contains("need the name of a room"));
    assert!(run(&["--with", "sofa"], 2).contains("goes with one room"));
    assert!(run(&["living", "bed", "--with", "washer"], 2).contains("needs a bath"));
    // among several rooms it goes into the bath
    let all = run(&["--with", "washer"], 0);
    assert_eq!(all.matches("washer on ").count(), 1, "{all}");
    assert!(run(&["bath", "--with", "rug"], 2).contains("not \"rug\""));
    assert!(run(&["bathroom", "--with", "washing-machine"], 0).contains("washer on "));
    assert!(run(&["living", "bed", "--as", "living,wc"], 2).contains("takes a wc"));
    let s = run(&["living", "--for", "2", "--write"], 0);
    assert!(s.contains("ok: 2 levels"), "{s}");
    let text = std::fs::read_to_string(&file).unwrap();
    let at = |w: &str| text.find(w).unwrap_or_else(|| panic!("no {w}: {text}"));
    assert!(at("type piece SOFA2") < at("template flat"));
    assert!(
        at("template flat") < at("  furnish living: ") && at("  furnish") < at("template roof")
    );
    assert!(run(&["living"], 2).contains("is furnished"));
    // another one in its place, with one --write; what heats or meters stays
    assert!(run(&["living", "--anew"], 2).contains("goes with the names"));
    let s = run(&["living", "--for", "2", "--anew", "--write"], 0);
    assert!(s.contains("took out") && s.contains("ok: 2 levels"), "{s}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    let s = run(&["--write"], 0);
    assert!(
        s.contains("L00/space/bed ") && !s.contains("L00/space/living "),
        "{s}"
    );
    assert!(s.contains("ok: 2 levels"), "{s}");
    assert!(run(&[], 0).contains("nothing to do"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Four people over three bedrooms: two in the largest, one in each of the others, and no bed too many.
#[test]
fn people_are_shared_out_among_the_bedrooms() {
    let dir = std::env::temp_dir().join(format!("bimowl-beds-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("t.bimowl");
    let src = "grid x A B C D at 0 4500 8500 12500\ngrid y 1..2 every 4000\nlevel L at 0\nlevel R at 3000\n\
               type wall W thickness 100 material masonry\ntype door D size 900x2100\noverride L\n  wall W along *\n\
               \x20 door D on 1 between A and D each bay at 300\n\
               \x20 space bedroom within B/1 .. C/2 as h.b2\n  space bedroom within A/1 .. B/2 as h.b1\n\
               \x20 space bedroom within C/1 .. D/2 as h.b3\n";
    std::fs::write(&file, src).unwrap();
    let o = bimowl(&[
        "furnish",
        file.to_str().unwrap(),
        "h.b1",
        "h.b2",
        "h.b3",
        "--for",
        "4",
    ]);
    let s = String::from_utf8_lossy(&o.stdout).to_string();
    for (room, n) in [("b1", 2), ("b2", 1), ("b3", 1)] {
        assert!(
            s.contains(&format!("L/space/h.{room} (bedroom for {n})")),
            "{s}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Furniture is counted, priced, drawn on its own layers and written to the IFC.
#[test]
fn a_furnished_flat_reaches_every_output() {
    let flat = golden("../fixtures/flat");
    let dir = std::env::temp_dir().join(format!("bimowl-flat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let run = |args: &[&str]| {
        let o = bimowl(args);
        assert!(
            o.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8_lossy(&o.stdout).to_string()
    };
    let s = run(&["qto", &flat, "--by", "type"]);
    assert!(s.contains("piece chair x6: count 6"), "{s}");
    let prices = out("p.prices");
    let book = "currency TRY\nitem CHAIR \"Chairs\" unit pcs price 1000\nmap CHAIR piece type chair measure count\n";
    std::fs::write(&prices, book).unwrap();
    let s = run(&["cost", &flat, "--prices", &prices]);
    assert!(s.contains("6,000"), "{s}");
    run(&["draw", &flat, "--level", "L00", "-o", &out("p.svg")]);
    let svg = std::fs::read_to_string(out("p.svg")).unwrap();
    assert!(svg.contains("A-FURN") && svg.contains("P-FIXT"));
    // a plan for a brochure: colours, furniture, names in the language of the project
    let tr = out("tr.bimowl");
    let text = std::fs::read_to_string(format!("{flat}/main.bimowl")).unwrap();
    let more = "\nlanguage tr\nlabel bed \"Uyku\"\nfinish kitchen floor oak\nlook oak colour \"c49a6c\"\nlabel oak \"Parke\"\n";
    std::fs::write(&tr, format!("{}{more}", text.trim_end())).unwrap();
    for by in ["use", "finish"] {
        let file = out("c.svg");
        let args = [
            "draw", &tr, "--level", "L00", "--colour", "grey", "--by", by, "-o", &file,
        ];
        run(&args);
        let svg = std::fs::read_to_string(&file).unwrap();
        run(&args);
        assert_eq!(svg, std::fs::read_to_string(&file).unwrap());
        for w in [
            "xml:lang=\"tr\"",
            "Mutfak",
            "Uyku",
            "Toplam",
            "m²",
            "chair.6",
        ] {
            assert!(svg.contains(w), "{by}: {w}");
        }
        assert_eq!(svg.contains("Parke"), by == "finish");
    }
    let o = bimowl(&["render", &flat, "--plan", "L09"]);
    let said = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(
        said.contains("no level \"L09\"\n  hint: levels: L00, RF"),
        "{said}"
    );
    let o = bimowl(&["draw", &flat, "--level", "L00", "--colour", "pink"]);
    let said = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(said.contains("palettes: warm, fresh, grey"), "{said}");
    let bad = text.trim_end().to_string() + "\nlanguage xx\nlabel sauna \"Sauna\"\n";
    std::fs::write(&tr, bad).unwrap();
    let said = String::from_utf8_lossy(&bimowl(&["check", &tr]).stdout).to_string();
    assert!(said.contains("E0033 no names in \"xx\""), "{said}");
    run(&["build", &flat, "-o", &out("f.ifc")]);
    let ifc = std::fs::read_to_string(out("f.ifc")).unwrap();
    assert_eq!(ifc.matches("=IFCFURNITURE(").count(), 18);
    assert_eq!(ifc.matches("=IFCSANITARYTERMINAL(").count(), 3);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The sales plan: one home alone, numbered from its entrance, and a floor with homes in tints.
#[test]
fn a_home_is_drawn_to_be_sold() {
    let dir = std::env::temp_dir().join(format!("bimowl-sale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let draw = |model: &str, more: &[&str]| {
        let args = [&["draw", model][..], more].concat();
        let o = bimowl(&args);
        String::from_utf8_lossy(&o.stdout).to_string()
    };
    let block = golden("../../examples/residential-6");
    let said = draw(&block, &["--home", "flat-1"]);
    assert!(said.contains("one of L01/flat-1, L02/flat-1"), "{said}");
    let said = draw(&block, &["--home", "attic"]);
    assert!(
        said.contains("no home \"attic\"\n  hint: homes: "),
        "{said}"
    );
    let file = out("a.svg");
    draw(&block, &["--home", "L02/flat-1", "-o", &file]);
    let svg = std::fs::read_to_string(&file).unwrap();
    // nothing of the neighbours but the small plan of the floor
    for w in ["flat-3", "flat.2", "corridor"] {
        assert!(!svg.contains(w), "{w}");
    }
    let at = |w: &str| svg.find(w).unwrap_or_else(|| panic!("{w}"));
    // the entrance leads into the hall; the balcony is a slab without a number
    assert!(at(">Hall<") < at(">Bathroom<") && at(">Bedroom<") < at(">Balcony<"));
    for w in [
        "Home 1<",
        "Type A · 1+1 · Level L02<",
        ">32.3 m²<",
        ">37.4 m²<",
        "class=\"heavy\"",
        "class=\"slight\"",
        "class=\"thin swing\"",
        "clip-path=\"url(#home)\"",
    ] {
        at(w);
    }
    let first = svg.clone();
    draw(&block, &["--home", "L02/flat-1", "-o", &file]);
    assert_eq!(first, std::fs::read_to_string(&file).unwrap());
    // a house on two levels, with an office and its mark, in Turkish
    let house = golden("../../examples/house");
    for f in std::fs::read_dir(&house).unwrap().flatten() {
        if f.path().is_file() {
            std::fs::copy(f.path(), dir.join(f.file_name())).unwrap();
        }
    }
    let main = std::fs::read_to_string(dir.join("main.bimowl")).unwrap();
    let more = "\nlanguage tr\noffice \"Kuzey\" logo \"mark.svg\"\n";
    std::fs::write(dir.join("main.bimowl"), main + more).unwrap();
    let model = dir.to_str().unwrap();
    let said = draw(model, &["--home", "home", "-o", &out("h.svg")]);
    assert!(said.contains("logo mark.svg: "), "{said}");
    let mark = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 9 9\"><path d=\"M0,0H9V9Z\"/></svg>";
    std::fs::write(dir.join("mark.svg"), mark).unwrap();
    draw(model, &["--home", "home", "-o", &out("h.svg")]);
    for (level, room) in [("L00", "Salon (L00)"), ("L01", "Yatak odası (L01)")] {
        let svg = std::fs::read_to_string(out(&format!("h-{level}.svg"))).unwrap();
        for w in ["Kuzey", "image/svg+xml", "Brüt alan", room] {
            assert!(svg.contains(w), "{level}: {w}");
        }
    }
    // the same as one file with a page for each level
    let file = out("h.pdf");
    let said = draw(model, &["--home", "home", "-o", &file]);
    assert!(
        said.contains("h.pdf: 2 pages, ") && !said.contains("note"),
        "{said}"
    );
    let pdf = std::fs::read(&file).unwrap();
    assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
    draw("--pdf", &[model, "--home", "home", "-o", &file]);
    assert_eq!(pdf, std::fs::read(&file).unwrap());
    let said = draw(model, &["--all", "--pdf", "-o", model]);
    assert!(
        said.contains(" pages, ") && !said.contains(".svg"),
        "{said}"
    );
    let file = out("floor.svg");
    draw(
        &block,
        &[
            "--level", "L02", "--colour", "warm", "--by", "home", "-o", &file,
        ],
    );
    let svg = std::fs::read_to_string(&file).unwrap();
    for w in ["Home 5<", "Type A · 1+1 · 32.3 m²", "Shared<"] {
        assert!(svg.contains(w), "{w}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A product of a catalogue is compared with its file, counted, priced and named in the IFC.
#[test]
fn products_are_checked_counted_priced_and_exported() {
    let model = golden("../fixtures/catalogue");
    let run = |args: &[&str]| String::from_utf8_lossy(&bimowl(args).stdout).to_string();
    let s = run(&["check", &model]);
    assert!(s.starts_with("ok: 2 levels"), "{s}");
    let s = run(&["qto", &model, "--by", "product"]);
    for want in [
        "\nLOUNGE x1: 800x900x650, maker Test Works, code LG-1, price 1250.5, model ",
        "/sideboard.gltf, licence CC0 1.0",
        "\nUNUSED x0: ",
    ] {
        assert!(s.contains(want), "{want}\n{s}");
    }
    // the price of the book before that of the product; what nobody bought costs nothing
    let book = format!("{model}/sample.prices");
    let s = run(&["cost", &model, "--prices", &book]);
    assert!(s.contains("2 items, total TRY 2,250.50"), "{s}");
    assert!(
        s.contains("LOUNGE, Test Works") && !s.contains("CH-9"),
        "{s}"
    );

    let dir = std::env::temp_dir().join(format!("bimowl-product-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ifc = dir.join("c.ifc");
    run(&["build", &model, "-o", ifc.to_str().unwrap()]);
    let s = std::fs::read_to_string(&ifc).unwrap();
    assert_eq!(s.matches("'Pset_ManufacturerTypeInformation'").count(), 2);
    assert!(s.contains("'ArticleNumber',$,IFCIDENTIFIER('LG-1'),$"));

    // a file that is not there, one of another size and one in other units
    let list = std::fs::read_to_string(format!("{model}/products.bimowl")).unwrap();
    let list = list
        .replace("lounge.gltf", "gone.glb")
        .replace(" scale 0.01", "");
    std::fs::write(dir.join("products.bimowl"), list).unwrap();
    for f in ["main.bimowl", "sideboard.gltf"] {
        std::fs::copy(format!("{model}/{f}"), dir.join(f)).unwrap();
    }
    let s = run(&["check", dir.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        s.contains("products.bimowl:4:12 warning W0546 cannot read"),
        "{s}"
    );
    assert!(
        s.contains("products.bimowl:5:12 warning W0545 SIDEBOARD is"),
        "{s}"
    );
    assert!(s.contains("drawn in centimetres: scale 0.01"), "{s}");
}

/// `people` on the block of flats: who rides, who walks, and what the numbers assume.
#[test]
fn people_say_who_rides_and_who_walks() {
    let model = golden("../../examples/residential-6");
    let run = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let out = run(&["people", &model]);
    for part in [
        "people: 75 over L00; L01..L05 15 each",
        "lift lift: 1 x P8",
        "stair stair: up 6 storeys, 19.0 m, 113 steps",
        // 15 persons and one stair of 1200
        "for 1.2 m of stair down from it, 12 a metre",
        "no simulation",
    ] {
        assert!(out.contains(part), "{part}\n{out}");
    }
    let json = run(&["people", &model, "--json"]);
    assert!(json.contains("\"above\":75,"), "{json}");
}

/// Flats of residential-6 by type; the numbers are those worked out by hand in docs/RULES.md.
/// The texts of a sheet and about where they stand: left, right, top, bottom.
fn text_boxes(svg: &str) -> Vec<(&str, [f64; 4])> {
    let of = |l: &str, key: &str| -> f64 {
        let from = l.find(key).unwrap() + key.len();
        let rest = &l[from..];
        rest[..rest.find('"').unwrap()].parse().unwrap()
    };
    let lines = svg.lines().filter(|l| l.starts_with("<text "));
    lines
        .map(|l| {
            let t = &l[l.find('>').unwrap() + 1..l.rfind("</text>").unwrap()];
            let (x, y, h) = (of(l, " x=\""), of(l, " y=\""), of(l, "font-size=\""));
            let w = t.chars().count() as f64 * h * 0.52;
            let left = match &l[..l.find('>').unwrap()] {
                l if l.contains("end") => x - w,
                l if l.contains("mid") => x - w / 2.0,
                _ => x,
            };
            (t, [left, left + w, y - h * 0.4, y + h * 0.4])
        })
        .collect()
}

#[test]
fn a_catalogue_has_a_page_for_each_type_and_a_table_of_all_homes() {
    let dir = std::env::temp_dir().join(format!("bimowl-catalogue-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let run = |args: &[&str]| {
        let out = bimowl(args);
        let said = [out.stdout, out.stderr].concat();
        (
            out.status.success(),
            String::from_utf8_lossy(&said).into_owned(),
        )
    };
    let bend = golden("../../examples/bend");
    // the same bytes twice: a cover, six types and the table
    let (a, b) = (to("a.pdf"), to("b.pdf"));
    let (ok, said) = run(&["catalogue", &bend, "-o", &a]);
    assert!(ok && said.contains(": 8 pages"), "{said}");
    run(&["catalogue", &bend, "-o", &b]);
    assert!(std::fs::read(&a).unwrap() == std::fs::read(&b).unwrap());
    // the pages as drawings, with the numbers of `homes`
    let pages = to("pages");
    let (ok, said) = run(&["catalogue", &bend, "-o", &pages]);
    assert!(ok, "{said}");
    let mut files: Vec<_> = std::fs::read_dir(&pages)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    assert_eq!(files.len(), 8, "{files:?}");
    let all: Vec<String> = files
        .iter()
        .map(|f| std::fs::read_to_string(f).unwrap())
        .collect();
    let (_, homes) = run(&["homes", &bend]);
    assert!(homes.contains("homes: 20 on L00..L03; net 1606.4 m2, gross 1876.3"));
    let with = |w: &str| all.iter().filter(|p| p.contains(w)).count();
    assert_eq!(with(">1606.4<"), 1);
    assert_eq!(with(">1876.3<"), 1);
    for t in ["A", "B", "C", "D", "E", "F"] {
        assert_eq!(with(&format!(">Type {t}<")), 1, "{t}");
    }
    assert_eq!(with(", mirrored<"), 2);
    // with the price and the sun of each home, as `homes` lists them
    let told = to("told");
    let book = golden("../../examples/homes.prices");
    let (ok, said) = run(&["catalogue", &bend, "--sun", "--prices", &book, "-o", &told]);
    assert!(ok, "{said}");
    let page = |n: &str| std::fs::read_to_string(format!("{told}/{n}.svg")).unwrap();
    let told = ["01-cover", "02-A", "08-homes"].map(|n| page(&format!("bend-catalogue-{n}")));
    let (_, list) = run(&["homes", &bend, "--prices", &book]);
    for v in ["3,826,000", "9,999,000"] {
        assert!(
            list.contains(v) && told[2].contains(&format!(">{v}<")),
            "{v}"
        );
    }
    assert!(told[0].contains(">TRY 3,826,000 – 9,999,000<"));
    assert!(told[1].contains(">TRY 3,826,000 – 4,334,000<") && told[1].contains(">9.1 h<"));
    assert!(!all.iter().any(|p| p.contains("TRY") || p.contains("Sun")));
    files.extend(["cover", "A", "homes"].map(Into::into));
    let all = [all, told.to_vec()].concat();
    // no text runs over another, or off the paper
    for (f, page) in files.iter().zip(&all) {
        let boxes = text_boxes(page);
        assert!(!boxes.is_empty());
        for (i, a) in boxes.iter().enumerate() {
            assert!(a.1[0] > 0.0 && a.1[1] < 420.0, "{f:?}: {a:?}");
            for b in &boxes[i + 1..] {
                let ([x0, x1, y0, y1], [u0, u1, v0, v1]) = (a.1, b.1);
                let over = x0 < u1 && u0 < x1 && y0 < v1 && v0 < y1;
                assert!(!over, "{f:?}: {a:?} and {b:?}");
            }
        }
    }
    // a picture for the cover, or a word about what is wrong with it
    let jpg = to("street.jpg");
    std::fs::write(
        &jpg,
        [
            0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0, 9, 0, 16, 3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0,
            0xFF, 0xD9,
        ],
    )
    .unwrap();
    let (ok, said) = run(&["catalogue", &bend, "--cover", &jpg, "-o", &a]);
    assert!(ok, "{said}");
    let pdf = std::fs::read(&a).unwrap();
    assert!(pdf.windows(9).any(|w| w == b"DCTDecode"));
    let bad = to("notes.txt");
    std::fs::write(&bad, "no picture").unwrap();
    let (ok, said) = run(&["catalogue", &bend, "--cover", &bad, "-o", &a]);
    assert!(!ok && said.contains("hint: "), "{said}");
    // a building without homes has nothing to show
    let (ok, said) = run(&["catalogue", &golden("../../examples/office"), "-o", &a]);
    assert!(!ok && said.contains("hint: "), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_page_to_choose_a_home_on() {
    let dir = std::env::temp_dir().join(format!("bimowl-web-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let run = |args: &[&str]| {
        let out = bimowl(args);
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        (out.status.success(), said)
    };
    let (model, book) = (
        golden("../../examples/residential-6"),
        golden("../../examples/homes.prices"),
    );
    std::fs::write(to("ok.state"), "flat-1 sold\nL05/flat-3 held\n").unwrap();
    std::fs::write(to("bad.state"), "flat-1 gone\n").unwrap();
    let (a, b, ok, bad) = (to("a.html"), to("b.html"), to("ok.state"), to("bad.state"));
    std::thread::scope(|s| {
        s.spawn(|| {
            let (good, said) = run(&["catalogue", &model, "--web", "--state", &ok, "-o", &a]);
            assert!(good && said.contains("25 homes, "), "{said}");
            assert!(said.ends_with("; 19 free, 1 held, 5 sold\n"), "{said}");
        });
        s.spawn(|| run(&["catalogue", &model, "--web", "--state", &ok, "-o", &b]));
        s.spawn(|| {
            let (good, said) = run(&["catalogue", &model, "--web", "--state", &bad]);
            assert!(
                !good && said.contains("bad.state:1:1 error E0210"),
                "{said}"
            );
        });
        s.spawn(|| {
            let c = to("c.html");
            let (good, said) = run(&["catalogue", &model, "--web", "--prices", &book, "-o", &c]);
            assert!(good && !said.contains("sold"), "{said}");
        });
        s.spawn(|| {
            let office = golden("../../examples/office");
            let (good, said) = run(&["catalogue", &office, "--web"]);
            assert!(!good && said.contains("hint: name rooms"), "{said}");
        });
    });
    let page = std::fs::read_to_string(&a).unwrap();
    assert!(page == std::fs::read_to_string(&b).unwrap());
    assert!(page.contains("default-src 'none'") && !page.contains("{{"));
    // nothing is fetched: no source, no style, no import from elsewhere
    for word in ["src=\"", "<link rel=\"style", "import ", "fetch("] {
        assert!(!page.contains(word), "{word}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_board_says_price_and_sun_if_asked() {
    let to = std::env::temp_dir().join(format!("bimowl-offer-{}.svg", std::process::id()));
    let to = to.to_str().unwrap();
    let bend = golden("../../examples/bend");
    let book = golden("../../examples/homes.prices");
    let out = bimowl(&[
        "board", &bend, "sales", "--sun", "--prices", &book, "-o", to,
    ]);
    assert!(out.status.success());
    let svg = std::fs::read_to_string(to).unwrap();
    let said: Vec<&str> = text_boxes(&svg).iter().map(|b| b.0).collect();
    for w in [
        "TRY 3,826,000 – 9,999,000",
        "TRY 9,131,000 · Sun in the living room 21.12.: 8.1 h",
    ] {
        assert!(said.contains(&w), "{w}: {said:?}");
    }
    std::fs::remove_file(to).unwrap();
    // the sun of nowhere
    let flat = golden("../fixtures/slope");
    let out = bimowl(&["board", &flat, "--sun"]);
    assert!(!out.status.success());
}

#[test]
fn boards_show_what_their_lines_name() {
    let dir = std::env::temp_dir().join(format!("bimowl-boards-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let run = |args: &[&str]| {
        let out = bimowl(&[&["board"][..], args].concat());
        let said = [out.stdout, out.stderr].concat();
        (
            out.status.success(),
            String::from_utf8_lossy(&said).into_owned(),
        )
    };
    let office = golden("../../examples/office");
    let (ok, said) = run(&[&office, "-o", &to("a.svg")]);
    assert!(ok && said.contains("board floor A3"), "{said}");
    run(&[&office, "floor", "-o", &to("b.svg")]);
    let svg = std::fs::read_to_string(to("a.svg")).unwrap();
    assert_eq!(svg, std::fs::read_to_string(to("b.svg")).unwrap());
    // a plan, a section and two views, each at a scale of a ruler, under its name
    assert_eq!(svg.matches("<image ").count(), 4);
    let boxes = text_boxes(&svg);
    let captions: Vec<&str> = boxes.iter().map(|b| b.0).collect();
    for w in [
        "Level L01 · 1:75 (A3)",
        "Section S1 · 1:200 (A3)",
        "South view · 1:200 (A3)",
        "Storeys",
        "378 m²",
        "9 / 9",
    ] {
        assert!(captions.contains(&w), "{w}: {captions:?}");
    }
    for (i, a) in boxes.iter().enumerate() {
        assert!(a.1[0] > 0.0 && a.1[1] < 420.0, "{a:?}");
        for b in &boxes[i + 1..] {
            let ([x0, x1, y0, y1], [u0, u1, v0, v1]) = (a.1, b.1);
            let over = x0 < u1 && u0 < x1 && y0 < v1 && v0 < y1;
            assert!(!over, "{a:?} and {b:?}");
        }
    }
    // a shot is drawn until somebody has rendered it
    let flat = golden("../../tests/fixtures/flat");
    let (ok, said) = run(&[
        &flat,
        "--pictures",
        dir.to_str().unwrap(),
        "-o",
        &to("f.svg"),
    ]);
    assert!(ok && said.contains("note: no living.jpg"), "{said}");
    let jpg = [
        0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0, 9, 0, 16, 3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0, 0xFF,
        0xD9,
    ];
    std::fs::write(to("flat-living.jpg"), jpg).unwrap();
    let (ok, said) = run(&[
        &flat,
        "--pictures",
        dir.to_str().unwrap(),
        "-o",
        &to("f.pdf"),
    ]);
    assert!(ok && !said.contains("note"), "{said}");
    let pdf = std::fs::read(to("f.pdf")).unwrap();
    assert!(pdf.windows(9).any(|w| w == b"DCTDecode"));
    // what is not there
    let (ok, said) = run(&[&office, "roof"]);
    assert!(
        !ok && said.contains("no board \"roof\"\n  hint: boards: floor"),
        "{said}"
    );
    let (ok, said) = run(&[&golden("../../examples/house")]);
    assert!(
        !ok && said.contains("the model has no board\n  hint: "),
        "{said}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn homes_by_type_with_their_areas() {
    let model = golden("../../examples/residential-6");
    let run = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let out = run(&["homes", &model]);
    for part in [
        "homes: 25 on L01..L05; net ",
        "type A 1+1: 10 on L01..L05, 5 mirrored; net 32.3, gross 37.4, balcony 4.1; looks n+w or s+w",
        "type B -: 5 on L01..L05;",
        "type D -: 5 on L01..L05;",
        "mix: 1+1 10 (40 %), not divided 15 (60 %)",
    ] {
        assert!(out.contains(part), "{part}\n{out}");
    }
    let json = run(&["homes", &model, "--json"]);
    let flat = "\"id\":\"L01/flat-1\",\"levels\":[\"L01\"],\"type\":\"A\",\"rooms\":\"1+1\",\
                \"net_m2\":32.26,\"gross_m2\":37.45,\"balcony_m2\":4.12,";
    assert!(json.contains(flat), "{json}");
    let to = std::env::temp_dir().join(format!("bimowl-homes-{}.csv", std::process::id()));
    let to = to.to_str().unwrap();
    assert!(run(&["homes", &model, "--csv", to]).ends_with("25 homes\n"));
    let csv = std::fs::read_to_string(to).unwrap();
    assert!(
        csv.contains("\nflat-1,L01,A,1+1,32.26,37.45,4.12,s+w\n"),
        "{csv}"
    );
    let _ = std::fs::remove_file(to);
}

#[test]
fn homes_have_sun_and_a_price() {
    let (model, book) = (
        golden("../../examples/residential-6"),
        golden("../../examples/homes.prices"),
    );
    let run = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let to = std::env::temp_dir().join(format!("bimowl-prices-{}.csv", std::process::id()));
    let to = to.to_str().unwrap();
    run(&["homes", &model, "--sun", "--prices", &book, "--csv", to]);
    let csv = std::fs::read_to_string(to).unwrap();
    let _ = std::fs::remove_file(to);
    let north = csv.lines().find(|l| l.starts_with("flat-3,L05")).unwrap();
    assert!(north.contains(",n+w,0.0,"), "{north}");
    // the list adds up, and every command has the same sum
    let price = |l: &str| -> i64 {
        let v = l.rsplit(',').next().unwrap();
        v.replace('.', "").parse().unwrap()
    };
    let sum = bimowl_cost::money(csv.lines().skip(1).map(price).sum());
    let whole = sum.trim_end_matches(".00");
    let (list, by) = (
        format!("sum of 25 homes: TRY {whole}\n"),
        format!("homes: 25 for TRY {sum} by"),
    );
    std::thread::scope(|s| {
        s.spawn(|| {
            let out = run(&["homes", &model, "--sun", "--prices", &book]);
            assert!(out.contains(&list), "{list}\n{out}");
            let dark = "sun: 5 of 10 living rooms have none on 21 December";
            assert!(out.contains(dark), "{out}");
        });
        s.spawn(|| assert!(run(&["cost", &model, "--prices", &book]).contains(&by)));
        s.spawn(|| assert!(run(&["schedule", &model, "--prices", &book]).contains(&by)));
        s.spawn(|| {
            let out = run(&["compare", &model, &model, "--prices", &book]);
            let row = |name: &str| {
                let l = out.lines().find(|l| l.starts_with(name)).unwrap();
                l[name.len()..]
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .to_string()
            };
            let got = [row("homes  "), row("homes net %"), row("homes TRY")];
            assert_eq!(got, ["25", "90.3", whole], "{out}");
        });
    });
}

/// Terraces have the same numbers in the takeoff, the spreadsheet and the IFC read back.
#[test]
fn terraces_agree_everywhere() {
    let slope = golden("../fixtures/slope");
    let prices = golden("../../examples/sample.prices");
    let dir = std::env::temp_dir().join(format!("bimowl-terraces-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let (ifc, xlsx) = (to("s.ifc"), to("s.xlsx"));
    let text = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let site = |path: &str, by: &str| {
        let all = text(&["qto", path, "--by", by, "--json"]);
        all.split_once("\"site\":[").unwrap().1.to_string()
    };
    text(&["build", &slope, "-o", &ifc]);
    let parts = site(&slope, "element");
    assert_eq!(parts, site(&ifc, "element"));
    assert_eq!(parts.matches("\"id\":").count(), 27);
    // counted by hand in phase 19/03a
    let sums = site(&ifc, "type");
    for w in [
        "\"length\":17.500,\"volume\":10.373,\"guard\":14.000,\"cut\":0.002,\"fill\":32.986",
        "\"length\":17.000,\"volume\":8.348,\"guard\":10.600,\"cut\":4.963,\"fill\":4.963",
    ] {
        assert!(sums.contains(w), "{w}: {sums}");
    }
    // the walls of the building are still its own
    let walls = |path: &str| {
        let all = text(&["qto", path]);
        let all = all.lines().filter(|l| l.starts_with("wall "));
        all.map(str::to_string).collect::<Vec<_>>()
    };
    assert_eq!(walls(&slope), walls(&ifc));

    let cost = text(&["cost", &slope, "--prices", &prices, "--xlsx", &xlsx]);
    assert!(cost.contains("\nof it TRY 223,917.75 on the plot, 552,374.00 the building"));
    let sheet = std::fs::read(&xlsx).unwrap();
    let sheet = String::from_utf8_lossy(&sheet);
    for part in parts.split("{\"id\":\"").skip(1) {
        let name = part.split('"').next().unwrap();
        let row = sheet
            .split("<row ")
            .find(|r| r.contains(&format!(">{name}<")));
        let row = row.unwrap_or_else(|| panic!("{name} is not in the spreadsheet"));
        let q = part
            .split_once("\"q\":{")
            .unwrap()
            .1
            .split('}')
            .next()
            .unwrap();
        for v in q.split(',').map(|x| x.split_once(':').unwrap().1) {
            assert!(row.contains(&format!("<v>{v}</v>")), "{name} {v}: {row}");
        }
    }
    // what is paid by week is what it costs
    let total = cost.lines().next().unwrap().split("total ").nth(1).unwrap();
    let plan = text(&["schedule", &slope, "--prices", &prices]);
    assert!(plan.lines().next().unwrap().ends_with(total), "{plan}");
    assert!(!plan.contains("not in it"), "{plan}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The sums of the schedule are those of the budget, and a week shows part of the building.
#[test]
fn schedule_agrees_with_cost() {
    let (tower, prices) = (
        golden("../../examples/tower-30"),
        golden("../../examples/sample.prices"),
    );
    let text = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let cost = text(&["cost", &tower, "--prices", &prices]);
    let total = cost.lines().next().unwrap().split("total ").nth(1).unwrap();
    let svg = std::env::temp_dir().join(format!("bimowl-plan-{}.svg", std::process::id()));
    let svg = svg.to_str().unwrap();
    let plan = text(&["schedule", &tower, "--prices", &prices, "-o", svg]);
    assert!(plan.lines().next().unwrap().ends_with(total), "{plan}");
    assert!(plan.contains("nothing to do: services"), "{plan}");
    let drawn = std::fs::read_to_string(svg).unwrap();
    assert!(drawn.contains("facade on L05: week"), "{}", drawn.len());
    let elements = |week: &str| {
        let t = text(&[
            "preview", &tower, "--week", week, "--prices", &prices, "-o", svg,
        ]);
        let n = t.split(".svg: ").nth(1).unwrap().split(' ').next().unwrap();
        n.replace(',', "").parse::<usize>().unwrap()
    };
    assert!(0 < elements("6") && elements("6") < elements("30"));
    let _ = std::fs::remove_file(svg);
}

/// What the villa takes of its plot, against briefs that allow less (docs/BRIEF.md).
#[test]
fn a_brief_limits_what_is_built_on_the_plot() {
    let dir = std::env::temp_dir().join(format!("bimowl-plot-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let brief = dir.join("less.req");
    let lines = "brief \"Less\"\nrequire coverage <= 15 %\nrequire floor ratio <= 0.3\nrequire setback south >= 15 m\n\
                 require setback >= 7 m\n";
    std::fs::write(&brief, lines).unwrap();
    let brief = brief.to_str().unwrap();
    let test = |model: &str| {
        let out = bimowl(&["test", &golden(model), "--brief", brief]);
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let s = test("../../examples/villa");
    for line in [
        "coverage is 16.21 % (160.78 m2 of 991.8 m2), required <= 15 %",
        "floor ratio is 0.324 (321.56 m2 on 991.8 m2), required <= 0.3",
        "setback is 6.848 m",
        "1 passed, 3 failed",
    ] {
        assert!(s.contains(line), "{line} in {s}");
    }
    // a model without a plot
    let s = test("../fixtures/wing");
    assert!(s.contains("coverage is unknown (no `site ground`"), "{s}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `draw --lists`: three sheets, or their rows.
#[test]
fn lists_are_sheets_and_rows() {
    let dir = std::env::temp_dir().join(format!("bimowl-lists-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = dir.to_str().unwrap();
    let villa = golden("../../examples/villa");
    let run = |more: &[&str]| {
        let out = bimowl(&[&["draw", &villa], more].concat());
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    assert_eq!(run(&["--lists", "-o", to]).lines().count(), 3);
    assert!(run(&["--lists", "--csv", "-o", to]).contains("villa-windows.csv: 3 rows"));
    let rows = std::fs::read_to_string(dir.join("villa-windows.csv")).unwrap();
    assert!(
        rows.contains("W18,1800,1300,1000,2,1,tilt-turn,aluminium,anthracite,1.912,,4,3,1,0"),
        "{rows}"
    );
    let pdf = format!("{to}/all.pdf");
    assert!(run(&["--lists", "-o", &pdf]).contains("all.pdf: 3 pages"));
    assert!(run(&["--site", "--csv"]).contains("--csv is for --lists"));
    // the sheet of areas is in a set only where the model asks for it
    let pdf = format!("{to}/areas.pdf");
    assert!(run(&["--areas", "-o", &pdf]).contains("areas.pdf: 1 page"));
    assert!(run(&["--areas", "--csv"]).contains("bimowl areas "));
    assert!(run(&["--all", "-o", to]).contains("areas"));
    let house = golden("../../examples/house");
    let out = bimowl(&["draw", &house, "--all", "-o", to]);
    let out = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!out.contains("areas"), "{out}");
    // walls at 1:20
    let said = run(&["--detail", "EW", "-o", &format!("{to}/w.svg")]);
    assert!(said.contains("w.svg: ") && said.contains("1:20"), "{said}");
    assert!(run(&["--detail", "X"]).contains("outer walls: EW; windows: W18, W8, W12, or all"));
    // and where a window meets it
    let said = run(&["--detail", "W18", "-o", &format!("{to}/j.svg")]);
    assert!(said.contains("1:10"), "{said}");
    let flats = golden("../../examples/residential-6");
    let out = bimowl(&["draw", &flats, "--all", "-o", to]);
    let out = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(out.contains("areas-2.svg"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `draw --room` and `sheets rooms`: named by what they are, numbered from 801 in the set.
#[test]
fn rooms_from_inside_are_sheets() {
    let dir = std::env::temp_dir().join(format!("bimowl-rooms-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = dir.to_str().unwrap();
    let villa = golden("../../examples/villa");
    let run = |more: &[&str]| {
        let out = bimowl(&[&["draw", &villa], more].concat());
        let (a, b) = (out.stdout, out.stderr);
        (String::from_utf8_lossy(&a) + String::from_utf8_lossy(&b)).to_string()
    };
    let one = run(&["--room", "L00/kitchen", "--paper", "A1", "--dxf", "-o", to]);
    assert!(one.contains("villa-room-L00-villa.kitchen.dxf"), "{one}");
    assert_eq!(one.lines().count(), 1, "{one}");
    // the name of the file tells its format
    let file = dir.join("kitchen.dxf");
    run(&["--level", "L00", "-o", file.to_str().unwrap()]);
    let made = std::fs::read_to_string(&file).unwrap();
    assert!(
        made.starts_with("  0\n") || made.starts_with("999"),
        "{}",
        &made[..40]
    );
    let none = run(&["--room", "pantry", "-o", to]);
    assert!(
        none.contains("pantry") && none.contains("kitchen"),
        "{none}"
    );

    let all = run(&["--all", "-o", to]);
    assert!(all.contains("villa-room-L01-villa.bath"), "{all}");
    let cover = std::fs::read_to_string(dir.join("villa-cover.svg")).unwrap();
    assert!(cover.contains(">801<"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// `draw --since`: clouds, the issue in the title block, the sheets that are the same named so; and
/// nothing of it without.
#[test]
fn a_set_shows_what_changed_since_the_last_issue() {
    let dir = std::env::temp_dir().join(format!("bimowl-since-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = dir.to_str().unwrap();
    let (old, new) = (golden("changes/old.bimowl"), golden("changes/new.bimowl"));
    let run = |more: &[&str]| {
        let out = bimowl(&[&["draw", &new], more].concat());
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
        )
    };
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
    let (code, s) = run(&["--all", "--since", &old, "-o", to]);
    assert_eq!(code, Some(0), "{s}");
    assert!(s.contains("9 of 10 sheets changed, 1 not"), "{s}");
    let plan = read("new-L00.svg");
    assert!(plan.contains("class=\"cloud\"") && plan.contains("B (since A)"));
    assert!(!read("new-doors.svg").contains("class=\"cloud\""));
    let cover = read("new-cover.svg");
    for word in [">changes<", ">none<", ">5 places<", ">1 place<"] {
        assert!(cover.contains(word), "{word}");
    }
    let (_, s) = run(&["--all", "--since", &old, "--dxf", "-o", to]);
    assert!(s.contains("9 of 10"), "{s}");
    assert!(read("new-L00.dxf").contains("A-ANNO-REVS"));
    assert!(!read("new-doors.dxf").contains("A-ANNO-REVS"));

    // the same model twice, and a set as ever
    let (_, s) = run(&["--all", "--since", &new, "-o", to]);
    assert!(
        s.contains("0 of 10 sheets changed") && s.contains("title issue"),
        "{s}"
    );
    run(&["--all", "-o", to]);
    assert!(!read("new-L00.svg").contains("cloud"));
    assert!(!read("new-cover.svg").contains(">changes<"));

    let lisp = run(&["--level", "L00", "--lisp", "--since", &old]);
    assert!(lisp.0 == Some(2) && lisp.1.contains("--since is for SVG"));
    let ifc = run(&["--level", "L00", "--since", "old.ifc"]);
    assert!(ifc.0 == Some(1) && ifc.1.contains("a model for a model"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// docs/PROJECT.md 7: about 20,000 elements from under 150 lines, and nothing wrong with them.
#[test]
fn the_large_tower_is_clean() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/flats-40");
    let lines = std::fs::read_to_string(format!("{dir}/main.bimowl")).unwrap();
    assert!(lines.lines().count() < 150);
    let out = bimowl(&["check", dir]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("ok: 42 levels, "), "{text}");
    let count = |x: &str| {
        let n = x.split(' ').next().unwrap_or_default().replace(',', "");
        n.parse::<usize>().unwrap_or(0)
    };
    let all = text.trim_start_matches("ok: 42 levels, ").split(", ");
    assert!(all.map(count).sum::<usize>() >= 20_000, "{text}");
}

/// A sheet as a picture: by the name of the file or `--png`, and `--width` for its size.
#[test]
fn sheets_as_pictures() {
    let dir = std::env::temp_dir().join(format!("bimowl-png-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let to = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let house = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/house");
    let wide = |file: &str| {
        let b = std::fs::read(file).unwrap();
        assert!(b.starts_with(b"\x89PNG"), "{file}");
        u32::from_be_bytes(b[16..20].try_into().unwrap())
    };
    let draw = |more: &[&str]| {
        let o = bimowl(&[&["draw", house], more].concat());
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).to_string(),
        )
    };
    let one = to("p.png");
    let (code, out) = draw(&["--level", "L00", "-o", &one]);
    assert!(code == Some(0) && out.contains("1:100"), "{out}");
    assert_eq!(wide(&one), 1568);
    draw(&["--room", "bath", "-o", &one, "--width", "400"]);
    assert_eq!(wide(&one), 400);
    let folder = to("all");
    draw(&["--lists", "--png", "-o", &folder]);
    assert_eq!(wide(&to("all/house-doors.png")), 1568);
    let (_, out) = draw(&["--level", "L00", "--colour", "--png", "-o", &one]);
    assert!(out.contains("palette warm"), "{out}");
    assert_eq!(wide(&one), 1568);
    let (code, out) = draw(&["--level", "L00", "--width", "900"]);
    assert!(code == Some(2) && out.contains("--png"), "{out}");
    let (code, _) = draw(&["--level", "L00", "--png", "--width", "9"]);
    assert_eq!(code, Some(2));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A sheet in words writes no file, unless one is named.
#[test]
fn sheets_in_words() {
    let house = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/house");
    let draw = |more: &[&str]| {
        let o = bimowl(&[&["draw", house], more].concat());
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        (o.status.code(), out)
    };
    let (code, out) = draw(&["--level", "L00", "--tell"]);
    assert!(code == Some(0) && out.starts_with("House L00 at +0"));
    assert!(!out.contains("wrote"), "{out}");
    let file = std::env::temp_dir().join(format!("bimowl-tell-{}.svg", std::process::id()));
    let (_, out) = draw(&["--room", "bath", "--tell", "-o", file.to_str().unwrap()]);
    assert!(out.contains("A north, ") && out.contains("wrote "), "{out}");
    let (code, out) = draw(&["--level", "L9", "--tell"]);
    assert!(code == Some(1) && out.contains("no level \"L9\""), "{out}");
    let (code, out) = draw(&["--elevation", "north", "--tell"]);
    assert!(code == Some(2) && out.contains("--png"), "{out}");
    for f in std::fs::read_dir(std::env::temp_dir()).unwrap().flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        if name.starts_with(&format!("bimowl-tell-{}", std::process::id())) {
            std::fs::remove_file(f.path()).unwrap();
        }
    }
}

/// One call for what took several: topics, the help of a command, all sheets in words.
#[test]
fn one_call_answers_all() {
    let run = |args: &[&str], code: i32| {
        let o = bimowl(args);
        assert_eq!(o.status.code(), Some(code), "{args:?}");
        String::from_utf8_lossy(&o.stdout).to_string()
    };
    let both = run(&["forms", "wing", "works"], 0);
    assert!(both.contains("building \"Wing\"") && both.contains("building \"Refit\""));
    assert_eq!(both, run(&["forms", "wing, works"], 0));
    assert!(run(&["forms", "wing", "stars"], 1).contains("no topic \"stars\""));
    let help = run(&["furnish", "--help"], 0);
    assert!(help.starts_with("  furnish <file|dir>") && !help.contains("  mcp"));
    let slope = golden("../fixtures/slope");
    let s = run(&["draw", &slope, "--site", "--tell"], 0);
    assert!(
        s.contains("; free: north ") && s.contains(": street, "),
        "{s}"
    );
    let s = run(
        &["draw", &golden("../../examples/villa"), "--all", "--tell"],
        0,
    );
    assert!(s.contains("before door ") && s.contains("A north, "), "{s}");
    assert!(
        s.trim_end().ends_with("lists of doors, windows and rooms"),
        "{s}"
    );
    let tower = run(
        &[
            "draw",
            &golden("../../examples/tower-30"),
            "--all",
            "--tell",
        ],
        0,
    );
    assert!(tower.contains("\nL02 as L01\n"), "{tower}");
    run(
        &["draw", &golden("../../examples/office"), "--site", "--tell"],
        1,
    );
    let office = golden("../../examples/office");
    let o = run(
        &["draw", &office, "--level", "L01", "--ceilings", "--tell"],
        0,
    );
    assert!(
        o.starts_with("L01 ceilings: 4 rooms, heights over the floor in mm\n")
            && o.contains("\noffice, meeting: board at 2615, 1 light\n"),
        "{o}"
    );
    // in the set of a model that says something of its ceilings
    for (model, has) in [("office", true), ("house", false)] {
        let model = golden(&format!("../../examples/{model}"));
        let dir = std::env::temp_dir().join(format!("bimowl-ceilings-{}", std::process::id()));
        let to = dir.display().to_string();
        let set = run(&["draw", &model, "--all", "--dxf", "-o", &to], 0);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(set.contains("-L01-ceilings.dxf"), has, "{set}");
    }
    let o = run(&["test", &golden("../../examples/villa"), "--final"], 0);
    assert!(
        o.contains("\nsheets of walls from inside: L00/villa.kitchen"),
        "{o}"
    );
    // the air of its rooms in one line, where a rule asks for it
    let o = run(
        &["test", &golden("../../examples/residential-6"), "--final"],
        0,
    );
    assert!(
        o.contains("\nair: 10 rooms, 0 without, the longest way 0.9 m to riser-"),
        "{o}"
    );
}

#[test]
fn heat_names_what_loses_most() {
    let villa = golden("../../examples/villa");
    let run = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let out = run(&["heat", &villa]);
    assert!(out.contains("no certificate"), "{out}");
    let first = out.lines().nth(2).unwrap().trim_start();
    assert!(first.starts_with("wall "), "{out}");
    assert!(out.contains("usual, not known"), "{out}");
    let json = run(&["heat", &villa, "--json"]);
    let roof = "\"part\":\"roof\",\"type\":\"RT\",\"u\":0.";
    assert!(json.contains(roof), "{json}");
}

/// Two rooms of the villa by hand, and all of them against the envelope (step 22/05a).
#[test]
fn heat_by_room() {
    let villa = golden("../../examples/villa");
    let run = |args: &[&str]| {
        let out = bimowl(args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let out = run(&["heat", &villa, "--rooms"]);
    let row = |room: &str| -> Vec<f64> {
        let l = out.lines().find(|l| l.contains(room)).unwrap();
        let words = l.split_whitespace().skip(1).take(8);
        words.map(|w| w.parse().unwrap()).collect()
    };
    // 28.56 m2 of roof at 0.262, 11.99 + 17.36 m2 of wall at 0.404, a door of 4.14 m2 at 1.8: 26.8 W/K
    // at 20 degrees; 88.5 m3 of air, half of it an hour, at 0.34 Wh
    assert_eq!(
        row("villa.child-2"),
        [20.0, 25.9, 536.0, 0.0, 0.0, 301.0, 837.0, 1030.0]
    );
    // 4.71 m2 of wall, a window of 0.56 m2; 5.70 m2 of floor at 0.387 to a ground of 10 degrees; 17.7 m3
    assert_eq!(
        row("villa.wc"),
        [20.0, 4.9, 58.0, 22.0, 0.0, 60.0, 140.0, 345.0]
    );
    let all = run(&["heat", &villa]);
    let loss = all.lines().find(|l| l.starts_with("  all")).unwrap();
    let loss = loss.split_whitespace().last().unwrap();
    assert!(out.contains(&format!("note: {loss} W/K")), "{out}");
    // without a line for the day there is no answer
    let house = golden("../../examples/house");
    let none = bimowl(&["heat", &house, "--rooms"]);
    assert_eq!(none.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&none.stderr).contains("site cold -12"));
}

/// `rule heat`: the limit beside the value, W0578 in `check`; the IFC has the value itself.
#[test]
fn heat_has_limits_and_goes_into_the_ifc() {
    let house = golden("../../examples/house");
    let dir = std::env::temp_dir().join(format!("bimowl-heat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("main.bimowl");
    let src = std::fs::read_to_string(std::path::Path::new(&house).join("main.bimowl")).unwrap();
    std::fs::write(&model, format!("{src}\nrule heat wall max 0.4\n")).unwrap();
    let model = model.to_str().unwrap();
    let text = |args: &[&str]| String::from_utf8_lossy(&bimowl(args).stdout).to_string();
    let said = text(&["check", model]);
    assert!(said.contains("W0578 wall W30 lets too much"), "{said}");
    assert!(said.contains("a layer more: wool "), "{said}");
    assert!(text(&["heat", model]).contains("over 0.4"));
    let ifc = dir.join("h.ifc");
    let ifc = ifc.to_str().unwrap();
    assert!(bimowl(&["build", model, "-o", ifc]).status.success());
    let ifc = std::fs::read_to_string(ifc).unwrap();
    assert!(ifc.contains("'ThermalTransmittance',$,IFCTHERMALTRANSMITTANCEMEASURE(1.851)"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `show` of a room says what is over it and the ceiling that hides it.
#[test]
fn a_room_tells_what_hangs_over_it() {
    let model = golden("../../examples/residential-6");
    let said =
        String::from_utf8(bimowl(&["show", &model, "L02/space/flat-1.bath"]).stdout).unwrap();
    assert!(
        said.contains(
            "over it, mm under the slab: beam B30 350, extract-100 150; drop 150 hides all but beams, "
        ),
        "{said}"
    );
}

/// The ceiling of one hall that hides the waste of a new bathroom: tests by the hint of `heat --pipes`.
#[test]
fn waste_in_sight_is_a_note_with_a_line_that_hides_it() {
    let dir = std::env::temp_dir().join(format!("bimowl-seen-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let start = golden("../../evals/tasks/refit-pipes/start/main.bimowl");
    let start = std::fs::read_to_string(start).unwrap();
    let file = dir.join("main.bimowl");
    let at = |src: &str, args: &[&str]| {
        std::fs::write(&file, src).unwrap();
        let mut all = vec![args[0], file.to_str().unwrap()];
        all.extend(&args[1..]);
        String::from_utf8(bimowl(&all).stdout).unwrap()
    };
    let said = at(&start, &["check"]);
    let note = said.lines().find(|l| l.starts_with("note: waste")).unwrap();
    assert!(
        note.starts_with("note: waste pipes hang in sight in L00/space/house."),
        "{said}"
    );
    let said = at(&start, &["heat", "--pipes"]);
    let line = said
        .lines()
        .find(|l| l.contains("seen in L00/space/house.wc"));
    let hint = line.expect("the wc is told").split(": ").nth(2).unwrap();
    let ceiling = hint.split(',').next().unwrap();
    assert!(
        ceiling.starts_with("finish wc levels L00 ceiling"),
        "{hint}"
    );
    // the kitchen must keep its 2600: only a strip along one wall may hang lower
    let kitchen = said
        .lines()
        .find(|l| l.contains("seen in L00/space/house.kitchen"));
    let strip = kitchen.unwrap().split(": ").nth(2).unwrap();
    let strip = strip.split(',').next().unwrap();
    // a basin and a shower only begin there: 50 mm and the fall
    let line = "finish kitchen levels L00 ceiling board border south 400 drop 90";
    assert_eq!(strip, line, "{said}");
    // so much a ceiling needs, said where the pipes are, and in `check` which rooms cannot have one
    let need = ceiling.rsplit(' ').next().unwrap();
    assert!(
        said.contains(&format!("; {need} mm under the slab")),
        "{said}"
    );
    assert!(
        note.contains("house.kitchen (border south 400 drop 90)"),
        "{note}"
    );
    let said = at(&format!("{start}\n{strip}\n"), &["check"]);
    assert!(said.contains("\nok") || said.starts_with("ok"), "{said}");
    assert!(!said.contains("house.kitchen"), "{said}");
    let said = at(&format!("{start}\n{ceiling}\n"), &["check"]);
    assert!(said.contains("\nok") || said.starts_with("ok"), "{said}");
    assert!(!said.contains("house.wc ("), "{said}");
    // `check` has the drop too; one much lower than that is told, one that would do is not
    assert!(note.contains(&format!("house.wc (drop {need})")), "{note}");
    let deep = ceiling.replace(&format!("drop {need}"), "drop 400");
    for (line, told) in [(ceiling, false), (deep.as_str(), true)] {
        let said = at(&format!("{start}\n{line}\n"), &["heat", "--pipes"]);
        let what = format!("house.wc: its ceiling hangs 400, the waste over it needs {need}");
        assert_eq!(said.contains(&what), told, "{said}");
    }
    // a door bricked up is told as one, and pipes by what they carry
    let works = "works\noverride L01\n  remove door child-1\n";
    let said = at(&format!("{start}\n{works}"), &["works"]);
    assert!(said.contains(" of it, where door child-1 was)"), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A ceiling hung in a room that stands costs a ceiling, and the floor of the room nothing.
#[test]
fn a_new_ceiling_is_not_a_new_room() {
    let dir = std::env::temp_dir().join(format!("bimowl-coat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.bimowl");
    let head = "building \"Coats\"\ngrid x A..C every 4000\ngrid y 1 2 at 0 5000\nlevel L00 at 0\nlevel L01 at 3000\n\
        type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
        finish hall floor tile walls paint\noverride L00..L01\n  slab S20 within A/1 .. C/2\n\
        override L00\n  wall W20 loop A/1 C/1 C/2 A/2 as ring\n  wall W20 along B from 1 to 2 as mid\n  \
        space hall within A/1 .. B/2 as hall\n  space hall within B/1 .. C/2 as den\n  \
        furnish den: shelf on east\nworks\n";
    let book = "currency TRY\nitem SCREED \"Screed\" unit m2 price 700\nitem CEIL \"Ceilings\" unit m2 price 100\n\
        map SCREED space measure area\nmap CEIL layer on ceiling measure area\n";
    let prices = dir.join("my.prices");
    std::fs::write(&prices, book).unwrap();
    let run = |more: &str, cmd: &str| {
        std::fs::write(&file, format!("{head}{more}\n")).unwrap();
        let mut args = vec![cmd, file.to_str().unwrap()];
        if cmd == "works" {
            args.extend(["--prices", prices.to_str().unwrap()]);
        }
        String::from_utf8(bimowl(&args).stdout).unwrap()
    };
    let said = run("finish den ceiling board drop 200", "works");
    assert!(said.contains("L00 finish den: ceiling board\n"), "{said}");
    assert!(said.contains("cost of the works TRY 2,000.00\n"), "{said}");
    // a new floor is a new room
    let said = run("finish den floor oak", "works");
    assert!(said.contains("SCREED 20.000 m2: 14,000.00"), "{said}");
    let said = run(
        "override L00\n  remove space den\n  space study within B/1 .. C/2 as study",
        "check",
    );
    assert!(
        said.contains("note: gone with the rooms removed: L00/den.shelf;"),
        "{said}"
    );
    // one of its type where it stood: nothing is missing
    let said = run(
        "override L00\n  remove space den\n  space study within B/1 .. C/2 as study\n  furnish study: shelf on east",
        "check",
    );
    assert!(!said.contains("gone with the rooms"), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Small answers that cost a call each when they were not there.
#[test]
fn one_word_one_page_and_one_file() {
    let run = |args: &[&str]| String::from_utf8(bimowl(args).stdout).unwrap();
    assert_eq!(
        run(&["forms", "boiler", "pipes", "heat"]),
        run(&["forms", "heat"])
    );
    assert!(run(&["forms", "services"]).contains("bimowl forms heat"));
    let dir = std::env::temp_dir().join(format!("bimowl-small-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let start = golden("../../evals/tasks/refit-pipes/start/main.bimowl");
    let said = run(&["show", &start, "L01/pipe/*stack*"]);
    assert!(
        said.contains("waste water, length") && said.contains("from shaft soil"),
        "{said}"
    );
    assert!(said.ends_with("and 1 pipe that bimowl found\n"), "{said}");
    let said = run(&["services", &start]);
    assert!(
        said.starts_with("services: every tap has its pipes"),
        "{said}"
    );
    let out = dir.join("r.svg");
    run(&["draw", &start, "--risers", "-o", out.to_str().unwrap()]);
    for kind in ["heating", "water", "waste"] {
        assert!(dir.join(format!("r-{kind}.svg")).is_file(), "{kind}");
    }
    let said = bimowl(&["draw", &start, "--level", "L00", "--furniture"]);
    let said = [said.stdout, said.stderr].concat();
    assert!(
        String::from_utf8(said)
            .unwrap()
            .contains("furniture is on every plan")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The villa has a board: metres of cable for each circuit, and the same in its takeoff.
#[test]
fn cables_from_the_board() {
    let villa = golden("../../examples/villa");
    let said = bimowl(&["circuits", &villa]);
    let said = String::from_utf8(said.stdout).unwrap();
    let with = said
        .lines()
        .filter(|l| l.contains(" m of cable, farthest "));
    assert_eq!(with.count(), 18, "{said}");
    let sum = said.lines().find_map(|l| l.strip_prefix("cable: lights "));
    let lights: f64 = sum.unwrap().split(' ').next().unwrap().parse().unwrap();
    let rows = bimowl(&["qto", &villa]);
    let rows = String::from_utf8(rows.stdout).unwrap();
    let row = rows.lines().find(|l| l.starts_with("cable lights "));
    let m = row.unwrap().split("length ").nth(1).unwrap();
    let m: f64 = m.split(' ').next().unwrap().parse().unwrap();
    assert!((m - lights).abs() < 0.6, "{m} {lights}");
}

/// Homes with the same circuits are told once, with the machines that have one of their own.
#[test]
fn circuits_by_home() {
    let model = golden("../fixtures/flats-40/main.bimowl");
    let said = bimowl(&["circuits", &model]);
    assert!(said.status.success());
    let said = String::from_utf8(said.stdout).unwrap();
    assert!(said.lines().count() < 40, "{said}");
    for part in [
        "Flats 40: 353 boards, ",
        "L01/flat-1, L01/flat-3, L01/flat-5 and 153 more like it: 6 circuits",
        "  M2  washer: bath",
        "note: no board in L01/flat-1 and ",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    let rows = bimowl(&["circuits", &model, "--json"]);
    let rows = String::from_utf8(rows.stdout).unwrap();
    assert_eq!(rows.matches("\"board\":").count(), 353);
    // two circuits of lights in each home by the Turkish rules
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("circuits");
    std::fs::create_dir_all(&dir).unwrap();
    let to = dir.join("main.bimowl");
    let text = std::fs::read_to_string(&model).unwrap();
    std::fs::write(&to, format!("{text}\nrules tr\n")).unwrap();
    let said = bimowl(&["circuits", to.to_str().unwrap()]);
    let said = String::from_utf8(said.stdout).unwrap();
    let part = "like it: 7 circuits\n  L1  2 lights: living, bedroom\n  L2  3 lights";
    assert!(said.contains(part), "{said}");
}

/// The board of a house: a rule for the way of a cable, and what `test --final` says of its circuits.
#[test]
fn a_shaft_for_air_finds_its_place() {
    let start = golden("../../evals/tasks/house-air/start/main.bimowl");
    let dir = std::env::temp_dir().join(format!("bimowl-vent-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let new = dir.join("main.bimowl");
    let path = new.to_str().unwrap();
    let said = |args: &[&str]| {
        let out = bimowl(args);
        (String::from_utf8(out.stdout).unwrap(), out.status.code())
    };
    // in the rooms that need it, by a wall, and not in the kitchen beside them
    let line =
        "shaft vent within wc.se+(-1450,160) .. wc.se+(-1150,460) levels L00..RF for air cased IW";
    let (text, _) = said(&["air", &start, "--shaft"]);
    assert_eq!(text.lines().nth(1), Some(line), "{text}");
    assert!(text.contains("note: how much air is not said"), "{text}");
    let rules = "rule room extract min 60 for bath\nrule room extract min 40 for wc\nhome house";
    let old = std::fs::read_to_string(&start).unwrap();
    std::fs::write(&new, old.replacen("home house", rules, 1)).unwrap();
    let (text, code) = said(&["air", path, "--shaft", "--write"]);
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(text.lines().nth(1), Some(line), "{text}");
    assert!(text.contains("the longest way is 1.0 m, its ducts need 150 mm"));
    assert!(!text.contains("warning"), "{text}");
    let (text, _) = said(&["air", path]);
    assert!(text.contains("2 rooms, 0 without air, 100 m3/h"), "{text}");
    assert!(text.contains("vent: 100 m3/h out over RF"), "{text}");
    let (text, code) = said(&["air", path, "--shaft"]);
    assert_eq!(code, Some(0));
    assert!(text.starts_with("air: no room without air"), "{text}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn air_goes_out_by_the_shaft() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("air");
    std::fs::create_dir_all(&dir).unwrap();
    let to = dir.join("main.bimowl");
    let text = std::fs::read_to_string(golden("../fixtures/flats-40/main.bimowl")).unwrap();
    let run = |args: &[&str], more: &str| {
        std::fs::write(&to, format!("{text}\n{more}\n")).unwrap();
        let out = bimowl(&[args, &[to.to_str().unwrap()]].concat());
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(run(&["air"], "").contains("no rule for the air of rooms"));
    let said = run(&["air"], "rule room extract min 40 for bath");
    // 8 baths of 40 on 39 levels, all in one shaft
    for part in [
        "Flats 40: 312 rooms, 0 without air, 12480 m3/h of extract\nL01 and ",
        "  to riser: ",
        "m of D100 to D200, the longest way ",
        "riser: 12480 m3/h out over L39, D200 from L01, D315 from L02,",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    let said = run(&["check"], "rule room extract min 40 for bath");
    assert!(
        said.contains("W0599 riser carries 5440 m3/h from L17 up"),
        "{said}"
    );
    assert!(said.contains("or `rule duct speed max 7`"), "{said}");
    let said = run(
        &["check"],
        "rule room extract min 40 for bath\nrule duct speed max 7",
    );
    assert!(!said.contains("W0599"), "{said}");
}

/// The ducts of the inner baths of residential-6: on the sheet, in the takeoff, in the IFC and back again.
#[test]
fn ducts_that_were_found_go_everywhere() {
    let model = golden("../../examples/residential-6/main.bimowl");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("ducts");
    std::fs::create_dir_all(&dir).unwrap();
    let to = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let said = |args: &[&str]| {
        let out = bimowl(args);
        assert!(
            out.status.success(),
            "{args:?}: {:?}",
            String::from_utf8(out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let (sheet, ifc) = (to("s.svg"), to("a.ifc"));
    said(&["draw", &model, "--services", "--level", "L02", "-o", &sheet]);
    let sheet = std::fs::read_to_string(sheet).unwrap();
    assert!(sheet.contains("M-HVAC-EXHS") && sheet.contains("D125 120 m3/h"));
    said(&["build", &model, "-o", &ifc]);
    let text = std::fs::read_to_string(&ifc).unwrap();
    assert_eq!(text.matches("=IFCDUCTSEGMENT(").count(), 22);
    assert_eq!(text.matches(".EXHAUST.").count(), 2);
    assert_eq!(said(&["air", &model]), said(&["air", &ifc]));
    let ducts = |from: &str| {
        let all = said(&["qto", from, "--by", "type"]);
        let of = all.lines().filter(|l| l.starts_with("duct extract-"));
        of.map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(ducts(&model).len(), 4);
    assert_eq!(ducts(&model), ducts(&ifc));
    let shown = said(&["show", &model, "L02/duct/*"]);
    assert!(shown.contains("and 4 ducts that bimowl found"), "{shown}");
}

#[test]
fn a_finished_house_tells_its_circuits() {
    let dir = std::env::temp_dir().join(format!("bimowl-circuits-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let start = golden("../../evals/tasks/house-power/start/main.bimowl");
    let start = std::fs::read_to_string(start).unwrap();
    let brief = "brief \"House\"\nrequire levels = 3\n";
    std::fs::write(dir.join("brief.req"), brief).unwrap();
    let run = |more: &str| {
        std::fs::write(dir.join("main.bimowl"), format!("{start}{more}")).unwrap();
        let out = bimowl(&["test", dir.to_str().unwrap(), "--final"]);
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(!run("").contains("power:"));
    let board = "override L00\n  furnish house.hall: fuseboard on west from north 3900\n";
    let said = run(board);
    assert!(
        said.contains("power: 9 circuits on 1 board, the farthest point 14.3 m"),
        "{said}"
    );
    let said = run(&format!("{board}rule circuit cable max 10000\n"));
    assert!(said.contains("warning W0597 house "), "{said}");
    assert!(said.contains("(max 10.0)"), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bath_is_laid_out_for_its_pipes() {
    let model = golden("../../evals/tasks/house-ceilings/start/main.bimowl");
    let said = |args: &[&str]| {
        let out = bimowl(args);
        (
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
            out.status.code(),
        )
    };
    let (text, _, code) = said(&["furnish", &model, "house.shower", "--pipes"]);
    assert_eq!(code, Some(0));
    assert!(text.contains("waste comes to 300 mm under a slab with the best"));
    assert!(
        text.contains("in place of what stands there, which comes to 330 mm\n"),
        "{text}"
    );
    // 150 may go in the living room, so that no place in the bath will do
    assert!(text.contains("L00/space/house.living needs 180 mm and may lose 150"));
    // with the ceilings that go with the first
    assert!(
        text.contains("\nfinish house.living levels L00 ceiling board "),
        "{text}"
    );
    // and `check` says where to look for one
    let (check, ..) = said(&["check", &model]);
    assert!(
        check.contains(
            "house.kitchen (4.7 m), too low for a ceiling (rule room height): `bimowl furnish"
        ),
        "{check}"
    );
    assert!(!check.contains(" …:"), "{check}");
    // so that a shaft of its own is looked for: by the outer wall, between two windows of the living room
    assert!(
        text.contains(
            "\nshaft soil-2 within wash.nw+(160,-700) .. wash.nw+(460,-400) levels L00..L01 for drain cased IW\n"
        ),
        "{text}"
    );
    assert!(text.contains("it takes 0.20 m2 of L00/space/house.living, 0.20 m2 of L01"));
    // one away from the walls comes after those that stand by them
    let (by, free) = text.split_once("it stands free in a room").unwrap();
    assert!(by.contains("wash.nw+(160,-700)") && !free.contains("wash.nw+(160,-700)"));
    // written, it is what the model then says
    let dir = std::env::temp_dir().join(format!("bimowl-laid-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let new = dir.join("main.bimowl");
    std::fs::copy(&model, &new).unwrap();
    let path = new.to_str().unwrap();
    let write = ["furnish", path, "house.shower", "--pipes", "--write"];
    let (text, _, code) = said(&write);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("furnish: wrote ") && text.contains("\nok: 3 levels, 26 walls"));
    assert!(!text.contains("too low for a ceiling"), "{text}");
    let lines = std::fs::read_to_string(&new).unwrap();
    let of = |w: &str| lines.lines().filter(|l| l.contains(w)).count();
    assert_eq!(
        (of("furnish house.shower:"), of("shaft soil-2 "), of("HAND")),
        (3, 1, 2)
    );
    // and there is nothing left to do
    let (text, ..) = said(&write);
    assert!(
        text.contains("  what stands there does:\nfinish "),
        "{text}"
    );
    assert!(text.contains("furnish: nothing written"));
    assert_eq!(std::fs::read_to_string(&new).unwrap(), lines);
    // only a wet room, and only what its pipes ask for
    for more in ["house.living", "house.shower --dressed"] {
        let mut args = vec!["furnish", model.as_str()];
        args.extend(more.split(' '));
        args.push("--pipes");
        let (_, err, code) = said(&args);
        assert_eq!(code, Some(2), "{err}");
        assert!(err.contains("--pipes goes with one bath or wc"), "{err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rooms_say_how_bright_they_are() {
    let said = |args: &[&str]| {
        let out = bimowl(args);
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap()
    };
    let villa = golden("../../examples/villa");
    let text = said(&["light", &villa, "--lux", "100"]);
    let of = |room: &str| text.lines().find(|l| l.contains(room)).unwrap();
    // rows beside the lamp over the table and the line in the edge
    let living = of("villa.living ");
    assert!(living.contains(" m of lit border, "), "{living}");
    assert!(living.ends_with("100 lx are there"), "{living}");
    assert!(of("villa.pass ").ends_with("100 lx are there"), "{text}");
    let json = said(&["light", &villa, "--json"]);
    assert!(json.starts_with("{\"rooms\":[{\"room\":\"L00/space/villa.living\",\"area\":51."));
    // the list, the takeoff and the plan count the same
    let list = said(&["light", &villa, "--lamps"]);
    let qto = said(&["qto", &villa, "--json"]);
    let costs = said(&[
        "cost",
        &villa,
        "--prices",
        &golden("../../examples/sample.prices"),
    ]);
    let mut all = 0;
    for name in ["SPOT", "DROP", "light"] {
        let line = list.lines().find(|l| l.trim_start().starts_with(name));
        let line = line.unwrap_or_else(|| panic!("{list}"));
        let count = line.split(" W): ").nth(1).and_then(|x| x.split(',').next());
        let count: usize = count.and_then(|x| x.parse().ok()).expect("a count");
        let rows = qto
            .matches(&format!("\"kind\":\"lamp\",\"type\":\"{name}\""))
            .count();
        assert!(count > 1 && rows > 0, "{line}\n{rows}");
        all += count;
        let mut drawn = 0;
        for level in ["L00", "L01"] {
            let file =
                std::env::temp_dir().join(format!("lamps-{level}-{}.svg", std::process::id()));
            let to = file.to_str().unwrap();
            said(&["draw", &villa, "--level", level, "--ceilings", "-o", to]);
            let svg = std::fs::read_to_string(&file).unwrap();
            std::fs::remove_file(&file).unwrap();
            let own = svg.split(&format!(">{name} x")).nth(1);
            let own = own.and_then(|x| x.split(',').next()?.parse::<usize>().ok());
            drawn += own.unwrap_or(0);
        }
        assert_eq!(drawn, count, "{name}");
    }
    // and each of them is paid once
    let row = costs.lines().find(|l| l.starts_with("LAMP ")).unwrap();
    let paid = row.split_whitespace().nth(1);
    assert_eq!(paid, Some(&format!("{all}.000")[..]), "{row}");
    assert!(said(&["light", &villa, "--lux", "bright"]).contains("--lux takes a number"));
}

/// Waste is deepest at its shaft: the hall it only begins over may keep a higher ceiling than the wc it
/// goes down in.
#[test]
fn a_ceiling_is_as_low_as_the_pipe_over_it() {
    let model = golden("../../evals/tasks/house-ceilings/start");
    let said = bimowl(&["check", &model]);
    let said = String::from_utf8(said.stdout).unwrap();
    assert!(said.contains("house.hall (drop 250)"), "{said}");
    assert!(said.contains("house.wc (drop 330)"), "{said}");
}

/// A stack between two windows of a living room, boxed in by the end of its line; an IFC keeps the walls.
#[test]
fn a_shaft_is_boxed_in_by_one_word() {
    let start = golden("../../evals/tasks/house-ceilings/start/main.bimowl");
    let start = std::fs::read_to_string(start).unwrap();
    let dir = std::env::temp_dir().join(format!("bimowl-cased-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (file, ifc) = (dir.join("main.bimowl"), dir.join("main.ifc"));
    let (file, ifc) = (file.to_str().unwrap(), ifc.to_str().unwrap());
    let said = |end: &str| {
        let line =
            "shaft pipes within wash.nw+(150,-950) .. wash.nw+(500,-700) levels L00..RF for drain";
        let text = start.replacen("\nshaft vent", &format!("\n{line}{end}\nshaft vent"), 1);
        std::fs::write(file, text).unwrap();
        String::from_utf8(bimowl(&["check", file]).stdout).unwrap()
    };
    let open = said("");
    assert!(
        open.contains("note: shafts stand open in rooms: ")
            && open.contains("pipes in L00/space/house.living"),
        "{open}"
    );
    assert!(open.contains("`cased IW` at the end of the line"), "{open}");
    let shut = said(" cased IW access 250x400");
    assert!(!shut.contains(" pipes in "), "{shut}");
    assert!(shut.contains("27 walls, 3 slabs, 8 openings"), "{shut}");
    assert!(bimowl(&["build", file, "-o", ifc]).status.success());
    let back = String::from_utf8(bimowl(&["check", ifc]).stdout).unwrap();
    assert!(back.contains("27 walls, 3 slabs, 8 openings"), "{back}");
    assert!(!back.contains(" pipes in "), "{back}");
}

/// `light --file`: what the file of a lamp holds, before a model names it.
#[test]
fn a_file_of_a_lamp_is_told_in_a_few_lines() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/lamps");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, said) = run(&["light", "--file", "lamps/spot.ies"]);
    assert!(ok, "{said}");
    for part in [
        "IES LM-63, \"Narrow spot\"",
        "601 lm, 6.5 W",
        "beam 36 degrees",
        "round, 90 mm",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    let (ok, said) = run(&["light", "--file", "main.bimowl"]);
    assert!(!ok && said.contains("line 2: neither IES"), "{said}");
    // from place to place: least, mean, most of each room, a map of one
    let (ok, said) = run(&["light", ".", "--points"]);
    let rooms = said.lines().filter(|l| l.contains(" even, glare ")).count();
    assert!(ok && rooms == 2 && !said.contains("from west"), "{said}");
    let (ok, said) = run(&["light", ".", "--points", "hall"]);
    let rows = said.lines().filter(|l| l.starts_with("    ")).count();
    assert!(ok && rows == 10 && said.contains("from west"), "{said}");
    // the same in colours on the floors
    let glb = std::env::temp_dir().join(format!("bimowl-lux-{}.glb", std::process::id()));
    let to = glb.to_str().unwrap();
    let (ok, said) = run(&["build", ".", "--no-ifc", "--glb", to, "--lux"]);
    assert!(ok, "{said}");
    let bytes = std::fs::read(&glb).unwrap();
    std::fs::remove_file(&glb).unwrap();
    let has = |w: &[u8]| bytes.windows(w.len()).any(|x| x == w);
    assert!(has(b"\"lux 300\"") && has(b"\"lux 500\"") && !has(b"\"lux 1000\""));
    let (ok, said) = run(&["build", ".", "--no-ifc", "--glb", to, "--day"]);
    assert!(ok, "{said}");
    let bytes = std::fs::read(&glb).unwrap();
    std::fs::remove_file(&glb).unwrap();
    let has = |w: &[u8]| bytes.windows(w.len()).any(|x| x == w);
    assert!(has(b"\"daylight ") && !has(b"\"lux "));
    let (ok, said) = run(&["light", ".", "--points", "attic"]);
    assert!(!ok && said.contains("no room attic with a light"), "{said}");
    let (ok, said) = run(&["light", ".", "--points", "--json"]);
    assert!(
        ok && said.starts_with("{\"rooms\":[{\"room\":\"L00/space/desks\""),
        "{said}"
    );
}

/// `light --day`: each room with a window, the map of one, and a room that has none.
#[test]
fn daylight_by_room() {
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples"))
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, said) = run(&["light", "villa", "--day"]);
    assert!(
        ok && said.contains("villa.living (living): half of it has "),
        "{said}"
    );
    assert!(said.contains("No trees, curtains or furniture"), "{said}");
    let (ok, said) = run(&["light", "villa", "--day", "living"]);
    assert!(
        ok && said.contains("from west") && !said.contains("kitchen"),
        "{said}"
    );
    let (ok, said) = run(&["light", "villa", "--day", "attic"]);
    assert!(
        !ok && said.contains("no room attic with a window to the open air"),
        "{said}"
    );
    let (ok, said) = run(&["light", "villa", "--day", "--json"]);
    assert!(
        ok && said.starts_with("{\"rooms\":[{\"room\":\"L00/space/"),
        "{said}"
    );
    assert!(said.contains("\"median\":"), "{said}");
    // a rule that the study does not meet, until its window is as much larger as the hint says
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/villa");
    let text = std::fs::read_to_string(from.join("main.bimowl")).unwrap();
    let text = text + "\nrule room daylight min 2 for study\n";
    let dir = std::env::temp_dir().join(format!("bimowl-day-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(from.join("rooms.bimowl"), dir.join("rooms.bimowl")).unwrap();
    let asked = |text: &str| {
        std::fs::write(dir.join("main.bimowl"), text).unwrap();
        run(&["check", dir.to_str().unwrap()]).1
    };
    let said = asked(&text);
    assert!(
        said.contains("W0632") && said.contains("about 0.6 m2 more of windows"),
        "{said}"
    );
    let wide = "type window W23 size 2300x1300 sill 1000 panes 2x1\ntype window W18";
    let text = text.replacen("type window W18", wide, 1);
    let text = text.replace(
        "window W18 on A between 2 and 3",
        "window W23 on A between 2 and 3",
    );
    let said = asked(&text);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!said.contains("W0632"), "{said}");
}

/// `light --sun`: every room with a window, the garden, and of one room when.
#[test]
fn sun_by_room() {
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples"))
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, said) = run(&["light", "villa", "--sun"]);
    assert!(
        ok && said.contains("hours of sun on 12-21, 03-21, 06-21"),
        "{said}"
    );
    assert!(
        said.contains("villa.kitchen") && said.contains("pool 2 (south): "),
        "{said}"
    );
    let (ok, said) = run(&["light", "villa", "--sun", "living", "--on", "03-21"]);
    assert!(
        ok && said.contains("03-21: 08:00 to ") && said.contains("balcony"),
        "{said}"
    );
    assert!(!run(&["light", "villa", "--sun", "--on", "13-1"]).0);
    let (ok, said) = run(&["light", "villa", "--sun", "--json"]);
    assert!(
        ok && said.contains("\"open\":[{\"name\":\"paving 1 (south)\",\"12-21\":"),
        "{said}"
    );
}

/// `compare --swap`: the same numbers as a model written with the other type.
#[test]
fn a_type_for_another() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let dir = std::env::temp_dir().join(format!("bimowl-swap-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let text = "building \"S\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 5000\nsite months 0 1 5 10 15 20 23 23 18 13 7 2\n\
                level L at 0 use t\nlevel R at 3000 use r\ntype slab S thickness 200 material concrete\n\
                type wall W layers masonry 200, plaster 20\ntype wall WW layers wool 100, masonry 200, plaster 20\n\
                template t\n  slab S within A/1 .. B/2\n  wall W loop A/1 B/1 B/2 A/2 as O\n  space living within A/1 .. B/2\n\
                template r\n  slab S within A/1 .. B/2\n";
    std::fs::write(dir.join("a.bimowl"), text).unwrap();
    std::fs::write(
        dir.join("b.bimowl"),
        text.replace("wall W loop", "wall WW loop"),
    )
    .unwrap();
    let book = format!("{root}/examples/sample.prices");
    let run = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_bimowl"));
        let out = c.args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, two) = run(&[
        "compare", "a.bimowl", "b.bimowl", "--prices", &book, "--json",
    ]);
    let (also, swapped) = run(&[
        "compare", "a.bimowl", "--swap", "W=WW", "--prices", &book, "--json",
    ]);
    let last = |said: &str| {
        said.lines()
            .nth(2)
            .unwrap()
            .split_once(',')
            .unwrap()
            .1
            .to_string()
    };
    assert!(
        ok && also && last(&two) == last(&swapped),
        "{two}\n{swapped}"
    );
    assert!(last(&swapped).contains("\"carbon_kg\":") && !swapped.contains("\"heating_kwh\":null"));
    let (ok, said) = run(&["compare", "a.bimowl", "--swap", "W=WW", "--prices", &book]);
    assert!(
        ok && said.contains(
            "W=WW: nothing is written; to take it change the word in 1 line, the first a.bimowl:12"
        ),
        "{said}"
    );
    let (ok, said) = run(&["compare", "a.bimowl", "--swap", "W=S"]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!ok && said.contains("W is a wall, S a slab"), "{said}");
}

/// `heat --year`: what ducts bring, in twelve months as cold as the coldest day, is what that day takes
/// through all hours of the year.
#[test]
fn brought_air_through_a_year() {
    let from = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/supply/main.bimowl"
    );
    let text = std::fs::read_to_string(from).unwrap();
    let dir = std::env::temp_dir().join(format!("bimowl-brought-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cold = "-12 ".repeat(12);
    std::fs::write(
        dir.join("main.bimowl"),
        format!("{text}\nsite months {cold}\n"),
    )
    .unwrap();
    let run = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_bimowl"));
        let out = c.args(args).current_dir(&dir).output().unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let num = |said: &str, key: &str| -> f64 {
        let t = &said[said.find(key).unwrap_or_else(|| panic!("{key}: {said}")) + key.len()..];
        t[..t.find([',', '}']).unwrap()].parse().unwrap()
    };
    let day = run(&["heat", ".", "--rooms", "--json"]);
    let brought = &day[day.find("\"brought\"").unwrap()..];
    let year = run(&["heat", ".", "--year", "--json"]);
    let half = run(&["heat", ".", "--year", "--hours", "6-18", "--json"]);
    std::fs::remove_dir_all(&dir).unwrap();
    let want = num(brought, "\"watts\":") * 8.76;
    assert!(
        (num(&year, "\"heat\":") / want - 1.0).abs() < 0.001,
        "{year}"
    );
    assert!(
        (num(&half, "\"heat\":") * 2.0 / want - 1.0).abs() < 0.001,
        "{half}"
    );
    assert!(num(&year, "\"fans\":") > 0.0);
}

/// `carbon`: the lines add up to the whole, and a book without values says what to write.
#[test]
fn carbon_of_a_house() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let run = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_bimowl"));
        let out = c.args(args).current_dir(root).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let book = ["--prices", "examples/sample.prices"];
    let (ok, said) = run(&["carbon", "examples/house", book[0], book[1]]);
    assert!(
        ok && said.starts_with("House: what is built gives off ") && said.contains(" kg/m2 of "),
        "{said}"
    );
    let (ok, json) = run(&["carbon", "examples/house", book[0], book[1], "--json"]);
    let all: Vec<f64> = (json.split("\"kg\":").skip(1))
        .map(|t| t[..t.find([',', '}']).unwrap()].parse().unwrap())
        .collect();
    assert!(ok && all.len() > 5, "{json}");
    assert!(
        (all[0] - all[1..].iter().sum::<f64>()).abs() < 0.01,
        "{json}"
    );
    // a limit in a brief, and the sheet
    let dir = std::env::temp_dir().join(format!("bimowl-carbon-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(format!("{root}/{}", book[1]), dir.join("b.prices")).unwrap();
    let brief = dir.join("c.req");
    let ask = |limit: &str| {
        let text = format!("brief \"C\"\nprices \"b.prices\"\nrequire carbon <= {limit}\n");
        std::fs::write(&brief, text).unwrap();
        run(&["test", "examples/house", "--brief", brief.to_str().unwrap()])
    };
    assert!(ask("300 kg/m2").0 && ask("40 t").0);
    let (ok, said) = ask("100 kg/m2");
    assert!(
        !ok && said.contains("T0001 carbon is ") && said.contains("most of it: CONC-SLAB "),
        "{said}"
    );
    assert!(!said.contains("not in the carbon"), "{said}");
    // what the book has no value for is named
    let all = std::fs::read_to_string(dir.join("b.prices")).unwrap();
    let less: Vec<&str> = (all.lines().filter(|l| !l.starts_with("map MAS-WALL"))).collect();
    std::fs::write(dir.join("b.prices"), less.join("\n")).unwrap();
    let (_, said) = ask("200 kg/m2");
    assert!(
        said.contains("not in the carbon, no value in the book: ") && said.contains(" wall W"),
        "{said}"
    );
    // a limit of cost is kept no better, and the last line says so
    let text = "brief \"C\"\nprices \"b.prices\"\nrequire cost <= 900000000\n";
    std::fs::write(&brief, text).unwrap();
    let file = brief.to_str().unwrap();
    let (_, said) = run(&["test", "examples/house", "--final", "--brief", file]);
    assert!(
        said.contains("not in the cost, no price in the book: ")
            && said.contains("  the cost is of a part of the building only"),
        "{said}"
    );
    let (ok, said) = ask("100 m2");
    assert!(!ok && said.contains("E0304 needs a mass"), "{said}");
    let out = dir.to_str().unwrap();
    let (ok, said) = run(&[
        "draw",
        "examples/house",
        "--carbon",
        book[0],
        book[1],
        "-o",
        out,
    ]);
    let drawn = std::fs::read_to_string(dir.join("house-carbon.svg")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        ok && drawn.contains("Reinforced concrete slabs") && drawn.contains("kg CO2"),
        "{said}"
    );
    // ten years: what the model does not say is told, what ducts bring is counted
    let years = ["--years", "10", "--hours", "8-18"];
    let of = |model: &str, more: &str| {
        let all = [
            &["carbon", model, book[0], book[1]][..],
            &years[..],
            &[more],
        ]
        .concat();
        run(&all[..all.len() - usize::from(more.is_empty())])
    };
    let (ok, said) = of("examples/house", "");
    assert!(
        ok && said.contains("heating: not in it") && said.contains("in 10 years 0 kg"),
        "{said}"
    );
    let (ok, json) = of("tests/fixtures/supply", "--json");
    assert!(ok && json.contains("\"years\":10,"), "{json}");
    let (ok, said) = run(&[
        "carbon",
        "examples/house",
        book[0],
        "tests/fixtures/refit/refit.prices",
    ]);
    assert!(!ok && said.contains("carbon 250 from"), "{said}");
}

/// `light --year`: what lamps take and daylight saves, and what it asks for where the model is silent.
#[test]
fn lamps_through_a_year() {
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/villa");
    let dir = std::env::temp_dir().join(format!("bimowl-year-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["main.bimowl", "rooms.bimowl"] {
        std::fs::copy(from.join(f), dir.join(f)).unwrap();
    }
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, said) = run(&["light", ".", "--year"]);
    assert!(!ok && said.contains("site sun 50 70"), "{said}");
    let text = std::fs::read_to_string(dir.join("main.bimowl")).unwrap();
    let sun = "\nsite sun 50 70 115 145 185 200 215 190 150 100 60 45\n";
    std::fs::write(dir.join("main.bimowl"), text + sun).unwrap();
    let (ok, day) = run(&["light", ".", "--year"]);
    assert!(
        ok && day.contains("from 8 to 18 o'clock; daylight saves "),
        "{day}"
    );
    let share = |said: &str| -> u32 {
        let line = said.lines().next().unwrap();
        line.split(' ').nth_back(1).unwrap().parse().unwrap()
    };
    assert!(day.contains("rooms have no `rule room light min`"), "{day}");
    // in the evening there is nothing to save
    let (ok, late) = run(&["light", ".", "--year", "--hours", "8-23"]);
    assert!(
        ok && share(&late) < share(&day) && share(&day) <= 100,
        "{late}"
    );
    let (ok, all) = run(&["light", ".", "--year", "--json"]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(ok && all.starts_with("{\"hours\":[8,18],\"kwh\":"), "{all}");
}

/// `light --choose`: of the files in a folder the one that does with the fewest watts, and into the model.
#[test]
fn a_lamp_is_chosen_from_a_folder() {
    let from = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/lamps");
    let dir = std::env::temp_dir().join(format!("bimowl-choose-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("house")).unwrap();
    std::fs::create_dir_all(dir.join("lamps")).unwrap();
    for f in ["spot.ies", "panel.ldt", "line.ldt"] {
        std::fs::copy(format!("{from}/lamps/{f}"), dir.join("lamps").join(f)).unwrap();
    }
    std::fs::write(dir.join("lamps/bad.ies"), "no\nlamp\nat\nall\n").unwrap();
    let own = std::fs::read_to_string(format!("{from}/main.bimowl")).unwrap();
    let kept = own
        .lines()
        .filter(|l| !l.starts_with("points") && !l.starts_with("type lamp"));
    let model = dir.join("house/main.bimowl");
    std::fs::write(&model, kept.collect::<Vec<_>>().join("\n") + "\n").unwrap();
    let run = |more: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(["light", "house", "--choose", "lamps"])
            .args(more)
            .current_dir(&dir)
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let ask = ["--room", "desks", "--lux", "300", "--even", "0.5"];
    let (ok, said) = run(&ask);
    assert!(ok, "{said}");
    let rows: Vec<&str> = said.lines().filter(|l| l.starts_with("  ")).collect();
    let watts = |l: &str| -> f64 {
        let w = l.split(": ").nth(1).and_then(|l| l.split(" W").next());
        w.and_then(|w| w.parse().ok()).unwrap_or(f64::MAX)
    };
    let does = rows
        .iter()
        .filter(|l| l.contains(" even, glare ") && !l.contains("too dark"));
    let does: Vec<f64> = does.map(|l| watts(l)).collect();
    assert!(does.len() >= 2 && does.is_sorted(), "{said}");
    assert!(said.contains("  BAD: line 2: neither IES"), "{said}");
    assert!(said.contains("file \"../lamps/"), "{said}");
    assert!(does.len() == 3, "{said}");
    // a room that is not there, and lux no lamp of the folder makes evenly enough
    let (ok, said) = run(&["--room", "attic", "--lux", "300"]);
    assert!(!ok && said.contains("rooms: desks, hall"), "{said}");
    let (ok, said) = run(&["--room", "desks", "--lux", "300", "--even", "0.99"]);
    assert!(!ok && said.contains("light: none does"), "{said}");
    // two rooms of one name and unlike size: as many as the larger needs
    let office = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/office");
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(["light", office, "--choose", "lamps"])
        .args(["--room", "meeting", "--lux", "300"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("each of L00/space/meeting, L01/space/meeting"),
        "{said}"
    );
    assert!(said.contains(") in L01/space/meeting, "), "{said}");
    // one that dazzles is left out
    let (ok, said) = run(&[&ask[..], &["--glare", "1"]].concat());
    assert!(!ok && said.contains("and glare 1 asked"), "{said}");
    let (ok, said) = run(&[&ask[..], &["--write"]].concat());
    assert!(
        ok && said.contains("light: wrote house/main.bimowl"),
        "{said}"
    );
    let now = std::fs::read_to_string(&model).unwrap();
    assert!(
        now.contains("points desks: ") && now.contains("type lamp "),
        "{now}"
    );
    // the next room takes the type that is there for the same file
    let (ok, said) = run(&["--room", "hall", "--lux", "200", "--write"]);
    let now = std::fs::read_to_string(&model).unwrap();
    assert!(ok && now.contains("points hall: "), "{said}");
    assert!(now.contains("type lamp ") && !now.contains("-2 "), "{now}");
    // the whole building by its rules, and a room by its id
    let rules = "rule room light min 300 for office\nrule room light even 0.5\nrule room light glare max 21\n";
    let own = std::fs::read_to_string(&model).unwrap();
    let kept = own
        .lines()
        .filter(|l| !l.contains("points ") && !l.starts_with("rule room light"));
    let own = kept.collect::<Vec<_>>().join("\n") + "\n" + rules;
    std::fs::write(&model, &own).unwrap();
    let (ok, said) = run(&["--write"]);
    assert!(
        ok && said.contains(" rooms by the rules, 4 files of lamps:"),
        "{said}"
    );
    assert!(
        said.contains(" W in all") && said.contains("points desks: "),
        "{said}"
    );
    assert!(!said.contains("W0604") && !said.contains("W0608"), "{said}");
    let (ok, said) = run(&[]);
    assert!(ok && said.contains("keep them"), "{said}");
    let (ok, _) = run(&["--room", "L00/space/desks", "--lux", "100"]);
    assert!(ok);
    let strict = std::fs::read_to_string(&model)
        .unwrap()
        .replace("max 21", "max 5");
    std::fs::write(&model, strict).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(["check", "house"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(
        said.contains("W0608") && said.contains(" dazzle, glare "),
        "{said}"
    );
}

/// `light --file -o`: the light of a lamp by angle as a picture, the same bytes each time.
#[test]
fn the_curve_of_a_lamp_is_drawn() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/lamps/lamps"
    );
    let to = std::env::temp_dir().join(format!("bimowl-curve-{}.svg", std::process::id()));
    let draw = |file: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(["light", "--file", file, "-o"])
            .arg(&to)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success());
        std::fs::read_to_string(&to).unwrap()
    };
    let line = draw("line.ldt");
    assert!(line.ends_with("</svg>\n") && line.contains("stroke-dasharray"));
    assert_eq!(line, draw("line.ldt"));
    // one line where it is the same all round
    assert!(!draw("panel.ldt").contains("stroke-dasharray"));
    std::fs::remove_file(&to).unwrap();
}

/// Minutes of types: a rule finds the one that says too little, and an IFC carries them there and back.
#[test]
fn minutes_of_types_go_to_ifc_and_back() {
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let model = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/fire");
    let told = run(&["check", model]);
    let word = "warning W0609 door D90 between home and stairwell holds EI 30 (min EI 60 (x)): L00/door/d1\n";
    assert!(
        told.contains(word) && told.matches("W0609").count() == 1,
        "{told}"
    );
    // the plan shows the door in red, in a wall of 90 minutes
    let svg = std::env::temp_dir().join(format!("bimowl-fire-{}.svg", std::process::id()));
    let out = svg.to_str().unwrap();
    run(&["draw", model, "--level", "L00", "--fire", "-o", out]);
    let drawn = std::fs::read_to_string(&svg).unwrap();
    std::fs::remove_file(&svg).unwrap();
    for word in ["A-FIRE-WEAK", "A-FIRE-0090", ">REI 90<", ">C1 30.0 m2<"] {
        assert!(drawn.contains(word), "{word}");
    }
    let ifc = std::env::temp_dir().join(format!("bimowl-fire-{}.ifc", std::process::id()));
    let ifc = ifc.to_str().unwrap();
    run(&["build", model, "-o", ifc]);
    let holds = |of: &str| -> Vec<String> {
        let said = run(&["qto", of]);
        let lines = said.lines().filter(|l| l.contains(", holds "));
        lines.map(String::from).collect()
    };
    let (own, back) = (holds(model), holds(ifc));
    std::fs::remove_file(ifc).unwrap();
    assert_eq!(own.len(), 5, "{own:?}");
    assert_eq!(own, back);
}

/// Flats with dB of made-up tests are judged by pair of rooms, and the IFC comes back with the same.
#[test]
fn decibels_of_types_by_pair_of_rooms() {
    let run = |args: &[&str]| -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let from = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/residential-6"
    ));
    let dir = std::env::temp_dir().join(format!("bimowl-sound-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("floors")).unwrap();
    for f in [
        "main.bimowl",
        "types.bimowl",
        "floors/typical.bimowl",
        "floors/roof.bimowl",
    ] {
        let mut text = std::fs::read_to_string(from.join(f)).unwrap();
        if f == "types.bimowl" {
            let lines = text.lines().map(|l| {
                let (said, rest) = l.split_once('#').unwrap_or((l, ""));
                let db = match said.split_whitespace().collect::<Vec<_>>()[..] {
                    ["type", "wall", ..] if !said.contains("louvres") => " sound Rw 53 C -2 Ctr -6",
                    ["type", "slab", ..] => " sound Rw 55 C -1 Lnw 77",
                    ["type", "door", ..] => " sound Rw 32",
                    _ => "",
                };
                format!("{}{db} #{rest}\n", said.trim_end())
            });
            text = lines.collect();
        }
        std::fs::write(dir.join(f), text).unwrap();
    }
    let main = dir.join("main.bimowl");
    let mut text = std::fs::read_to_string(&main).unwrap();
    text.push_str("\nrule wall sound min Rw 52 with C between home and home\nrule door sound min Rw 34 between home and others\nrule slab sound min Rw 54 with C between home and home\n");
    std::fs::write(&main, text).unwrap();
    let model = dir.to_str().unwrap();
    let ifc = dir.join("out.ifc");
    // through a door of 32 dB in a wall of 53, and where the wall leaves a gap
    let rooms = run(&["sound", model]);
    assert!(
        rooms.contains("corridor | home, door D100 Rw 32 lets "),
        "{rooms}"
    );
    assert!(
        rooms.contains("open: a wall that ends 350 mm under the ceiling, 20 pairs"),
        "{rooms}"
    );
    // 77 dB of the bare slab, nothing on it; a carpet of 20 dB in all rooms of the homes
    assert!(
        rooms.contains("home over home, slab S25 Lnw 77, no dLw; "),
        "{rooms}"
    );
    let plain = std::fs::read_to_string(&main).unwrap();
    let soft = plain.clone() + "\nfinish flat, bath, hall, bedroom, living floor carpet dLw 20\n";
    std::fs::write(&main, soft).unwrap();
    let soft = run(&["sound", model]);
    assert!(
        soft.contains("slab S25 Lnw 77, dLw 20 of carpet; ") && !soft.contains("no dLw"),
        "{soft}"
    );
    std::fs::write(&main, plain).unwrap();
    let each = run(&["sound", model, "--json"]);
    assert!(each.matches("\"LnTw\":").count() >= 52, "{each}");
    assert!(each.matches("\"DnTw\":").count() > 150, "{each}");
    // a row for each part, and the plan: 32 dB of a door, what a room hears
    let (table, sheet) = (dir.join("rooms.csv"), dir.join("sound.svg"));
    run(&["sound", model, "--csv", table.to_str().unwrap()]);
    let rows = std::fs::read_to_string(&table).unwrap();
    let wide = |l: &str| l.matches(',').count();
    assert!(rows.lines().all(|l| wide(l) == 16), "{rows}");
    assert!(
        rows.contains(",door,D100,") && rows.contains("\nsteps,L02/space/"),
        "{rows}"
    );
    run(&[
        "draw",
        model,
        "--level",
        "L02",
        "--sound",
        "-o",
        sheet.to_str().unwrap(),
    ]);
    let drawn = std::fs::read_to_string(&sheet).unwrap();
    for word in ["A-SOUN-WEAK", "A-SOUN-0050", ">Rw 32<", ">D 50, L 8"] {
        assert!(drawn.contains(word), "{word}");
    }
    let told = run(&["check", model]);
    assert!(
        told.contains("sound between home and others (BGKKHY Ek-3, 3.4, rules tr): "),
        "{told}"
    );
    let mine: Vec<&str> = told.lines().filter(|l| l.contains("W0613")).collect();
    run(&["build", model, "-o", ifc.to_str().unwrap()]);
    let said = |of: &str| -> Vec<String> {
        let all = run(&["qto", of]);
        let lines = all.lines().filter_map(|l| l.split_once(", sound "));
        let of = |(l, db): (&str, &str)| format!("{} {db}", l.split(':').next().unwrap());
        lines.map(of).collect()
    };
    let (own, back) = (said(model), said(ifc.to_str().unwrap()));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        !mine.is_empty() && mine.iter().all(|l| l.contains(" | L0")),
        "{told}"
    );
    assert!(
        mine.iter()
            .any(|l| l.contains("has Rw 51 with C, dB of the part alone (min Rw 52 with C)")),
        "{mine:?}"
    );
    assert!(
        mine.iter()
            .any(|l| l.contains("door ") && l.contains("(min Rw 34)")),
        "{mine:?}"
    );
    assert!(!mine.iter().any(|l| l.contains("W0613 slab")), "{mine:?}");
    assert!(own.len() > 5, "{own:?}");
    assert_eq!(own, back);
}

#[test]
fn what_lies_between_is_told() {
    let office = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/office");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let said = run(&["qto", office, "--by", "between"]);
    assert!(said.contains("\ncorridor | office: wall P15 "), "{said}");
    assert!(
        said.contains("\noffice over office: slab FL 64.8 m2 (1)\n"),
        "{said}"
    );
    let said = run(&["show", office, "L00/wall/B.1-3"]);
    assert!(
        said.contains("\n  between: ") && said.contains("L00/space/office"),
        "{said}"
    );
    let said = run(&["qto", office, "--by", "between", "--json"]);
    assert!(
        said.contains("{\"between\":[\"corridor\",\"office\"],\"kind\":\"wall\""),
        "{said}"
    );
}

/// Floors and people for JuPedSim, the shell for FDS: files of our own, without either program.
#[test]
fn other_programs_go_on_with_fire() {
    let dir = std::env::temp_dir().join(format!("bimowl-others-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let at = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let run = |args: &[&str]| String::from_utf8(bimowl(args).stdout).unwrap();
    let school = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/school");
    let said = run(&["ways", school, "--jupedsim", &at("walk")]);
    assert!(said.contains("3 levels, and escape.py"), "{said}");
    let json = std::fs::read_to_string(at("walk/escape.json")).unwrap();
    assert!(json.contains("\"id\":\"L00/door/entrance\",\"width\":2400,"));
    assert!(std::path::Path::new(&at("walk/escape.py")).is_file());
    let said = run(&["fire", school, "--fds", &at("s.fds"), "--level", "L01"]);
    assert!(
        said.contains(" boxes, ") && said.contains("cells of 200 mm"),
        "{said}"
    );
    let fds = std::fs::read_to_string(at("s.fds")).unwrap();
    assert!(fds.contains("&HOLE ID='L01/door/") && !fds.contains("L02/wall"));
    assert_eq!(
        bimowl(&["fire", school, "--fds", "x", "--level", "L9"])
            .status
            .code(),
        Some(1)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// One call in place of a row of them: the reports stand under the answer, whose exit code stays.
#[test]
fn also_answers_more_questions_in_one_call() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let house = format!("{root}/examples/residential-6");
    let asks = "areas; heat --rooms; draw --level L01;show L01/door/*; forms heat";
    let out = bimowl(&["test", &house, "--final", "--also", asks]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{text}");
    let heads: Vec<&str> = text.lines().filter(|l| l.starts_with("== ")).collect();
    let want = [
        "== areas",
        "== heat --rooms",
        "== draw --level L01 --tell",
        "== show L01/door/*",
        "== forms heat",
    ];
    assert_eq!(heads, want);
    assert!(text.find("done: ").unwrap() < text.find("== areas").unwrap());
    let alone = bimowl(&["areas", &house]);
    assert!(text.contains(&*String::from_utf8_lossy(&alone.stdout)));
    let wrong = |args: &[&str]| {
        let out = bimowl(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    for bad in ["edit main.bimowl", "areas -o x", "draw --all --dwg"] {
        assert!(wrong(&["check", &house, "--also", bad]).contains("--also"));
    }
    // a picture of a plan is an answer too
    let png = std::env::temp_dir().join(format!("bimowl-also-{}.png", std::process::id()));
    let ask = format!("draw --level L01 -o {}", png.display());
    assert!(bimowl(&["check", &house, "--also", &ask]).status.success());
    assert!(std::fs::remove_file(&png).is_ok());
    let both = ["test", &house, "--json", "--also", "areas"];
    assert!(wrong(&both).contains("do not go together"));
    let edit = ["edit", "x", "--old", "a", "--new", "b", "--also", "areas"];
    assert!(wrong(&edit).contains("--check <model>"));
}

/// What one would ask `areas`, `heat` and `sound` for stands before the last line, only where the model asks.
#[test]
fn a_finished_design_tells_its_numbers() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let last = |dir: &str| {
        let out = bimowl(&["test", dir, "--final"]);
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let text = last(&format!("{root}/examples/residential-6"));
    assert!(text.contains("\nmeasured: height 19 m (<= "), "{text}");
    assert!(!text.contains("\nheat: "), "no `site cold` there: {text}");
    assert!(
        text.trim_end()
            .lines()
            .last()
            .unwrap()
            .starts_with("done: ")
    );

    let brief = std::env::temp_dir().join(format!("bimowl-{}.req", std::process::id()));
    std::fs::write(&brief, "brief \"V\"\nrequire levels >= 1\n").unwrap();
    let villa = format!("{root}/examples/villa");
    let out = bimowl(&[
        "test",
        &villa,
        "--final",
        "--brief",
        brief.to_str().unwrap(),
    ]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    std::fs::remove_file(&brief).unwrap();
    for word in [
        "\nheat: ",
        " kW needed at 0 C in ",
        "\ncooling: ",
        " at 36 C outside",
    ] {
        assert!(text.contains(word), "{word}: {text}");
    }
    assert!(!text.contains("measured:"), "{text}");
}

/// A car comes down the ramp; the bays one only gets into by backing up on the way are told as such.
#[test]
fn cars_tells_how_a_car_gets_into_each_bay() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .output();
        String::from_utf8(out.expect("runs").stdout).expect("utf-8")
    };
    let said = run(&["cars", &format!("{root}winding")]);
    assert!(said.contains("a car gets into 9 of 9 bays"), "{said}");
    let said = run(&["cars", &format!("{root}ramp")]);
    assert!(
        said.contains("only backing up on the way there: "),
        "{said}"
    );
    let said = run(&["cars", &format!("{root}ramp"), "--json"]);
    assert!(said.contains("\"backing up\""), "{said}");
    let to = concat!(env!("CARGO_TARGET_TMPDIR"), "/cars.svg");
    run(&[
        "draw",
        &format!("{root}ramp"),
        "--level",
        "B1",
        "--cars",
        "-o",
        to,
    ]);
    let said = std::fs::read_to_string(to).expect("a sheet");
    assert!(
        said.contains("A-PRKG-WAYS") && said.contains("gets into 10 of 10 bays"),
        "{}",
        said.len()
    );
    let said = run(&["draw", &format!("{root}ramp"), "--level", "L00", "--cars"]);
    assert!(said.contains("no parking bays on \"L00\""), "{said}");
    let said = run(&["cars", &format!("{root}roofs")]);
    assert!(said.contains("no parking bays"), "{said}");
}
