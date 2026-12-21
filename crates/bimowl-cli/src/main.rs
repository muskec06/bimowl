// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `bimowl` command. Commands are added phase by phase (docs/PROJECT.md §5).

use std::process::ExitCode;

const USAGE: &str = "\
bimowl — BIM as code, built for AI agents

Usage: bimowl <command> [options]

Commands:
  check <file|dir>   Parse and resolve a model; print diagnostics and a summary.
                     A directory means <dir>/main.bimowl. Exit code 1 on errors.
  build <file|dir> [-o out.ifc]
                     Write IFC4 (default: <name>.ifc in the current directory).
  stats <file|dir> [--json]
                     Element counts per kind and per level, source lines and
                     resolve time; --json for scripts.

Options:
  -h, --help       Print this help
  -V, --version    Print the version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            println!("bimowl {}", bimowl_core::VERSION);
            ExitCode::SUCCESS
        }
        Some("check") => match args.get(1) {
            Some(path) => check(path),
            None => {
                eprintln!("bimowl check: missing <file|dir>\n  hint: bimowl check tower.bimowl");
                ExitCode::from(2)
            }
        },
        Some("build") => {
            let out = args
                .iter()
                .position(|a| a == "-o")
                .and_then(|i| args.get(i + 1));
            let path =
                args.iter().skip(1).enumerate().find(|(i, a)| {
                    !a.starts_with('-') && args.get(*i).is_none_or(|prev| prev != "-o")
                });
            match path {
                Some((_, path)) => build(path, out.map(String::as_str)),
                None => {
                    eprintln!(
                        "bimowl build: missing <file|dir>\n  hint: bimowl build tower.bimowl -o tower.ifc"
                    );
                    ExitCode::from(2)
                }
            }
        }
        Some("stats") => {
            let json = args.iter().any(|a| a == "--json");
            match args.iter().skip(1).find(|a| !a.starts_with("--")) {
                Some(path) => stats(path, json),
                None => {
                    eprintln!(
                        "bimowl stats: missing <file|dir>\n  hint: bimowl stats tower.bimowl"
                    );
                    ExitCode::from(2)
                }
            }
        }
        Some(other) => {
            eprintln!("bimowl: unknown command \"{other}\"\n  hint: run `bimowl --help`");
            ExitCode::from(2)
        }
    }
}

/// The file to load for `path`: the path itself, or `<dir>/main.bimowl` for a directory.
fn entry(path: &str) -> String {
    if std::path::Path::new(path).is_dir() {
        format!("{}/main.bimowl", path.trim_end_matches('/'))
    } else {
        path.to_string()
    }
}

fn check(path: &str) -> ExitCode {
    use bimowl_core::resolve;
    let (project, diags) = resolve::load(&entry(path), &resolve::FsLoader);
    for d in &diags {
        println!("{d}");
    }
    println!("{}", resolve::summary(project.as_ref(), &diags));
    if project.is_some() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn stats(path: &str, json: bool) -> ExitCode {
    use bimowl_core::model::Kind;
    use bimowl_core::resolve::{self, count, thousands};
    let start = std::time::Instant::now();
    let loaded = resolve::load_sources(&entry(path), &resolve::FsLoader);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let Some(p) = loaded.project else {
        for d in &loaded.diags {
            println!("{d}");
        }
        println!("{}", resolve::summary(None, &loaded.diags));
        return ExitCode::from(1);
    };
    let lines: usize = loaded.files.iter().map(|f| f.1).sum();
    let kinds = p.count_by_kind();
    let per_level: Vec<(String, Vec<usize>)> = p
        .levels
        .iter()
        .map(|l| {
            let mut v = vec![0; Kind::ALL.len()];
            for e in p.elements_on(&l.name) {
                v[Kind::ALL.iter().position(|k| *k == e.kind()).unwrap_or(0)] += 1;
            }
            (l.name.clone(), v)
        })
        .collect();
    if json {
        let kv = |items: Vec<(String, usize)>| {
            items
                .iter()
                .map(|(k, v)| format!("\"{k}\":{v}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let k = kv(kinds
            .iter()
            .map(|(k, n)| (k.as_str().to_string(), *n))
            .collect());
        let l = kv(per_level
            .iter()
            .map(|(n, v)| (n.clone(), v.iter().sum()))
            .collect());
        println!(
            "{{\"building\":\"{}\",\"levels\":{},\"elements\":{},\"files\":{},\"source_lines\":{lines},\"resolve_ms\":{ms:.1},\"kinds\":{{{k}}},\"per_level\":{{{l}}}}}",
            p.name.replace('"', "'"),
            p.levels.len(),
            p.elements.len(),
            loaded.files.len(),
        );
        return ExitCode::SUCCESS;
    }
    println!(
        "{}: {}, {}, {} in {}, resolved in {ms:.0} ms",
        p.name,
        count(p.levels.len(), "level"),
        count(p.elements.len(), "element"),
        count(lines, "source line"),
        count(loaded.files.len(), "file"),
    );
    for (k, n) in &kinds {
        println!("  {:<12} {:>7}", k.as_str(), thousands(*n));
    }
    // runs of consecutive levels with identical counts print as one row
    let mut i = 0;
    while i < per_level.len() {
        let mut j = i;
        while j + 1 < per_level.len() && per_level[j + 1].1 == per_level[i].1 {
            j += 1;
        }
        let total: usize = per_level[i].1.iter().sum();
        let (name, each) = if j > i {
            (format!("{}..{}", per_level[i].0, per_level[j].0), " each")
        } else {
            (per_level[i].0.clone(), "")
        };
        println!("  {name:<12} {:>7}{each}", thousands(total));
        i = j + 1;
    }
    ExitCode::SUCCESS
}

fn build(path: &str, out: Option<&str>) -> ExitCode {
    use bimowl_core::resolve;
    let (project, diags) = resolve::load(&entry(path), &resolve::FsLoader);
    let Some(p) = project else {
        for d in &diags {
            println!("{d}");
        }
        println!("{}", resolve::summary(None, &diags));
        return ExitCode::from(1);
    };
    for d in &diags {
        println!("{d}");
    }
    let out = out.map(str::to_string).unwrap_or_else(|| {
        let pth = std::path::Path::new(path.trim_end_matches('/'));
        let stem = if pth.is_dir() {
            pth.file_name()
        } else {
            pth.file_stem()
        };
        format!(
            "{}.ifc",
            stem.map_or("model".into(), |s| s.to_string_lossy())
        )
    });
    let file_name = std::path::Path::new(&out)
        .file_name()
        .map_or(out.clone(), |f| f.to_string_lossy().into_owned());
    let (text, entities) = bimowl_ifc::write_counted(&p, &file_name);
    if let Err(e) = std::fs::write(&out, &text) {
        eprintln!("bimowl build: cannot write {out}: {e}");
        return ExitCode::from(1);
    }
    println!(
        "wrote {out}: {} entities, {} elements, {} bytes",
        resolve::thousands(entities),
        resolve::thousands(p.elements.len()),
        resolve::thousands(text.len())
    );
    ExitCode::SUCCESS
}
