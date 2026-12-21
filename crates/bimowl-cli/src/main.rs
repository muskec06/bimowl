// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `bimowl` command. Commands are added phase by phase (docs/PROJECT.md §5).

use std::process::ExitCode;

const USAGE: &str = "\
bimowl — BIM as code, built for AI agents

Usage: bimowl <command> [options]

Commands:
  check <file|dir> [--no-lint]
                     Parse and resolve a model, then lint its geometry (W05xx);
                     print diagnostics and a summary. A directory means
                     <dir>/main.bimowl. Exit code 1 on errors.
  build <file|dir> [-o out.ifc] [--glb out.glb]
                     Write IFC4 (default: <name>.ifc in the current directory),
                     and glTF binary with --glb.
  preview <file|dir> [-o out.svg] [--level L03]
                     Axonometric SVG picture of the model or one level.
  qto <file|dir> [--by type|level|element] [--json]
                     Quantity takeoff (m, m2, m3, pcs), net of openings, after
                     wall joins; totals per kind and type by default.
  cost <file|dir> --prices <book> [--json] [--csv out.csv] [--xlsx out.xlsx]
                     Budget from a price book (docs/PRICEBOOK.md): quantity,
                     unit price and amount per item, total, unpriced elements;
                     also as CSV and as XLSX (Budget and Takeoff sheets).
  test <file|dir> [--brief brief.req] [--json]
                     Check the model against its brief (docs/BRIEF.md; default
                     <dir>/brief.req): failures located on the brief, a pass/fail
                     summary. Exit code 1 on any failure.
  clash <file|dir> [--json]
                     Structural elements whose solids overlap (more than 1 mm),
                     beyond wall joins and normal bearing; a count per kind pair,
                     then the first 20 clashes located on the model. Exit code 1
                     on any clash.
  mcp [--root <dir>]  Model Context Protocol server on stdio: the commands above as
                     agent tools, paths relative to the root (default: current
                     directory).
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
        Some("check") => match positional(&args) {
            Some(path) => check(path, !args.iter().any(|a| a == "--no-lint")),
            None => {
                eprintln!("bimowl check: missing <file|dir>\n  hint: bimowl check tower.bimowl");
                ExitCode::from(2)
            }
        },
        Some("build") => match positional(&args) {
            Some(path) => build(path, flag(&args, "-o"), flag(&args, "--glb")),
            None => {
                eprintln!(
                    "bimowl build: missing <file|dir>\n  hint: bimowl build tower.bimowl -o tower.ifc"
                );
                ExitCode::from(2)
            }
        },
        Some("preview") => match positional(&args) {
            Some(path) => preview(path, flag(&args, "-o"), flag(&args, "--level")),
            None => {
                eprintln!(
                    "bimowl preview: missing <file|dir>\n  hint: bimowl preview tower.bimowl --level L03"
                );
                ExitCode::from(2)
            }
        },
        Some("qto") => match positional(&args) {
            Some(path) => qto(
                path,
                flag(&args, "--by").unwrap_or("type"),
                args.iter().any(|a| a == "--json"),
            ),
            None => {
                eprintln!(
                    "bimowl qto: missing <file|dir>\n  hint: bimowl qto tower.bimowl --by level"
                );
                ExitCode::from(2)
            }
        },
        Some("cost") => match (positional(&args), flag(&args, "--prices")) {
            (Some(path), Some(book)) => cost(
                path,
                book,
                args.iter().any(|a| a == "--json"),
                (flag(&args, "--csv"), flag(&args, "--xlsx")),
            ),
            _ => {
                eprintln!(
                    "bimowl cost: needs <file|dir> and --prices <book>\n  hint: bimowl cost tower.bimowl --prices sample.prices"
                );
                ExitCode::from(2)
            }
        },
        Some("test") => match positional(&args) {
            Some(path) => test(
                path,
                flag(&args, "--brief"),
                args.iter().any(|a| a == "--json"),
            ),
            None => {
                eprintln!("bimowl test: missing <file|dir>\n  hint: bimowl test examples/tower-30");
                ExitCode::from(2)
            }
        },
        Some("clash") => match positional(&args) {
            Some(path) => clash(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl clash: missing <file|dir>\n  hint: bimowl clash examples/tower-30"
                );
                ExitCode::from(2)
            }
        },
        Some("mcp") => mcp(flag(&args, "--root").unwrap_or(".")),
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

