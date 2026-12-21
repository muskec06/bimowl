// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Evaluates a brief against a model, its takeoff and (for `cost`) its budget.

use crate::{Brief, Filter, Req, Subject, Unit, num};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Kind, Project};
use bimowl_cost::book::glob;
use bimowl_qto::{Row, Takeoff};

/// Result of one requirement.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub line: u32,
    pub pass: bool,
    /// The measured value as text with its unit (`41,230 m2`, `2 on L03, L05..L07`).
    pub got: String,
}

fn row_matches(f: &Filter, r: &Row) -> bool {
    let ok = |p: &Option<String>, v: &str| p.as_ref().is_none_or(|p| glob(p, v));
    ok(&f.type_pat, &r.type_name) && ok(&f.level_pat, &r.level) && ok(&f.material_pat, &r.material)
}

/// Levels of `p` selected by a glob or an `A..B` range (in level order).
pub fn select_levels<'a>(p: &'a Project, pat: &str) -> Vec<&'a str> {
    let names: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
    if let Some((a, b)) = pat.split_once("..") {
        let (Some(i), Some(j)) = (
            names.iter().position(|n| *n == a),
            names.iter().position(|n| *n == b),
        ) else {
            return Vec::new();
        };
        let (i, j) = (i.min(j), i.max(j));
        return names[i..=j].to_vec();
    }
    names.into_iter().filter(|n| glob(pat, n)).collect()
}

/// `L01, L03..L05` from level names in model order (runs of neighbours are merged).
fn ranges(p: &Project, levels: &[&str]) -> String {
    let idx: Vec<usize> = levels
        .iter()
        .filter_map(|l| p.levels.iter().position(|x| x.name == *l))
        .collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < idx.len() {
        let mut j = i;
        while j + 1 < idx.len() && idx[j + 1] == idx[j] + 1 {
            j += 1;
        }
        let (a, b) = (&p.levels[idx[i]].name, &p.levels[idx[j]].name);
        out.push(if i == j {
            a.clone()
        } else {
            format!("{a}..{b}")
        });
        i = j + 1;
    }
    out.join(", ")
}

/// `45000` → `45,000`, keeping decimals: `1234.5` → `1,234.5`.
pub fn grouped(v: f64) -> String {
    let s = num(v);
    let (int, frac) = s.split_once('.').map_or((s.as_str(), ""), |(a, b)| (a, b));
    let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
    let mut g = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            g.push(',');
        }
        g.push(c);
    }
    if frac.is_empty() {
        format!("{sign}{g}")
    } else {
        format!("{sign}{g}.{frac}")
    }
}

fn with_unit(v: f64, u: Unit) -> String {
    let v = (v * 1000.0).round() / 1000.0;
    match u {
        Unit::None => grouped(v),
        Unit::Length => format!("{} m", grouped(v)),
        Unit::Area => format!("{} m2", grouped(v)),
        Unit::Volume => format!("{} m3", grouped(v)),
    }
}

/// Evaluates every requirement. `cost_total` is the budget total in currency units, when
/// the brief names a price book that loaded.
pub fn evaluate(b: &Brief, p: &Project, t: &Takeoff, cost_total: Option<f64>) -> Vec<Outcome> {
    b.reqs
        .iter()
        .map(|r| {
            let single = |v: f64| Outcome {
                line: r.line,
                pass: r.op.holds(v, r.value),
                got: with_unit(v, r.subject.unit()),
            };
            match &r.subject {
                Subject::Levels => single(p.levels.len() as f64),
                Subject::Height => single(p.levels.last().map_or(0.0, |l| l.elevation) / 1000.0),
                Subject::Elements(k, f) => single(
                    t.rows
                        .iter()
                        .filter(|x| x.kind == *k && row_matches(f, x))
                        .count() as f64,
                ),
                Subject::Sum(k, f, m) => single(
                    t.rows
                        .iter()
                        .filter(|x| x.kind == *k && row_matches(f, x))
                        .filter_map(|x| x.get(*m))
                        .sum(),
                ),
                Subject::Cost => match cost_total {
                    Some(v) => single(v),
                    None => Outcome {
                        line: r.line,
                        pass: false,
                        got: "unknown (no price book)".into(),
                    },
                },
                Subject::PerLevel(pat, k, f) => per_level(p, t, r, pat, *k, f),
                Subject::GridSpacing(a) => spacing(p, r, *a),
            }
        })
        .collect()
}

