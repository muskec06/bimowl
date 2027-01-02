// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Element expansion: templates onto levels, overrides (add, remove, replace), then hosts
//! (doors, windows and openings in walls, voids in slabs) and type checks.

use super::regions::Regions;
use super::rooms::Rooms;
use super::routes::Route;
use super::{Ctx, FileStmt, Loc};
use crate::diag::{Diagnostic, Severity};
use crate::lang::ast::{
    AnchorPat, BodyKind, BodyStmt, Clause, ElemKind, ElemStmt, Endpoint, Name, NameItem, PointPat,
    Selector, StmtKind,
};
use crate::math::Exact;
use crate::model::Back;
use crate::model::Level;
use crate::model::project;
use crate::model::{
    Anchor, Arc, ArcEdge, AxisDir, Base, Beam, Column, Compass, Curve, Door, Element, ElementData,
    Footing, GridRef, Hang, Kind, Legs, Lies, Load, Look, Mm, Opening, OpeningHost, Parking,
    PiecePlace, Pitch, Point2, Project, Railing, Ramp, Run, Shaft, Slab, Space, Stair, Wall,
    WallPath, Window,
};
use std::collections::{BTreeMap, HashSet};

pub(super) const EPS: Mm = 1e-6;

pub(super) struct Draft {
    pub(super) level: usize,
    pub(super) ek: ElemKind,
    pub(super) name: String,
    pub(super) loc: Loc,
    pub(super) type_name: Option<String>,
    /// Grid intersections the element is placed on, for `remove … at` / `replace … at`.
    pub(super) refs: Vec<GridRef>,
    pub(super) body: Body,
    pub(super) removed: bool,
    /// Name of the balcony this slab or railing is a part of.
    pub(super) balcony: Option<String>,
    /// Name of the stair or ramp this railing goes with, written in the same line.
    pub(super) flight: Option<String>,
    pub(super) arcs: Vec<ArcEdge>,
    /// A guard round a hole: [`super::rails`] leaves open what nobody falls from.
    pub(super) round: bool,
}

impl Draft {
    /// The same line of the model with another name and body.
    pub(super) fn with(&self, name: String, body: Body) -> Draft {
        Draft {
            level: self.level,
            ek: self.ek,
            name,
            loc: self.loc,
            type_name: self.type_name.clone(),
            refs: self.refs.clone(),
            body,
            removed: self.removed,
            balcony: self.balcony.clone(),
            flight: self.flight.clone(),
            arcs: self.arcs.clone(),
            round: self.round,
        }
    }

    /// Whether it is a room of that use.
    pub(super) fn uses(&self, word: &str) -> bool {
        matches!(&self.body, Body::Ready(ElementData::Space(s)) if !s.massing && s.usage == word)
    }
}

/// Those of one level, by number: `finish` has them level by level.
pub(super) fn numbered(drafts: &[Draft], level: usize) -> impl Iterator<Item = (usize, &Draft)> {
    debug_assert!(drafts.is_sorted_by_key(|d| d.level));
    let from = drafts.partition_point(|d| d.level < level);
    let here = drafts[from..].iter().take_while(move |d| d.level == level);
    here.enumerate().map(move |(k, d)| (from + k, d))
}

pub(super) fn on_level(drafts: &[Draft], level: usize) -> impl Iterator<Item = &Draft> {
    numbered(drafts, level).map(|x| x.1)
}

/// Points of an outline, which of its edges are arcs, and the name `within` gives.
type Outline = (Vec<Anchor>, Vec<ArcEdge>, Option<String>);

pub(super) enum Body {
    Ready(ElementData),
    /// Door, window or wall opening; `slot` is (i, n) of n evenly spaced in the span.
    Hosted {
        target: Target,
        at: Option<(Mm, Count)>,
        sill: Option<Mm>,
        size: Option<(Mm, Mm)>,
        slot: (u32, u32),
        /// The room a door opens to.
        into: Option<Name>,
        /// The side its hinges are on.
        hinge: Option<Look>,
    },
    Void {
        boundary: Vec<Anchor>,
        slab: Option<Name>,
    },
    /// A window that lies in a slab, its middle over a point.
    Skylight {
        at: Anchor,
        slab: Option<Name>,
    },
    /// A footing under each of the columns or walls of its level that the line names.
    Under(ElemKind, Selector, Option<Mm>),
    /// A run through rooms.
    Route(Route),
    /// Gutters, outlets and downpipes of a slab.
    Drain(Name, super::drains::Ways),
    /// Dormers of a slab.
    Dormer(Name, super::dormers::Wish),
}

/// Which end of its stretch of wall `at` counts from.
#[derive(Clone)]
pub(super) enum Count {
    /// The one nearer the start of the wall.
    Start,
    /// An axis of `between`, the one with the higher position or not. Without `from` it is the one
    /// named first, and the other is told here.
    Axis(bool, Option<String>),
    Side(Look),
}

pub(super) enum Target {
    /// The wall along `axis` covering `lo..hi` (positions on the crossing direction).
    Axis {
        axis: String,
        lo: Mm,
        hi: Mm,
    },
    Wall(Name),
    /// The wall between two rooms.
    Rooms(Name, Name),
    /// All of the wall along an axis.
    Along(String),
    /// The part of a wall that looks that way: `in drum facing ne`.
    Facing(Name, Compass),
}

/// A stretch of wall for something in it: the wall's place in the drafts, the way from its start,
/// the length.
type Stretch = (usize, Mm, Mm);

/// Between a run and the slab, beam or ceiling it keeps close to, unless the line says.
pub(super) const RUN_GAP: Mm = 50.0;

pub(super) fn kind_of(ek: ElemKind) -> Kind {
    match ek {
        ElemKind::Column => Kind::Column,
        // the walls of a dormer carry the type
        ElemKind::Wall | ElemKind::Dormer => Kind::Wall,
        // its slab carries the type
        ElemKind::Slab | ElemKind::Balcony => Kind::Slab,
        ElemKind::Beam => Kind::Beam,
        ElemKind::Door => Kind::Door,
        ElemKind::Window => Kind::Window,
        ElemKind::Opening | ElemKind::Void => Kind::Opening,
        ElemKind::Space => Kind::Space,
        ElemKind::Stair => Kind::Stair,
        ElemKind::Ramp => Kind::Ramp,
        ElemKind::Parking => Kind::Parking,
        ElemKind::Railing => Kind::Railing,
        ElemKind::Duct => Kind::Duct,
        ElemKind::Pipe => Kind::Pipe,
        ElemKind::Tray => Kind::Tray,
        ElemKind::Piece => Kind::Piece,
        ElemKind::Lift => Kind::Lift,
        ElemKind::Footing => Kind::Footing,
        ElemKind::Drain => Kind::Drain,
    }
}

fn dir_name(d: AxisDir) -> &'static str {
    match d {
        AxisDir::X => "x",
        AxisDir::Y => "y",
    }
}

pub(super) fn other(d: AxisDir) -> AxisDir {
    match d {
        AxisDir::X => AxisDir::Y,
        AxisDir::Y => AxisDir::X,
    }
}

/// Grid reference of the intersection of `axis` (direction `d`) with crossing axis `cross`.
pub(super) fn gref(d: AxisDir, axis: &str, cross: &str) -> GridRef {
    match d {
        AxisDir::X => GridRef::new(axis, cross),
        AxisDir::Y => GridRef::new(cross, axis),
    }
}

/// Smallest radius of a wall on its centre line.
const TIGHT: Mm = 500.0;

fn turns_left(ring: &[Point2]) -> bool {
    let next = |i: usize| ring[(i + 1) % ring.len()];
    let twice = (0..ring.len()).map(|i| ring[i].x * next(i).y - next(i).x * ring[i].y);
    twice.sum::<Mm>() >= 0.0
}

/// The region that gives all these points (`within core`, `loop core`), if one does.
fn whole_region(pats: &[&AnchorPat]) -> Option<String> {
    let name = |p: &AnchorPat| match &p.at {
        PointPat::Region(n, _) if p.offset.is_none() => Some(n.text.clone()),
        _ => None,
    };
    let first = name(pats.first()?)?;
    let same = |p: &&AnchorPat| name(p).as_deref() == Some(first.as_str());
    pats.iter().all(same).then_some(first)
}

pub(super) struct B<'c, 'a> {
    pub(super) cx: &'c mut Ctx<'a>,
    pub(super) drafts: Vec<Draft>,
    pub(super) regions: Regions,
    pub(super) rooms: Rooms,
    /// Levels on which a `rooms` statement failed.
    pub(super) broken: HashSet<usize>,
    /// `flat-1.hall` of a line for several regions, and the name as written: a corridor beside
    /// the regions has only that.
    pub(super) outside: BTreeMap<String, String>,
}

/// One grid point outside of any block. Only for a model without errors so far, whose regions
/// are read a second time here.
pub(super) fn point(
    cx: &mut Ctx<'_>,
    stmts: &[FileStmt],
    file: usize,
    p: &AnchorPat,
) -> Option<Anchor> {
    let error = |d: &Diagnostic| d.severity == Severity::Error;
    if cx.diags.iter().any(error) {
        return None;
    }
    let known = cx.diags.len();
    let mut b = B {
        cx,
        drafts: Vec::new(),
        regions: Regions::new(),
        rooms: Rooms::new(),
        broken: HashSet::new(),
        outside: BTreeMap::new(),
    };
    b.read_regions(stmts);
    b.cx.diags.truncate(known);
    b.anchor(file, p)
}

/// Elements, loads, shafts and homes.
type Built = (
    Vec<Element>,
    Vec<Load>,
    Vec<Shaft>,
    Vec<project::HomeLine>,
    Vec<project::UnitLine>,
);

pub(super) fn build(cx: &mut Ctx<'_>, stmts: &[FileStmt]) -> Built {
    let mut b = B {
        cx,
        drafts: Vec::new(),
        regions: Regions::new(),
        rooms: Rooms::new(),
        broken: HashSet::new(),
        outside: BTreeMap::new(),
    };
    b.read_regions(stmts);
    let n = b.cx.levels.len();
    let mut touched = vec![false; n];
    for (li, t) in touched.iter_mut().enumerate() {
        let Some(tpl) = b.cx.levels[li].1.clone() else {
            continue;
        };
        *t = true;
        let t = tpl;
        let found = b.cx.templates.get(&t.text).copied();
        match found {
            Some((file, body)) => {
                for bs in body {
                    if let BodyKind::Element(e) = &bs.kind
                        && e.kind != ElemKind::Balcony
                    {
                        b.element(li, file, bs, e);
                    }
                }
                // balconies and rooms measure from the walls, so those come first
                for bs in body {
                    if let BodyKind::Element(e) = &bs.kind
                        && e.kind == ElemKind::Balcony
                    {
                        b.element(li, file, bs, e);
                    }
                    if let BodyKind::Rooms(r) = &bs.kind {
                        b.rooms(li, file, bs.span, r);
                    }
                }
                for bs in body {
                    if let BodyKind::Furnish(f) = &bs.kind {
                        b.furnish(li, file, f);
                    }
                }
            }
            None => {
                let loc = Loc {
                    file: b.cx.levels[li].2.file,
                    span: t.span,
                };
                let names: Vec<&String> = b.cx.templates.keys().collect();
                let mut names: Vec<String> = names.into_iter().cloned().collect();
                names.sort();
                let hint = if names.is_empty() {
                    "declare it with `template <name>`".to_string()
                } else {
                    format!("templates: {}", names.join(", "))
                };
                b.cx.error(
                    loc,
                    "E0106",
                    format!("unknown template \"{}\"", t.text),
                    Some(hint),
                );
            }
        }
    }
    for s in stmts {
        let StmtKind::Finish {
            uses,
            levels,
            finish,
        } = &s.kind
        else {
            continue;
        };
        if levels.is_empty() {
            continue;
        }
        let on = b.level_items(s.file, levels).into_iter();
        let on: Vec<String> = on.map(|li| b.cx.levels[li].0.name.clone()).collect();
        for u in uses {
            b.cx.finishes_on.push(super::FinishOn {
                loc: Loc {
                    file: s.file,
                    span: u.span,
                },
                word: u.text.clone(),
                levels: Some(on.clone()),
                finish: finish.clone(),
            });
        }
    }
    for s in stmts {
        let StmtKind::Override { levels, body } = &s.kind else {
            continue;
        };
        let lis = b.level_items(s.file, levels);
        for &li in &lis {
            touched[li] = true;
        }
        for bs in body {
            let loc = Loc {
                file: s.file,
                span: bs.span,
            };
            match &bs.kind {
                BodyKind::Element(e) => {
                    for &li in &lis {
                        b.element(li, s.file, bs, e);
                    }
                }
                BodyKind::Rooms(r) => {
                    for &li in &lis {
                        b.rooms(li, s.file, bs.span, r);
                    }
                }
                BodyKind::Furnish(f) => {
                    for &li in &lis {
                        b.furnish(li, s.file, f);
                    }
                }
                BodyKind::Remove { kind, sel } => {
                    let hits = b.select(s.file, &lis, *kind, sel);
                    for &i in &hits {
                        b.drafts[i].removed = true;
                    }
                    b.no_match(loc, hits.is_empty(), &lis);
                }
                BodyKind::Replace { kind, sel, with } => {
                    let k = kind_of(*kind);
                    if matches!(
                        k,
                        Kind::Opening | Kind::Space | Kind::Stair | Kind::Ramp | Kind::Parking
                    ) {
                        b.cx.error(
                            loc,
                            "E0110",
                            format!("{} has no type to replace", kind.as_str()),
                            Some("use `remove` and add the new element".into()),
                        );
                        continue;
                    }
                    if !b.type_exists(k, &with.text) {
                        let l = Loc {
                            file: s.file,
                            span: with.span,
                        };
                        let hint = b.type_hint(k, &with.text);
                        b.cx.error(
                            l,
                            "E0104",
                            format!("unknown {k} type \"{}\"", with.text),
                            Some(hint),
                        );
                        continue;
                    }
                    let hits = b.select(s.file, &lis, *kind, sel);
                    // a balcony has the type of its slab
                    for &i in &hits {
                        if kind_of(b.drafts[i].ek) == k {
                            b.drafts[i].type_name = Some(with.text.clone());
                        }
                    }
                    b.no_match(loc, hits.is_empty(), &lis);
                }
            }
        }
    }
    b.settle_pieces();
    b.massing(stmts, &mut touched);
    // while others are massing, an empty level is an open one, not a mistake
    let early = b
        .drafts
        .iter()
        .any(|d| matches!(&d.body, Body::Ready(ElementData::Space(s)) if s.massing));
    for (li, t) in touched.iter().enumerate() {
        if !t && !early {
            let (l, _, loc) = &b.cx.levels[li];
            let msg = format!("level {} has no template and no override", l.name);
            let loc = *loc;
            b.cx.warning(
                loc,
                "W0101",
                msg,
                Some("add `use <template>` to the level".into()),
            );
        }
    }
    let loads = b.loads(stmts);
    let shafts = b.shafts(stmts);
    let homes = b.homes(stmts);
    let units = b.units(stmts);
    let rain = stmts.iter().find_map(|s| match &s.kind {
        StmtKind::Rule {
            kind: Kind::Drain,
            max,
            ..
        } => *max,
        _ => None,
    });
    let all = b.finish(&shafts, rain.unwrap_or(crate::model::drain::RAIN));
    (all, loads, shafts, homes, units)
}

impl B<'_, '_> {
    /// `shaft` lines: an opening in every floor above the foot of each.
    fn shafts(&mut self, stmts: &[FileStmt]) -> Vec<Shaft> {
        let mut out: Vec<Shaft> = Vec::new();
        // casings of the shafts so far
        let mut cases = Vec::new();
        for s in stmts {
            let StmtKind::Shaft {
                name,
                within,
                levels,
                media,
                cars,
                walls,
                cased,
            } = &s.kind
            else {
                continue;
            };
            let loc = Loc {
                file: s.file,
                span: s.span,
            };
            let known = self.cx.diags.len();
            let lis = self.level_items(s.file, levels);
            let Some((boundary, _)) = self.rectangle(s.file, loc, &within.0, &within.1) else {
                continue;
            };
            let (Some(&foot), Some(&top)) = (lis.first(), lis.last()) else {
                continue;
            };
            if self.cx.diags.len() > known {
                continue;
            }
            let hint = "e.g. shaft air within A/1 .. B/2 levels L00..RF for air".to_string();
            if foot == top {
                let msg = format!("shaft {} needs two levels or more", name.text);
                self.cx.error(loc, "E0132", msg, Some(hint));
                continue;
            }
            if out.iter().any(|x| x.name == name.text) {
                let msg = format!("duplicate shaft \"{}\"", name.text);
                self.cx
                    .error(loc, "E0132", msg, Some("one line per shaft".into()));
                continue;
            }
            let pts: Vec<Point2> = boundary
                .iter()
                .filter_map(|a| self.cx.grid.resolve(a))
                .collect();
            let mid = Point2::new(
                pts.iter().map(|q| q.x).sum::<Mm>() / pts.len() as Mm,
                pts.iter().map(|q| q.y).sum::<Mm>() / pts.len() as Mm,
            );
            for li in self.between(foot, top).into_iter().skip(1) {
                let slabs: Vec<Name> = self
                    .drafts
                    .iter()
                    .filter(|d| d.level == li && !d.removed)
                    .filter(|d| {
                        let Body::Ready(ElementData::Slab(sl)) = &d.body else {
                            return false;
                        };
                        let at = sl.boundary.iter();
                        let ring: Vec<Point2> =
                            at.filter_map(|a| self.cx.grid.resolve(a)).collect();
                        !sl.balcony && contains(&ring, mid)
                    })
                    .map(|d| Name {
                        text: d.name.clone(),
                        span: s.span,
                    })
                    .collect();
                for (k, slab) in slabs.into_iter().enumerate() {
                    let own = match k {
                        0 => name.text.clone(),
                        _ => format!("{}.{}", name.text, slab.text),
                    };
                    let body = Body::Void {
                        boundary: boundary.clone(),
                        slab: Some(slab),
                    };
                    self.push(li, ElemKind::Void, own, loc, None, Vec::new(), body);
                }
            }
            if let Some(w) = walls {
                if !self.type_exists(Kind::Wall, &w.text) {
                    let at = Loc {
                        file: s.file,
                        span: w.span,
                    };
                    let msg = format!("unknown wall type \"{w}\"");
                    let hint = self.type_hint(Kind::Wall, &w.text);
                    self.cx.error(at, "E0104", msg, Some(hint));
                    continue;
                }
                // none on the last level, there is nothing over it
                for li in self.between(foot, top) {
                    if self.over(li).is_none() {
                        continue;
                    }
                    for k in 0..boundary.len() {
                        let to = boundary[(k + 1) % boundary.len()].clone();
                        let data = ElementData::Wall(Wall {
                            wall_type: String::new(),
                            path: WallPath::Between {
                                start: boundary[k].clone(),
                                end: to,
                            },
                            height: None,
                            under: false,
                            lean: 0.0,
                            dormer: None,
                        });
                        let own = format!("{}.{}", name.text, k + 1);
                        let ty = Some(w.text.clone());
                        self.push(
                            li,
                            ElemKind::Wall,
                            own,
                            loc,
                            ty,
                            Vec::new(),
                            Body::Ready(data),
                        );
                    }
                }
            }
            if let Some(c) = cased {
                let on = self.between(foot, top);
                self.cased(loc, name, c, &boundary, &on, &mut cases);
            }
            if let Some(c) = cars {
                self.lifts(loc, name, c, &boundary, &self.between(foot, top));
            }
            let named = |li: usize| self.cx.levels[li].0.name.clone();
            out.push(Shaft {
                name: name.text.clone(),
                levels: self.between(foot, top).into_iter().map(named).collect(),
                boundary,
                media: media.iter().map(|m| m.text.clone()).collect(),
            });
        }
        out
    }