fn check(path: &str, lint: bool) -> ExitCode {
    use bimowl_core::resolve;
    let loaded = resolve::load_sources(&entry(path), &resolve::FsLoader);
    let mut diags = loaded.diags;
    if lint && let Some(p) = &loaded.project {
        let g = bimowl_geom::build(p);
        diags.extend(bimowl_lint::lint(p, &g, &loaded.origins));
        diags.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    }
    for d in &diags {
        println!("{d}");
    }
    println!("{}", resolve::summary(loaded.project.as_ref(), &diags));
    if loaded.project.is_some() {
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
        // net geometric volume per kind (prisms minus voids), m³: a check value, not a quantity take-off
        let mut vol = std::collections::BTreeMap::new();
        for it in bimowl_geom::build(&p).items {
            *vol.entry(it.kind.as_str()).or_insert(0.0) += it.net_volume() / 1e9;
        }
        let v = vol
            .iter()
            .map(|(k, m3)| format!("\"{k}\":{m3:.3}"))
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{{\"building\":\"{}\",\"levels\":{},\"elements\":{},\"files\":{},\"source_lines\":{lines},\"resolve_ms\":{ms:.1},\"kinds\":{{{k}}},\"per_level\":{{{l}}},\"volume_m3\":{{{v}}}}}",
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

/// Value after `name` (`-o out.ifc`).
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).map(String::as_str)
}

/// First argument after the command that is neither a flag nor a flag's value.
fn positional(args: &[String]) -> Option<&str> {
    let mut i = 1;
    while i < args.len() {
        if args[i].starts_with('-') {
            i += if args[i] == "--json" || args[i] == "--no-lint" {
                1
            } else {
                2
            };
            continue;
        }
        return Some(&args[i]);
    }
    None
}

/// Default output name: `<dir name or file stem>.<ext>` in the current directory.
fn default_out(path: &str, ext: &str) -> String {
    let pth = std::path::Path::new(path.trim_end_matches('/'));
    let stem = if pth.is_dir() {
        pth.file_name()
    } else {
        pth.file_stem()
    };
    format!(
        "{}.{ext}",
        stem.map_or("model".into(), |s| s.to_string_lossy())
    )
}

/// Loads a model for an output command; prints diagnostics; `None` on errors.
fn load_ok(path: &str) -> Option<bimowl_core::model::Project> {
    use bimowl_core::resolve;
    let (project, diags) = resolve::load(&entry(path), &resolve::FsLoader);
    for d in &diags {
        println!("{d}");
    }
    if project.is_none() {
        println!("{}", resolve::summary(None, &diags));
    }
    project
}

fn write_out(out: &str, bytes: &[u8]) -> bool {
    if let Some(dir) = std::path::Path::new(out).parent()
        && !dir.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(out, bytes) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("bimowl: cannot write {out}: {e}");
            false
        }
    }
}

fn preview(path: &str, out: Option<&str>, level: Option<&str>) -> ExitCode {
    use bimowl_core::resolve::thousands;
    let Some(p) = load_ok(path) else {
        return ExitCode::from(1);
    };
    if let Some(l) = level
        && p.level(l).is_none()
    {
        println!("bimowl preview: unknown level \"{l}\"");
        return ExitCode::from(1);
    }
    let out = out.map_or_else(|| default_out(path, "svg"), str::to_string);
    let pv = bimowl_glb::svg::write(&p, level);
    if !write_out(&out, pv.svg.as_bytes()) {
        return ExitCode::from(1);
    }
    println!(
        "wrote {out}: {} elements drawn, {} faces, {} bytes",
        thousands(pv.elements),
        thousands(pv.faces),
        thousands(pv.svg.len())
    );
    ExitCode::SUCCESS
}