fn per_level(p: &Project, t: &Takeoff, r: &Req, pat: &str, k: Kind, f: &Filter) -> Outcome {
    let levels = select_levels(p, pat);
    if levels.is_empty() {
        return Outcome {
            line: r.line,
            pass: false,
            got: format!("no level matches {pat}"),
        };
    }
    let counts: Vec<(&str, usize)> = levels
        .iter()
        .map(|l| {
            let n = t
                .rows
                .iter()
                .filter(|x| x.kind == k && x.level == *l && row_matches(f, x))
                .count();
            (*l, n)
        })
        .collect();
    let failing: Vec<&(&str, usize)> = counts
        .iter()
        .filter(|(_, n)| !r.op.holds(*n as f64, r.value))
        .collect();
    if failing.is_empty() {
        let (lo, hi) = counts
            .iter()
            .fold((usize::MAX, 0), |(a, b), (_, n)| (a.min(*n), b.max(*n)));
        let got = if lo == hi {
            format!("{lo} on each of {} levels", counts.len())
        } else {
            format!("{lo}..{hi} on {} levels", counts.len())
        };
        return Outcome {
            line: r.line,
            pass: true,
            got,
        };
    }
    // group failing levels by count, smallest count first
    let mut by_n: Vec<(usize, Vec<&str>)> = Vec::new();
    for (l, n) in failing {
        match by_n.iter_mut().find(|(m, _)| m == n) {
            Some((_, ls)) => ls.push(l),
            None => by_n.push((*n, vec![l])),
        }
    }
    by_n.sort_by_key(|(n, _)| *n);
    let got = by_n
        .iter()
        .map(|(n, ls)| format!("{n} on {}", ranges(p, ls)))
        .collect::<Vec<_>>()
        .join("; ");
    Outcome {
        line: r.line,
        pass: false,
        got,
    }
}

fn spacing(p: &Project, r: &Req, a: char) -> Outcome {
    let axes = if a == 'x' { &p.grid.x } else { &p.grid.y };
    let mut pos: Vec<f64> = axes.iter().map(|x| x.position / 1000.0).collect();
    pos.sort_by(f64::total_cmp);
    let gaps: Vec<f64> = pos.windows(2).map(|w| w[1] - w[0]).collect();
    if gaps.is_empty() {
        return Outcome {
            line: r.line,
            pass: false,
            got: format!("fewer than two {a} axes"),
        };
    }
    let bad: Vec<f64> = gaps
        .iter()
        .copied()
        .filter(|g| !r.op.holds(*g, r.value))
        .collect();
    let (lo, hi) = gaps
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), g| (l.min(*g), h.max(*g)));
    let shown = if bad.is_empty() {
        (lo, hi)
    } else {
        bad.iter()
            .fold((f64::MAX, f64::MIN), |(l, h), g| (l.min(*g), h.max(*g)))
    };
    let got = if (shown.0 - shown.1).abs() < 1e-9 {
        with_unit(shown.0, Unit::Length)
    } else {
        format!("{}..{}", grouped(shown.0), with_unit(shown.1, Unit::Length))
    };
    Outcome {
        line: r.line,
        pass: bad.is_empty(),
        got,
    }
}

/// Failures as located diagnostics (T0001), in brief order.
pub fn diagnostics(file: &str, b: &Brief, out: &[Outcome]) -> Vec<Diagnostic> {
    b.reqs
        .iter()
        .zip(out)
        .filter(|(_, o)| !o.pass)
        .map(|(r, o)| {
            let want = with_unit(r.value, r.subject.unit());
            Diagnostic::error(
                file,
                r.line,
                1,
                "T0001",
                format!(
                    "{} is {}, required {} {want}",
                    r.subject,
                    o.got,
                    r.op.as_str()
                ),
            )
        })
        .collect()
}
