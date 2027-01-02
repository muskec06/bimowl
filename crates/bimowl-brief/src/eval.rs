// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Evaluates a brief against a model, its takeoff and (for `cost`) its budget.

use crate::{Brief, Filter, HomeMeasure, Op, Req, Subject, Unit, num};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::kin;
use bimowl_core::model::{Element, ElementData, Kind, Look, Project, usual};
use bimowl_cost::book::glob;
use bimowl_geom::plot::Built;
use bimowl_homes::{HOUSE, Home, Size, home_of};
use bimowl_qto::{Measure, Row, Takeoff};

/// Result of one requirement.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub line: u32,
    pub pass: bool,
    /// Neither met nor missed: it depends on levels that are not laid out yet. `pass` is false.
    pub later: bool,
    /// The measured value as text with its unit (`41,230 m2`, `2 on L03, L05..L07`).
    pub got: String,
}

/// Whether a requirement about such elements speaks of this row.
pub fn row_matches(f: &Filter, r: &Row) -> bool {
    let ok = |p: &Option<String>, v: &str| p.as_ref().is_none_or(|p| glob(p, v));
    // `bathroom` for a bath, `brickwork` for masonry, as in models
    let either = |p: &Option<String>, v: &str, group: &str| {
        ok(p, v) || p.as_ref().is_some_and(|p| usual(group, p) == v)
    };
    let word = if r.kind == Kind::Space {
        "room"
    } else {
        "piece"
    };
    // whoever asks for timber takes it glued too
    let wood = (f.material_pat.as_deref()).is_some_and(|p| ["timber", "wood"].contains(&p));
    let timber = wood && kin(&r.material) == "timber";
    either(&f.type_pat, &r.type_name, word)
        && ok(&f.level_pat, &r.level)
        && (either(&f.material_pat, &r.material, "material") || timber)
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
        Unit::Percent => format!("{} %", grouped(v)),
        Unit::Mass => format!("{} kg", grouped(v.round())),
        Unit::Each => format!("{} kg/m2", grouped((v * 10.0).round() / 10.0)),
    }
}

/// The measures a brief may ask for that the model and its takeoff do not hold; each is worked out
/// only if a line asks.
pub struct Ask<'a> {
    /// Lines with a warning about load path or pre-sizing.
    pub structure: &'a dyn Fn() -> usize,
    /// Gross floor area in m2.
    pub gross: &'a dyn Fn() -> f64,
    pub homes: &'a dyn Fn() -> Vec<(Home, Size)>,
    pub plot: &'a dyn Fn() -> Option<Built>,
    /// kg of CO2 of what is built; `None` if the book has no values.
    pub carbon: &'a dyn Fn() -> Option<f64>,
}