fn build(path: &str, out: Option<&str>, glb: Option<&str>) -> ExitCode {
    use bimowl_core::resolve;
    let Some(p) = load_ok(path) else {
        return ExitCode::from(1);
    };
    let out = out.map_or_else(|| default_out(path, "ifc"), str::to_string);
    let file_name = std::path::Path::new(&out)
        .file_name()
        .map_or(out.clone(), |f| f.to_string_lossy().into_owned());
    let (text, entities) = bimowl_ifc::write_counted(&p, &file_name);
    if !write_out(&out, text.as_bytes()) {
        return ExitCode::from(1);
    }
    println!(
        "wrote {out}: {} entities, {} elements, {} bytes",
        resolve::thousands(entities),
        resolve::thousands(p.elements.len()),
        resolve::thousands(text.len())
    );
    if let Some(g) = glb {
        let bytes = bimowl_glb::glb::write(&p, None);
        if !write_out(g, &bytes) {
            return ExitCode::from(1);
        }
        println!("wrote {g}: {} bytes", resolve::thousands(bytes.len()));
    }
    ExitCode::SUCCESS
}

fn qto(path: &str, by: &str, json: bool) -> ExitCode {
    use bimowl_core::resolve::count;
    use bimowl_qto::{describe, fmt3};
    if !["type", "level", "element"].contains(&by) {
        println!("bimowl qto: unknown --by \"{by}\"\n  hint: --by type, level or element");
        return ExitCode::from(2);
    }
    let Some(p) = load_ok(path) else {
        return ExitCode::from(1);
    };
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let q_json = |q: &mut dyn Iterator<Item = (&bimowl_qto::Measure, &f64)>| {
        q.map(|(m, v)| {
            let v = if m.unit() == "pcs" {
                format!("{}", v.round())
            } else {
                fmt3(*v)
            };
            format!("\"{}\":{v}", m.name())
        })
        .collect::<Vec<_>>()
        .join(",")
    };
    let mut lines: Vec<String> = Vec::new();
    match by {
        "type" => {
            for ((k, ty), tot) in t.by_type() {
                lines.push(if json {
                    format!(
                        "{{\"kind\":\"{}\",\"type\":\"{ty}\",\"elements\":{},\"q\":{{{}}}}}",
                        k.as_str(),
                        tot.elements,
                        q_json(&mut tot.q.iter())
                    )
                } else {
                    format!(
                        "{} {ty} x{}: {}",
                        k.as_str(),
                        tot.elements,
                        describe(&tot.q)
                    )
                });
            }
        }
        "level" => {
            for ((l, k), tot) in t.by_level(&p) {
                lines.push(if json {
                    format!(
                        "{{\"level\":\"{l}\",\"kind\":\"{}\",\"elements\":{},\"q\":{{{}}}}}",
                        k.as_str(),
                        tot.elements,
                        q_json(&mut tot.q.iter())
                    )
                } else {
                    format!("{l} {} x{}: {}", k.as_str(), tot.elements, describe(&tot.q))
                });
            }
        }
        _ => {
            for r in &t.rows {
                let q: Vec<_> = r.q.iter().map(|(m, v)| (m, v)).collect();
                lines.push(if json {
                    format!(
                        "{{\"id\":\"{}\",\"type\":\"{}\",\"q\":{{{}}}}}",
                        r.id.as_str(),
                        r.type_name,
                        q_json(&mut q.into_iter())
                    )
                } else {
                    format!("{} {}: {}", r.id.as_str(), r.type_name, describe(q))
                });
            }
        }
    }
    if json {
        println!(
            "{{\"building\":\"{}\",\"by\":\"{by}\",\"rows\":[\n{}\n]}}",
            p.name.replace('"', "'"),
            lines.join(",\n")
        );
    } else {
        println!(
            "{}: quantities by {by}, {} ({})",
            p.name,
            count(p.elements.len(), "element"),
            count(lines.len(), "line")
        );
        for l in lines {
            println!("{l}");
        }
    }
    ExitCode::SUCCESS
}

