// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the documents say is true: the first tutorial runs, its answers are the real ones
//! (`BLESS=1` writes them), every line of code in docs/LANGUAGE.md is read without a syntax error,
//! every command exists, and docs/CODES.md has all codes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(file: &str) -> String {
    std::fs::read_to_string(root().join(file)).unwrap()
}

/// A fenced block: the words after the fence, its text, and where the text is.
struct Block {
    info: String,
    text: String,
    at: std::ops::Range<usize>,
    line: usize,
}

fn blocks(doc: &str) -> Vec<Block> {
    let (mut out, mut open, mut pos) = (Vec::new(), None, 0);
    for (n, l) in doc.split_inclusive('\n').enumerate() {
        if let Some(info) = l.strip_prefix("```") {
            open = match open.take() {
                None => Some((info.trim().to_string(), pos + l.len(), n + 2)),
                Some((info, start, line)) => {
                    let text = doc[start..pos].to_string();
                    let at = start..pos;
                    out.push(Block {
                        info,
                        text,
                        at,
                        line,
                    });
                    None
                }
            };
        }
        pos += l.len();
    }
    assert!(open.is_none(), "a block without its end");
    out
}

/// `model` after a step: a whole model, lines more at its end or at the end of a block, or lines
/// in place of one.
fn step(model: &str, info: &str, text: &str) -> String {
    let quoted = |s: &str| s.trim_matches('"').to_string();
    let rest = info.strip_prefix("bimowl").unwrap().trim();
    if rest.is_empty() {
        return text.to_string();
    }
    if rest == "add" {
        return format!("{model}\n{text}");
    }
    let lines: Vec<&str> = model.lines().collect();
    let find = |what: &str| {
        let n = lines.iter().position(|l| *l == what);
        n.unwrap_or_else(|| panic!("no line `{what}`"))
    };
    let (from, to) = if let Some(at) = rest.strip_prefix("add=") {
        let n = find(&quoted(at)) + 1;
        let end = lines[n..].iter().take_while(|l| l.starts_with(' ')).count();
        (n + end, n + end)
    } else {
        let at = rest
            .strip_prefix("replace=")
            .expect("add, add= or replace=");
        let n = find(&quoted(at));
        (n, n + 1)
    };
    let (a, b) = (lines[..from].join("\n"), lines[to..].join("\n"));
    format!("{a}\n{text}{b}\n")
}

