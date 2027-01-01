// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Named rectangles (`region core within C/3 .. D/4 inset 400`). Each side keeps the axis it
//! came from, so an element placed by a region carries the same grid anchor as one placed by
//! a grid reference with an offset (D-053).

use super::elements::{B, EPS};
use super::{FileStmt, Loc};
use crate::lang::ast::{AnchorPat, Corner, Name, PointPat, RegionBase, Side, SiteStmt, StmtKind};
use crate::lang::near;
use crate::model::{Anchor, AxisDir, GridRef, Mm};
use std::collections::HashMap;

/// A line on the plan: an axis and the distance from it.
#[derive(Debug, Clone)]
pub(super) struct Edge {
    pub(super) axis: String,
    off: Mm,
    /// Position on the plan.
    pub(super) at: Mm,
}

impl Edge {
    pub(super) fn moved(&self, by: Mm) -> Edge {
        Edge {
            axis: self.axis.clone(),
            off: round(self.off + by),
            at: self.at + by,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Region {
    pub(super) w: Edge,
    pub(super) e: Edge,
    pub(super) s: Edge,
    pub(super) n: Edge,
}

/// By name; `None` if its statement has an error (already reported).
pub(super) type Regions = HashMap<String, Option<Region>>;

struct Def<'s> {
    file: usize,
    name: &'s Name,
    base: &'s RegionBase,
    without: &'s [Name],
    strip: &'s [(Side, Mm)],
    inset: (Mm, Mm),
}

pub(super) fn round(v: Mm) -> Mm {
    (v * 1e6).round() / 1e6
}

impl Region {
    fn size(&self) -> (Mm, Mm) {
        (self.e.at - self.w.at, self.n.at - self.s.at)
    }

    pub(super) fn point(&self, c: Corner) -> Anchor {
        let mid = |a: &Edge, b: &Edge| a.moved((b.at - a.at) / 2.0);
        let x = match c {
            Corner::SW | Corner::W | Corner::NW => self.w.clone(),
            Corner::SE | Corner::E | Corner::NE => self.e.clone(),
            Corner::S | Corner::C | Corner::N => mid(&self.w, &self.e),
        };
        let y = match c {
            Corner::SW | Corner::S | Corner::SE => self.s.clone(),
            Corner::NW | Corner::N | Corner::NE => self.n.clone(),
            Corner::W | Corner::C | Corner::E => mid(&self.s, &self.n),
        };
        Anchor::at(GridRef::new(&x.axis, &y.axis)).offset(x.off, y.off)
    }

    /// What is left when `cut`, which must fill one side of it, is taken away.
    fn minus(&self, cut: &Region) -> Option<Region> {
        let eq = |a: &Edge, b: &Edge| (a.at - b.at).abs() < EPS;
        let mut r = self.clone();
        let (we, sn) = (
            eq(&self.w, &cut.w) && eq(&self.e, &cut.e),
            eq(&self.s, &cut.s) && eq(&self.n, &cut.n),
        );
        match (we, sn) {
            (false, true) if eq(&self.w, &cut.w) => r.w = cut.e.clone(),
            (false, true) if eq(&self.e, &cut.e) => r.e = cut.w.clone(),
            (true, false) if eq(&self.s, &cut.s) => r.s = cut.n.clone(),
            (true, false) if eq(&self.n, &cut.n) => r.n = cut.s.clone(),
            _ => return None,
        }
        Some(r)
    }
}

impl B<'_, '_> {
    /// Works out every `region` statement; they may come in any order.
    pub(super) fn read_regions(&mut self, stmts: &[FileStmt]) {
        let mut open: Vec<Def> = Vec::new();
        for s in stmts {
            let StmtKind::Region {
                name,
                base,
                without,
                strip,
                inset,
            } = &s.kind
            else {
                continue;
            };
            if open.iter().any(|d| d.name.text == name.text) {
                let loc = Loc {
                    file: s.file,
                    span: name.span,
                };
                let msg = format!("duplicate region \"{}\"", name.text);
                self.cx.error(loc, "E0102", msg, None);
                continue;
            }
            open.push(Def {
                file: s.file,
                name,
                base,
                without,
                strip,
                inset: *inset,
            });
        }
        // paving with a name is a region too
        for s in stmts {
            let StmtKind::Site(SiteStmt::Patch(x)) = &s.kind else {
                continue;
            };
            let Some(name) = &x.region else { continue };
            if self.regions.contains_key(name) || open.iter().any(|d| d.name.text == *name) {
                let loc = Loc {
                    file: s.file,
                    span: s.span,
                };
                let msg = format!("duplicate region \"{name}\"");
                self.cx.error(loc, "E0102", msg, None);
                continue;
            }
            let grid = &self.cx.grid;
            let r = match (grid.x.first(), grid.y.first(), x.place(grid)) {
                (Some(i), Some(k), Some((a, b))) => {
                    let edge = |axis: &crate::model::Axis, at: Mm| Edge {
                        axis: axis.name.clone(),
                        off: round(at - axis.position),
                        at,
                    };
                    Some(Region {
                        w: edge(i, a.x),
                        e: edge(i, b.x),
                        s: edge(k, a.y),
                        n: edge(k, b.y),
                    })
                }
                _ => None,
            };
            self.regions.insert(name.clone(), r);
        }
        while !open.is_empty() {
            let waits = |d: &Def| {
                needs(d)
                    .iter()
                    .any(|n| open.iter().any(|o| o.name.text == **n))
            };
            let Some(i) = open.iter().position(|d| !waits(d)) else {
                break;
            };
            let d = open.remove(i);
            let r = self.region(&d);
            self.regions.insert(d.name.text.clone(), r);
        }
        for d in &open {
            let loc = Loc {
                file: d.file,
                span: d.name.span,
            };
            let msg = format!("region \"{}\" depends on itself", d.name.text);
            let hint = format!("it uses: {}", needs(d).join(", "));
            self.cx.error(loc, "E0124", msg, Some(hint));
            self.regions.insert(d.name.text.clone(), None);
        }
    }

    fn region(&mut self, d: &Def) -> Option<Region> {
        let loc = Loc {
            file: d.file,
            span: d.name.span,
        };
        let mut r = match d.base {
            RegionBase::Of(n) => self.find_region(d.file, n)?,
            RegionBase::Within(r) => {
                let (a, b) = (self.anchor(d.file, &r.0)?, self.anchor(d.file, &r.1)?);
                if self.cx.grid.part(&a.grid.x) != self.cx.grid.part(&b.grid.x) {
                    self.apart(loc, &a.grid.x, &b.grid.x);
                    return None;
                }
                let (pa, pb) = (self.cx.grid.local(&a)?, self.cx.grid.local(&b)?);
                let edge = |axis: &str, off, at| Edge {
                    axis: axis.to_string(),
                    off,
                    at,
                };
                let sorted = |p: Edge, q: Edge| if p.at <= q.at { (p, q) } else { (q, p) };
                let (w, e) = sorted(edge(&a.grid.x, a.dx, pa.x), edge(&b.grid.x, b.dx, pb.x));
                let (s, n) = sorted(edge(&a.grid.y, a.dy, pa.y), edge(&b.grid.y, b.dy, pb.y));
                Region { w, e, s, n }
            }
        };
        for n in d.without {
            let cut = self.find_region(d.file, n)?;
            let Some(left) = r.minus(&cut) else {
                let at = Loc {
                    file: d.file,
                    span: n.span,
                };
                let msg = format!("taking \"{}\" away does not leave a rectangle", n.text);
                let hint = "it must fill one whole side, like a strip: region lift of core west 3400; or the room by its corners: space bedroom outline a.nw b.ne b.se c.nw";
                self.cx.error(at, "E0123", msg, Some(hint.into()));
                return None;
            };
            r = left;
        }
        for (side, by) in d.strip.iter().copied() {
            let (w, h) = r.size();
            let have = match side {
                Side::West | Side::East => w,
                Side::South | Side::North => h,
            };
            if by <= 0.0 || by > have + EPS {
                let msg = format!(
                    "a strip of {by} does not fit: \"{}\" has {} there",
                    d.name.text,
                    round(have)
                );
                self.cx.error(loc, "E0123", msg, None);
                return None;
            }
            match side {
                Side::West => r.e = r.w.moved(by),
                Side::East => r.w = r.e.moved(-by),
                Side::South => r.n = r.s.moved(by),
                Side::North => r.s = r.n.moved(-by),
            }
        }
        let (dx, dy) = d.inset;
        r.w = r.w.moved(dx);
        r.e = r.e.moved(-dx);
        r.s = r.s.moved(dy);
        r.n = r.n.moved(-dy);
        let (w, h) = r.size();
        if w < EPS || h < EPS {
            let msg = format!(
                "region \"{}\" is empty: {} x {}",
                d.name.text,
                round(w),
                round(h)
            );
            let hint = "corners must differ in x and in y, and the inset must leave something";
            self.cx.error(loc, "E0122", msg, Some(hint.into()));
            return None;
        }
        Some(r)
    }

    /// The region `n` names; reports E0121 if there is none.
    pub(super) fn find_region(&mut self, file: usize, n: &Name) -> Option<Region> {
        if let Some(r) = self.regions.get(&n.text) {
            return r.clone();
        }
        let mut names: Vec<&str> = self.regions.keys().map(String::as_str).collect();
        names.sort_unstable();
        let hint = match n.text.rsplit_once('.') {
            Some((base, _)) if self.regions.contains_key(base) => {
                "points of a region: .sw .s .se .e .ne .n .nw .w .c".to_string()
            }
            _ => match near(&n.text, names.iter().copied()) {
                Some(n) => format!("did you mean {n}?"),
                None if names.is_empty() => {
                    format!("declare it: region {} within A/1 .. B/2", n.text)
                }
                None => format!("regions: {}", names.join(", ")),
            },
        };
        let loc = Loc { file, span: n.span };
        let msg = format!("unknown region \"{}\"", n.text);
        self.cx.error(loc, "E0121", msg, Some(hint));
        None
    }

    /// Every point an anchor pattern matches.
    pub(super) fn points(&mut self, file: usize, p: &AnchorPat) -> Option<Vec<Anchor>> {
        match &p.at {
            PointPat::Region(n, c) => Some(vec![self.find_region(file, n)?.point(*c)]),
            PointPat::Grid(x, y) => {
                let h = "grid references are <x-axis>/<y-axis>, e.g. A/1";
                let (_, mut xs) = self.axis_item(file, x, Some(AxisDir::X), h)?;
                let (_, mut ys) = self.axis_item(file, y, Some(AxisDir::Y), h)?;
                // `P/*`: the axes that cross P, not those of the other grid
                let g = &self.cx.grid;
                let names = |v: &[crate::model::Axis]| v.iter().map(|a| a.name.clone()).collect();
                match (x, y) {
                    (crate::lang::ast::NameItem::All(_), crate::lang::ast::NameItem::All(_)) => {}
                    (_, crate::lang::ast::NameItem::All(_)) => {
                        ys = names(g.beside(&xs[0], AxisDir::Y))
                    }
                    (crate::lang::ast::NameItem::All(_), _) => {
                        xs = names(g.beside(&ys[0], AxisDir::X))
                    }
                    _ => {}
                }
                if let (Some(x), Some(y)) = (xs.first(), ys.first())
                    && g.part(x) != g.part(y)
                {
                    let (x, y) = (x.clone(), y.clone());
                    self.apart(Loc { file, span: p.span }, &x, &y);
                    return None;
                }
                let at = |x: &String, y: &String| Anchor::at(GridRef::new(x, y));
                Some(
                    xs.iter()
                        .flat_map(|x| ys.iter().map(move |y| at(x, y)))
                        .collect(),
                )
            }
        }
    }
}

/// Regions a definition refers to.
fn needs<'s>(d: &Def<'s>) -> Vec<&'s str> {
    let mut v: Vec<&str> = d.without.iter().map(|n| n.text.as_str()).collect();
    match d.base {
        RegionBase::Of(n) => v.push(&n.text),
        RegionBase::Within(r) => v.extend([&r.0, &r.1].iter().filter_map(|p| match &p.at {
            PointPat::Region(n, _) => Some(n.text.as_str()),
            PointPat::Grid(..) => None,
        })),
    }
    v
}
