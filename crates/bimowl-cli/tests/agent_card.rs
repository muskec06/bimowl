// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The language card in docs/AGENT-PROMPT.md is a valid model: `check` (with lint) and
//! `clash` are clean on it, and the prompt stays within its token budget.

use std::process::Command;

fn card() -> String {
    let doc = std::fs::read_to_string(format!(
        "{}/../../docs/AGENT-PROMPT.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let start = doc.find("```bimowl\n").expect("card block") + "```bimowl\n".len();
    let end = start + doc[start..].find("```").expect("card end");
    doc[start..end].to_string()
}

#[test]
fn card_is_a_clean_model() {
    let dir = std::env::temp_dir().join(format!("bimowl-card-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.bimowl"), card()).unwrap();
    for cmd in ["check", "clash"] {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args([cmd, dir.to_str().unwrap()])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{cmd}: {text}");
        assert!(
            !text.contains(" warning ") && !text.contains(" error "),
            "{cmd}: {text}"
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