#[test]
fn the_tutorial_runs_as_it_says() {
    let file = "docs/TUTORIAL.md";
    let doc = read(file);
    let dir = std::env::temp_dir().join(format!("bimowl-tutorial-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("house")).unwrap();
    let (mut model, mut said) = (String::new(), doc.clone());
    for b in blocks(&doc) {
        if b.info.starts_with("bimowl") {
            model = step(&model, &b.info, &b.text);
            std::fs::write(dir.join("house/main.bimowl"), &model).unwrap();
        } else if b.info == "req" {
            std::fs::write(dir.join("house/brief.req"), &b.text).unwrap();
        } else if b.info == "console" || b.info == "bash" {
            let mut got = String::new();
            for l in b.text.lines() {
                let c = match b.info.as_str() {
                    "bash" => l,
                    _ => match l.strip_prefix("$ ") {
                        Some(c) => c,
                        None => continue,
                    },
                };
                let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
                    .args(c.split_whitespace().skip(1))
                    .current_dir(&dir)
                    .output()
                    .unwrap();
                assert!(out.status.success(), "{file}:{}: {c}", b.line);
                got += &format!("$ {c}\n{}", String::from_utf8_lossy(&out.stdout));
            }
            if b.info == "console" && got != b.text {
                assert!(
                    std::env::var_os("BLESS").is_some(),
                    "{file}:{}: the answer is\n{got}",
                    b.line
                );
                let moved = said.len() as isize - doc.len() as isize;
                let at = |x: usize| (x as isize + moved) as usize;
                said.replace_range(at(b.at.start)..at(b.at.end), &got);
            }
        }
    }
    if said != doc {
        std::fs::write(root().join(file), said).unwrap();
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// docs/RULES.md shows what the pack says about an example.
#[test]
fn the_pack_judges_an_example() {
    let doc = read("docs/RULES.md");
    let b = blocks(&doc).into_iter().find(|b| b.info == "text").unwrap();
    let dir = std::env::temp_dir().join(format!("bimowl-rules-{}", std::process::id()));
    let (from, to) = (
        root().join("examples/residential-6"),
        dir.join("residential-6"),
    );
    std::fs::create_dir_all(to.join("floors")).unwrap();
    for sub in ["", "floors"] {
        for e in std::fs::read_dir(from.join(sub)).unwrap() {
            let e = e.unwrap();
            if e.path().is_file() {
                std::fs::copy(e.path(), to.join(sub).join(e.file_name())).unwrap();
            }
        }
    }
    let main = to.join("main.bimowl");
    let model = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{}\nrules tr\n", model.trim_end())).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(["check", "residential-6"])
        .current_dir(&dir)
        .output();
    let got = String::from_utf8(out.unwrap().stdout).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    if got != b.text {
        assert!(
            std::env::var_os("BLESS").is_some(),
            "docs/RULES.md:{}: {got}",
            b.line
        );
        let mut said = doc.clone();
        said.replace_range(b.at, &got);
        std::fs::write(root().join("docs/RULES.md"), said).unwrap();
    }
}

/// A line of the reference without its comment and with its optional parts taken out.
fn plain(l: &str) -> String {
    let (mut out, mut depth, mut quoted) = (String::new(), 0, false);
    for c in l.chars() {
        match c {
            '"' if depth == 0 => quoted = !quoted,
            '#' if !quoted => break,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                continue;
            }
            _ => {}
        }
        if depth == 0 {
            out.push(c);
        }
    }
    out.trim_end().to_string()
}

/// Lines of code as they stand in the reference: some start a line, some belong in a block.
/// Names may be unknown here; how it is written may not be wrong.
#[test]
fn the_reference_is_written_right() {
    let file = "docs/LANGUAGE.md";
    let doc = read(file);
    let mut bad = Vec::new();
    for b in blocks(&doc) {
        let lets: Vec<_> = b
            .text
            .lines()
            .map(plain)
            .filter(|l| l.starts_with("let "))
            .collect();
        let lets = lets.join("\n");
        let (_, said) = bimowl_core::lang::parse("x", &lets);
        bad.extend(
            said.iter()
                .filter(|d| d.code.starts_with('E'))
                .map(|d| format!("{file}:{}: {}", b.line, d.message)),
        );
        for (n, l) in b.text.lines().enumerate() {
            let l = plain(l);
            if l.trim().is_empty() || l.starts_with("let ") {
                continue;
            }
            if let Some(c) = l.strip_prefix("bimowl ") {
                command(file, b.line + n, c, &mut bad);
                continue;
            }
            let at = l.trim();
            let tries = [
                at.to_string(),
                format!("{lets}\n{at}"),
                format!("{lets}\ntemplate t\n  {at}"),
                format!("{lets}\noverride L\n  {at}"),
            ];
            let wrong = |src: &String| {
                let (_, d) = bimowl_core::lang::parse("x", src);
                d.into_iter().find(|d| d.code.starts_with("E00"))
            };
            if let Some(d) = tries
                .iter()
                .map(wrong)
                .min_by_key(|d| d.is_some())
                .flatten()
            {
                bad.push(format!(
                    "{file}:{}: {at}: {} {}",
                    b.line + n,
                    d.code,
                    d.message
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The command is one of `bimowl --help`.
fn command(file: &str, line: usize, c: &str, bad: &mut Vec<String>) {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .arg("--help")
        .output();
    let help = String::from_utf8(out.unwrap().stdout).unwrap();
    let word = c.split_whitespace().next().unwrap_or("");
    if !help
        .lines()
        .any(|l| l.split_whitespace().next() == Some(word))
    {
        bad.push(format!("{file}:{line}: no command `{word}`"));
    }
}

/// `bimowl …` in blocks of the other documents.
#[test]
fn commands_in_the_documents_exist() {
    let mut bad = Vec::new();
    for e in std::fs::read_dir(root().join("docs")).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_none_or(|x| x != "md") {
            continue;
        }
        let file = path.file_name().unwrap().to_str().unwrap();
        for b in blocks(&std::fs::read_to_string(&path).unwrap()) {
            for (n, l) in b.text.lines().enumerate() {
                if let Some(c) = l.trim_start_matches("$ ").strip_prefix("bimowl ") {
                    command(file, b.line + n, c, &mut bad);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The model on top of the README, the first thing anybody sees, has nothing to complain about.
#[test]
fn the_readme_starts_with_a_clean_model() {
    let doc = read("README.md");
    let first = blocks(&doc)
        .into_iter()
        .find(|b| b.info == "bimowl")
        .unwrap();
    let file = std::env::temp_dir().join(format!("bimowl-readme-{}.bimowl", std::process::id()));
    std::fs::write(&file, &first.text).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .arg("check")
        .arg(&file)
        .output();
    let _ = std::fs::remove_file(&file);
    let said = String::from_utf8(out.unwrap().stdout).unwrap();
    assert!(said.starts_with("ok: 10 levels"), "{said}");
    let mut bad = Vec::new();
    for b in blocks(&doc) {
        for (n, l) in b.text.lines().enumerate() {
            if let Some(c) = l.strip_prefix("bimowl ") {
                command("README.md", b.line + n, c, &mut bad);
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Codes in the source, without the parts that are tests.
fn codes(dir: &Path, out: &mut BTreeSet<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() {
            codes(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") && !path.ends_with("tests.rs") {
            let src = std::fs::read_to_string(&path).unwrap();
            let src = src.split("#[cfg(test)]\nmod ").next().unwrap();
            let words = src
                .split('"')
                .filter(|w| w.len() == 5 && w.starts_with(['E', 'W', 'C', 'T']));
            out.extend(
                words
                    .filter(|w| w[1..].bytes().all(|c| c.is_ascii_digit()))
                    .map(str::to_string),
            );
        }
    }
}

#[test]
fn every_code_is_in_the_table() {
    let mut source = BTreeSet::new();
    for e in std::fs::read_dir(root().join("crates")).unwrap() {
        codes(&e.unwrap().path().join("src"), &mut source);
    }
    let doc = read("docs/CODES.md");
    let rows: Vec<String> = doc
        .lines()
        .filter_map(|l| Some(l.strip_prefix("| ")?.split_once(" |")?.0.to_string()))
        .collect();
    let table: BTreeSet<String> = rows
        .iter()
        .filter(|c| c.len() == 5 && *c != "Code")
        .cloned()
        .collect();
    assert!(source.len() > 100);
    let missing: Vec<_> = source.difference(&table).collect();
    let gone: Vec<_> = table.difference(&source).collect();
    assert!(
        missing.is_empty() && gone.is_empty(),
        "not in the table: {missing:?}; not in the source: {gone:?}"
    );
    assert_eq!(
        rows.iter().filter(|c| c.len() == 5).count(),
        table.len(),
        "a code twice"
    );
}