    /// `load` lines with their level ranges written out.
    fn loads(&mut self, stmts: &[FileStmt]) -> Vec<Load> {
        let mut out = Vec::new();
        for s in stmts {
            let StmtKind::Load {
                usage,
                live,
                dead,
                levels,
            } = &s.kind
            else {
                continue;
            };
            let levels = levels.as_ref().map(|items| {
                self.level_items(s.file, items)
                    .into_iter()
                    .map(|li| self.cx.levels[li].0.name.clone())
                    .collect()
            });
            out.push(Load {
                usage: usage.as_ref().map(|u| u.text.clone()),
                levels,
                live: *live,
                dead: *dead,
            });
        }
        out
    }

    /// `massing` lines: one space per level, on levels that have no spaces of their own yet.
    fn massing(&mut self, stmts: &[FileStmt], touched: &mut [bool]) {
        let laid_out: HashSet<usize> = self
            .drafts
            .iter()
            .filter(|d| !d.removed && d.ek == ElemKind::Space)
            .map(|d| d.level)
            .collect();
        for s in stmts {
            let StmtKind::Massing {
                usage,
                within,
                levels,
                name,
            } = &s.kind
            else {
                continue;
            };
            let loc = Loc {
                file: s.file,
                span: s.span,
            };
            let outline = self.rectangle(s.file, loc, &within.0, &within.1);
            for li in self.level_items(s.file, levels) {
                touched[li] = true;
                if laid_out.contains(&li) {
                    continue;
                }
                let Some((boundary, _)) = outline.clone() else {
                    break;
                };
                let refs = boundary.iter().map(|a| a.grid.clone()).collect();
                let space = ElementData::Space(Space {
                    usage: usage.text.clone(),
                    boundary,
                    massing: true,
                });
                let name = name.as_ref().unwrap_or(usage).text.clone();
                self.push(
                    li,
                    ElemKind::Space,
                    name,
                    loc,
                    None,
                    refs,
                    Body::Ready(space),
                );
            }
        }
    }

    fn no_match(&mut self, loc: Loc, none: bool, lis: &[usize]) {
        if none && !lis.is_empty() {
            self.cx.warning(
                loc,
                "W0103",
                "override matches nothing",
                Some("check the element kind, names or grid references".into()),
            );
        }
    }