fn cost(path: &str, prices: &str, json: bool, files: (Option<&str>, Option<&str>)) -> ExitCode {
    use bimowl_core::diag::{Severity, summary};
    use bimowl_cost::{decimal, milli, money};
    let (book, mut diags) = bimowl_cost::parse(prices, &bimowl_core::resolve::FsLoader);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        for d in &diags {
            println!("{d}");
        }
        println!("{}", summary(&diags));
        return ExitCode::from(1);
    }
    let Some(p) = load_ok(path) else {
        return ExitCode::from(1);
    };
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let (c, more) = bimowl_cost::cost(&book, &t);
    diags.extend(more);
    if let Some(out) = files.0 {
        if !write_out(out, bimowl_cost::export::csv(&c).as_bytes()) {
            return ExitCode::from(1);
        }
        eprintln!("wrote {out}");
    }
    if let Some(out) = files.1 {
        if !write_out(out, &bimowl_cost::export::xlsx(&c, &t)) {
            return ExitCode::from(1);
        }
        eprintln!("wrote {out}");
    }
    if json {
        let lines: Vec<String> = c
            .lines
            .iter()
            .map(|l| {
                format!(
                    "{{\"code\":\"{}\",\"description\":\"{}\",\"unit\":\"{}\",\"quantity\":{},\"price\":{},\"amount\":{},\"elements\":{}}}",
                    l.code,
                    l.description.replace('"', "'"),
                    l.unit,
                    milli(l.quantity),
                    decimal(l.price),
                    decimal(l.amount),
                    l.elements
                )
            })
            .collect();
        let unpriced: Vec<String> = c
            .unpriced
            .iter()
            .map(|(k, ty, n)| {
                format!(
                    "{{\"kind\":\"{}\",\"type\":\"{ty}\",\"elements\":{n}}}",
                    k.as_str()
                )
            })
            .collect();
        println!(
            "{{\"building\":\"{}\",\"currency\":\"{}\",\"total\":{},\"lines\":[\n{}\n],\"unpriced\":[{}]}}",
            p.name.replace('"', "'"),
            c.currency,
            decimal(c.total),
            lines.join(",\n"),
            unpriced.join(",")
        );
        return ExitCode::SUCCESS;
    }
    let book_name = std::path::Path::new(prices)
        .file_name()
        .map_or(prices.into(), |f| f.to_string_lossy());
    println!(
        "{}: cost from {book_name}, {} items, total {} {}",
        p.name,
        c.lines.len(),
        c.currency,
        money(c.total)
    );
    let w = c.lines.iter().map(|l| l.code.len()).max().unwrap_or(0);
    for l in &c.lines {
        println!(
            "{:w$}  {:>14} {:<3} x {:>12} = {:>16}  {}",
            l.code,
            milli(l.quantity),
            l.unit,
            money(l.price),
            money(l.amount),
            l.description
        );
    }
    for d in &diags {
        println!("{d}");
    }
    println!("{}", summary(&diags));
    ExitCode::SUCCESS
}