/// Evaluates every requirement. `cost_total` is the budget total in currency units, when
/// the brief names a price book that loaded.
pub fn evaluate(
    b: &Brief,
    p: &Project,
    t: &Takeoff,
    cost_total: Option<f64>,
    ask: &Ask,
) -> Vec<Outcome> {
    let open = p.open_levels();
    let asked = |r: &Req| matches!(r.subject, Subject::Home(..));
    let homes = if b.reqs.iter().any(asked) {
        (ask.homes)()
    } else {
        Vec::new()
    };
    let on_plot = |r: &Req| {
        matches!(
            r.subject,
            Subject::Coverage | Subject::FloorRatio | Subject::Setback(_)
        )
    };
    let plot = b.reqs.iter().any(on_plot).then(|| (ask.plot)()).flatten();
    b.reqs
        .iter()
        .map(|r| {
            // the value so far, on a model that will still grow
            let growing = |v: f64| {
                let holds = r.op.holds(v, r.value);
                let sure = match r.op {
                    Op::Ge | Op::Gt => holds,
                    Op::Le | Op::Lt => !holds,
                    Op::Eq => v > r.value,
                    Op::Ne => false,
                };
                let later = !open.is_empty() && !sure;
                Outcome {
                    line: r.line,
                    pass: holds && !later,
                    later,
                    got: with_unit(v, r.subject.unit()),
                }
            };
            let single = |v: f64| Outcome {
                line: r.line,
                pass: r.op.holds(v, r.value),
                later: false,
                got: with_unit(v, r.subject.unit()),
            };
            match &r.subject {
                Subject::Levels => single(p.own_levels().count() as f64),
                Subject::Height => {
                    single(p.own_levels().next_back().map_or(0.0, |l| l.elevation) / 1000.0)
                }
                Subject::Elements(k, f) => growing(
                    t.rows
                        .iter()
                        .filter(|x| x.kind == *k && row_matches(f, x))
                        .count() as f64,
                ),
                Subject::Sum(k, f, m) => {
                    let rows: Vec<&Row> = t.outer(|x| x.kind == *k && row_matches(f, x)).collect();
                    let v = rows.iter().filter_map(|x| x.of_material(*m)).sum();
                    if r.of_gross {
                        return share(r, v, (ask.gross)(), !open.is_empty());
                    }
                    // massing says how large a use is
                    if *k == Kind::Space && !rows.is_empty() {
                        single(v)
                    } else {
                        growing(v)
                    }
                }
                Subject::Structure => {
                    let n = (ask.structure)();
                    let holds = r.op.holds(n as f64, r.value);
                    Outcome {
                        line: r.line,
                        pass: holds && open.is_empty(),
                        later: !open.is_empty(),
                        got: n.to_string(),
                    }
                }
                Subject::Cost => match cost_total {
                    Some(v) => growing(v),
                    None => Outcome {
                        line: r.line,
                        pass: false,
                        later: false,
                        got: "unknown (no price book)".into(),
                    },
                },
                Subject::Carbon(each) => match (ask.carbon)() {
                    Some(v) if *each => growing(v / (ask.gross)().max(1e-9)),
                    Some(v) => growing(v),
                    None => Outcome {
                        line: r.line,
                        pass: false,
                        later: false,
                        got: "unknown (no item of the price book has `carbon`)".into(),
                    },
                },
                Subject::Coverage | Subject::FloorRatio | Subject::Setback(_) => {
                    let Some(b) = &plot else {
                        return Outcome {
                            line: r.line,
                            pass: false,
                            later: !open.is_empty(),
                            got: "unknown (no `site ground`, or nothing above it)".into(),
                        };
                    };
                    let mut out = match &r.subject {
                        // as it is printed: 40.004 % is 40 %
                        Subject::Coverage => growing((b.coverage() * 100.0).round() / 100.0),
                        Subject::FloorRatio => growing((b.ratio() * 1000.0).round() / 1000.0),
                        Subject::Setback(Some(l)) => single(b.free[*l as usize].round() / 1000.0),
                        _ => {
                            single(b.free.iter().copied().fold(f64::MAX, f64::min).round() / 1000.0)
                        }
                    };
                    match &r.subject {
                        Subject::Coverage => {
                            let m2 = |v: f64| with_unit((v * 100.0).round() / 100.0, Unit::Area);
                            out.got += &format!(" ({} of {})", m2(b.covered), m2(b.plot));
                        }
                        Subject::FloorRatio => {
                            let m2 = |v: f64| with_unit((v * 100.0).round() / 100.0, Unit::Area);
                            out.got += &format!(" ({} on {})", m2(b.counted()), m2(b.plot));
                        }
                        Subject::Setback(None) => {
                            let near = Look::ALL
                                .into_iter()
                                .min_by(|x, y| b.free[*x as usize].total_cmp(&b.free[*y as usize]));
                            out.got += &near.map_or(String::new(), |l| format!(" {}", l.name()));
                        }
                        _ => {}
                    }
                    out
                }
                Subject::PerLevel(pat, k, f) => per_level(p, t, r, pat, *k, f, &open),
                Subject::GridSpacing(a) => spacing(p, r, *a),
                Subject::Home(plan, f, m) => {
                    let ok = |p: &Option<String>, v: &str| p.as_ref().is_none_or(|p| glob(p, v));
                    let on = f.level_pat.as_ref().map(|l| select_levels(p, l));
                    let of = |h: &Home| {
                        plan.as_ref()
                            .is_none_or(|x| h.mix.is_some() && h.plan() == *x)
                            && ok(&f.type_pat, h.kind.as_deref().unwrap_or_default())
                            && on.as_ref().is_none_or(|on| {
                                h.levels.first().is_some_and(|l| on.contains(&l.as_str()))
                            })
                    };
                    let all: Vec<_> = homes.iter().filter(|x| of(&x.0)).collect();
                    match m {
                        HomeMeasure::Count => {
                            let mut o = growing(all.len() as f64);
                            if all.is_empty() && plan.is_some() {
                                o.got.push_str(&halves(p, &homes));
                            }
                            o
                        }
                        _ => sizes(r, &all, *m, !open.is_empty()),
                    }
                }
            }
        })
        .collect()
}

