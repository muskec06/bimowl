// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The part of CSS our drawings use: tags, classes and one inside another.

use crate::xml::Node;

/// `.wall`, `path`, `*`.
#[derive(Debug, Default)]
struct Part {
    tag: Option<String>,
    classes: Vec<String>,
}

#[derive(Debug)]
struct Rule {
    parts: Vec<Part>,
    says: Vec<(String, String)>,
    /// Classes, then tags.
    weight: (usize, usize),
}

/// The rules of a drawing, those that win last.
#[derive(Debug, Default)]
pub struct Sheet(Vec<Rule>);

impl Sheet {
    pub fn read(root: &Node) -> Sheet {
        let mut out = Vec::new();
        texts(root, &mut |s| {
            for rule in s.split('}') {
                let Some((who, says)) = rule.split_once('{') else {
                    continue;
                };
                for w in who.split(',') {
                    let parts: Vec<Part> = w.split_whitespace().map(part).collect();
                    let weight = (
                        parts.iter().map(|p| p.classes.len()).sum(),
                        parts.iter().filter(|p| p.tag.is_some()).count(),
                    );
                    out.push(Rule {
                        parts,
                        says: pairs(says),
                        weight,
                    });
                }
            }
        });
        out.sort_by_key(|r| r.weight);
        Sheet(out)
    }

    /// What is said of a node inside others, weakest first.
    pub fn of<'a>(&'a self, inside: &[&Node], node: &Node) -> Vec<(&'a str, &'a str)> {
        let mut out = Vec::new();
        for r in &self.0 {
            let Some((last, before)) = r.parts.split_last() else {
                continue;
            };
            if !last.fits(node) {
                continue;
            }
            // each part finds a parent further out than the one before
            let mut up = inside.iter().rev();
            if before.iter().rev().all(|p| up.any(|n| p.fits(n))) {
                out.extend(r.says.iter().map(|s| (s.0.as_str(), s.1.as_str())));
            }
        }
        out
    }
}

impl Part {
    fn fits(&self, n: &Node) -> bool {
        let own = n.get("class").unwrap_or_default();
        self.tag.as_ref().is_none_or(|t| *t == n.tag)
            && self
                .classes
                .iter()
                .all(|c| own.split_whitespace().any(|x| x == c))
    }
}

fn texts(n: &Node, f: &mut impl FnMut(&str)) {
    if n.tag == "style" {
        f(&n.text);
    }
    n.children.iter().for_each(|c| texts(c, f));
}

fn part(s: &str) -> Part {
    let mut all = s.split('.');
    let tag = all.next().filter(|t| !t.is_empty() && *t != "*");
    Part {
        tag: tag.map(str::to_string),
        classes: all.map(str::to_string).collect(),
    }
}

/// `fill:#fff;stroke:none`.
pub fn pairs(s: &str) -> Vec<(String, String)> {
    let all = s.split(';').filter_map(|d| d.split_once(':'));
    all.map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}