fn test(path: &str, brief: Option<&str>, json: bool) -> ExitCode {
    use bimowl_core::diag::{Severity, summary};
    use bimowl_core::resolve::{FsLoader, join};
    let brief_path = brief.map_or_else(|| join(&entry(path), "brief.req"), str::to_string);
    let src = match std::fs::read_to_string(&brief_path) {
        Ok(s) => s,
        Err(e) => {
            println!(
                "bimowl test: cannot read {brief_path}: {e}\n  hint: write a brief (docs/BRIEF.md) or pass --brief <file>"
            );
            return ExitCode::from(1);
        }
    };
    let (b, mut diags) = bimowl_brief::parse(&brief_path, &src);
    let Some(p) = load_ok(path) else {
        return ExitCode::from(1);
    };
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    let mut total = None;
    if let Some((rel, line)) = &b.prices {
        let book_path = join(&brief_path, rel);
        let (book, d) = bimowl_cost::parse(&book_path, &FsLoader);
        if d.iter().any(|x| x.severity == Severity::Error) {
            diags.extend(d);
            diags.push(bimowl_core::diag::Diagnostic::error(
                &brief_path,
                *line,
                1,
                "E0309",
                format!("price book {rel} has errors"),
            ));
        } else {
            total = Some(bimowl_cost::cost(&book, &t).0.total as f64 / 100.0);
        }
    }
    if diags.iter().any(|d| d.severity == Severity::Error) {
        for d in &diags {
            println!("{d}");
        }
        println!("{}", summary(&diags));
        return ExitCode::from(1);
    }
    let out = bimowl_brief::eval::evaluate(&b, &p, &t, total);
    let failed = out.iter().filter(|o| !o.pass).count();
    if json {
        let items: Vec<String> = b
            .reqs
            .iter()
            .zip(&out)
            .map(|(r, o)| {
                format!(
                    "{{\"line\":{},\"requirement\":\"{}\",\"pass\":{},\"got\":\"{}\"}}",
                    r.line,
                    r.to_string().replace('"', "'"),
                    o.pass,
                    o.got.replace('"', "'")
                )
            })
            .collect();
        println!(
            "{{\"brief\":\"{}\",\"passed\":{},\"failed\":{failed},\"results\":[\n{}\n]}}",
            b.name.replace('"', "'"),
            out.len() - failed,
            items.join(",\n")
        );
    } else {
        for d in diags
            .iter()
            .chain(&bimowl_brief::eval::diagnostics(&brief_path, &b, &out))
        {
            println!("{d}");
        }
        println!(
            "{}: {} passed, {failed} failed",
            if b.name.is_empty() { &p.name } else { &b.name },
            out.len() - failed
        );
    }
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// How many clashes `bimowl clash` lists after the summary.
const CLASH_LIST: usize = 20;

fn clash(path: &str, json: bool) -> ExitCode {
    use bimowl_core::resolve;
    let start = std::time::Instant::now();
    let loaded = resolve::load_sources(&entry(path), &resolve::FsLoader);
    let Some(p) = &loaded.project else {
        for d in &loaded.diags {
            println!("{d}");
        }
        println!("{}", resolve::summary(None, &loaded.diags));
        return ExitCode::from(1);
    };
    let g = bimowl_geom::build(p);
    let found = bimowl_lint::clashes(p, &g);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let id = |i: usize| p.elements[i].id().to_string();
    let mut pairs: std::collections::BTreeMap<(String, String), (usize, f64)> =
        std::collections::BTreeMap::new();
    for c in &found {
        let mut k = [
            p.elements[c.a].kind().as_str(),
            p.elements[c.b].kind().as_str(),
        ];
        k.sort();
        let e = pairs
            .entry((k[0].to_string(), k[1].to_string()))
            .or_default();
        e.0 += 1;
        e.1 += c.volume;
    }
    let total: f64 = found.iter().map(|c| c.volume).sum();
    if json {
        let list: Vec<String> = found
            .iter()
            .map(|c| {
                let (f, l, col) = &loaded.origins[c.a];
                format!(
                    "{{\"a\":\"{}\",\"b\":\"{}\",\"volume_m3\":{},\"at\":\"{f}:{l}:{col}\"}}",
                    id(c.a),
                    id(c.b),
                    bimowl_qto::fmt3(c.volume)
                )
            })
            .collect();
        println!(
            "{{\"elements\":{},\"clashes\":{},\"volume_m3\":{},\"list\":[{}]}}",
            p.elements.len(),
            found.len(),
            bimowl_qto::fmt3(total),
            list.join(",")
        );
    } else {
        for ((a, b), (n, v)) in &pairs {
            println!("{a}-{b}: {n} clashes, {} m3", bimowl_qto::fmt3(*v));
        }
        for c in found.iter().take(CLASH_LIST) {
            let (f, l, col) = &loaded.origins[c.a];
            println!(
                "{f}:{l}:{col} warning C0001 {} clashes with {} ({} m3)",
                id(c.a),
                id(c.b),
                bimowl_qto::fmt3(c.volume)
            );
        }
        if found.len() > CLASH_LIST {
            println!("... {} more (--json lists all)", found.len() - CLASH_LIST);
        }
        println!(
            "clash: {} elements, {} clashes, {} m3 overlap ({ms:.0} ms)",
            p.elements.len(),
            found.len(),
            bimowl_qto::fmt3(total)
        );
    }
    if found.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn mcp(root: &str) -> ExitCode {
    let Ok(exe) = std::env::current_exe() else {
        eprintln!("bimowl mcp: cannot find the bimowl executable");
        return ExitCode::from(2);
    };
    if !std::path::Path::new(root).is_dir() {
        eprintln!("bimowl mcp: root \"{root}\" is not a directory");
        return ExitCode::from(2);
    }
    let run = |args: &[String]| -> (String, bool) {
        match std::process::Command::new(&exe)
            .args(args)
            .current_dir(root)
            .output()
        {
            Ok(o) => {
                let mut text = String::from_utf8_lossy(&o.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&o.stderr));
                (text.trim_end().to_string(), o.status.success())
            }
            Err(e) => (format!("bimowl {}: {e}", args[0]), false),
        }
    };
    let stdin = std::io::stdin();
    match bimowl_mcp::serve(stdin.lock(), std::io::stdout().lock(), &run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bimowl mcp: {e}");
            ExitCode::from(1)
        }
    }
}