/// What homes there are instead: one on two storeys counts as two until a line joins them.
fn halves(p: &Project, homes: &[(Home, Size)]) -> String {
    let known = |h: &&(Home, Size)| h.0.mix.is_some();
    let all: Vec<&Home> = homes.iter().filter(known).map(|h| &h.0).collect();
    let is: Vec<String> = all
        .iter()
        .take(3)
        .map(|h| format!("{} {}", h.id(), h.plan()))
        .collect();
    if is.is_empty() {
        return String::new();
    }
    // rooms of its name on other levels
    let twice = all.iter().find_map(|h| {
        let mine = |e: &&Element| {
            let ElementData::Space(s) = &e.data else {
                return false;
            };
            let of = home_of(&e.name, &s.usage).unwrap_or(HOUSE);
            of == h.name && !h.levels.contains(&e.level)
        };
        let far = p.elements.iter().rfind(mine)?;
        Some((h, far.level.as_str()))
    });
    let join = twice.map_or(String::new(), |(h, far)| {
        format!(
            "; `home {} joins {}..{far}` makes one of both storeys",
            h.name, h.levels[0]
        )
    });
    let study = |h: &&&Home| {
        h.rooms
            .iter()
            .any(|i| matches!(&p.elements[*i].data, ElementData::Space(s) if s.usage == "study"))
    };
    let study = match all.iter().take(3).find(study) {
        Some(_) => "; a `study` counts as a room, an `office` does not",
        None => "",
    };
    format!(" (there is {}{join}{study})", is.join(", "))
}

/// The area of every home that is meant; those that miss are named.
fn sizes(r: &Req, all: &[&(Home, Size)], m: HomeMeasure, open: bool) -> Outcome {
    let area = |s: &Size| match m {
        HomeMeasure::Net => s.net,
        HomeMeasure::Gross => s.gross,
        _ => s.open,
    };
    // two decimals, as `bimowl homes --csv` prints them
    let of: Vec<(String, f64)> = all
        .iter()
        .map(|(h, s)| (h.id(), (area(s) * 100.0).round() / 100.0))
        .collect();
    let bad: Vec<_> = of.iter().filter(|x| !r.op.holds(x.1, r.value)).collect();
    let shown: Vec<_> = if bad.is_empty() {
        of.iter().collect()
    } else {
        bad.clone()
    };
    let lo = shown.iter().map(|x| x.1).fold(f64::MAX, f64::min);
    let hi = shown.iter().map(|x| x.1).fold(f64::MIN, f64::max);
    let range = if lo == hi {
        with_unit(lo, Unit::Area)
    } else {
        format!("{}..{}", grouped(lo), with_unit(hi, Unit::Area))
    };
    let got = match (of.len(), bad.len()) {
        (0, _) => "of no home".to_string(),
        (n, 0) => format!("{range} in {n} homes"),
        (n, k) => format!("{range} in {k} of {n} homes, as {}", bad[0].0),
    };
    Outcome {
        line: r.line,
        pass: !of.is_empty() && bad.is_empty() && !open,
        later: open && bad.is_empty(),
        got,
    }
}

/// An area as a share of the gross area.
fn share(r: &Req, v: f64, gross: f64, open: bool) -> Outcome {
    let part = if gross > 0.0 { v / gross * 100.0 } else { 0.0 };
    let holds = r.op.holds(part, r.value);
    let m2 = |v| with_unit(v, Unit::Area);
    let shown = num((part * 100.0).round() / 100.0);
    Outcome {
        line: r.line,
        pass: holds,
        later: open && !holds,
        got: format!("{shown} % ({} of {})", m2(v), m2(gross)),
    }
}

