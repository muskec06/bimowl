// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The language card in docs/AGENT-PROMPT.md is a valid model: `check` (with lint) and
//! `clash` are clean on it, and the prompt stays within its token budget.

use std::process::Command;

/// The first model in a file of docs.
fn card(file: &str) -> String {
    let path = format!("{}/../../docs/{file}", env!("CARGO_MANIFEST_DIR"));
    block(&std::fs::read_to_string(path).unwrap())
}

fn block(doc: &str) -> String {
    let start = doc.find("```bimowl\n").expect("card block") + "```bimowl\n".len();
    let end = start + doc[start..].find("```").expect("card end");
    doc[start..end].to_string()
}

#[test]
fn card_is_a_clean_model() {
    clean("card", &card("AGENT-PROMPT.md"));
}

/// Each topic of `bimowl forms` is a clean model too, and short.
#[test]
fn forms_are_clean_models() {
    let forms = |topic: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .arg("forms")
            .args(topic)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let list = forms(&[]);
    let topics = list.lines().next().unwrap().strip_prefix("topics: ");
    for t in topics.unwrap().split(", ") {
        let text = forms(&[t]);
        assert!(text.len() / 4 <= 1100, "{t}: ~{} tokens", text.len() / 4);
        clean(t, &block(&text));
    }
    assert_eq!(forms(&["board"]), forms(&["homes"]));
    assert_eq!(forms(&["lamps"]), forms(&["light"]));
    assert_eq!(forms(&["cove"]), forms(&["ceilings"]));
    assert_eq!(forms(&["ratio", "trees"]), forms(&["areas"]));
    assert_eq!(forms(&["parking"]), forms(&["cars"]));
    assert!(forms(&["ponds"]).contains(
        "hint: topics: services, air, furniture, interiors, site, areas, cars, lifts, stairs, access, rules, heat, split"
    ));
}

fn clean(name: &str, model: &str) {
    let dir = std::env::temp_dir().join(format!("bimowl-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.bimowl"), model).unwrap();
    for cmd in ["check", "clash"] {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args([cmd, dir.to_str().unwrap()])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{name} {cmd}: {text}");
        assert!(
            !text.contains(" warning ") && !text.contains(" error "),
            "{name} {cmd}: {text}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn prompt_within_budget() {
    let n = std::fs::metadata(format!(
        "{}/../../docs/AGENT-PROMPT.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
    .len();
    assert!(n / 4 <= 2500, "docs/AGENT-PROMPT.md: ~{} tokens", n / 4);
}