    pub(super) fn level_items(&mut self, file: usize, items: &[NameItem]) -> Vec<usize> {
        let mut out = Vec::new();
        for it in items {
            match it {
                NameItem::All(_) => out.extend(0..self.cx.levels.len()),
                NameItem::One(n) => out.extend(self.level_index(file, n)),
                NameItem::Range(a, b) => {
                    if let (Some(i), Some(j)) =
                        (self.level_index(file, a), self.level_index(file, b))
                    {
                        out.extend(self.between(i.min(j), i.max(j)));
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The level over number `li`.
    pub(super) fn over(&self, li: usize) -> Option<usize> {
        let all: Vec<&Level> = self.cx.levels.iter().map(|l| &l.0).collect();
        project::next(&all, li)
    }

    /// The levels from `i` up to `j`: of one part of the building when both are of it, else all.
    fn between(&self, i: usize, j: usize) -> Vec<usize> {
        let part = |k: usize| &self.cx.levels[k].0.part;
        let one = part(i) == part(j);
        let on = |k: &usize| !one || part(*k) == part(i);
        (i..=j).filter(on).collect()
    }

    fn level_index(&mut self, file: usize, n: &Name) -> Option<usize> {
        let i = self.cx.levels.iter().position(|l| l.0.name == n.text);
        if i.is_none() {
            let hint = self.levels_hint();
            self.cx.error(
                Loc { file, span: n.span },
                "E0103",
                format!("unknown level \"{}\"", n.text),
                Some(hint),
            );
        }
        i
    }

    fn levels_hint(&self) -> String {
        let l = &self.cx.levels;
        match l.len() {
            0 => "declare levels with `level` or `levels`".into(),
            1 => format!("levels: {}", l[0].0.name),
            n => format!("levels: {} … {} ({n})", l[0].0.name, l[n - 1].0.name),
        }
    }

    fn axes_hint(&self, d: AxisDir) -> String {
        let a = match d {
            AxisDir::X => &self.cx.grid.x,
            AxisDir::Y => &self.cx.grid.y,
        };
        let names: Vec<&str> = a.iter().map(|x| x.name.as_str()).collect();
        let list = if names.len() > 6 {
            format!(
                "{} … {} ({})",
                names[0],
                names[names.len() - 1],
                names.len()
            )
        } else {
            names.join(", ")
        };
        format!("{} axes: {list}", dir_name(d))
    }

    /// Looks up an axis; `want` restricts the direction. Reports E0101/E0108.
    pub(super) fn axis(
        &mut self,
        file: usize,
        n: &Name,
        want: Option<AxisDir>,
        hint: &str,
    ) -> Option<(AxisDir, Mm)> {
        let loc = Loc { file, span: n.span };
        match self.cx.grid.axis(&n.text) {
            None => {
                let d = want.unwrap_or(AxisDir::X);
                let mut h = self.axes_hint(d);
                if want.is_none() {
                    h = format!("{h}; {}", self.axes_hint(AxisDir::Y));
                }
                self.cx.error(
                    loc,
                    "E0101",
                    format!("unknown axis \"{}\"", n.text),
                    Some(h),
                );
                None
            }
            Some((d, a)) if want.is_some_and(|w| w != d) => {
                let msg = format!(
                    "\"{}\" is {} axis, expected {} axis",
                    n.text,
                    article(d),
                    article(other(d))
                );
                let _ = a;
                self.cx.error(loc, "E0108", msg, Some(hint.to_string()));
                None
            }
            Some((d, a)) => Some((d, a.position)),
        }
    }

    /// An axis that has to cross `of`: of the other direction and on the same grid.
    pub(super) fn across(
        &mut self,
        file: usize,
        n: &Name,
        (want, of): (AxisDir, &str),
        hint: &str,
    ) -> Option<(AxisDir, Mm)> {
        let found = self.axis(file, n, Some(want), hint)?;
        let g = &self.cx.grid;
        if g.part(&n.text) != g.part(of) {
            self.apart(Loc { file, span: n.span }, of, &n.text);
            return None;
        }
        Some(found)
    }

    /// E0146: two axes that do not cross.
    pub(super) fn apart(&mut self, loc: Loc, x: &str, y: &str) {
        let g = &self.cx.grid;
        let d = g.axis(x).map_or(AxisDir::X, |a| a.0);
        let with = g.beside(x, other(d));
        let with: Vec<&str> = with.iter().map(|a| a.name.as_str()).collect();
        let hint = format!("axes that cross {x}: {}", with.join(", "));
        let msg = format!("axes {x} and {y} are on grids at different angles");
        self.cx.error(loc, "E0146", msg, Some(hint));
    }

    /// Axis names of one direction matched by an item (`A`, `A..F`, `*`), in position order.
    pub(super) fn axis_item(
        &mut self,
        file: usize,
        it: &NameItem,
        want: Option<AxisDir>,
        hint: &str,
    ) -> Option<(AxisDir, Vec<String>)> {
        let names_of = |cx: &Ctx, d: AxisDir, with: &str| -> Vec<String> {
            let a = cx.grid.beside(with, d);
            a.iter().map(|x| x.name.clone()).collect()
        };
        match it {
            NameItem::All(_) => {
                let d = want.unwrap_or(AxisDir::X);
                Some((d, names_of(self.cx, d, "")))
            }
            NameItem::One(n) => {
                let (d, _) = self.axis(file, n, want, hint)?;
                Some((d, vec![n.text.clone()]))
            }
            NameItem::Range(a, b) => {
                let (da, _) = self.axis(file, a, want, hint)?;
                let (db, _) = self.axis(
                    file,
                    b,
                    Some(da),
                    "both ends of a range are axes of one direction",
                )?;
                let all = names_of(self.cx, db, &a.text);
                let i = all.iter().position(|x| *x == a.text)?;
                let j = all.iter().position(|x| *x == b.text)?;
                Some((da, all[i.min(j)..=i.max(j)].to_vec()))
            }
        }
    }

    fn anchors_of(&mut self, file: usize, p: &AnchorPat) -> Option<Vec<Anchor>> {
        let mut out = self.points(file, p)?;
        if let Some((dx, dy)) = p.offset {
            for a in &mut out {
                a.dx += dx;
                a.dy += dy;
            }
        }
        if p.offset.is_some() {
            for a in &out {
                self.inside(file, p, a);
            }
        }
        Some(out)
    }

    /// One anchor (no ranges).
    pub(super) fn anchor(&mut self, file: usize, p: &AnchorPat) -> Option<Anchor> {
        let mut v = self.anchors_of(file, p)?;
        if v.len() != 1 {
            let loc = Loc { file, span: p.span };
            self.cx.error(
                loc,
                "E0110",
                format!("{p} names {} points, expected one", v.len()),
                Some("use a single reference such as A/1".into()),
            );
            return None;
        }
        v.pop()
    }

    fn inside(&mut self, file: usize, p: &AnchorPat, a: &Anchor) {
        let g = &self.cx.grid;
        let Some(pt) = g.local(a) else { return };
        let span = |ax: &[crate::model::Axis]| {
            let lo = ax.first().map_or(0.0, |x| x.position);
            let hi = ax.last().map_or(0.0, |x| x.position);
            (lo, hi)
        };
        let ((x0, x1), (y0, y1)) = (
            span(g.beside(&a.grid.x, AxisDir::X)),
            span(g.beside(&a.grid.x, AxisDir::Y)),
        );
        if pt.x < x0 - EPS || pt.x > x1 + EPS || pt.y < y0 - EPS || pt.y > y1 + EPS {
            let loc = Loc { file, span: p.span };
            let msg = format!("{p} is outside the grid at ({},{})", pt.x, pt.y);
            self.cx.outside.push((loc, pt, msg));
        }
    }

    fn type_exists(&self, k: Kind, name: &str) -> bool {
        let t = &self.cx.types;
        match k {
            Kind::Wall => t.wall.contains_key(name),
            Kind::Slab => t.slab.contains_key(name),
            Kind::Column => t.column.contains_key(name),
            Kind::Beam => t.beam.contains_key(name),
            Kind::Door => t.door.contains_key(name),
            Kind::Window => t.window.contains_key(name),
            Kind::Railing => t.railing.contains_key(name),
            Kind::Lift => t.lift.contains_key(name),
            Kind::Stair => t.stair.contains_key(name),
            Kind::Footing => t.footing.contains_key(name),
            Kind::Drain => t.drain.contains_key(name),
            Kind::Piece => t.piece(name).is_some(),
            k if k.is_run() => t.run.contains_key(&(k, name.to_string())),
            _ => true,
        }
    }

    pub(super) fn type_hint(&self, k: Kind, word: &str) -> String {
        let t = &self.cx.types;
        if k == Kind::Piece {
            return super::furnish::known(word, &t.pieces.keys().collect::<Vec<_>>());
        }
        let names: Vec<&String> = match k {
            Kind::Wall => t.wall.keys().collect(),
            Kind::Slab => t.slab.keys().collect(),
            Kind::Column => t.column.keys().collect(),
            Kind::Beam => t.beam.keys().collect(),
            Kind::Door => t.door.keys().collect(),
            Kind::Window => t.window.keys().collect(),
            Kind::Railing => t.railing.keys().collect(),
            Kind::Lift => t.lift.keys().collect(),
            Kind::Stair => t.stair.keys().collect(),
            Kind::Footing => t.footing.keys().collect(),
            Kind::Drain => t.drain.keys().collect(),
            k if k.is_run() => {
                let own = t.run.keys().filter(|x| x.0 == k);
                own.map(|x| &x.1).collect()
            }
            _ => Vec::new(),
        };
        if names.is_empty() {
            let ex = match k {
                Kind::Wall | Kind::Slab => "thickness 200",
                Kind::Column | Kind::Beam => "section 600x600",
                Kind::Railing => "height 1100",
                Kind::Footing => "size 2500x2500 thickness 600",
                Kind::Stair => "material timber",
                Kind::Drain => "diameter 100",
                Kind::Lift => "size 1100x2100 door D90 persons 13 speed 1.6",
                k if k.is_run() => "section 500x300 medium air",
                _ => "size 900x2100",
            };
            format!("declare one: type {k} <name> {ex}")
        } else {
            let n: Vec<&str> = names.into_iter().map(String::as_str).collect();
            format!("{k} types: {}", n.join(", "))
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn push(
        &mut self,
        level: usize,
        ek: ElemKind,
        name: String,
        loc: Loc,
        type_name: Option<String>,
        refs: Vec<GridRef>,
        body: Body,
    ) {
        self.drafts.push(Draft {
            level,
            ek,
            name,
            loc,
            type_name,
            refs,
            body,
            removed: false,
            balcony: None,
            flight: None,
            arcs: Vec::new(),
            round: false,
        });
    }

    /// Whether a door of that name is there already, elsewhere in the bay and for another room:
    /// then this one is told apart by its room. Else it is the same door written twice.
    fn beside_another(&self, li: usize, name: &str, at: Mm, room: &Name) -> bool {
        let mut here = self.drafts.iter().filter(|d| d.level == li && !d.removed);
        here.any(|d| {
            d.ek == ElemKind::Door
                && d.name == name
                && matches!(&d.body, Body::Hosted { at: Some((a, _)), into: Some(r), .. }
                    if (a - at).abs() > EPS && r.text != room.text)
        })
    }

    /// `as` names exactly one element; reports E0107 otherwise. Returns the names to use.
    /// Names for the elements of one statement: derived ones, or `as` (`name` for one
    /// element, `name.1`, `name.2`, … for several).
    fn names(&self, as_name: Option<&Name>, derived: Vec<String>) -> Vec<String> {
        match as_name {
            Some(n) if derived.len() == 1 => vec![n.text.clone()],
            Some(n) => (1..=derived.len())
                .map(|i| format!("{}.{i}", n.text))
                .collect(),
            None => derived,
        }
    }

    /// The ways of a duct, pipe or tray line: along each axis named, or one from point to point.
    /// With each its own name (empty: it needs `as`), its number among several, and its ends.
    #[allow(clippy::type_complexity)]
    fn run_ways(
        &mut self,
        file: usize,
        loc: Loc,
        e: &ElemStmt,
    ) -> Vec<((String, Option<usize>), Vec<GridRef>, Vec<WallPath>)> {
        let kw = e.kind.as_str();
        let hint =
            format!("e.g. {kw} X along B from 1 to 3 offset 1500, or from A/1 to B/1 to B/3 as x");
        let fail = |b: &mut Self, msg: String| {
            b.cx.error(loc, "E0110", msg, Some(hint.clone()));
            Vec::new()
        };
        let (mut along, mut offset) = (None, None);
        let mut ends: Vec<&Endpoint> = Vec::new();
        for c in &e.clauses {
            match c {
                Clause::Along(x) => along = Some(x),
                Clause::Offset(v) => offset = Some(*v),
                Clause::From(x) => ends.insert(0, x),
                Clause::To(x) => ends.push(x),
                _ => {}
            }
        }
        let froms = e.clauses.iter().filter(|c| matches!(c, Clause::From(_)));
        if froms.count() == 0 && !ends.is_empty() || ends.len() == 1 {
            return fail(self, format!("{kw} needs both `from` and `to`"));
        }
        let Some(items) = along else {
            if offset.is_some() {
                return fail(self, "`offset` needs `along`".into());
            }
            let mut at = Vec::new();
            for x in ends {
                let Endpoint::Anchor(p) = x else {
                    return fail(self, "axis names in `from`/`to` need `along`".into());
                };
                match self.anchor(file, p) {
                    Some(a) => at.push(a),
                    None => return Vec::new(),
                }
            }
            let refs = at.iter().map(|a| a.grid.clone()).collect();
            let legs = at.windows(2).map(|w| WallPath::Between {
                start: w[0].clone(),
                end: w[1].clone(),
            });
            return vec![((String::new(), None), refs, legs.collect())];
        };
        let ends = match ends[..] {
            [Endpoint::Axis(a), Endpoint::Axis(b)] => Some((a, b)),
            [] => None,
            _ => {
                return fail(
                    self,
                    "with `along`, `from` and `to` name crossing axes".into(),
                );
            }
        };
        let mut axes = Vec::new();
        for it in items {
            match self.axis_item(file, it, None, "") {
                Some((d, v)) => axes.extend(v.into_iter().map(|n| (d, n))),
                None => return Vec::new(),
            }
        }
        let many = axes.len() > 1;
        let mut out = Vec::new();
        for (k, (d, ax)) in axes.into_iter().enumerate() {
            let cd = other(d);
            let hint = format!("`from`/`to` name {} axes that cross {ax}", dir_name(cd));
            let (from, to) = match ends {
                Some((a, b)) => {
                    let known = |b_: &mut Self, n| b_.across(file, n, (cd, &ax), &hint).is_some();
                    if !known(self, a) || !known(self, b) {
                        return Vec::new();
                    }
                    (a.text.clone(), b.text.clone())
                }
                None => {
                    let crossing = self.cx.grid.beside(&ax, cd);
                    match (crossing.first(), crossing.last()) {
                        (Some(a), Some(b)) => (a.name.clone(), b.name.clone()),
                        _ => return Vec::new(),
                    }
                }
            };
            let refs = vec![gref(d, &ax, &from), gref(d, &ax, &to)];
            let name = format!("{ax}.{from}-{to}");
            let path = WallPath::Along {
                axis: ax,
                from,
                to,
                offset: offset.unwrap_or(0.0),
            };
            out.push(((name, many.then_some(k + 1)), refs, vec![path]));
        }
        out
    }

    fn need_as(&mut self, loc: Loc, as_name: Option<&Name>, kw: &str) -> Option<String> {
        match as_name {
            Some(n) => Some(n.text.clone()),
            None => {
                self.cx.error(
                    loc,
                    "E0107",
                    format!("this {kw} needs a name"),
                    Some("add `as <name>`".into()),
                );
                None
            }
        }
    }

    fn element(&mut self, li: usize, file: usize, bs: &BodyStmt, e: &ElemStmt) {
        let loc = Loc {
            file,
            span: bs.span,
        };
        let kw = e.kind.as_str();
        let as_name = e.clauses.iter().find_map(|c| match c {
            Clause::As(n) => Some(n),
            _ => None,
        });
        let num = |k: &str| {
            e.clauses.iter().find_map(|c| match (k, c) {
                ("height", Clause::Height(v))
                | ("out", Clause::Out(v))
                | ("offset", Clause::Offset(v))
                | ("rotate", Clause::Rotate(v))
                | ("sill", Clause::Sill(v))
                | ("drop", Clause::Drop(v))
                | ("width", Clause::Width(v))
                | ("thickness", Clause::Thickness(v))
                | ("at", Clause::AtDist(v, _)) => Some(*v),
                _ => None,
            })
        };
        let has = |k: &str| e.clauses.iter().any(|c| c.keyword() == k);
        let head = e.head.as_ref().map(|h| h.text.clone());
        let combo = |b: &mut Self, msg: &str, hint: &str| {
            b.cx.error(loc, "E0110", msg.to_string(), Some(hint.to_string()));
        };
        match e.kind {
            ElemKind::Column => {
                let mut anchors = Vec::new();
                let mut derived: Vec<String> = Vec::new();
                for c in &e.clauses {
                    if let Clause::At(pats) = c {
                        for p in pats {
                            match self.anchors_of(file, p) {
                                Some(v) => {
                                    derived.extend(v.iter().map(|a| match &p.at {
                                        PointPat::Grid(..) => a.grid.id_name(),
                                        at @ PointPat::Region(..) => at.to_string(),
                                    }));
                                    anchors.extend(v);
                                }
                                None => return,
                            }
                        }
                    }
                }
                let mut lean = Point2::default();
                for c in &e.clauses {
                    if let Clause::Lean(ways) = c {
                        for (far, side) in ways {
                            let d = side.dir();
                            lean = Point2::new(lean.x + d.x * far, lean.y + d.y * far);
                        }
                    }
                }
                let names = self.names(as_name, derived);
                for (a, name) in anchors.into_iter().zip(names) {
                    let refs = vec![a.grid.clone()];
                    let turned = self.cx.grid.degrees(&a.grid.x);
                    let data = ElementData::Column(Column {
                        lean,
                        column_type: String::new(),
                        at: a,
                        rotation: num("rotate").unwrap_or(0.0) + turned,
                        height: num("height"),
                    });
                    self.push(li, e.kind, name, loc, head.clone(), refs, Body::Ready(data));
                }
            }
            ElemKind::Duct | ElemKind::Pipe | ElemKind::Tray => {
                let hang = e.clauses.iter().find_map(|c| match c {
                    Clause::Hang(h) => Some(*h),
                    _ => None,
                });
                let gap = e.clauses.iter().find_map(|c| match c {
                    Clause::Gap(v) => Some(*v),
                    _ => None,
                });
                let (hang, gap) = (hang.unwrap_or(Hang::UnderBeams), gap.unwrap_or(RUN_GAP));
                let shaft = e.clauses.iter().find_map(|c| match c {
                    Clause::FromShaft(n) => Some(n.clone()),
                    _ => None,
                });
                let rooms = |k: &str| -> Vec<Name> {
                    let of = e.clauses.iter().filter(|c| c.keyword() == k);
                    of.flat_map(|c| match c {
                        Clause::Through(v) | Clause::ToRooms(v) => v.clone(),
                        _ => Vec::new(),
                    })
                    .collect()
                };
                let (through, to) = (rooms("through"), rooms("to"));
                let hint = format!("e.g. {kw} X from shaft riser through corridor to office as x");
                if let Some(shaft) = shaft {
                    if has("along") || has("offset") || through.is_empty() && to.is_empty() {
                        let msg = "from a shaft a run goes `through` rooms, `to` rooms or both";
                        return combo(self, msg, &hint);
                    }
                    let Some(name) = self.need_as(loc, as_name, kw) else {
                        return;
                    };
                    let body = Body::Route(Route {
                        shaft,
                        through,
                        to,
                        hang,
                        gap,
                    });
                    self.push(li, e.kind, name, loc, head.clone(), Vec::new(), body);
                    return;
                }
                if has("through") {
                    return combo(self, "`through` needs `from shaft <name>`", &hint);
                }
                for (derived, refs, pieces) in self.run_ways(file, loc, e) {
                    let many = derived.1;
                    let name = match (as_name, many) {
                        (Some(n), None) => n.text.clone(),
                        (Some(n), Some(k)) => format!("{}.{k}", n.text),
                        (None, _) if derived.0.is_empty() => {
                            self.need_as(loc, None, kw);
                            return;
                        }
                        (None, _) => derived.0,
                    };
                    let data = ElementData::Run(Run {
                        kind: kind_of(e.kind),
                        run_type: String::new(),
                        pieces,
                        shaft: None,
                        hang,
                        gap,
                    });
                    self.push(li, e.kind, name, loc, head.clone(), refs, Body::Ready(data));
                }
            }
            ElemKind::Wall | ElemKind::Beam | ElemKind::Railing | ElemKind::Parking => {
                let from = e.clauses.iter().find_map(|c| match c {
                    Clause::From(x) => Some(x),
                    _ => None,
                });
                let tos: Vec<&Endpoint> = e
                    .clauses
                    .iter()
                    .filter_map(|c| match c {
                        Clause::To(x) => Some(x),
                        _ => None,
                    })
                    .collect();
                let along = e.clauses.iter().find_map(|c| match c {
                    Clause::Along(x) => Some(x),
                    _ => None,
                });
                let lp = e.clauses.iter().find_map(|c| match c {
                    Clause::Loop(x, arcs) => Some((x, arcs)),
                    Clause::Around(x) => Some((x, const { &Vec::new() })),
                    _ => None,
                });
                let circle = e.clauses.iter().find_map(|c| match c {
                    Clause::Circle(at, r) => Some((at, *r)),
                    _ => None,
                });
                // edges of the way that are arcs: each counts the `to` it comes before
                let mut bows: Vec<(usize, Mm)> = Vec::new();
                let mut legs = 0;
                for c in &e.clauses {
                    match c {
                        Clause::To(_) => legs += 1,
                        Clause::Arc(rise) => bows.push((legs, *rise)),
                        _ => {}
                    }
                }
                // with a single leg it does not matter where the arc is written
                if let ([bow], 1) = (&mut bows[..], legs) {
                    bow.0 = 0;
                }
                let twice = bows.windows(2).any(|w| w[0].0 == w[1].0);
                if has("out") && lp.is_none() {
                    let hint = "e.g. loop A/1 .. D/3 out 600; elsewhere `offset` moves a line";
                    return combo(self, "`out` goes with `loop`", hint);
                }
                let ways = [
                    along.is_some() || from.is_some(),
                    lp.is_some(),
                    circle.is_some(),
                ];
                if ways.iter().filter(|x| **x).count() > 1 {
                    return combo(
                        self,
                        "give one of `along`, `from`, `loop` and `circle`",
                        "write one line per way",
                    );
                }
                if twice || bows.iter().any(|b| b.0 >= legs.max(along.map_or(0, |_| 1))) {
                    return combo(
                        self,
                        "`arc` bows the way to the next `to`",
                        "e.g. from A/1 arc 2000 to D/1; in a loop it follows a corner",
                    );
                }
                if has("under") && has("height") {
                    return combo(
                        self,
                        "give one of `height` and `under roof`",
                        "`under roof` goes up to the slab with `fall` on the same level or the one over it",
                    );
                }
                if e.kind == ElemKind::Beam && along.is_some() && !bows.is_empty() {
                    return combo(
                        self,
                        "a beam along an axis is straight",
                        "e.g. beam B40 from A/1 arc 2000 to D/1 as front",
                    );
                }
                if from.is_some() != !tos.is_empty() {
                    return combo(
                        self,
                        &format!("{kw} needs both `from` and `to`"),
                        "e.g. from A to F, or from A/1 to B/1",
                    );
                }
                if has("under") && has("lean") {
                    let hint = "give it a height, or leave the lean out";
                    return combo(self, "a wall under a roof is upright", hint);
                }
                if has("offset") && along.is_none() {
                    return combo(
                        self,
                        "`offset` needs `along`",
                        "offset moves a wall off its axis: wall W20 along 1 offset 300",
                    );
                }
                let aisle = e.clauses.iter().find_map(|c| match c {
                    Clause::Aisle(l, w) => Some((*l, w.unwrap_or(6000.0))),
                    _ => None,
                });
                let bay = e.clauses.iter().find_map(|c| match c {
                    Clause::Size(w, d) => Some((*w, *d)),
                    _ => None,
                });
                let (aisle, bay) = (
                    aisle.unwrap_or((Look::North, 0.0)),
                    bay.unwrap_or((2500.0, 5000.0)),
                );
                if e.kind == ElemKind::Parking
                    && (bay.0 < 1000.0 || bay.1 < 1000.0 || aisle.1 < 0.0)
                {
                    return combo(
                        self,
                        "a parking bay is at least a metre wide and deep",
                        "e.g. size 2500x5000: width along the row, then depth",
                    );
                }
                let mk = |path: WallPath, start: &Anchor, end: &Anchor| -> ElementData {
                    if e.kind == ElemKind::Parking {
                        ElementData::Parking(Parking {
                            path,
                            aisle: aisle.0,
                            aisle_width: aisle.1,
                            bay,
                        })
                    } else if e.kind == ElemKind::Railing {
                        ElementData::Railing(Railing {
                            railing_type: String::new(),
                            path,
                            foot: None,
                        })
                    } else if e.kind == ElemKind::Wall {
                        ElementData::Wall(Wall {
                            wall_type: String::new(),
                            path,
                            height: num("height"),
                            under: has("under"),
                            lean: 0.0,
                            dormer: None,
                        })
                    } else {
                        ElementData::Beam(Beam {
                            beam_type: String::new(),
                            start: start.clone(),
                            end: end.clone(),
                            top_offset: 0.0 - num("drop").unwrap_or(0.0),
                            rise: match path {
                                WallPath::Arc { rise, .. } => rise,
                                _ => 0.0,
                            },
                        })
                    }
                };
                if let Some(items) = along {
                    let ends = match (from, tos.first()) {
                        (Some(Endpoint::Axis(a)), Some(Endpoint::Axis(b))) if tos.len() == 1 => {
                            Some((a, b))
                        }
                        (None, None) => None,
                        _ => {
                            return combo(
                                self,
                                "with `along`, `from` and `to` name crossing axes",
                                "e.g. wall W20 along 1 from A to F",
                            );
                        }
                    };
                    let mut axes = Vec::new();
                    for it in items {
                        match it {
                            NameItem::All(_) => {
                                for d in [AxisDir::X, AxisDir::Y] {
                                    if let Some((_, v)) = self.axis_item(file, it, Some(d), "") {
                                        axes.extend(v.into_iter().map(|n| (d, n)));
                                    }
                                }
                            }
                            _ => match self.axis_item(file, it, None, "") {
                                Some((d, v)) => axes.extend(v.into_iter().map(|n| (d, n))),
                                None => return,
                            },
                        }
                    }
                    let mut made: Vec<(String, Vec<GridRef>, ElementData)> = Vec::new();
                    for (d, ax) in axes {
                        let cd = other(d);
                        let crossing: Vec<(String, Mm)> = (self.cx.grid.beside(&ax, cd))
                            .iter()
                            .map(|a| (a.name.clone(), a.position))
                            .collect();
                        let hint =
                            format!("`from`/`to` name {} axes that cross {ax}", dir_name(cd));
                        let (f, t) = match ends {
                            Some((a, b)) => {
                                let (Some((_, pa)), Some((_, pb))) = (
                                    self.across(file, a, (cd, &ax), &hint),
                                    self.across(file, b, (cd, &ax), &hint),
                                ) else {
                                    return;
                                };
                                ((a.text.clone(), pa), (b.text.clone(), pb))
                            }
                            None => match (crossing.first(), crossing.last()) {
                                (Some(a), Some(b)) => (a.clone(), b.clone()),
                                _ => return,
                            },
                        };
                        if e.kind != ElemKind::Beam {
                            let offset = num("offset").unwrap_or(0.0);
                            let (s, en) = (
                                Anchor::at(gref(d, &ax, &f.0)),
                                Anchor::at(gref(d, &ax, &t.0)),
                            );
                            let path = if let Some((_, rise)) = bows.first() {
                                let (dx, dy) = match d {
                                    AxisDir::X => (offset, 0.0),
                                    AxisDir::Y => (0.0, offset),
                                };
                                let ends = [&s, &en].map(|a| a.clone().offset(dx, dy));
                                let Some(path) = self.bowed(loc, &ends[0], &ends[1], *rise) else {
                                    return;
                                };
                                path
                            } else {
                                WallPath::Along {
                                    axis: ax.clone(),
                                    from: f.0.clone(),
                                    to: t.0.clone(),
                                    offset,
                                }
                            };
                            let refs = vec![s.grid.clone(), en.grid.clone()];
                            made.push((format!("{ax}.{}-{}", f.0, t.0), refs, mk(path, &s, &en)));
                        } else {
                            let (lo, hi) = (f.1.min(t.1), f.1.max(t.1));
                            let bay: Vec<&(String, Mm)> = crossing
                                .iter()
                                .filter(|c| c.1 >= lo - EPS && c.1 <= hi + EPS)
                                .collect();
                            for w in bay.windows(2) {
                                let (s, en) = (
                                    Anchor::at(gref(d, &ax, &w[0].0)),
                                    Anchor::at(gref(d, &ax, &w[1].0)),
                                );
                                let refs = vec![s.grid.clone(), en.grid.clone()];
                                let path = WallPath::Between {
                                    start: s.clone(),
                                    end: en.clone(),
                                };
                                made.push((
                                    format!("{ax}.{}-{}", w[0].0, w[1].0),
                                    refs,
                                    mk(path, &s, &en),
                                ));
                            }
                        }
                    }
                    let derived = made.iter().map(|m| m.0.clone()).collect();
                    let names = self.names(as_name, derived);
                    for ((_, refs, mut data), name) in made.into_iter().zip(names) {
                        let ends = [&refs[0], &refs[1]].map(|r| Anchor::at(r.clone()));
                        if !self.leaning(loc, e, &mut data, [&ends[0], &ends[1]], None) {
                            return;
                        }
                        self.push(li, e.kind, name, loc, head.clone(), refs, Body::Ready(data));
                    }
                    return;
                }
                // anchor paths: from/to (polyline) or loop (closed)
                let mut pts: Vec<Anchor> = Vec::new();
                let closed = lp.is_some() || circle.is_some();
                let mut round = None;
                if let Some((at, radius)) = circle {
                    let Some((corners, quarter, name)) = self.quarters(file, loc, at, radius)
                    else {
                        return;
                    };
                    pts.extend(corners);
                    bows = [0, 1, 2, 3].map(|i| (i, quarter)).to_vec();
                    round = Some(name);
                } else if let Some((l, arcs)) = lp {
                    if l.len() < 3 {
                        return combo(
                            self,
                            "a loop needs at least 3 corners",
                            "e.g. loop C/3 D/3 D/4 C/4",
                        );
                    }
                    for p in l {
                        match self.anchor(file, p) {
                            Some(a) => pts.push(a),
                            None => return,
                        }
                    }
                    // outside is to the right of a way round to the left
                    let g = &self.cx.grid;
                    let q: Vec<Point2> = pts.iter().filter_map(|a| g.resolve(a)).collect();
                    let k = if turns_left(&q) { 1.0 } else { -1.0 };
                    bows = arcs.iter().map(|(i, rise)| (*i, rise * k)).collect();
                    if let Some(out) = num("out") {
                        if !arcs.is_empty() {
                            let hint = "draw the loop where it is to stand";
                            return combo(self, "`out` moves straight sides, not arcs", hint);
                        }
                        pts = self.outwards(&q, out * k);
                    }
                } else {
                    for ep in from.into_iter().chain(tos) {
                        match ep {
                            Endpoint::Anchor(p) => match self.anchor(file, p) {
                                Some(a) => pts.push(a),
                                None => return,
                            },
                            // a beam may name the column it lies on
                            Endpoint::Axis(n) if e.kind == ElemKind::Beam => {
                                let up: Vec<Mm> =
                                    self.cx.levels.iter().map(|l| l.0.elevation).collect();
                                let on = super::heads::named(&up, &self.drafts, li, &n.text);
                                let Some(on) = on else {
                                    let msg = format!("no column \"{}\" under this beam", n.text);
                                    let hint = "a column of the level below by its name, or a grid reference: from A/1 to F/1; an axis needs `along`";
                                    let loc = Loc { file, span: n.span };
                                    return self.cx.error(loc, "E0110", msg, Some(hint.into()));
                                };
                                pts.push(on);
                            }
                            Endpoint::Axis(_) => {
                                return combo(
                                    self,
                                    "axis names in `from`/`to` need `along`",
                                    "use along 1 from A to F, or grid references: from A/1 to F/1",
                                );
                            }
                        }
                    }
                }
                let region = lp
                    .and_then(|(l, _)| whole_region(&l.iter().collect::<Vec<_>>()))
                    .or(round);
                let base = match (as_name, region) {
                    (None, Some(r)) => r,
                    _ => match self.need_as(loc, as_name, kw) {
                        Some(b) => b,
                        None => return,
                    },
                };
                let n = if closed { pts.len() } else { pts.len() - 1 };
                for i in 0..n {
                    let (s, en) = (&pts[i], &pts[(i + 1) % pts.len()]);
                    let name = if n == 1 {
                        base.clone()
                    } else {
                        format!("{base}.{}", i + 1)
                    };
                    let refs = vec![s.grid.clone(), en.grid.clone()];
                    let rise = bows.iter().find(|b| b.0 == i).map_or(0.0, |b| b.1);
                    let Some(path) = self.bowed(loc, s, en, rise) else {
                        return;
                    };
                    let mut data = mk(path, s, en);
                    let way = closed.then(|| self.left_round(&pts));
                    if !self.leaning(loc, e, &mut data, [s, en], way) {
                        return;
                    }
                    self.push(li, e.kind, name, loc, head.clone(), refs, Body::Ready(data));
                    if let Some(d) = self.drafts.last_mut() {
                        d.round = has("round");
                    }
                }
            }
            ElemKind::Footing if has("under") => {
                let outline = ["within", "outline", "circle", "margin"]
                    .into_iter()
                    .find(|k| has(k));
                if let Some(k) = outline {
                    let msg = format!("a footing is `under` something or has `{k}`, not both");
                    return combo(self, &msg, "write a line for each");
                }
                let deep = e.clauses.iter().find_map(|c| match c {
                    Clause::Deep(v) => Some(*v),
                    _ => None,
                });
                for c in &e.clauses {
                    if let Clause::Carries(what, sel) = c {
                        // the names come with what is above
                        let name = as_name.map_or(String::new(), |n| n.text.clone());
                        let body = Body::Under(*what, sel.clone(), deep);
                        self.push(li, e.kind, name, loc, head.clone(), Vec::new(), body);
                    }
                }
            }
            ElemKind::Footing if has("deep") => {
                let msg = "`deep` is for a footing `under` something";
                combo(
                    self,
                    msg,
                    "a raft lies under its floor: give a deeper part a level",
                );
            }
            ElemKind::Slab | ElemKind::Space | ElemKind::Void | ElemKind::Footing => {
                let (mut boundary, arcs, derived) = match self.boundary(file, loc, e) {
                    Some(b) => b,
                    None => return,
                };
                let name = match (as_name, derived, e.kind) {
                    (Some(n), _, _) => n.text.clone(),
                    (None, Some(d), ElemKind::Slab | ElemKind::Space | ElemKind::Footing) => d,
                    // a void has no name of its own unless a region gives it one
                    (None, Some(d), _) if self.regions.contains_key(&d) => d,
                    _ => match self.need_as(loc, None, kw) {
                        Some(n) => n,
                        None => return,
                    },
                };
                let mut refs: Vec<GridRef> = boundary.iter().map(|a| a.grid.clone()).collect();
                refs.dedup();
                let margin = e.clauses.iter().find_map(|c| match c {
                    Clause::Margin(v) => Some(*v),
                    _ => None,
                });
                if let Some(m) = margin {
                    if !has("within") {
                        let msg = "`margin` goes with `within`";
                        return combo(self, msg, "e.g. footing R12 within A/1 .. F/4 margin 1000");
                    }
                    boundary = self.widened(&boundary, m);
                }
                let fall = e.clauses.iter().find_map(|c| match c {
                    Clause::Fall(percent, to) => Some((*percent, to.clone())),
                    _ => None,
                });
                let eaves = e.clauses.iter().find_map(|c| match c {
                    Clause::Eaves(v) => Some(*v),
                    _ => None,
                });
                let curve = e.clauses.iter().find_map(|c| match c {
                    Clause::Round(v) => Some(*v),
                    _ => None,
                });
                if fall.is_some() && curve.is_some() || has("dome") && has("vault") {
                    return combo(
                        self,
                        "a roof is one of `fall`, `dome` and `vault`",
                        "write one slab for each roof",
                    );
                }
                if let Some(c) = curve {
                    let half = self.half_span(&boundary, c);
                    if c.rise() > half * 0.8 {
                        let msg = format!(
                            "a roof {} high over a half span of {half:.0} is too steep",
                            c.rise()
                        );
                        let hint = format!(
                            "up to {:.0} here; higher up put it on walls of its own",
                            (half * 0.8 / 100.0).floor() * 100.0
                        );
                        return combo(self, &msg, &hint);
                    }
                }
                let pitch = match (fall, eaves) {
                    (None, eaves) if curve.is_some() => Some(Pitch {
                        percent: 0.0,
                        to: Vec::new(),
                        eaves: eaves.unwrap_or(0.0).max(0.0),
                        curve,
                    }),
                    (None, Some(_)) => {
                        return combo(
                            self,
                            "`eaves` belongs to a slab with `fall`, `dome` or `vault`",
                            "e.g. slab S20 within A/1 .. D/3 fall 33 north south eaves 600",
                        );
                    }
                    (fall, eaves) => fall.map(|(percent, to)| Pitch {
                        percent,
                        to,
                        eaves: eaves.unwrap_or(0.0).max(0.0),
                        curve: None,
                    }),
                };
                let round = matches!(curve, Some(Curve::Dome { .. }));
                if pitch.is_some() && (!arcs.is_empty() && !round || !self.convex(&boundary)) {
                    return combo(
                        self,
                        "a slab with `fall` or `vault` needs straight sides and no corner that goes in",
                        "write one slab for each wing",
                    );
                }
                let body = match e.kind {
                    ElemKind::Slab => Body::Ready(ElementData::Slab(Slab {
                        slab_type: String::new(),
                        boundary,
                        balcony: false,
                        pitch,
                        dormer: None,
                    })),
                    ElemKind::Footing => Body::Ready(ElementData::Footing(Footing {
                        footing_type: String::new(),
                        base: Base::Raft(boundary),
                        under: None,
                        deep: None,
                    })),
                    ElemKind::Space => Body::Ready(ElementData::Space(Space {
                        usage: super::rooms::usage(head.as_deref().unwrap_or_default()),
                        boundary,
                        massing: false,
                    })),
                    _ => Body::Void {
                        boundary,
                        slab: e.clauses.iter().find_map(|c| match c {
                            Clause::In(n) => Some(n.clone()),
                            _ => None,
                        }),
                    },
                };
                let typed = matches!(e.kind, ElemKind::Slab | ElemKind::Footing);
                let tn = if typed { head } else { None };
                self.push(li, e.kind, name, loc, tn, refs, body);
                if let Some(d) = self.drafts.last_mut() {
                    d.arcs = arcs;
                }
            }
            // the parser takes it from `furnish` only
            ElemKind::Piece | ElemKind::Lift => {}
            ElemKind::Balcony => self.balcony(li, file, loc, e),
            ElemKind::Drain => {
                let (mut on, mut at) = (None, super::drains::Ways::default());
                for c in &e.clauses {
                    match c {
                        Clause::On(n) => on = Some(n.clone()),
                        Clause::AtAxes(v) => at.axes.clone_from(v),
                        Clause::ToSides(v) => at.to.clone_from(v),
                        Clause::IntoShafts(v) => at.into.clone_from(v),
                        Clause::Overflow(v) => at.overflow.clone_from(v),
                        Clause::Slight(v) => at.fall = Some(*v),
                        _ => {}
                    }
                }
                let Some(on) = on else { return };
                let name = as_name.unwrap_or(&on).text.clone();
                let body = Body::Drain(on, at);
                self.push(li, e.kind, name, loc, head, Vec::new(), body);
            }
            ElemKind::Dormer => {
                let mut on = None;
                let mut window = None;
                let mut side = Look::South;
                let mut w = super::dormers::Wish {
                    side,
                    axes: Vec::new(),
                    offset: 0.0,
                    inset: 0.0,
                    width: 0.0,
                    height: 0.0,
                    fall: 10.0,
                    gable: false,
                    eaves: 150.0,
                    window: Name {
                        text: String::new(),
                        span: loc.span,
                    },
                };
                for c in &e.clauses {
                    match c {
                        Clause::On(n) => on = Some(n.clone()),
                        Clause::AtAxes(v) => w.axes.clone_from(v),
                        Clause::ToSides(v) => side = v[0],
                        Clause::Offset(v) => w.offset = *v,
                        Clause::Inset(v) => w.inset = *v,
                        Clause::Width(v) => w.width = *v,
                        Clause::Height(v) => w.height = *v,
                        Clause::Slight(v) => w.fall = *v,
                        Clause::Gable(v) => (w.fall, w.gable) = (*v, true),
                        Clause::Eaves(v) => w.eaves = v.max(0.0),
                        Clause::OfWindow(n) => window = Some(n.clone()),
                        _ => {}
                    }
                }
                w.side = side;
                let has = |k: &str| e.clauses.iter().any(|c| c.keyword() == k);
                if has("fall") && has("gable") {
                    return combo(
                        self,
                        "a dormer has `fall` (over its front) or `gable` (to its sides)",
                        "e.g. dormer W20 on house to south at B width 2400 height 1700 window F12 gable 60",
                    );
                }
                let (Some(on), Some(window)) = (on, window) else {
                    return;
                };
                w.window = window;
                let name = as_name.map_or_else(|| format!("{on}.dormer"), |n| n.text.clone());
                let body = Body::Dormer(on, w);
                self.push(li, e.kind, name, loc, head, Vec::new(), body);
            }
            ElemKind::Door | ElemKind::Window | ElemKind::Opening => {
                self.hosted(li, file, loc, e, as_name)
            }
            ElemKind::Stair | ElemKind::Ramp => {
                let has = |k: &str| e.clauses.iter().any(|c| c.keyword() == k);
                let well = has("within");
                if !well && has("to") && has("tread") && !has("turn") {
                    return combo(
                        self,
                        "`tread` goes with `within`",
                        "a flight `from … to …` is as long as these are apart, its treads follow",
                    );
                }
                if has("straight") && (!well || has("turn") || has("tread")) {
                    return combo(
                        self,
                        "`straight` is one flight through its region, whose length gives the treads",
                        "e.g. stair within flight from west straight as st; `width` is that of the region if none is given",
                    );
                }
                if well && has("to") || !well && (has("turn") || has("tread")) {
                    return combo(
                        self,
                        "a stair goes `from … to …` two points, or `within` a region",
                        "two flights: stair width 1200 within well from south turn right as st; one: stair within flight from south straight as st",
                    );
                }
                let mut ends = Vec::new();
                for c in e.clauses.iter().filter(|_| !well) {
                    if let Clause::From(ep) | Clause::To(ep) = c {
                        match ep {
                            Endpoint::Anchor(p) => match self.anchor(file, p) {
                                Some(a) => ends.push(a),
                                None => return,
                            },
                            Endpoint::Axis(_) => {
                                return combo(
                                    self,
                                    &format!("a {kw} runs between grid references"),
                                    "e.g. from C/4+(400,-2000) to D/4+(-400,-2000)",
                                );
                            }
                        }
                    }
                }
                let to_level = match e.clauses.iter().find_map(|c| match c {
                    Clause::UpTo(n) => Some(n),
                    _ => None,
                }) {
                    Some(n) => {
                        let Some(j) = self.level_index(file, n) else {
                            return;
                        };
                        if j <= li {
                            return combo(
                                self,
                                &format!(
                                    "`up to {}` is not above {}",
                                    n.text, self.cx.levels[li].0.name
                                ),
                                &format!("a {kw} climbs to a higher level"),
                            );
                        }
                        n.text.clone()
                    }
                    None => match match e.clauses.contains(&Clause::UpHalf) {
                        true => Some(li + 1).filter(|k| *k < self.cx.levels.len()),
                        false => self.over(li),
                    } {
                        Some(j) => self.cx.levels[j].0.name.clone(),
                        None => {
                            let msg = format!(
                                "{kw} on the top level {} has no level to climb to",
                                self.cx.levels[li].0.name
                            );
                            self.cx.error(
                                loc,
                                "E0103",
                                msg,
                                Some("add a level above, or `up to <level>`".into()),
                            );
                            return;
                        }
                    },
                };
                let Some(name) = self.need_as(loc, as_name, kw) else {
                    return;
                };
                if has("straight") {
                    return self.one_flight(li, file, loc, e, (name, to_level));
                }
                if well {
                    return self.turning(li, file, loc, e, (name, to_level));
                }
                let (start, end) = (ends[0].clone(), ends[1].clone());
                let refs = vec![start.grid.clone(), end.grid.clone()];
                let data = if e.kind == ElemKind::Ramp {
                    let width = num("width").unwrap_or(0.0);
                    let thickness = num("thickness").unwrap_or(200.0);
                    let g = &self.cx.grid;
                    let apart = g.resolve(&start).zip(g.resolve(&end));
                    let short = apart.is_none_or(|(a, b)| (a.x - b.x).hypotenuse(a.y - b.y) < 1.0);
                    if short || width < 1.0 || thickness < 1.0 {
                        return combo(
                            self,
                            "a ramp needs a length, a width and a thickness",
                            "e.g. ramp width 3500 from B/1+(0,2000) to E/1+(0,2000) as down",
                        );
                    }
                    let bent = e.clauses.iter().find_map(|c| match c {
                        Clause::Arc(rise) => Some(*rise),
                        _ => None,
                    });
                    let rise = bent.unwrap_or(0.0);
                    let tight = rise != 0.0
                        && apart.is_some_and(|(a, b)| {
                            Arc::new(a, b, rise).radius() - width / 2.0 < TIGHT
                        });
                    if tight {
                        return combo(
                            self,
                            &format!(
                                "the inner side of a ramp needs a radius of at least {TIGHT} mm"
                            ),
                            "a car needs far more; put the ends further apart or make it flatter",
                        );
                    }
                    let ease = e.clauses.iter().find_map(|c| match c {
                        Clause::Ease(v) => Some(*v),
                        _ => None,
                    });
                    let ease = ease.unwrap_or(0.0);
                    let long =
                        apart.map_or(0.0, |(a, b)| crate::model::Track::bow(a, b, rise).length());
                    if 2.0 * ease > long {
                        return combo(
                            self,
                            &format!(
                                "a ramp {long:.0} mm long has no room for two eases of {ease}"
                            ),
                            "`ease 3000` is the stretch at each end that climbs half as steep",
                        );
                    }
                    let walks = e.clauses.iter().any(|c| matches!(c, Clause::ForPeople));
                    if walks && (ease > 0.0 || rise != 0.0) {
                        return combo(
                            self,
                            "a ramp for people is straight and has landings, not an `ease`",
                            "several ramps with a floor between them, e.g. by `up half`, or without `for people`",
                        );
                    }
                    let up = (self.cx.levels.iter().find(|l| l.0.name == to_level))
                        .map_or(0.0, |l| l.0.elevation - self.cx.levels[li].0.elevation);
                    let (leg, rest) = self.cx.walked;
                    let people = walks.then(|| Legs {
                        n: ((up / leg - 1e-9).ceil() as usize).max(1),
                        rest,
                    });
                    let flat = people.map_or(0.0, Legs::flat);
                    if flat > long - 1000.0 && flat > 0.0 {
                        return combo(
                            self,
                            &format!(
                                "a ramp {long:.0} mm long has no room for landings of {flat:.0} mm in all"
                            ),
                            "make it longer, or turn: one ramp `up half`, one from there; `rule ramp rise max 500 for people` is how high it goes without a landing",
                        );
                    }
                    ElementData::Ramp(Ramp {
                        start,
                        end,
                        rise,
                        width,
                        thickness,
                        ease,
                        people,
                        to_level,
                    })
                } else {
                    let riser = e.clauses.iter().find_map(|c| match c {
                        Clause::Riser(v) => Some(*v),
                        _ => None,
                    });
                    ElementData::Stair(Stair {
                        stair_type: head.clone().unwrap_or_default(),
                        start,
                        end,
                        width: num("width").unwrap_or(1200.0),
                        to_level,
                        back: None,
                        riser: riser.unwrap_or(Stair::MAX_RISER),
                    })
                };
                self.push(li, e.kind, name, loc, head, refs, Body::Ready(data));
                self.guards(li, e);
            }
        }
    }

    /// One flight through a region, from the middle of one side to the other: `stair within flight from west straight`.
    fn one_flight(
        &mut self,
        li: usize,
        file: usize,
        loc: Loc,
        e: &ElemStmt,
        (name, to_level): (String, String),
    ) {
        let (mut within, mut from) = (None, None);
        let (mut width, mut riser) = (None, Stair::MAX_RISER);
        for c in &e.clauses {
            match c {
                Clause::Within(a, b) => within = Some((a, b)),
                Clause::From(Endpoint::Axis(n)) => from = Look::parse(&n.text),
                Clause::Width(w) => width = Some(*w),
                Clause::Riser(r) => riser = *r,
                _ => {}
            }
        }
        let Some((a, b)) = within else { return };
        let Some(from) = from else {
            let msg = "a stair within a region starts `from` north, south, east or west";
            let hint = "e.g. stair within flight from west straight as st";
            self.cx.error(loc, "E0110", msg, Some(hint.into()));
            return;
        };
        let Some((corners, _)) = self.rectangle(file, loc, a, b) else {
            return;
        };
        let at: Vec<Point2> = (corners.iter())
            .filter_map(|c| self.cx.grid.local(c))
            .collect();
        let far =
            |f: fn(Mm, Mm) -> Mm, of: fn(&Point2) -> Mm| at.iter().map(of).reduce(f).unwrap_or(0.0);
        let lo = Point2::new(far(Mm::min, |q| q.x), far(Mm::min, |q| q.y));
        let hi = Point2::new(far(Mm::max, |q| q.x), far(Mm::max, |q| q.y));
        let d = from.dir();
        let half = Point2::new((hi.x - lo.x) / 2.0, (hi.y - lo.y) / 2.0);
        let across = 2.0 * (d.y * half.x).abs().max((d.x * half.y).abs());
        let base = corners[0].clone();
        // `k` 1: where it starts; -1: where it ends
        let place = |k: f64| {
            let x = lo.x + half.x * (1.0 + k * d.x);
            let y = lo.y + half.y * (1.0 + k * d.y);
            Anchor {
                grid: base.grid.clone(),
                dx: base.dx + x - at[0].x,
                dy: base.dy + y - at[0].y,
            }
        };
        let head = e.head.as_ref().map(|n| n.text.clone());
        let data = ElementData::Stair(Stair {
            stair_type: head.clone().unwrap_or_default(),
            start: place(1.0),
            end: place(-1.0),
            width: width.unwrap_or(across),
            to_level,
            back: None,
            riser,
        });
        let refs = vec![corners[0].grid.clone(), corners[2].grid.clone()];
        self.push(li, e.kind, name, loc, head, refs, Body::Ready(data));
        self.guards(li, e);
    }

    /// Two flights and a landing, fitted into a well: `stair within well from south turn right`.
    fn turning(&mut self, li: usize, file: usize, loc: Loc, e: &ElemStmt, to: (String, String)) {
        let hint = "e.g. stair width 1200 within well from south turn right as st";
        let (name, to_level) = to;
        let (mut within, mut from, mut right) = (None, None, true);
        let (mut width, mut tread, mut riser) = (1200.0, 280.0, Stair::MAX_RISER);
        for c in &e.clauses {
            match c {
                Clause::Within(a, b) => within = Some((a, b)),
                Clause::From(Endpoint::Axis(n)) => from = Look::parse(&n.text),
                Clause::Turn(r) => right = *r,
                Clause::Width(w) => width = *w,
                Clause::Tread(t) => tread = *t,
                Clause::Riser(r) => riser = *r,
                _ => {}
            }
        }
        let Some((a, b)) = within else { return };
        let Some(from) = from else {
            let msg = "a stair within a well starts `from` north, south, east or west";
            self.cx.error(loc, "E0110", msg, Some(hint.into()));
            return;
        };
        let Some((corners, _)) = self.rectangle(file, loc, a, b) else {
            return;
        };
        let levels = &self.cx.levels;
        let top = levels.iter().find(|l| l.0.name == to_level);
        let rise = top.map_or(0.0, |l| l.0.elevation) - levels[li].0.elevation;
        let at: Vec<Point2> = corners
            .iter()
            .filter_map(|c| self.cx.grid.local(c))
            .collect();
        let far = |i: usize, f: fn(Mm, Mm) -> Mm| {
            let v = at.iter().map(|q| if i == 0 { q.x } else { q.y });
            v.reduce(f).unwrap_or(0.0)
        };
        let (lo, hi) = (
            Point2::new(far(0, Mm::min), far(1, Mm::min)),
            Point2::new(far(0, Mm::max), far(1, Mm::max)),
        );
        // up the first flight, and the way to the right of it
        let side = from.dir();
        let (u, v) = (Point2::new(-side.x, -side.y), Point2::new(-side.y, side.x));
        let size = |d: Point2| (d.x * (hi.x - lo.x)).abs() + (d.y * (hi.y - lo.y)).abs();
        let (deep, across) = (size(u), size(v));
        let first = Stair::first(Stair::risers(rise, riser));
        let going = (first.max(2) - 1) as Mm * tread;
        let landing = deep - going;
        let small = if width < 1.0 || first < 2 {
            Some("needs a width, and more than two steps".to_string())
        } else if across < 2.0 * width - EPS || landing < width - EPS {
            Some(format!(
                "needs a well {} wide and {} long, this is {} x {}: {} treads of {tread} and a landing of {width}",
                mm(2.0 * width),
                mm(going + width),
                mm(across),
                mm(deep),
                first - 1
            ))
        } else {
            None
        };
        if let Some(what) = small {
            let what = format!("a stair of two flights to {to_level} {what}");
            let hint = format!(
                "a larger region, or a smaller `width` or `tread` (default 280), or one flight: `straight` in place of `turn`; keep {} of floor free before its first step too",
                mm(width.max(0.0))
            );
            self.cx.error(loc, "E0145", what, Some(hint));
            return;
        }
        let hand = if right { 1.0 } else { -1.0 };
        let mid = Point2::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
        let beside = hand * (across - width);
        let (base, from_base) = (corners[0].clone(), at[0]);
        let place = |ahead: Mm| {
            let q = Point2::new(
                mid.x + u.x * (ahead - deep / 2.0) - v.x * beside / 2.0,
                mid.y + u.y * (ahead - deep / 2.0) - v.y * beside / 2.0,
            );
            Anchor {
                grid: base.grid.clone(),
                dx: base.dx + q.x - from_base.x,
                dy: base.dy + q.y - from_base.y,
            }
        };
        let head = e.head.as_ref().map(|n| n.text.clone());
        let data = ElementData::Stair(Stair {
            stair_type: head.clone().unwrap_or_default(),
            start: place(0.0),
            end: place(going),
            width,
            to_level,
            back: Some(Back { beside, landing }),
            riser,
        });
        let refs = vec![corners[0].grid.clone(), corners[2].grid.clone()];
        self.push(li, e.kind, name, loc, head, refs, Body::Ready(data));
        self.guards(li, e);
    }

    /// Boundary of a slab, space or void, and its derived name for `within`.
    /// Corners of `a .. b`, and the name an element there gets.
    fn rectangle(
        &mut self,
        file: usize,
        loc: Loc,
        a: &AnchorPat,
        b: &AnchorPat,
    ) -> Option<(Vec<Anchor>, Option<String>)> {
        let region = whole_region(&[a, b]);
        let (a, b) = (self.anchor(file, a)?, self.anchor(file, b)?);
        let g = &self.cx.grid;
        if g.part(&a.grid.x) != g.part(&b.grid.x) {
            let msg = format!("{} and {} are on grids at different angles", a.grid, b.grid);
            let hint = "`within` takes corners on one grid; for a shape between them: outline D/1 D/4 P/13 as …";
            self.cx.error(loc, "E0146", msg, Some(hint.into()));
            return None;
        }
        let (pa, pb) = (g.local(&a)?, g.local(&b)?);
        if (pa.x - pb.x).abs() < EPS || (pa.y - pb.y).abs() < EPS {
            self.cx.error(
                loc,
                "E0110",
                "`within` corners must differ in x and in y",
                Some("give opposite corners, e.g. A/1 .. C/3".into()),
            );
            return None;
        }
        let corner = |x: &Anchor, y: &Anchor| {
            Anchor::at(GridRef::new(&x.grid.x, &y.grid.y)).offset(x.dx, y.dy)
        };
        let name = region.unwrap_or_else(|| format!("{}.{}", a.grid.id_name(), b.grid.id_name()));
        Some((
            vec![
                corner(&a, &a),
                corner(&b, &a),
                corner(&b, &b),
                corner(&a, &b),
            ],
            Some(name),
        ))
    }

    fn boundary(&mut self, file: usize, loc: Loc, e: &ElemStmt) -> Option<Outline> {
        let shape = |c: &&Clause| matches!(c.keyword(), "within" | "outline" | "circle");
        if e.clauses.iter().filter(shape).count() > 1 {
            self.cx.error(
                loc,
                "E0110",
                "give one of `within`, `outline` and `circle`",
                Some("write one line per shape".into()),
            );
            return None;
        }
        for c in &e.clauses {
            match c {
                Clause::Within(a, b) => {
                    let (v, name) = self.rectangle(file, loc, a, b)?;
                    return Some((v, Vec::new(), name));
                }
                Clause::Circle(at, radius) => {
                    let (corners, quarter, name) = self.quarters(file, loc, at, *radius)?;
                    let (v, arcs) = self.arched(&corners, &[0, 1, 2, 3].map(|i| (i, quarter)))?;
                    return Some((v, arcs, Some(name)));
                }
                Clause::Outline(pats, arcs) => {
                    if pats.len() < 3 {
                        self.cx.error(
                            loc,
                            "E0110",
                            "an outline needs at least 3 corners",
                            Some("e.g. outline A/1 C/1 C/3 A/3".into()),
                        );
                        return None;
                    }
                    let mut v = Vec::new();
                    for p in pats {
                        v.push(self.anchor(file, p)?);
                    }
                    let name = whole_region(&pats.iter().collect::<Vec<_>>());
                    let (v, arcs) = self.arched(&v, arcs)?;
                    return Some((v, arcs, name));
                }
                _ => {}
            }
        }
        None
    }

    /// A rectangle with its corners moved out by `m` along both of its sides.
    fn widened(&self, b: &[Anchor], m: Mm) -> Vec<Anchor> {
        let grid = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        let q: Vec<Point2> = b.iter().filter_map(|a| self.cx.grid.resolve(a)).collect();
        let n = q.len();
        let unit = |a: Point2, b: Point2| {
            let l = (b.x - a.x).hypotenuse(b.y - a.y).max(EPS);
            Point2::new((b.x - a.x) / l * m, (b.y - a.y) / l * m)
        };
        let moved = |i: usize| {
            let (u, v) = (unit(q[(i + n - 1) % n], q[i]), unit(q[(i + 1) % n], q[i]));
            let at = Point2::new(q[i].x + u.x + v.x, q[i].y + u.y + v.y);
            super::routes::anchor(&grid, at)
        };
        (0..n).filter_map(moved).collect()
    }

    /// The corners of a closed way with every side `m` to its right.
    fn outwards(&self, q: &[Point2], m: Mm) -> Vec<Anchor> {
        let grid = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        let n = q.len();
        let right = |i: usize| {
            let (a, b) = (q[i % n], q[(i + 1) % n]);
            let l = (b.x - a.x).hypotenuse(b.y - a.y).max(EPS);
            Point2::new((b.y - a.y) / l, -(b.x - a.x) / l)
        };
        let moved = |i: usize| {
            let (u, v) = (right(i + n - 1), right(i));
            // where the two moved sides meet; sides in one line move straight out
            let k = m / (1.0 + u.x * v.x + u.y * v.y).max(0.1);
            let at = Point2::new(q[i].x + (u.x + v.x) * k, q[i].y + (u.y + v.y) * k);
            super::routes::anchor(&grid, at)
        };
        (0..n).filter_map(moved).collect()
    }

    /// From the middle of an outline to its nearest side, the way the roof bends.
    fn half_span(&self, b: &[Anchor], c: Curve) -> Mm {
        let q: Vec<Point2> = b.iter().filter_map(|a| self.cx.grid.resolve(a)).collect();
        let wide = |of: fn(&Point2) -> f64| {
            let lo = q.iter().map(of).fold(f64::MAX, f64::min);
            (q.iter().map(of).fold(f64::MIN, f64::max) - lo) / 2.0
        };
        let (x, y) = (wide(|q| q.x), wide(|q| q.y));
        match c {
            Curve::Vault { along_x: true, .. } => y,
            Curve::Vault { .. } => x,
            Curve::Dome { .. } => x.min(y),
        }
    }

    /// Whether an outline turns one way only.
    fn convex(&self, b: &[Anchor]) -> bool {
        let q: Vec<Point2> = b.iter().filter_map(|a| self.cx.grid.resolve(a)).collect();
        let n = q.len();
        let turn = |i: usize| {
            let (a, b, c) = (q[i], q[(i + 1) % n], q[(i + 2) % n]);
            (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x)
        };
        let turns: Vec<f64> = (0..n).map(turn).collect();
        turns.iter().all(|t| *t >= -EPS) || turns.iter().all(|t| *t <= EPS)
    }

    /// A circle as four points round to the left, the rise of each quarter, and its name.
    fn quarters(
        &mut self,
        file: usize,
        loc: Loc,
        at: &AnchorPat,
        r: Mm,
    ) -> Option<([Anchor; 4], Mm, String)> {
        if r <= 0.0 {
            let hint = "e.g. circle C/2 radius 9000";
            let msg = "a circle needs a radius above 0";
            self.cx.error(loc, "E0110", msg, Some(hint.into()));
            return None;
        }
        let at = self.anchor(file, at)?;
        let corners = [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)]
            .map(|(x, y)| at.clone().offset(at.dx + x, at.dy + y));
        let rise = r * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
        Some((corners, rise, at.grid.id_name()))
    }

    /// The way from one anchor to another, an arc if it rises.
    fn bowed(&mut self, loc: Loc, s: &Anchor, e: &Anchor, rise: Mm) -> Option<WallPath> {
        let (start, end) = (s.clone(), e.clone());
        if rise == 0.0 {
            return Some(WallPath::Between { start, end });
        }
        let g = &self.cx.grid;
        let ends = g.resolve(s).zip(g.resolve(e));
        if ends.is_some_and(|(a, b)| Arc::new(a, b, rise).radius() < TIGHT) {
            let msg = format!("an arc needs a radius of at least {TIGHT} mm");
            let hint = "a small round corner is a column or a chamfer";
            self.cx.error(loc, "E0110", msg, Some(hint.into()));
            return None;
        }
        Some(WallPath::Arc { start, end, rise })
    }

    /// The outline with the chords of its arcs; `arcs` are edges and how far they reach outwards.
    fn arched(&self, v: &[Anchor], arcs: &[(usize, Mm)]) -> Option<(Vec<Anchor>, Vec<ArcEdge>)> {
        let g = &self.cx.grid;
        let pts: Vec<Point2> = v.iter().map(|a| g.resolve(a)).collect::<Option<_>>()?;
        let n = pts.len();
        let next = |i: usize| pts[(i + 1) % n];
        let left = turns_left(&pts);
        let (mut out, mut edges) = (Vec::new(), Vec::new());
        for (i, a) in v.iter().enumerate() {
            let from = out.len();
            out.push(a.clone());
            let Some((_, rise)) = arcs.iter().find(|x| x.0 == i) else {
                continue;
            };
            // outside is to the right of a way round to the left
            let arc = Arc::new(pts[i], next(i), if left { *rise } else { -rise });
            for q in arc.between() {
                let (dx, dy) = (a.dx + q.x - pts[i].x, a.dy + q.y - pts[i].y);
                out.push(a.clone().offset(dx, dy));
            }
            if arc.steps > 1 {
                edges.push(ArcEdge {
                    from,
                    steps: arc.steps,
                    rise: arc.rise(),
                });
            }
        }
        Some((out, edges))
    }

    /// Whether the way through the points turns left.
    fn left_round(&self, pts: &[Anchor]) -> bool {
        let q: Vec<Point2> = (pts.iter())
            .filter_map(|a| self.cx.grid.resolve(a))
            .collect();
        turns_left(&q)
    }

    /// Puts the `lean` of the statement on a wall from one end to the other. `round`: it is part of a
    /// loop, and whether that turns left. False if it was told.
    fn leaning(
        &mut self,
        loc: Loc,
        e: &ElemStmt,
        data: &mut ElementData,
        ends: [&Anchor; 2],
        round: Option<bool>,
    ) -> bool {
        let ElementData::Wall(w) = data else {
            return true;
        };
        let out = match (&w.path, round) {
            (_, Some(left)) => Some(if left { 1.0 } else { -1.0 }),
            (WallPath::Arc { rise, .. }, _) => Some(rise.signum()),
            _ => None,
        };
        let q = ends.map(|a| self.cx.grid.resolve(a).unwrap_or_default());
        let (dx, dy) = (q[1].x - q[0].x, q[1].y - q[0].y);
        let l = dx.hypotenuse(dy).max(EPS);
        for c in &e.clauses {
            let lean = match (c, out) {
                (Clause::LeanOut(v), Some(out)) => v * out,
                (Clause::LeanOut(_), None) => 0.0,
                // the part of it across the wall
                (Clause::Lean(ways), _) => (ways.iter())
                    .map(|(far, side)| (side.dir(), *far))
                    .map(|(d, far)| (d.x * dy - d.y * dx) / l * far)
                    .sum(),
                _ => continue,
            };
            if lean.abs() < 1.0 {
                let (msg, hint) = match c {
                    Clause::LeanOut(_) => (
                        "a straight wall has no out and in".to_string(),
                        "say the side: lean 500 south; `out` is for a loop, a circle or an arc",
                    ),
                    _ => (
                        "a wall leans across its line, not along it".to_string(),
                        "a wall from west to east leans north or south",
                    ),
                };
                self.cx.error(loc, "E0110", msg, Some(hint.into()));
                return false;
            }
            w.lean = lean;
        }
        true
    }

    /// Walls that lean are plain ones: no curtain, no doors or windows.
    fn leans(&mut self, all: &[Element]) {
        let from = self.cx.origins.len() - all.len();
        let mut walls: HashSet<(&str, &str)> = HashSet::new();
        let mut leaning: HashSet<(&str, &str)> = HashSet::new();
        for (i, e) in all.iter().enumerate() {
            let ElementData::Wall(w) = &e.data else {
                continue;
            };
            if w.lean == 0.0 {
                continue;
            }
            if matches!(w.path, WallPath::Arc { .. }) {
                walls.insert((&e.level, &e.name));
            }
            leaning.insert((&e.level, &e.name));
            let ty = self.cx.types.wall.get(&w.wall_type);
            if ty.is_some_and(|t| t.curtain.is_some()) {
                let msg = "a curtain wall stands upright".to_string();
                let hint = "lean a wall of one material or of layers, e.g. type wall G10 thickness 100 material glass";
                self.cx
                    .error(self.cx.origins[from + i], "E0110", msg, Some(hint.into()));
            }
        }
        for (i, e) in all.iter().enumerate() {
            let wall = match &e.data {
                ElementData::Door(x) => &x.wall,
                ElementData::Window(x) => &x.wall,
                ElementData::Opening(x) => match &x.host {
                    OpeningHost::Wall { wall, .. } => wall,
                    OpeningHost::Slab { .. } => continue,
                },
                _ => continue,
            };
            if walls.contains(&(e.level.as_str(), wall.as_str())) {
                let msg = format!("{} is in wall {wall}, which leans and is round", e.id());
                let hint = "put it in a straight or an upright wall";
                self.cx
                    .error(self.cx.origins[from + i], "E0110", msg, Some(hint.into()));
            }
            let round = matches!(&e.data, ElementData::Window(x) if x.corner != [None; 2]);
            if round && leaning.contains(&(e.level.as_str(), wall.as_str())) {
                let msg = format!("{} goes round a corner of walls that lean", e.id());
                let hint = "end it before the corner: on <axis> between … and …, or a plain window";
                self.cx
                    .error(self.cx.origins[from + i], "E0110", msg, Some(hint.into()));
            }
        }
    }

    /// `door D90 between hall and bath into bath of flat-1, flat-2`: the same line for the rooms
    /// of each region.
    fn of_each(
        &mut self,
        li: usize,
        file: usize,
        loc: Loc,
        e: &ElemStmt,
        as_name: Option<&Name>,
        regions: &[Name],
    ) {
        let has = |k: &str| e.clauses.iter().any(|c| c.keyword() == k);
        if !has("between") || has("on") {
            let msg = "`of` goes with `between` two rooms".to_string();
            let hint = "e.g. door D90 between hall and bath of flat-1, flat-2";
            return self.cx.error(loc, "E0110", msg, Some(hint.into()));
        }
        for r in regions {
            // where the name was written, for messages about the room
            let mut full = |n: &Name| {
                let text = format!("{}.{}", r.text, n.text);
                self.outside.insert(text.clone(), n.text.clone());
                Name { text, ..n.clone() }
            };
            let clauses = (e.clauses.iter())
                .filter_map(|c| match c {
                    Clause::Of(_) => None,
                    Clause::Between(a, b) => Some(Clause::Between(full(a), full(b))),
                    Clause::Into(a) => Some(Clause::Into(full(a))),
                    c => Some(c.clone()),
                })
                .collect();
            let one = ElemStmt {
                clauses,
                ..e.clone()
            };
            let name = as_name.map(&mut full);
            self.hosted(li, file, loc, &one, name.as_ref());
        }
    }

    fn hosted(&mut self, li: usize, file: usize, loc: Loc, e: &ElemStmt, as_name: Option<&Name>) {
        let get = |k: &str| e.clauses.iter().find(|c| c.keyword() == k);
        if let Some(Clause::Of(regions)) = get("of") {
            return self.of_each(li, file, loc, e, as_name, regions);
        }
        let at = e.clauses.iter().find_map(|c| match c {
            Clause::AtDist(v, from) => Some((*v, from.clone())),
            _ => None,
        });
        let hinge = e.clauses.iter().find_map(|c| match c {
            Clause::Hinge(l) => Some(*l),
            _ => None,
        });
        let sill = e.clauses.iter().find_map(|c| match c {
            Clause::Sill(v) => Some(*v),
            _ => None,
        });
        let size = e.clauses.iter().find_map(|c| match c {
            Clause::Size(a, b) => Some((*a, *b)),
            _ => None,
        });
        let count = e.clauses.iter().find_map(|c| match c {
            Clause::Count(n) => Some(*n),
            _ => None,
        });
        let into = e.clauses.iter().find_map(|c| match c {
            Clause::Into(n) => Some(n.clone()),
            _ => None,
        });
        let facing = e.clauses.iter().find_map(|c| match c {
            Clause::Facing(w) => Some(*w),
            _ => None,
        });
        let each = get("each").is_some();
        let err = |b: &mut Self, msg: &str, hint: &str| {
            b.cx.error(loc, "E0110", msg.to_string(), Some(hint.to_string()))
        };
        if facing.is_some() && (at.is_some() || get("in").is_none()) {
            return err(
                self,
                "`facing` goes with `in <wall>`, and says itself where",
                "e.g. door D90 in drum facing south; with `at` name a part: in drum.1 at 2000",
            );
        }
        if at.is_some() && count.is_some_and(|n| n > 1) {
            return err(
                self,
                "`at` cannot be combined with `count`",
                "without `at` the elements are spaced evenly",
            );
        }
        // the end it counts from, if it names one: an axis of `between` or a side
        let axes = match (get("on"), get("between")) {
            (Some(_), Some(Clause::Between(a, b))) => Some([a.text.as_str(), b.text.as_str()]),
            _ => None,
        };
        let from = match at.as_ref().and_then(|x| x.1.as_ref()) {
            Some(n) if axes.is_some_and(|x| x.contains(&n.text.as_str())) => None,
            Some(n) => match Look::parse(&n.text) {
                Some(l) => Some(Count::Side(l)),
                None => {
                    let ends = axes.map_or(String::new(), |[a, b]| format!("{a}, {b}, "));
                    let msg = format!("`at` cannot count from \"{}\"", n.text);
                    let hint = format!("one of {ends}north, south, east or west");
                    let loc = Loc { file, span: n.span };
                    return self.cx.error(loc, "E0110", msg, Some(hint));
                }
            },
            None => axes.is_none().then_some(Count::Start),
        };
        let head = e.head.as_ref().map(|h| h.text.clone());
        let n = count.unwrap_or(1);
        let ribbon = e.kind == ElemKind::Window && {
            let ty = head.as_ref().and_then(|t| self.cx.types.window.get(t));
            ty.is_some_and(|t| t.every.is_some())
        };
        if ribbon && (at.is_some() || count.is_some()) {
            return err(
                self,
                "a ribbon window fills its stretch of wall: no `at` or `count`",
                "e.g. window RB on 1 between A and C, or window RB along 1, D",
            );
        }
        if let Some(Clause::At(pats)) = get("at") {
            let lone = ["on", "between", "along", "each", "sill", "count"];
            if ribbon || lone.iter().any(|k| get(k).is_some()) {
                return err(
                    self,
                    "a window `at` a grid point lies in the roof there: only `in <slab>` and `as` go with it",
                    "e.g. window SK9 at B/2 in roof, or window F15 on 1 between A and B at 1200",
                );
            }
            let slab = match get("in") {
                Some(Clause::In(n)) => Some(n.clone()),
                _ => None,
            };
            let (mut at, mut derived) = (Vec::new(), Vec::new());
            for p in pats {
                let Some(v) = self.anchors_of(file, p) else {
                    return;
                };
                derived.extend(v.iter().map(|a| match &p.at {
                    PointPat::Grid(..) => a.grid.id_name(),
                    at @ PointPat::Region(..) => at.to_string(),
                }));
                at.extend(v);
            }
            let names = self.names(as_name, derived);
            for (at, name) in at.into_iter().zip(names) {
                let refs = vec![at.grid.clone()];
                let slab = slab.clone();
                let body = Body::Skylight { at, slab };
                self.push(li, e.kind, name, loc, head.clone(), refs, body);
            }
            return;
        }
        if let Some(Clause::Along(items)) = get("along") {
            let alone = ["on", "between", "in", "each"]
                .iter()
                .all(|k| get(k).is_none());
            if !ribbon || !alone {
                return err(
                    self,
                    "`along` is for ribbon windows, on whole walls",
                    "e.g. type window RB height 1100 every 1500 sill 900, then window RB along 1, D",
                );
            }
            let end = Count::Start;
            let mut axes = Vec::new();
            for it in items {
                match self.axis_item(file, it, None, "") {
                    Some((_, v)) => axes.extend(v),
                    None => return,
                }
            }
            let names = self.names(as_name, axes.clone());
            for (axis, name) in axes.into_iter().zip(names) {
                let body = Body::Hosted {
                    target: Target::Along(axis),
                    at: at.as_ref().map(|x| (x.0, end.clone())),
                    sill,
                    size,
                    slot: (1, 1),
                    into: into.clone(),
                    hinge,
                };
                self.push(li, e.kind, name, loc, head.clone(), Vec::new(), body);
            }
            return;
        }
        let end = from.clone().unwrap_or(Count::Start);
        match (get("on"), get("between"), get("in")) {
            (Some(Clause::On(ax)), Some(Clause::Between(a, b)), None) => {
                let Some((d, _)) = self.axis(file, ax, None, "") else {
                    return;
                };
                let hint = format!(
                    "`between` names {} axes that cross {}",
                    dir_name(other(d)),
                    ax.text
                );
                let (Some((_, pa)), Some((_, pb))) = (
                    self.across(file, a, (other(d), &ax.text), &hint),
                    self.across(file, b, (other(d), &ax.text), &hint),
                ) else {
                    return;
                };
                if (pa - pb).abs() < EPS {
                    return err(
                        self,
                        "`between` needs two different axes",
                        "e.g. between A and B",
                    );
                }
                let end = match (&from, at.as_ref().and_then(|x| x.1.as_ref())) {
                    (Some(c), _) => c.clone(),
                    (None, Some(n)) => Count::Axis((n.text == a.text) == (pa > pb), None),
                    (None, None) => Count::Axis(pa > pb, Some(b.text.clone())),
                };
                let (lo, hi) = (pa.min(pb), pa.max(pb));
                let spans: Vec<(String, Mm, Mm)> = if each {
                    let cross: Vec<(String, Mm)> = (self.cx.grid.beside(&ax.text, other(d)))
                        .iter()
                        .filter(|c| c.position >= lo - EPS && c.position <= hi + EPS)
                        .map(|c| (c.name.clone(), c.position))
                        .collect();
                    cross
                        .windows(2)
                        .map(|w| (format!("{}.{}-{}", ax.text, w[0].0, w[1].0), w[0].1, w[1].1))
                        .collect()
                } else {
                    vec![(format!("{}.{}-{}", ax.text, a.text, b.text), lo, hi)]
                };
                let mut made = Vec::new();
                for (base, lo, hi) in spans {
                    for i in 1..=n {
                        let name = if count.is_some() {
                            format!("{base}.{i}")
                        } else {
                            base.clone()
                        };
                        made.push((name, lo, hi, i));
                    }
                }
                let derived = made.iter().map(|m| m.0.clone()).collect();
                let names = self.names(as_name, derived);
                for ((_, lo, hi, i), mut name) in made.into_iter().zip(names) {
                    if let (None, Some(room), Some((d, _))) = (as_name, &into, &at)
                        && self.beside_another(li, &name, *d, room)
                    {
                        name = format!("{name}.{}", room.text);
                    }
                    let target = Target::Axis {
                        axis: ax.text.clone(),
                        lo,
                        hi,
                    };
                    let body = Body::Hosted {
                        target,
                        at: at.as_ref().map(|x| (x.0, end.clone())),
                        sill,
                        size,
                        slot: (i, n),
                        into: into.clone(),
                        hinge,
                    };
                    // grid points of the span ends, so `remove window at C..D/1` matches
                    let cross = self.cx.grid.beside(&ax.text, other(d));
                    let end = |p: Mm| {
                        cross
                            .iter()
                            .find(|c| (c.position - p).abs() < EPS)
                            .map(|c| gref(d, &ax.text, &c.name))
                    };
                    let refs = [end(lo), end(hi)].into_iter().flatten().collect();
                    self.push(li, e.kind, name, loc, head.clone(), refs, body);
                }
            }
            (None, None, Some(Clause::In(w))) => {
                if each {
                    return err(
                        self,
                        "`each bay` needs `on <axis> between A and B`",
                        "with `in <wall>` use `count`",
                    );
                }
                // without a name it has that of its wall
                let base = as_name.map_or(&w.text, |x| &x.text).clone();
                for i in 1..=n {
                    let name = if n == 1 {
                        base.clone()
                    } else {
                        format!("{base}.{i}")
                    };
                    let target = match facing {
                        Some(to) => Target::Facing(w.clone(), to),
                        None => Target::Wall(w.clone()),
                    };
                    let body = Body::Hosted {
                        target,
                        at: at.as_ref().map(|x| (x.0, end.clone())),
                        sill,
                        size,
                        slot: (i, n),
                        into: into.clone(),
                        hinge,
                    };
                    self.push(li, e.kind, name, loc, head.clone(), Vec::new(), body);
                }
            }
            (None, Some(Clause::Between(a, b)), None) => {
                if each {
                    return err(
                        self,
                        "`each bay` needs `on <axis>`",
                        "between two rooms use `count`",
                    );
                }
                // hall-bath, or flat-1.hall-bath for two rooms of one region
                let split = |n: &str| {
                    n.rsplit_once('.')
                        .map(|(p, l)| (p.to_string(), l.to_string()))
                };
                let derived = match (split(&a.text), split(&b.text)) {
                    (Some((p, x)), Some((q, y))) if p == q => format!("{p}.{x}-{y}"),
                    _ => format!("{}-{}", a.text, b.text),
                };
                let base = as_name.map_or(derived, |n| n.text.clone());
                for i in 1..=n {
                    let name = if n == 1 {
                        base.clone()
                    } else {
                        format!("{base}.{i}")
                    };
                    let body = Body::Hosted {
                        target: Target::Rooms(a.clone(), b.clone()),
                        at: at.as_ref().map(|x| (x.0, end.clone())),
                        sill,
                        size,
                        slot: (i, n),
                        into: into.clone(),
                        hinge,
                    };
                    self.push(li, e.kind, name, loc, head.clone(), Vec::new(), body);
                }
            }
            (Some(_), None, _) => err(
                self,
                "`on` needs `between A and B`",
                "e.g. door D90 on 1 between A and B",
            ),
            (None, Some(_), _) => err(
                self,
                "`between` goes with `on <axis>` or alone, not with `in`",
                "e.g. door D90 on 1 between A and B, or door D90 between hall and office",
            ),
            _ => err(
                self,
                "use either `on <axis> between A and B` or `in <wall>`",
                "not both",
            ),
        }
    }

    fn select(&mut self, file: usize, lis: &[usize], ek: ElemKind, sel: &Selector) -> Vec<usize> {
        let mut set: Option<HashSet<GridRef>> = None;
        if let Selector::At(pats) = sel {
            let mut s = HashSet::new();
            for p in pats {
                match self.points(file, p) {
                    Some(v) => s.extend(v.into_iter().map(|a| a.grid)),
                    None => return Vec::new(),
                }
            }
            set = Some(s);
        }
        let mut out = Vec::new();
        for (i, d) in self.drafts.iter().enumerate() {
            let own = match ek {
                ElemKind::Balcony => d.balcony.as_ref(),
                _ => (d.ek == ek).then_some(&d.name),
            };
            let Some(name) = own.filter(|_| !d.removed && lis.contains(&d.level)) else {
                continue;
            };
            let hit = match sel {
                Selector::All(_) => true,
                Selector::Names(names) => names.iter().any(|n| {
                    // `balcony.1.A-B` also answers to `1.A-B`
                    let short = name.strip_prefix("balcony.").unwrap_or(name);
                    let is = |x: &str| x == n.text || x.starts_with(&format!("{}.", n.text));
                    is(name) || (ek == ElemKind::Balcony && is(short))
                }),
                Selector::At(_) => {
                    let s = set.as_ref().expect("set built above");
                    !d.refs.is_empty() && d.refs.iter().all(|r| s.contains(r))
                }
            };
            if hit {
                out.push(i);
            }
        }
        out
    }

    fn finish(mut self, shafts: &[Shaft], rain: f64) -> Vec<Element> {
        let grid = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        let mut drafts = std::mem::take(&mut self.drafts);
        drafts.retain(|d| !d.removed);
        super::flights::settle(&mut drafts);
        drafts.sort_by_key(|d| d.level);
        super::facing::turn(&grid, &mut drafts);
        let up: Vec<Mm> = self.cx.levels.iter().map(|l| l.0.elevation).collect();
        super::heads::reach(&grid, &up, &mut drafts);
        let names: Vec<String> = self.cx.levels.iter().map(|l| l.0.name.clone()).collect();
        super::rails::trim(&grid, &names, &up, &mut drafts);
        let drafts = self.footings(drafts);
        let placed = self.places(&grid, &drafts, shafts);
        let mut out = Vec::new();
        let mut ids = HashSet::new();
        for i in 0..drafts.len() {
            let d = &drafts[i];
            let kind = kind_of(d.ek);
            if let Some(t) = &d.type_name
                && !self.type_exists(kind, t)
            {
                let hint = self.type_hint(kind, t);
                self.cx.error(
                    d.loc,
                    "E0104",
                    format!("unknown {kind} type \"{t}\""),
                    Some(hint),
                );
                continue;
            }
            let level_name = self.cx.levels[d.level].0.name.clone();
            let stood = match &d.body {
                Body::Hosted { .. } | Body::Void { .. } | Body::Skylight { .. } => {
                    self.stood(&drafts, d, &level_name)
                }
                _ => None,
            };
            let data = match &d.body {
                Body::Ready(data) => Some(data.clone()),
                _ if stood.is_some() => stood.flatten(),
                Body::Hosted {
                    target,
                    at,
                    sill,
                    size,
                    slot,
                    into,
                    hinge,
                } => {
                    let host = self.host(
                        &grid,
                        &drafts,
                        d,
                        target,
                        at.as_ref(),
                        *sill,
                        *size,
                        *slot,
                        &level_name,
                    );
                    match host {
                        Some(ElementData::Door(x)) => {
                            let x = match into {
                                Some(n) => self.opens_to(&grid, &drafts, d, x, n, &level_name),
                                None => Some(x),
                            };
                            let x = x.map(|x| self.hangs_on(&grid, &drafts, d, x, *hinge));
                            x.map(ElementData::Door)
                        }
                        host => host,
                    }
                }
                Body::Route(_) => self.route(&grid, &drafts, &placed, i),
                Body::Under(..) | Body::Drain(..) | Body::Dormer(..) => None,
                Body::Void { boundary, slab } => self
                    .slab_under(&grid, &drafts, d, boundary, slab.as_ref(), &level_name)
                    .map(|slab| {
                        let boundary = boundary.clone();
                        let host = OpeningHost::Slab { slab, boundary };
                        ElementData::Opening(Opening { host })
                    }),
                Body::Skylight { at, slab } => {
                    let one = std::slice::from_ref(at);
                    self.slab_under(&grid, &drafts, d, one, slab.as_ref(), &level_name)
                        .map(|slab| {
                            ElementData::Window(Window {
                                window_type: d.type_name.clone().unwrap_or_default(),
                                wall: String::new(),
                                at: 0.0,
                                sill: None,
                                corner: [None; 2],
                                lies: Some(Lies {
                                    slab,
                                    at: at.clone(),
                                }),
                            })
                        })
                }
            };
            let Some(mut data) = data else { continue };
            if let (Some(t), Body::Ready(_) | Body::Route(_)) = (&d.type_name, &d.body) {
                set_type(&mut data, t);
            }
            let el = Element {
                level: level_name,
                name: d.name.clone(),
                data,
                arcs: d.arcs.clone(),
            };
            let id = el.id();
            if !ids.insert(id.clone()) {
                self.cx.error(
                    d.loc,
                    "E0105",
                    format!("duplicate element {id}"),
                    Some(match &el.data {
                        // a room of two in a home: the name changes, the use stays
                        ElementData::Space(s) if d.name.contains('.') => format!(
                            "name one of them, it stays a {0}: `{0} rest as {0}-2`",
                            s.usage
                        ),
                        _ => {
                            let such = match &el.data {
                                ElementData::Piece(x) => {
                                    let name = d.name.strip_prefix(&x.room);
                                    // `chair.1` of `chair x4`: the name goes with all of them
                                    name.map(|n| {
                                        super::rooms::unnumbered(n.trim_start_matches('.'))
                                            .to_string()
                                    })
                                }
                                ElementData::Door(_) | ElementData::Window(_) => {
                                    Some(kind.to_string())
                                }
                                _ => None,
                            };
                            let such = such.map_or("<name>".into(), |n| {
                                format!("{}-2", n.trim_end_matches('.'))
                            });
                            format!("give one of them another name with `as {such}`")
                        }
                    }),
                );
                continue;
            }
            self.cx.origins.push(d.loc);
            out.push(el);
        }
        self.roofs(&out);
        self.leans(&out);
        let out = self.dormers(&grid, &drafts, out);
        self.drains(&grid, &drafts, out, shafts, rain)
    }

    /// What stood in a wall or floor before the works: the same as it was, or nothing if that is
    /// gone. `None`: it is new.
    fn stood(&self, drafts: &[Draft], d: &Draft, level: &str) -> Option<Option<ElementData>> {
        let was = |kind: Kind, name: &str, loc: Loc| {
            let (file, line, data) = self.cx.stood.get(&format!("{level}/{kind}/{name}"))?;
            (*file == self.cx.files[loc.file] && *line == loc.span.line).then_some(data)
        };
        let mut data = was(kind_of(d.ek), &d.name, d.loc)?.clone();
        let (kind, host) = match &data {
            ElementData::Door(x) => (Kind::Wall, &x.wall),
            ElementData::Window(x) => match &x.lies {
                Some(l) => (Kind::Slab, &l.slab),
                None => (Kind::Wall, &x.wall),
            },
            ElementData::Opening(x) => match &x.host {
                OpeningHost::Wall { wall, .. } => (Kind::Wall, wall),
                OpeningHost::Slab { slab, .. } => (Kind::Slab, slab),
            },
            _ => return None,
        };
        let holds = |x: &&Draft| kind_of(x.ek) == kind && x.name == *host;
        let host = on_level(drafts, d.level).find(holds);
        if host.and_then(|x| was(kind, &x.name, x.loc)).is_none() {
            return Some(None);
        }
        // another type goes where the middle of the old one was; a ribbon finds its ends again
        let t = &self.cx.types;
        let wide = |x: &str| match d.ek {
            ElemKind::Door => t.door.get(x).map(|t| t.width),
            _ => (t.window.get(x).filter(|t| t.every.is_none())).map(|t| t.width),
        };
        if let ElementData::Door(Door {
            door_type: old, at, ..
        })
        | ElementData::Window(Window {
            window_type: old,
            at,
            ..
        }) = &mut data
        {
            let new = d.type_name.as_deref()?;
            *at += (wide(old)? - wide(new)?) / 2.0;
            *old = new.to_string();
        }
        Some(Some(data))
    }

    /// What belongs together under a roof that falls.
    fn roofs(&mut self, all: &[Element]) {
        let from = self.cx.origins.len() - all.len();
        let roof = |level: &str| {
            let on = all.iter().filter(|e| e.level == level);
            on.filter(|e| matches!(&e.data, ElementData::Slab(s) if s.pitch.is_some()))
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>()
        };
        for (i, e) in all.iter().enumerate() {
            let loc = self.cx.origins[from + i];
            match &e.data {
                ElementData::Wall(w) if w.under => {
                    let curtain = self.cx.types.wall.get(&w.wall_type);
                    let above = self.cx.over(&e.level);
                    let none = roof(&e.level).is_empty()
                        && above.as_ref().is_none_or(|l| roof(l).is_empty());
                    let (msg, hint) = if none {
                        let or = above.map_or(String::new(), |l| format!(" or {l}"));
                        (
                            format!("no slab on {}{or} falls: nothing to reach up to", e.level),
                            "e.g. slab S20 within A/1 .. D/3 fall 33 north south",
                        )
                    } else if matches!(w.path, WallPath::Arc { .. }) {
                        (
                            "a wall under a roof is straight".to_string(),
                            "give the curved one a height",
                        )
                    } else if curtain.is_some_and(|t| t.curtain.is_some()) {
                        (
                            "a curtain wall does not reach up to a roof".to_string(),
                            "give it a height, or use another type",
                        )
                    } else {
                        continue;
                    };
                    self.cx.error(loc, "E0110", msg, Some(hint.into()));
                }
                ElementData::Opening(Opening {
                    host: OpeningHost::Slab { slab, boundary },
                }) if roof(&e.level).contains(&slab.as_str()) && !self.convex(boundary) => {
                    let msg =
                        format!("a void in the falling slab {slab} has no corner that goes in");
                    let hint = "write one void for each part of it";
                    self.cx.error(loc, "E0110", msg, Some(hint.into()));
                }
                _ => {}
            }
        }
    }

    /// A ribbon window in a stretch of a wall. Where that reaches the wall's end, it goes round
    /// the corner if there is one like it in the other wall, else it stops at that wall.
    fn ribbon(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        (wall, start, len): (&str, Mm, Mm),
        every: Mm,
        sill: Option<Mm>,
    ) -> Option<ElementData> {
        let types = &self.cx.types;
        let base = types.window.get(d.type_name.as_ref()?)?.clone();
        // walls of this level by draft: line and thickness
        let line = |i: usize| match &drafts[i].body {
            Body::Ready(ElementData::Wall(w)) if drafts[i].level == d.level => {
                let ty = types.wall.get(drafts[i].type_name.as_ref()?)?;
                Some((grid.wall_track(&w.path)?, ty.thickness))
            }
            _ => None,
        };
        let me = (0..drafts.len()).find(|i| {
            let x = &drafts[*i];
            x.level == d.level && x.ek == ElemKind::Wall && x.name == wall
        })?;
        let (own, _) = line(me)?;
        let long = own.length();
        let apart = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y);
        // ribbons like this one, as stretches
        let like: Vec<Stretch> = drafts
            .iter()
            .filter(|x| x.level == d.level && x.ek == ElemKind::Window)
            .filter(|x| x.type_name == d.type_name)
            .filter_map(|x| match &x.body {
                Body::Hosted {
                    target, sill: s, ..
                } if *s == sill => stretch(grid, drafts, d.level, target),
                _ => None,
            })
            .collect();
        let (mut u, mut corner) = ([start, start + len], [None; 2]);
        for k in 0..2 {
            let (end, out) = if k == 0 { (0.0, -1.0) } else { (long, 1.0) };
            // a wall that ends or passes here holds the end of the ribbon
            if (u[k] - end) * out < -1.0 {
                continue;
            }
            u[k] = end;
            let (p, way) = own.at(end, 0.0);
            let mut stop: Mm = 0.0;
            for i in (0..drafts.len()).filter(|i| *i != me) {
                let Some((l, t)) = line(i) else { continue };
                let (v, w) = l.local(p);
                let whole = l.length();
                if w.abs() > 1.0 || v < -1.0 || v > whole + 1.0 {
                    continue;
                }
                let along = l.at(v, 0.0).1;
                let sin = (way.x * along.y - way.y * along.x).abs();
                if sin < 0.5 {
                    continue; // goes on in the same line
                }
                let first = apart(p, l.a) < 1.0;
                let last = apart(p, l.b) < 1.0;
                let round = like
                    .iter()
                    .any(|(j, s, n)| *j == i && (first && *s < 1.0 || last && s + n > whole - 1.0));
                let square = sin > 0.999 && l.arc.is_none() && own.arc.is_none();
                if !(round && square) {
                    stop = stop.max(t / 2.0 / sin);
                } else if me < i {
                    // this wall runs through to the corner
                    let to = l.at(whole / 2.0, 0.0).0;
                    corner[k] = Some(own.local(to).1 > 0.0);
                    stop = -t / 2.0;
                } else {
                    stop = t / 2.0;
                }
            }
            u[k] -= stop * out;
        }
        let width = u[1] - u[0];
        if width < 6.0 * base.frame.width.max(1.0) {
            let msg = format!(
                "no room for window {}: {width:.0} mm of wall {wall}",
                d.name
            );
            let hint = "give it a longer stretch".to_string();
            self.cx.error(d.loc, "E0111", msg, Some(hint));
            return None;
        }
        let name = format!("{}-{width:.0}", d.type_name.as_deref().unwrap_or_default());
        let mut ty = base;
        ty.frame.panes = (((width / every) - 1e-6).ceil().max(1.0) as u32, 1);
        (ty.width, ty.every) = (width, None);
        let types = &mut self.cx.types;
        let key = |n: &str| (Kind::Window, n.to_string());
        let worn = types.worn.get(&key(d.type_name.as_deref()?)).cloned();
        if let Some(w) = worn {
            types.worn.insert(key(&name), w);
        }
        types.window.entry(name.clone()).or_insert(ty);
        Some(ElementData::Window(Window {
            window_type: name,
            wall: wall.to_string(),
            at: u[0],
            sill,
            corner,
            lies: None,
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn host(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        target: &Target,
        at: Option<&(Mm, Count)>,
        sill: Option<Mm>,
        size: Option<(Mm, Mm)>,
        slot: (u32, u32),
        level: &str,
    ) -> Option<ElementData> {
        let t = &self.cx.types;
        let tn = d.type_name.clone().unwrap_or_default();
        let width = match d.ek {
            ElemKind::Door => t.door.get(&tn)?.width,
            ElemKind::Window => t.window.get(&tn)?.width,
            _ => size?.0,
        };
        let every = t.window.get(&tn).and_then(|x| x.every);
        // (wall name, distance from wall start to span start, span length)
        let found = match target {
            Target::Rooms(a, b) => Some(self.wall_between(grid, drafts, d, [a, b], level)?),
            Target::Facing(n, to) => {
                match super::facing::find(grid, drafts, d.level, (n, *to), level) {
                    Ok((i, start, len)) => Some((drafts[i].name.clone(), start, len)),
                    Err((msg, hint)) => {
                        let (file, span) = (d.loc.file, n.span);
                        self.cx.error(Loc { file, span }, "E0111", msg, Some(hint));
                        return None;
                    }
                }
            }
            _ => stretch(grid, drafts, d.level, target)
                .map(|(i, start, len)| (drafts[i].name.clone(), start, len)),
        };
        let kw = d.ek.as_str();
        let Some((wall, start, len)) = found else {
            let (msg, hint) = match target {
                Target::Axis { axis, .. } => (
                    format!("no wall along {axis} for {kw} {} on {level}", d.name),
                    format!(
                        "add `wall <type> along {axis} …` covering this span, or use `in <wall>`"
                    ),
                ),
                Target::Rooms(..) | Target::Facing(..) => return None, // reported
                Target::Wall(n) => super::facing::in_parts(grid, drafts, d.level, &n.text, level)
                    .unwrap_or_else(|| {
                        (
                            format!("no wall \"{}\" on {level}", n.text),
                            "name a wall of the same level".to_string(),
                        )
                    }),
                Target::Along(axis) => (
                    format!("not one wall along {axis} for {kw} {} on {level}", d.name),
                    format!("say which part: {kw} … on {axis} between … and …, or in <wall>"),
                ),
            };
            let loc = match target {
                Target::Wall(n) => Loc {
                    file: d.loc.file,
                    span: n.span,
                },
                _ => d.loc,
            };
            self.cx.error(loc, "E0111", msg, Some(hint));
            return None;
        };
        if d.ek == ElemKind::Window
            && let Some(every) = every
        {
            return self.ribbon(grid, drafts, d, (&wall, start, len), every, sill);
        }
        let (i, n) = slot;
        let gap = (len - n as Mm * width) / (n as Mm + 1.0);
        let mut local = gap + (i as Mm - 1.0) * (width + gap);
        if let Some((v, count)) = at {
            local = *v;
            let axis = match target {
                Target::Axis { axis, .. } => Some(axis.as_str()),
                _ => None,
            };
            if self.far(grid, drafts, d, (&wall, axis), count) == Some(true) {
                local = len - v - width;
                if let Count::Axis(_, Some(other)) = count
                    && (local - v).abs() > 1.0
                {
                    let msg = format!(
                        "{kw} {}: `at {v}` counted from {other} before 0.1.0; `at {v} from {other}` puts it there",
                        d.name
                    );
                    self.cx.recount.push((d.loc, msg));
                }
            }
        }
        if local < -EPS || local + width > len + EPS {
            let bay = start;
            let room = len - width;
            let start = at.as_ref().map(|a| a.0).filter(|_| room > 0.0);
            let msg = format!(
                "{kw} {} ({width:.0} wide) does not fit in {len:.0} of wall {wall}{}",
                d.name,
                start.map_or(String::new(), |v| format!(" at {v:.0}"))
            );
            // the wall may go on beyond the axis that was named
            let on = Target::Wall(Name {
                text: wall.clone(),
                span: d.loc.span,
            });
            let whole = stretch(grid, drafts, d.level, &on).filter(|_| start.is_some());
            let from = whole.map(|w| (w.2, bay + local - w.1));
            let from = from.filter(|(end, v)| {
                matches!(target, Target::Axis { .. }) && *v >= -EPS && v + width <= end + EPS
            });
            let hint = match start {
                Some(_) if from.is_some() => format!(
                    "`at` is where it starts, {room:.0} at most here; the wall goes on: {kw} … in {wall} at {:.0}",
                    from.map_or(0.0, |x| x.1)
                ),
                Some(_) => format!("`at` is where it starts, {room:.0} at most here"),
                None => "use a smaller type, fewer per bay or another `at`".into(),
            };
            self.cx.warning(d.loc, "W0104", msg, Some(hint));
        }
        let at = start + local;
        Some(match d.ek {
            ElemKind::Door => ElementData::Door(Door {
                door_type: tn,
                wall,
                at,
                into: None,
                hinge: None,
            }),
            ElemKind::Window => ElementData::Window(Window {
                window_type: tn,
                wall,
                at,
                sill,
                corner: [None; 2],
                lies: None,
            }),
            _ => {
                let (width, height) = size?;
                ElementData::Opening(Opening {
                    host: OpeningHost::Wall {
                        wall,
                        at,
                        width,
                        height,
                        sill: sill.unwrap_or(0.0),
                    },
                })
            }
        })
    }

    /// Whether an end of a stretch of `wall` is the one away from its start; reports a side that
    /// is neither.
    fn far(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        (wall, axis): (&str, Option<&str>),
        end: &Count,
    ) -> Option<bool> {
        let host = |w: &&Draft| w.ek == ElemKind::Wall && w.name == wall;
        let Body::Ready(ElementData::Wall(w)) = &on_level(drafts, d.level).find(host)?.body else {
            return None;
        };
        match end {
            Count::Start => Some(false),
            Count::Axis(high, _) => {
                let axis = axis?;
                let (a, b) = ends_on(grid, axis, &w.path)?;
                Some((b >= a) == *high)
            }
            Count::Side(look) => {
                let line = grid.wall_track(&w.path)?;
                let ((a, _), (b, _)) = (line.at(0.0, 0.0), line.at(line.length(), 0.0));
                let (x, y) = (b.x - a.x, b.y - a.y);
                let to = look.dir();
                let on = (x * to.x + y * to.y) / x.hypotenuse(y).max(EPS);
                if on.abs() < 0.2 {
                    let (msg, hint) = match x.abs() > y.abs() {
                        true => ("east-west", "east or west"),
                        false => ("north-south", "north or south"),
                    };
                    let msg = format!("wall {wall} runs {msg}: it has no {} end", look.name());
                    self.cx
                        .error(d.loc, "E0111", msg, Some(format!("say {hint}")));
                    return None;
                }
                Some(on > 0.0)
            }
        }
    }

    /// `door` with its hinges at that end of it.
    fn hangs_on(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        mut door: Door,
        side: Option<Look>,
    ) -> Door {
        let Some(side) = side else { return door };
        let Some(t) = self.cx.types.door.get(&door.door_type) else {
            return door;
        };
        let width = t.width;
        if t.slides || t.frame.panes.0 > 1 {
            let what = if t.slides { "slides" } else { "has two leaves" };
            let msg = format!(
                "door type {} {what}: there is no side to choose",
                door.door_type
            );
            self.cx
                .error(d.loc, "E0110", msg, Some("leave `hinge` out".into()));
            return door;
        }
        let Some(far) = self.far(grid, drafts, d, (&door.wall, None), &Count::Side(side)) else {
            return door;
        };
        let host = |w: &&Draft| w.ek == ElemKind::Wall && w.name == door.wall;
        if let Some(Body::Ready(ElementData::Wall(w))) =
            on_level(drafts, d.level).find(host).map(|w| &w.body)
            && let Some(line) = grid.wall_track(&w.path)
        {
            let u = if far { door.at + width } else { door.at };
            door.hinge = Some(line.at(u, 0.0).0);
        }
        door
    }

    /// The slab named, or the one under the middle of these points.
    fn slab_under(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        boundary: &[Anchor],
        slab: Option<&Name>,
        level: &str,
    ) -> Option<String> {
        let slabs = drafts
            .iter()
            .filter(|s| s.level == d.level && s.ek == ElemKind::Slab);
        let found = match slab {
            Some(n) => slabs
                .into_iter()
                .find(|s| s.name == n.text)
                .map(|s| s.name.clone()),
            None => {
                let pts: Vec<Point2> = boundary
                    .iter()
                    .filter_map(|a| grid.grid.resolve(a))
                    .collect();
                let c = Point2::new(
                    pts.iter().map(|p| p.x).sum::<Mm>() / pts.len() as Mm,
                    pts.iter().map(|p| p.y).sum::<Mm>() / pts.len() as Mm,
                );
                slabs.into_iter().find_map(|s| {
                    let Body::Ready(ElementData::Slab(sl)) = &s.body else {
                        return None;
                    };
                    let poly: Vec<Point2> = sl
                        .boundary
                        .iter()
                        .filter_map(|a| grid.grid.resolve(a))
                        .collect();
                    contains(&poly, c).then(|| s.name.clone())
                })
            }
        };
        if found.is_none() {
            let msg = match slab {
                Some(n) => format!("no slab \"{}\" on {level}", n.text),
                None => format!("no slab under {} {} on {level}", d.ek.as_str(), d.name),
            };
            self.cx.error(
                d.loc,
                "E0111",
                msg,
                Some("add a slab that covers it, or `in <slab>`".into()),
            );
        }
        found
    }
}

/// Even-odd point-in-polygon test.
pub(super) fn contains(poly: &[Point2], p: Point2) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    inside
}

/// Where a wall that lies on `axis` starts and ends along it: one of `along`, or one side of a
/// `loop` or of a way from point to point.
fn ends_on(grid: &Project, axis: &str, path: &WallPath) -> Option<(Mm, Mm)> {
    let g = &grid.grid;
    match path {
        WallPath::Along {
            axis: a, from, to, ..
        } if a == axis => Some((g.axis(from)?.1.position, g.axis(to)?.1.position)),
        WallPath::Between { start, end } => {
            let (d, line) = g.axis(axis)?;
            let along = |x: &Anchor| {
                let q = g.resolve(x)?;
                let q = g.part(axis).map_or(q, |t| t.local(q));
                let (off, at) = match d {
                    AxisDir::X => (q.x, q.y),
                    AxisDir::Y => (q.y, q.x),
                };
                ((off - line.position).abs() < 1.0).then(|| (at * 1e6).round() / 1e6)
            };
            Some((along(start)?, along(end)?))
        }
        _ => None,
    }
}

/// How far from an axis a side of a `loop` may run that is still the wall there (mm): a region drawn in
/// by half a wall, or a wall that moved out with its insulation.
const BESIDE: Mm = 500.0;

/// As [`ends_on`] for a wall that runs beside the axis, and how far from it.
fn ends_beside(grid: &Project, axis: &str, path: &WallPath) -> Option<(Mm, Mm, Mm)> {
    let WallPath::Between { start, end } = path else {
        return None;
    };
    let g = &grid.grid;
    let (d, line) = g.axis(axis)?;
    let place = |x: &Anchor| {
        let q = g.resolve(x)?;
        let q = g.part(axis).map_or(q, |t| t.local(q));
        let (off, at) = match d {
            AxisDir::X => (q.x, q.y),
            AxisDir::Y => (q.y, q.x),
        };
        Some((off - line.position, (at * 1e6).round() / 1e6))
    };
    let (a, b) = (place(start)?, place(end)?);
    let runs = (a.0 - b.0).abs() < 1.0 && a.0.abs() <= BESIDE;
    runs.then_some((a.1, b.1, a.0.abs()))
}

/// The wall that `target` names on a level, and which stretch of it.
fn stretch(grid: &Project, drafts: &[Draft], level: usize, target: &Target) -> Option<Stretch> {
    let mut walls = numbered(drafts, level).filter_map(|(i, w)| {
        let Body::Ready(ElementData::Wall(wall)) = &w.body else {
            return None;
        };
        Some((i, w, wall))
    });
    let on = |wall: &Wall, axis: &str| matches!(&wall.path, WallPath::Along { axis: a, .. } if a == axis);
    match target {
        Target::Rooms(..) | Target::Facing(..) => None,
        Target::Axis { axis, lo, hi } => {
            let mut other = None;
            let mut near: Option<(Mm, Stretch)> = None;
            for (i, _, wall) in walls {
                let Some((a, b)) = ends_on(grid, axis, &wall.path) else {
                    // a loop drawn in is as much shorter at its ends
                    if let Some((a, b, off)) = ends_beside(grid, axis, &wall.path)
                        && lo + BESIDE >= a.min(b)
                        && hi - BESIDE <= a.max(b)
                        && near.is_none_or(|n| off < n.0)
                    {
                        let s = if b >= a { 1.0 } else { -1.0 };
                        let (ua, ub) = ((lo - a) * s, (hi - a) * s);
                        near = Some((off, (i, ua.min(ub), hi - lo)));
                    }
                    continue;
                };
                let slack = if on(wall, axis) { EPS } else { 1.0 };
                if lo + slack < a.min(b) || hi - slack > a.max(b) {
                    continue;
                }
                let s = if b >= a { 1.0 } else { -1.0 };
                let (ua, ub) = ((lo - a) * s, (hi - a) * s);
                let found = Some((i, ua.min(ub), hi - lo));
                if on(wall, axis) {
                    return found;
                }
                other = other.or(found);
            }
            other.or(near.map(|n| n.1))
        }
        Target::Wall(n) => {
            let (i, _, wall) = walls.find(|(_, w, _)| w.name == n.text)?;
            Some((i, 0.0, grid.wall_track(&wall.path)?.length()))
        }
        Target::Along(axis) => {
            let mut all = walls.filter(|(_, _, wall)| on(wall, axis));
            let (i, _, wall) = all.next()?;
            let one = all.next().is_none();
            let len = grid.wall_track(&wall.path)?.length();
            one.then_some((i, 0.0, len))
        }
    }
}

fn set_type(data: &mut ElementData, t: &str) {
    let slot = match data {
        ElementData::Wall(w) => &mut w.wall_type,
        ElementData::Slab(s) => &mut s.slab_type,
        ElementData::Column(c) => &mut c.column_type,
        ElementData::Beam(b) => &mut b.beam_type,
        ElementData::Door(d) => &mut d.door_type,
        ElementData::Window(w) => &mut w.window_type,
        ElementData::Railing(r) => &mut r.railing_type,
        ElementData::Run(r) => &mut r.run_type,
        ElementData::Piece(x) => &mut x.piece_type,
        ElementData::Lift(x) => &mut x.lift_type,
        ElementData::Footing(x) => &mut x.footing_type,
        ElementData::Drain(x) => &mut x.drain_type,
        ElementData::Opening(_)
        | ElementData::Space(_)
        | ElementData::Stair(_)
        | ElementData::Ramp(_)
        | ElementData::Parking(_) => return,
    };
    *slot = t.to_string();
}

/// A length for the dump: rounded to 0.001 mm so float noise does not show.
fn mm(v: Mm) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    format!("{}", if r == 0.0 { 0.0 } else { r })
}

fn pt(p: Option<Point2>) -> String {
    p.map_or_else(|| "(?)".into(), |p| format!("({},{})", mm(p.x), mm(p.y)))
}

pub(super) fn dump(p: &Project) -> String {
    let mut s = format!("building \"{}\"\n", p.name);
    for (d, axes) in [("x", &p.grid.x), ("y", &p.grid.y)] {
        let a: Vec<String> = axes
            .iter()
            .map(|a| format!("{}={}", a.name, a.position))
            .collect();
        s += &format!("grid {d} {}\n", a.join(" "));
    }
    for t in &p.grid.turned {
        let name = |v: &[crate::model::Axis]| {
            let v: Vec<String> = v
                .iter()
                .map(|a| format!("{}={}", a.name, a.position))
                .collect();
            v.join(" ")
        };
        let at = pt(Some(t.at));
        s += &format!(
            "grid turned {} at {at} x {} y {}\n",
            t.degrees,
            name(&t.x),
            name(&t.y)
        );
    }
    for l in &p.levels {
        s += &format!("level {} {}\n", l.name, l.elevation);
    }
    for c in &p.sections {
        s += &format!(
            "section {} along {} offset {} from {} to {} look {} line {} {}\n",
            c.name,
            c.axis,
            c.offset,
            c.from,
            c.to,
            c.look.name(),
            pt(Some(c.line.0)),
            pt(Some(c.line.1))
        );
    }
    let g = &p.grid;
    let arc = |rise: Mm| match rise {
        0.0 => String::new(),
        _ => format!(" arc {}", mm(rise)),
    };
    let bow = |path: &WallPath| match path {
        WallPath::Arc { rise, .. } => arc(*rise),
        _ => String::new(),
    };
    for e in &p.elements {
        // an arc is said by its ends and its rise, not by its chords
        let poly = |b: &[Anchor]| {
            let mut out = Vec::new();
            let mut skip = 0..0;
            for (i, a) in b.iter().enumerate() {
                if skip.contains(&i) {
                    continue;
                }
                out.push(pt(g.resolve(a)));
                if let Some(x) = e.arcs.iter().find(|x| x.from == i) {
                    out.push(format!("arc {}", mm(x.rise)));
                    skip = i + 1..i + x.steps;
                }
            }
            out.join(" ")
        };
        let detail = match &e.data {
            ElementData::Column(c) => {
                let lean = match (c.lean.x, c.lean.y) {
                    (0.0, 0.0) => String::new(),
                    (x, y) => format!(" lean ({},{})", mm(x), mm(y)),
                };
                format!("{} at {}{lean}", c.column_type, pt(g.resolve(&c.at)))
            }
            ElementData::Wall(w) => {
                let (a, b) = p
                    .wall_endpoints(&w.path)
                    .map_or((None, None), |(a, b)| (Some(a), Some(b)));
                let under = if w.under { " under roof" } else { "" };
                format!("{} {}-{}{}{under}", w.wall_type, pt(a), pt(b), bow(&w.path))
                    + &match w.lean == 0.0 {
                        true => String::new(),
                        false => format!(" lean {}", mm(w.lean)),
                    }
            }
            ElementData::Slab(sl) => {
                let fall = sl.pitch.as_ref().map(|f| {
                    let to: Vec<&str> = f.to.iter().map(|l| l.name()).collect();
                    let (percent, eaves) = (f.percent, mm(f.eaves));
                    if let Some(c) = f.curve {
                        return format!(" {c} eaves {eaves}");
                    }
                    format!(" fall {percent} {} eaves {eaves}", to.join(" "))
                });
                let fall = fall.unwrap_or_default();
                format!("{} [{}]{fall}", sl.slab_type, poly(&sl.boundary))
            }
            ElementData::Railing(r) => {
                let (a, b) = p
                    .wall_endpoints(&r.path)
                    .map_or((None, None), |(a, b)| (Some(a), Some(b)));
                let foot = r.foot.map(|[a, b]| format!(" foot {a:.0}..{b:.0}"));
                let foot = foot.unwrap_or_default();
                format!(
                    "{} {}-{}{}{foot}",
                    r.railing_type,
                    pt(a),
                    pt(b),
                    bow(&r.path)
                )
            }
            ElementData::Run(r) => {
                let hang = Clause::Hang(r.hang);
                let ways = r.pieces.iter().map(|w| {
                    let (a, b) = p.wall_endpoints(w).unzip();
                    format!(" {}-{}", pt(a), pt(b))
                });
                let ways: String = ways.collect();
                format!("{}{ways} {hang} gap {}", r.run_type, mm(r.gap))
            }
            ElementData::Beam(b) => format!(
                "{} {}-{}{} top {}",
                b.beam_type,
                pt(g.resolve(&b.start)),
                pt(g.resolve(&b.end)),
                arc(b.rise),
                b.top_offset
            ),
            ElementData::Door(d) => {
                let into = d
                    .into
                    .map_or(String::new(), |q| format!(" into {}", pt(Some(q))));
                let hinge = d
                    .hinge
                    .map_or(String::new(), |q| format!(" hinge {}", pt(Some(q))));
                format!("{} in {} at {}{into}{hinge}", d.door_type, d.wall, mm(d.at))
            }
            ElementData::Window(Window {
                window_type,
                lies: Some(x),
                ..
            }) => format!("{window_type} in {} at {}", x.slab, pt(g.resolve(&x.at))),
            ElementData::Window(w) => format!(
                "{} in {} at {}{}",
                w.window_type,
                w.wall,
                mm(w.at),
                w.sill.map_or(String::new(), |s| format!(" sill {s}"))
            ),
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall {
                    wall,
                    at,
                    width,
                    height,
                    sill,
                } => format!("in {wall} at {} {width}x{height} sill {sill}", mm(*at)),
                OpeningHost::Slab { slab, boundary } => format!("in {slab} [{}]", poly(boundary)),
            },
            ElementData::Space(sp) => format!("{} [{}]", sp.usage, poly(&sp.boundary)),
            ElementData::Piece(x) => {
                let place = match &x.place {
                    PiecePlace::On { side, from: None } => format!("on {}", side.name()),
                    PiecePlace::On {
                        side,
                        from: Some((end, d)),
                    } => format!("on {} from {} {d}", side.name(), end.name()),
                    PiecePlace::Along { side } => format!("along {}", side.name()),
                    PiecePlace::Centre { look } => format!("centre look {}", look.name()),
                    PiecePlace::Before { of } => format!("before {of}"),
                    PiecePlace::Over { of } => format!("over {of}"),
                    PiecePlace::Under { window } => format!("under window {window}"),
                    PiecePlace::Free(x) => format!("at {}", pt(Some(x.back))),
                    PiecePlace::Beside { of, side, nth } => {
                        let side = side.map_or(["left", "right"][*nth as usize & 1], |s| s.name());
                        format!("beside {of} {side}")
                    }
                    PiecePlace::Across { of, nth, count } => {
                        format!("across {of} {} of {count}", nth + 1)
                    }
                    PiecePlace::Spread { nth, count, by, .. } => {
                        format!("spread by {by} {} of {count}", nth + 1)
                    }
                    PiecePlace::Around { of, nth, count } => {
                        format!("around {of} {} of {count}", nth + 1)
                    }
                };
                let gap = x.gap.map_or(String::new(), |g| format!(" gap {g}"));
                format!("{} in {} {place}{gap}", x.piece_type, x.room)
            }
            ElementData::Footing(x) => {
                let under = x.under.as_ref();
                let under = under.map_or(String::new(), |(k, n)| format!(" under {k} {n}"));
                let deep = x.deep.map_or(String::new(), |d| format!(" deep {d}"));
                let place = match &x.base {
                    Base::Pad { at, rotation } if *rotation != 0.0 => {
                        format!("{} rotate {rotation}", pt(g.resolve(at)))
                    }
                    Base::Pad { at, .. } => pt(g.resolve(at)),
                    Base::Strip(path) => p.wall_track(path).map_or(String::new(), |t| {
                        let end = t.at(t.length(), 0.0).0;
                        format!("{}-{}", pt(Some(t.at(0.0, 0.0).0)), pt(Some(end)))
                    }),
                    Base::Raft(all) => {
                        let all: Vec<String> = all.iter().map(|a| pt(g.resolve(a))).collect();
                        all.join(" ")
                    }
                };
                format!("{} {place}{under}{deep}", x.footing_type)
            }
            ElementData::Drain(x) => {
                let [a, b] = [0, 1].map(|i| pt(g.resolve(&x.ends[i])));
                format!("{} on {} {a}-{b}", x.drain_type, x.roof)
            }
            ElementData::Lift(x) => {
                let at = |i: usize| pt(x.car.get(i).and_then(|a| g.resolve(a)));
                format!(
                    "{} in {} {}-{} doors {}-{}",
                    x.lift_type,
                    x.shaft,
                    at(0),
                    at(2),
                    at(0),
                    at(1)
                )
            }
            ElementData::Parking(x) => {
                let (a, b) = p
                    .wall_endpoints(&x.path)
                    .map_or((None, None), |(a, b)| (Some(a), Some(b)));
                format!(
                    "{}-{} bays {}x{} aisle {} {}",
                    pt(a),
                    pt(b),
                    x.bay.0,
                    x.bay.1,
                    x.aisle.name(),
                    x.aisle_width
                )
            }
            ElementData::Ramp(r) => format!(
                "{}-{}{} width {} thickness {}{} to {}",
                pt(g.resolve(&r.start)),
                pt(g.resolve(&r.end)),
                arc(r.rise),
                r.width,
                r.thickness,
                match r.ease > 0.0 {
                    true => format!(" ease {}", r.ease),
                    false => match r.people {
                        Some(l) if l.n > 1 =>
                            format!(" for people, {} legs, landings {}", l.n, l.rest),
                        Some(_) => " for people".to_string(),
                        None => String::new(),
                    },
                },
                r.to_level
            ),
            ElementData::Stair(st) => {
                let back = st.back.map_or(String::new(), |b| {
                    format!(" back beside {} landing {}", mm(b.beside), mm(b.landing))
                });
                let steps = match st.riser == Stair::MAX_RISER {
                    true => String::new(),
                    false => format!(" riser {}", st.riser),
                };
                format!(
                    "{}-{} width {} to {}{back}{steps}",
                    pt(g.resolve(&st.start)),
                    pt(g.resolve(&st.end)),
                    st.width,
                    st.to_level
                )
            }
        };
        s += &format!("{} {detail}\n", e.id());
    }
    s
}

fn article(d: AxisDir) -> &'static str {
    match d {
        AxisDir::X => "an x",
        AxisDir::Y => "a y",
    }
}