fn per_level(
    p: &Project,
    t: &Takeoff,
    r: &Req,
    pat: &str,
    k: Kind,
    f: &Filter,
    open: &[&str],
) -> Outcome {
    let levels = select_levels(p, pat);
    if levels.is_empty() {
        return Outcome {
            line: r.line,
            pass: false,
            later: false,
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
        .filter(|(l, n)| !r.op.holds(*n as f64, r.value) && !open.contains(l))
        .collect();
    let waiting: Vec<&str> = levels
        .iter()
        .filter(|l| open.contains(l))
        .copied()
        .collect();
    if failing.is_empty() && !waiting.is_empty() {
        return Outcome {
            line: r.line,
            pass: false,
            later: true,
            got: format!("{} open", p.level_ranges(&waiting)),
        };
    }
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
            later: false,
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
        .map(|(n, ls)| format!("{n} on {}", p.level_ranges(ls)))
        .collect::<Vec<_>>()
        .join("; ");
    Outcome {
        line: r.line,
        pass: false,
        later: false,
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
            later: false,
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
        later: false,
        got,
    }
}

/// Failures as located diagnostics (T0001), in brief order.
///
/// A cost over the budget comes with what `size` says: too much floor is the usual reason.
pub fn diagnostics(
    file: &str,
    b: &Brief,
    out: &[Outcome],
    (size, heavy): (&dyn Fn() -> Option<String>, &dyn Fn() -> Option<String>),
) -> Vec<Diagnostic> {
    b.reqs
        .iter()
        .zip(out)
        .filter(|(_, o)| !o.pass && !o.later)
        .map(|(r, o)| {
            let want = match r.of_gross {
                true => format!("{} % of gross", num(r.value)),
                false => with_unit(r.value, r.subject.unit()),
            };
            let d = Diagnostic::error(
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
            );
            let over = r.subject == Subject::Cost && matches!(r.op, Op::Le | Op::Lt);
            let heavy = matches!(r.subject, Subject::Carbon(_))
                .then(heavy)
                .flatten();
            match over.then(size).flatten().or(heavy) {
                Some(hint) => d.with_hint(hint),
                None => d,
            }
        })
        .collect()
}

/// The floor of the model against the rooms the brief asks for, `gross` in m2:
/// `936 m2 of floor for 280 m2 of rooms asked for; consulting has 324 of 100, treatment 324 of 100`.
pub fn size(b: &Brief, t: &Takeoff, gross: f64) -> Option<String> {
    let m2 = |v: f64| with_unit(v.round(), Unit::Area);
    let mut asked = 0.0;
    let mut large: Vec<(f64, String)> = Vec::new();
    for r in &b.reqs {
        let Subject::Sum(Kind::Space, f, Measure::Area) = &r.subject else {
            continue;
        };
        let least = matches!(r.op, Op::Ge | Op::Gt | Op::Eq);
        // a sum over all uses holds the others
        let Some(of) = f.type_pat.as_ref().filter(|x| *x != "*") else {
            continue;
        };
        if r.of_gross || !least || r.value <= 0.0 {
            continue;
        }
        asked += r.value;
        let rows = t.outer(|x| x.kind == Kind::Space && row_matches(f, x));
        let has: f64 = rows.filter_map(|x| x.of_material(Measure::Area)).sum();
        if has > r.value * ROOMY {
            let on = f.level_pat.as_ref();
            let on = on.map_or(String::new(), |l| format!(" on {l}"));
            let text = format!("{of}{on} has {} of {}", num(has.round()), num(r.value));
            large.push((has - r.value, text));
        }
    }
    if asked == 0.0 || gross <= 0.0 {
        return None;
    }
    large.sort_by(|a, b| b.0.total_cmp(&a.0));
    let large: Vec<String> = large.into_iter().take(3).map(|x| x.1).collect();
    let more = match large.is_empty() {
        true => String::new(),
        false => format!("; {}", large.join(", ")),
    };
    Some(format!(
        "{} of floor for {} of rooms asked for{more}",
        m2(gross),
        m2(asked)
    ))
}

/// A use with so many times the area asked for is worth a word.
const ROOMY: f64 = 1.25;
