// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `balcony S15 on 1 between A and B depth 1500 railing R11`: a slab outside the facade and
//! railings on its free sides, measured from the outer face of the wall on that axis.

use super::Loc;
use super::elements::{B, Body, EPS, gref, other};
use crate::lang::ast::{Clause, ElemKind, ElemStmt};
use crate::model::{Anchor, AxisDir, ElementData, GridRef, Mm, Railing, Slab, WallPath};

/// Distance of the hand rail from the edge of the slab.
const INSET: Mm = 50.0;

/// One balcony along its axis: name, grid reference of the span start, both ends (from there).
struct Span {
    name: String,
    refs: Vec<GridRef>,
    from: Mm,
    to: Mm,
}

impl B<'_, '_> {
    pub(super) fn balcony(&mut self, li: usize, file: usize, loc: Loc, e: &ElemStmt) {
        let num = |k: &str| {
            e.clauses.iter().find_map(|c| match (k, c) {
                ("depth", Clause::Depth(v))
                | ("width", Clause::Width(v))
                | ("at", Clause::AtDist(v, _)) => Some(*v),
                _ => None,
            })
        };
        let (mut on, mut between, mut railing, mut base) = (None, None, None, "balcony");
        let mut each = false;
        for c in &e.clauses {
            match c {
                Clause::On(n) => on = Some(n),
                Clause::Between(a, b) => between = Some((a, b)),
                Clause::Railing(n) => railing = Some(n),
                Clause::As(n) => base = &n.text,
                Clause::EachBay => each = true,
                _ => {}
            }
        }
        let (Some(on), Some((a, b)), Some(depth)) = (on, between, num("depth")) else {
            return;
        };
        let Some((d, pos)) = self.axis(file, on, None, "") else {
            return;
        };
        let g = &self.cx.grid;
        let (axes, cross) = (g.beside(&on.text, d), g.beside(&on.text, other(d)));
        // outwards is away from the other axes
        let before = axes.iter().any(|x| x.position < pos - EPS);
        let after = axes.iter().any(|x| x.position > pos + EPS);
        let out = if before { 1.0 } else { -1.0 };
        let cross: Vec<(String, Mm)> = cross.iter().map(|c| (c.name.clone(), c.position)).collect();
        let hint = format!("`between` names axes that cross {}", on.text);
        let (Some((_, pa)), Some((_, pb))) = (
            self.across(file, a, (other(d), &on.text), &hint),
            self.across(file, b, (other(d), &on.text), &hint),
        ) else {
            return;
        };
        let mut fail = |msg: String, hint: &str| {
            self.cx.error(loc, "E0127", msg, Some(hint.to_string()));
        };
        if before && after {
            let msg = format!(
                "axis {} is not an outer axis: which side is outside?",
                on.text
            );
            return fail(
                msg,
                "draw it with `slab … within` and `railing … from … to`",
            );
        }
        if depth <= 2.0 * INSET {
            return fail(format!("a balcony {depth} deep"), "e.g. depth 1500");
        }
        let (lo, hi) = (pa.min(pb), pa.max(pb));
        let on_span: Vec<&(String, Mm)> = cross
            .iter()
            .filter(|c| c.1 >= lo - EPS && c.1 <= hi + EPS)
            .collect();
        let (Some(first), Some(last)) = (on_span.first(), on_span.last()) else {
            return;
        };
        let bays: Vec<[&(String, Mm); 2]> = match each {
            true => on_span.windows(2).map(|w| [w[0], w[1]]).collect(),
            false => vec![[*first, *last]],
        };
        let mut spans = Vec::new();
        for [s, t] in bays {
            let room = t.1 - s.1;
            let width = num("width").unwrap_or(room);
            let from = num("at").unwrap_or((room - width) / 2.0);
            if width <= 2.0 * INSET || from < -EPS || from + width > room + EPS {
                let msg = format!(
                    "a balcony from {from} to {} does not fit between {} and {} ({room})",
                    from + width,
                    s.0,
                    t.0
                );
                return fail(msg, "check `at` and `width`");
            }
            spans.push(Span {
                name: format!("{base}.{}.{}-{}", on.text, s.0, t.0),
                refs: vec![gref(d, &on.text, &s.0), gref(d, &on.text, &t.0)],
                from,
                to: from + width,
            });
        }
        let face = self.half_on(li, (d, &on.text), pos, (lo, hi));
        for s in spans {
            // `u` along the axis from the span start, `v` outwards from the axis
            let at = |u: Mm, v: Mm| {
                let a = Anchor::at(s.refs[0].clone());
                match d {
                    AxisDir::X => a.offset(out * v, u),
                    AxisDir::Y => a.offset(u, out * v),
                }
            };
            let edge = face + depth;
            let slab = ElementData::Slab(Slab {
                slab_type: String::new(),
                boundary: vec![
                    at(s.from, 0.0),
                    at(s.to, 0.0),
                    at(s.to, edge),
                    at(s.from, edge),
                ],
                balcony: true,
                pitch: None,
                dormer: None,
            });
            let head = e.head.as_ref().map(|h| h.text.clone());
            let mut parts = vec![(ElemKind::Slab, s.name.clone(), head, slab)];
            if let Some(r) = railing {
                let (u0, u1, v) = (s.from + INSET, s.to - INSET, edge - INSET);
                let line = [at(u0, face), at(u0, v), at(u1, v), at(u1, face)];
                for (i, w) in line.windows(2).enumerate() {
                    let path = WallPath::Between {
                        start: w[0].clone(),
                        end: w[1].clone(),
                    };
                    parts.push((
                        ElemKind::Railing,
                        format!("{}.{}", s.name, i + 1),
                        Some(r.text.clone()),
                        ElementData::Railing(Railing {
                            railing_type: String::new(),
                            path,
                            foot: None,
                        }),
                    ));
                }
            }
            for (kind, name, ty, data) in parts {
                let refs = s.refs.clone();
                self.push(li, kind, name, loc, ty, refs, Body::Ready(data));
                if let Some(d) = self.drafts.last_mut() {
                    d.balcony = Some(s.name.clone());
                }
            }
        }
    }
}
