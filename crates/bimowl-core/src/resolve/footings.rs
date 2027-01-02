// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `footing P25 under column *`: a footing for each column or wall of the level that the line
//! names, by its own name or by its type; none for what stands on a raft.

use super::elements::{B, Body, Draft, contains};
use crate::lang::ast::{ElemKind, Selector};
use crate::math::Exact;
use crate::model::project::wall_ends;
use crate::model::{Base, ElementData, Footing, Kind, Mm, Point2};

/// As far from the edge of a floor as half of a thick wall.
const RIM: Mm = 300.0;

impl B<'_, '_> {
    /// `drafts` with one footing for each thing over it, in place of the line that asks for them.
    pub(super) fn footings(&mut self, drafts: Vec<Draft>) -> Vec<Draft> {
        if !drafts.iter().any(|d| d.ek == ElemKind::Footing) {
            return drafts;
        }
        let mut made: Vec<Vec<Draft>> = Vec::new();
        for d in &drafts {
            made.push(self.under(d, &drafts));
        }
        let mut out = Vec::new();
        for (d, made) in drafts.into_iter().zip(made) {
            match d.body {
                Body::Under(..) => out.extend(made),
                _ => out.push(d),
            }
        }
        out
    }

    fn under(&mut self, d: &Draft, all: &[Draft]) -> Vec<Draft> {
        let ty = d.type_name.as_ref();
        let ty = ty.and_then(|t| self.cx.types.footing.get(t).map(|x| (t, x.clone())));
        let mut wrong = |msg: String, hint: &str| {
            self.cx.error(d.loc, "E0110", msg, Some(hint.into()));
            Vec::new()
        };
        let (what, sel, deep) = match (&d.body, &ty) {
            (Body::Under(what, sel, deep), _) => (*what, sel, *deep),
            (Body::Ready(ElementData::Footing(_)), Some((t, x)))
                if x.size.is_some() || x.width.is_some() =>
            {
                let msg = format!("{t} has a size of its own and no outline");
                return wrong(
                    msg,
                    "a raft has only a thickness: type footing R12 thickness 1200",
                );
            }
            _ => return Vec::new(),
        };
        let pad = what == ElemKind::Column;
        if let Some((t, x)) = &ty {
            if pad && x.size.is_none() {
                let msg = format!("{t} has no `size`, a footing under a column needs one");
                return wrong(msg, "e.g. type footing P25 size 2500x2500 thickness 600");
            }
            if !pad && x.width.is_none() {
                let msg = format!("{t} has no `width`, a footing under a wall needs one");
                return wrong(msg, "e.g. type footing S10 width 1000 thickness 400");
            }
        }
        if let (Some((t, x)), Some(deep)) = (&ty, deep)
            && deep < x.thickness
        {
            let msg = format!("{t} is {} thick, deeper than `deep {deep}`", x.thickness);
            return wrong(
                msg,
                "`deep` is from the level down to the underside of the footing",
            );
        }
        let grid_refs = match sel {
            Selector::At(pats) => {
                let of = pats.iter().filter_map(|p| self.points(d.loc.file, p));
                Some(of.flatten().map(|a| a.grid).collect::<Vec<_>>())
            }
            _ => None,
        };
        let named = |o: &&Draft| match sel {
            Selector::All(_) => true,
            Selector::Names(names) => names.iter().any(|n| {
                let part = |x: &str| x.strip_prefix(&n.text).is_some_and(|r| r.starts_with('.'));
                o.name == n.text || part(&o.name) || o.type_name.as_ref() == Some(&n.text)
            }),
            Selector::At(_) => {
                let at = grid_refs.as_ref();
                at.is_some_and(|at| !o.refs.is_empty() && o.refs.iter().all(|r| at.contains(r)))
            }
        };
        let on = all.iter().filter(|o| o.level == d.level && o.ek == what);
        let on: Vec<&Draft> = on.filter(named).collect();
        if on.is_empty() {
            let msg = format!("no {} here to put a footing under", what.as_str());
            let hint = "name columns, walls or their types on this level, or `*`";
            self.cx.error(d.loc, "E0111", msg, Some(hint.into()));
        }
        // what stands on a raft needs no footing of its own
        let rafts: Vec<Vec<Point2>> = (all.iter())
            .filter(|o| o.level == d.level)
            .filter_map(|o| match &o.body {
                Body::Ready(ElementData::Footing(Footing {
                    base: Base::Raft(ring),
                    ..
                })) => Some(
                    ring.iter()
                        .filter_map(|a| self.cx.grid.resolve(a))
                        .collect(),
                ),
                _ => None,
            })
            .collect();
        // nor does what has a floor of a lower level under it: beside a cellar only the rest does
        let z = |l: usize| self.cx.levels[l].0.elevation;
        let below: Vec<Vec<Point2>> = (all.iter())
            .filter(|o| z(o.level) < z(d.level))
            .filter_map(|o| match &o.body {
                Body::Ready(ElementData::Slab(s)) if !s.balcony => Some(
                    s.boundary
                        .iter()
                        .filter_map(|a| self.cx.grid.resolve(a))
                        .collect(),
                ),
                _ => None,
            })
            .collect();
        let named = on.len();
        let on: Vec<&Draft> = (on.into_iter())
            .filter(|o| {
                let at: Vec<Point2> = match &o.body {
                    Body::Ready(ElementData::Column(c)) => {
                        self.cx.grid.resolve(&c.at).into_iter().collect()
                    }
                    Body::Ready(ElementData::Wall(w)) => match wall_ends(&self.cx.grid, &w.path) {
                        Some((a, b)) => vec![a, b],
                        None => return true,
                    },
                    _ => return true,
                };
                !rafts.iter().any(|r| at.iter().all(|p| contains(r, *p)))
            })
            .collect();
        let free = on.len();
        let on: Vec<&Draft> = (on.into_iter())
            .filter(|o| {
                let at: Vec<Point2> = match &o.body {
                    Body::Ready(ElementData::Column(c)) => {
                        self.cx.grid.resolve(&c.at).into_iter().collect()
                    }
                    Body::Ready(ElementData::Wall(w)) => match wall_ends(&self.cx.grid, &w.path) {
                        Some((a, b)) => {
                            vec![a, Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0), b]
                        }
                        None => return true,
                    },
                    _ => return true,
                };
                let over = |p: &Point2| below.iter().any(|r| contains(r, *p) || rim(r, *p));
                !at.iter().all(over)
            })
            .collect();
        if on.is_empty() && free > 0 && free == named {
            let msg = format!(
                "every {} here has a floor of a lower level under it",
                what.as_str()
            );
            let hint = "put the footings on the lowest level, under what stands there";
            self.cx.error(d.loc, "E0111", msg, Some(hint.into()));
        }
        let one = on.len() == 1;
        let of = on.into_iter().filter_map(|o| {
            let (base, kind) = match &o.body {
                Body::Ready(ElementData::Column(c)) => {
                    let (at, rotation) = (c.at.clone(), c.rotation);
                    (Base::Pad { at, rotation }, Kind::Column)
                }
                Body::Ready(ElementData::Wall(w)) => (Base::Strip(w.path.clone()), Kind::Wall),
                _ => return None,
            };
            let name = match d.name.as_str() {
                "" => o.name.clone(),
                n if one => n.to_string(),
                n => format!("{n}.{}", o.name),
            };
            let data = ElementData::Footing(Footing {
                footing_type: String::new(),
                base,
                under: Some((kind, o.name.clone())),
                deep,
            });
            Some(Draft {
                level: d.level,
                ek: ElemKind::Footing,
                name,
                loc: d.loc,
                type_name: d.type_name.clone(),
                refs: o.refs.clone(),
                body: Body::Ready(data),
                removed: false,
                flight: None,
                balcony: None,
                arcs: o.arcs.clone(),
                round: false,
            })
        });
        of.collect()
    }
}

/// Whether `p` is at the edge of an outline: a wall there stands on the wall below.
fn rim(poly: &[Point2], p: Point2) -> bool {
    (0..poly.len()).any(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let t = ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy).max(1e-9);
        let t = t.clamp(0.0, 1.0);
        (a.x + dx * t - p.x).hypotenuse(a.y + dy * t - p.y) < RIM
    })
}
