// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Elements, openings, types and materials (phase-1/03).
//!
//! Walls and slabs keep their full profile; openings cut them through IfcOpeningElement and
//! IfcRelVoidsElement, and doors/windows fill an opening of their own (IfcRelFillsElement).

use super::Ifc;
use super::step::{Ref, list, opt, real, s};
use bimowl_core::math::Exact;
use bimowl_core::model::{
    Arc, Edge, Element, ElementData, ElementId, Kind, Layer, OpeningHost, Point2, Project,
    RoomFinish, Shaft, Track, core, ifc_global_id,
};
use bimowl_geom::doors::{Hung, Swing, swing};
use bimowl_geom::furniture::{self, Frame};
use bimowl_geom::roof::{Face, Foot, Pitched};
use bimowl_geom::{Geometry, Item, Prism, Profile, Rake, Slope};
use bimowl_qto::{Measure, Takeoff};
use std::collections::BTreeMap;

/// How the layers of a level wall or slab lie in it: the centre line of a wall, the sense along the
/// axis across the element, and where the first layer starts. The layers of a curved wall are in
/// its type only.
fn laid(
    p: &Project,
    e: &Element,
    it: &Item,
    base: f64,
) -> Option<(Option<Track>, &'static str, f64)> {
    let (first, last) = (it.layers.first()?, it.layers.last()?);
    if it.slope.is_some() || it.rake.is_some() || it.pitched.is_some() {
        return None;
    }
    let ElementData::Wall(w) = &e.data else {
        return Some((None, ".NEGATIVE.", it.solids.first()?.z1 - base));
    };
    let line = p.wall_track(&w.path).filter(|l| l.arc.is_none())?;
    Some(match first.at.0 <= last.at.0 {
        true => (Some(line), ".POSITIVE.", first.at.0),
        false => (Some(line), ".NEGATIVE.", first.at.1),
    })
}

/// A piece of a wall in the coordinates of its centre line.
fn in_wall(s: &Prism, line: Option<&Track>) -> Prism {
    let (Some(line), Profile::Polygon { outer, .. }) = (line, &s.profile) else {
        return s.clone();
    };
    let local = |q: &Point2| {
        let (u, v) = line.local(*q);
        Point2::new(u, v)
    };
    Prism {
        profile: Profile::Polygon {
            outer: outer.iter().map(local).collect(),
            holes: Vec::new(),
        },
        ..*s
    }
}

/// A body of a piece in its own measures, along `line`.
fn own(s: &Prism, line: &Track) -> Prism {
    let to = |q: &Point2| {
        let (u, v) = line.local(*q);
        Point2::new(u, v)
    };
    let ring = |r: &Vec<Point2>| r.iter().map(to).collect();
    let profile = match &s.profile {
        Profile::Polygon { outer, holes } => Profile::Polygon {
            outer: ring(outer),
            holes: holes.iter().map(ring).collect(),
        },
        Profile::Circle { center, radius } => Profile::Circle {
            center: to(center),
            radius: *radius,
        },
    };
    Prism { profile, ..*s }
}

impl Ifc<'_> {
    /// A closed curve; true arcs where `arcs` has them.
    fn curve(&mut self, pts: &[Point2], arcs: &[Arc]) -> Ref {
        let edges = Arc::edges(pts, arcs);
        if edges.iter().all(|e| e.1 == Edge::Line) {
            let mut refs: Vec<Ref> = pts
                .iter()
                .map(|p| {
                    self.st
                        .add("IFCCARTESIANPOINT", &list([real(p.x), real(p.y)]))
                })
                .collect();
            if let Some(&first) = refs.first() {
                refs.push(first);
            }
            return self.st.add("IFCPOLYLINE", &list(&refs));
        }
        let xy = |p: &Point2| list([real(p.x), real(p.y)]);
        let (mut at, mut parts) = (Vec::new(), Vec::new());
        for (p, _) in &edges {
            at.push(xy(p));
        }
        for (i, (_, e)) in edges.iter().enumerate() {
            let (a, b) = (i + 1, (i + 1) % edges.len() + 1);
            parts.push(match e {
                Edge::Line => format!("IFCLINEINDEX(({a},{b}))"),
                Edge::Arc(mid) => {
                    at.push(xy(mid));
                    format!("IFCARCINDEX(({a},{},{b}))", at.len())
                }
            });
        }
        let points = self
            .st
            .add("IFCCARTESIANPOINTLIST2D", &format!("({})", at.join(",")));
        self.st.add(
            "IFCINDEXEDPOLYCURVE",
            &format!("{points},({}),.F.", parts.join(",")),
        )
    }

    /// Profile definition; slab holes are left to openings (`holes` are not written).
    pub(crate) fn profile(&mut self, p: &Profile, arcs: &[Arc]) -> Ref {
        match p {
            Profile::Polygon { outer, holes } => {
                let c = self.curve(outer, arcs);
                if !holes.is_empty() {
                    let inner: Vec<Ref> = holes.iter().map(|h| self.curve(h, arcs)).collect();
                    return self.st.add(
                        "IFCARBITRARYPROFILEDEFWITHVOIDS",
                        &format!(".AREA.,$,{c},{}", list(&inner)),
                    );
                }
                self.st
                    .add("IFCARBITRARYCLOSEDPROFILEDEF", &format!(".AREA.,$,{c}"))
            }
            Profile::Circle { center, radius } => {
                let pt = self
                    .st
                    .add("IFCCARTESIANPOINT", &list([real(center.x), real(center.y)]));
                let pl = self.st.add("IFCAXIS2PLACEMENT2D", &format!("{pt},$"));
                self.st.add(
                    "IFCCIRCLEPROFILEDEF",
                    &format!(".AREA.,$,{pl},{}", real(*radius)),
                )
            }
        }
    }

    /// Extrusion of a prism, z relative to the storey elevation `base`.
    pub(crate) fn solid(&mut self, pr: &Prism, arcs: &[Arc], base: f64) -> Ref {
        let prof = self.profile(&pr.profile, arcs);
        let pos = if pr.z0 - base == 0.0 {
            self.origin
        } else {
            let pt = self.st.add(
                "IFCCARTESIANPOINT",
                &list([real(0.0), real(0.0), real(pr.z0 - base)]),
            );
            self.st.add("IFCAXIS2PLACEMENT3D", &format!("{pt},$,$"))
        };
        let up = self.up();
        self.st.add(
            "IFCEXTRUDEDAREASOLID",
            &format!("{prof},{pos},{up},{}", real(pr.z1 - pr.z0)),
        )
    }

    /// A leaning column: its level cut, extruded along its axis.
    fn raking(&mut self, r: &Rake, base: f64) -> Ref {
        if r.head.is_some() {
            return self.faced(r, base);
        }
        let prof = self.profile(&r.foot, &[]);
        let pt = self.st.add(
            "IFCCARTESIANPOINT",
            &list([0.0, 0.0, r.z0 - base].map(real)),
        );
        let pos = self.st.add("IFCAXIS2PLACEMENT3D", &format!("{pt},$,$"));
        let l = r.length();
        let way = [r.lean.x / l, r.lean.y / l, (r.z1 - r.z0) / l].map(real);
        let way = self.st.add("IFCDIRECTION", &list(way));
        let solid = self.st.add(
            "IFCEXTRUDEDAREASOLID",
            &format!("{prof},{pos},{way},{}", real(l)),
        );
        self.swept(&[solid])
    }

    /// A leaning wall by its faces: foot, head and sides.
    fn faced(&mut self, r: &Rake, base: f64) -> Ref {
        let body = self.faces(r, base);
        self.bodies("Tessellation", &[body])
    }

    fn faces(&mut self, r: &Rake, base: f64) -> Ref {
        let edges = r.edges();
        let low = edges.iter().map(|e| [e.0.x, e.0.y, r.z0 - base]);
        let high = edges.iter().map(|e| [e.1.x, e.1.y, r.z1 - base]);
        self.between(low.chain(high).collect())
    }

    /// A room under a slope: a body for each piece under one plane.
    fn loft(&mut self, pieces: &[Face], base: f64) -> Ref {
        let all: Vec<Ref> = pieces.iter().map(|f| self.wedge(f, base)).collect();
        self.bodies("Tessellation", &all)
    }

    /// From the foot of a face up to its top, which may meet it on one side.
    fn wedge(&mut self, f: &Face, base: f64) -> Ref {
        let n = f.ring.len();
        let mut corners: Vec<[f64; 3]> = Vec::new();
        corners.extend(f.ring.iter().map(|q| [q.x, q.y, f.bottom(*q) - base]));
        // the number of the upper corner over each lower one, from 1
        let mut over: Vec<usize> = Vec::new();
        for (i, q) in f.ring.iter().enumerate() {
            let z = f.top(*q) - base;
            over.push(match z - corners[i][2] > 0.5 {
                true => {
                    corners.push([q.x, q.y, z]);
                    corners.len()
                }
                false => i + 1,
            });
        }
        let mut faces = vec![(1..=n).rev().collect::<Vec<_>>(), over.clone()];
        faces.extend((0..n).map(|i| {
            let j = (i + 1) % n;
            let mut side = vec![i + 1, j + 1, over[j], over[i]];
            side.dedup();
            if side.first() == side.last() {
                side.pop();
            }
            side
        }));
        faces.retain(|f| f.len() > 2);
        let points: Vec<String> = corners.iter().map(|q| list(q.map(real))).collect();
        let points = list(points);
        let points = self.st.add("IFCCARTESIANPOINTLIST3D", &points);
        let faces: Vec<Ref> = (faces.into_iter())
            .map(|f| self.st.add("IFCINDEXEDPOLYGONALFACE", &list(f)))
            .collect();
        self.st.add(
            "IFCPOLYGONALFACESET",
            &format!("{points},.T.,{},$", list(&faces)),
        )
    }

    /// The body between a lower ring and an upper one of as many corners.
    pub(crate) fn between(&mut self, corners: Vec<[f64; 3]>) -> Ref {
        let n = corners.len() / 2;
        let points: Vec<String> = corners.iter().map(|q| list(q.map(real))).collect();
        let points = list(points);
        let points = self.st.add("IFCCARTESIANPOINTLIST3D", &points);
        let mut faces = vec![(1..=n).rev().collect::<Vec<_>>(), (n + 1..=2 * n).collect()];
        faces.extend((0..n).map(|i| {
            let j = (i + 1) % n;
            vec![i + 1, j + 1, n + j + 1, n + i + 1]
        }));
        let faces: Vec<Ref> = faces
            .into_iter()
            .map(|f| self.st.add("IFCINDEXEDPOLYGONALFACE", &list(f)))
            .collect();
        self.st.add(
            "IFCPOLYGONALFACESET",
            &format!("{points},.T.,{},$", list(&faces)),
        )
    }

    /// Pieces under planes that fall.
    fn pitched(&mut self, p: &Pitched, base: f64) -> Ref {
        // holes are openings, as in other hosts
        let faces = p.whole().iter();
        let solids: Vec<Ref> = faces.map(|f| self.face(f, base)).collect();
        self.swept(&solids)
    }

    /// A roof face: its outline in its own plane, extruded upright. A piece of a wall: its side,
    /// extruded across.
    fn face(&mut self, f: &Face, base: f64) -> Ref {
        let dir = |v: [f64; 3]| list(v.map(real));
        let g = f.climb.x.hypotenuse(f.climb.y);
        let (outer, origin, z, x, way, depth) = match f.foot {
            Foot::Under(t) => {
                let l = g.hypotenuse(1.0);
                let z = [-f.climb.x / l, -f.climb.y / l, 1.0 / l];
                // level, square to the way up
                let x = match g > 1e-9 {
                    true => [f.climb.y / g, -f.climb.x / g, 0.0],
                    false => [1.0, 0.0, 0.0],
                };
                let y = [-z[2] * x[1], z[2] * x[0], z[0] * x[1] - z[1] * x[0]];
                let o = [f.at.x, f.at.y, f.z - t];
                let local = |q: &Point2| {
                    let d = [q.x - o[0], q.y - o[1], f.top(*q) - t - o[2]];
                    let on = |v: [f64; 3]| d[0] * v[0] + d[1] * v[1] + d[2] * v[2];
                    Point2::new(on(x), on(y))
                };
                let ring: Vec<Point2> = f.ring.iter().map(local).collect();
                (ring, o, z, x, [0.0, y[2], z[2]], t)
            }
            Foot::Level(_) | Foot::Falls { .. } => {
                // along the wall, and to its right
                let (u, side) = f.side();
                let r = Point2::new(u.y, -u.x);
                let across = f.ring.iter();
                let across = across.map(|q| (q.x - f.at.x) * r.x + (q.y - f.at.y) * r.y);
                let (r0, r1) = across.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
                let o = [f.at.x + r.x * r0, f.at.y + r.y * r0, 0.0];
                let (z, x) = ([r.x, r.y, 0.0], [u.x, u.y, 0.0]);
                (side, o, z, x, [0.0, 0.0, 1.0], r1 - r0)
            }
        };
        let lift = |q: &Point2| match f.foot {
            Foot::Under(_) => *q,
            _ => Point2::new(q.x, q.y - base),
        };
        let outer = outer.iter().map(lift).collect();
        let origin = match f.foot {
            Foot::Under(_) => [origin[0], origin[1], origin[2] - base],
            _ => origin,
        };
        let holes = Vec::new();
        let prof = self.profile(&Profile::Polygon { outer, holes }, &[]);
        let pt = self.st.add("IFCCARTESIANPOINT", &dir(origin));
        let (z, x) = (dir(z), dir(x));
        let z = self.st.add("IFCDIRECTION", &z);
        let x = self.st.add("IFCDIRECTION", &x);
        let pos = self.st.add("IFCAXIS2PLACEMENT3D", &format!("{pt},{z},{x}"));
        let way = self.st.add("IFCDIRECTION", &dir(way));
        let args = format!("{prof},{pos},{way},{}", real(depth));
        self.st.add("IFCEXTRUDEDAREASOLID", &args)
    }

    fn swept(&mut self, solids: &[Ref]) -> Ref {
        self.bodies("SweptSolid", solids)
    }

    pub(crate) fn bodies(&mut self, how: &str, solids: &[Ref]) -> Ref {
        let rep = self.st.add(
            "IFCSHAPEREPRESENTATION",
            &format!("{},'Body','{how}',{}", self.body, list(solids)),
        );
        self.st
            .add("IFCPRODUCTDEFINITIONSHAPE", &format!("$,$,({rep})"))
    }

    pub(crate) fn up(&mut self) -> Ref {
        if let Some(r) = self.up_dir {
            return r;
        }
        let r = self.st.add("IFCDIRECTION", "(0.,0.,1.)");
        self.up_dir = Some(r);
        r
    }

    pub(crate) fn shape(&mut self, prisms: &[Prism], arcs: &[Arc], base: f64) -> Ref {
        let solids: Vec<Ref> = prisms.iter().map(|p| self.solid(p, arcs, base)).collect();
        self.swept(&solids)
    }

    /// A ramp: its long side, extruded across.
    fn leaning(&mut self, s: &Slope, base: f64) -> Ref {
        let l = s.length().max(1e-9);
        let u = s.line.at(0.0, 0.0).1;
        // to the right of the way up
        let r = Point2::new(u.y, -u.x);
        let (lo, hi, t) = (s.za - base, s.zb - base, s.thickness);
        let side = Profile::Polygon {
            outer: vec![
                Point2::new(0.0, lo - t),
                Point2::new(l, hi - t),
                Point2::new(l, hi),
                Point2::new(0.0, lo),
            ],
            holes: Vec::new(),
        };
        let prof = self.profile(&side, &[]);
        let half = s.width / 2.0;
        let corner = [s.line.a.x - r.x * half, s.line.a.y - r.y * half, 0.0].map(real);
        let pt = self.st.add("IFCCARTESIANPOINT", &list(corner));
        let across = self
            .st
            .add("IFCDIRECTION", &list([r.x, r.y, 0.0].map(real)));
        let along = self
            .st
            .add("IFCDIRECTION", &list([u.x, u.y, 0.0].map(real)));
        let pos = self
            .st
            .add("IFCAXIS2PLACEMENT3D", &format!("{pt},{across},{along}"));
        let up = self.up();
        let solid = self.st.add(
            "IFCEXTRUDEDAREASOLID",
            &format!("{prof},{pos},{up},{}", real(s.width)),
        );
        self.swept(&[solid])
    }

    /// Shape of an element: its parts if they are wanted and there are any.
    fn detailed(&mut self, it: &Item, base: f64) -> Ref {
        if self.detail && !it.parts.is_empty() {
            let mut all: Vec<Ref> = Vec::new();
            let mut rakes = Vec::new();
            for part in &it.parts {
                all.extend(part.solids.iter().map(|s| self.solid(s, &[], base)));
                all.extend(part.faces.iter().map(|f| self.face(f, base)));
                rakes.extend(&part.rakes);
            }
            if !rakes.is_empty() {
                // one body is of one sort
                let level = it.parts.iter().flat_map(|x| &x.solids).map(|s| Rake {
                    foot: s.profile.clone(),
                    lean: Point2::new(0.0, 0.0),
                    head: None,
                    z0: s.z0,
                    z1: s.z1,
                });
                let level: Vec<Rake> = level.filter(|_| it.kind == Kind::Stair).collect();
                let all = rakes.into_iter().chain(&level);
                let all: Vec<Ref> = all.map(|r| self.faces(r, base)).collect();
                return self.bodies("Tessellation", &all);
            }
            self.swept(&all)
        } else if let Some(p) = &it.pitched {
            self.pitched(p, base)
        } else if let Some(r) = &it.rake {
            self.raking(r, base)
        } else {
            self.shape(&it.solids, &it.arcs, base)
        }
    }

    /// The place of a door on its storey.
    fn placed(&mut self, storey: Ref, x: &Swing) -> Ref {
        let at = [x.corner.x, x.corner.y, 0.0].map(real);
        let at = self.st.add("IFCCARTESIANPOINT", &list(at));
        let up = self.up();
        let right = [x.open.y, -x.open.x + 0.0, 0.0].map(real);
        let right = self.st.add("IFCDIRECTION", &list(right));
        let at = self
            .st
            .add("IFCAXIS2PLACEMENT3D", &format!("{at},{up},{right}"));
        self.st.add("IFCLOCALPLACEMENT", &format!("{storey},{at}"))
    }

    fn rel(&mut self, entity: &str, path: &str, a: Ref, b: Ref) {
        let g = self.gid(path);
        self.st.add(entity, &format!("{g},$,$,$,{a},{b}"));
    }

    /// Writes every element of the model and the relations around it; returns the product
    /// entity of each element ID (openings excluded).
    pub fn elements(&mut self, g: &Geometry) -> BTreeMap<String, Ref> {
        let mut products = BTreeMap::new();
        let p = self.p;
        let ns = p.name.clone();
        let top = p.levels.last().map(|l| l.name.clone());
        // per level: contained elements and spaces
        let mut contained: Vec<Vec<Ref>> = vec![Vec::new(); p.levels.len()];
        let mut spaces: Vec<Vec<Ref>> = vec![Vec::new(); p.levels.len()];
        // (kind, type name) → occurrences
        let mut typed: Typed = BTreeMap::new();
        // (level, wall/slab name) → entity, for voids
        let mut hosts: BTreeMap<(String, String), Ref> = BTreeMap::new();
        let mut pending: Vec<(usize, &Element, &Item)> = Vec::new();
        let spots: BTreeMap<usize, Frame> = (furniture::frames(p, &g.items).into_iter())
            .filter_map(|(i, f)| Some((i, f.ok()?)))
            .collect();
        for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
            let li = p.levels.iter().position(|l| l.name == e.level).unwrap_or(0);
            let (_, pl_storey) = self.storeys[li];
            let base = p.levels[li].elevation;
            let id = e.id();
            let gid = s(&ifc_global_id(&ns, &id));
            let (name, tag) = (s(&e.name), s(id.as_str()));
            let balcony = matches!(&e.data, ElementData::Slab(x) if x.balcony);
            match &e.data {
                ElementData::Wall(_)
                | ElementData::Slab(_)
                | ElementData::Column(_)
                | ElementData::Beam(_)
                | ElementData::Stair(_)
                | ElementData::Ramp(_)
                | ElementData::Footing(_)
                | ElementData::Railing(_) => {
                    let laid = laid(p, e, it, base);
                    let line = laid.as_ref().and_then(|l| l.0.as_ref());
                    let pl = match line {
                        Some(line) => self.along(pl_storey, line),
                        None => self.placement(Some(pl_storey), 0.0),
                    };
                    let shape = match (&it.slope, &it.rake, &it.pitched) {
                        _ if line.is_some() => {
                            let own = it.solids.iter().map(|s| in_wall(s, line));
                            self.shape(&own.collect::<Vec<_>>(), &[], base)
                        }
                        (.., Some(p)) => self.pitched(p, base),
                        (Some(s), ..) => self.leaning(s, base),
                        (_, Some(r), _) => self.raking(r, base),
                        // its holes are openings of their own
                        _ if e.kind() == Kind::Slab => {
                            let whole = |s: &Prism| {
                                let mut s = s.clone();
                                if let Profile::Polygon { holes, .. } = &mut s.profile {
                                    holes.clear();
                                }
                                s
                            };
                            let own: Vec<Prism> = it.solids.iter().map(whole).collect();
                            self.shape(&own, &it.arcs, base)
                        }
                        _ => self.detailed(it, base),
                    };
                    let (ent, pt) = match e.kind() {
                        Kind::Wall => ("IFCWALL", ".NOTDEFINED."),
                        // a floor to other programs: Revit has no category for USERDEFINED
                        Kind::Slab if balcony => ("IFCSLAB", ".FLOOR."),
                        Kind::Slab if Some(&e.level) == top.as_ref() => ("IFCSLAB", ".ROOF."),
                        Kind::Slab => ("IFCSLAB", ".FLOOR."),
                        Kind::Column => ("IFCCOLUMN", ".COLUMN."),
                        Kind::Beam => ("IFCBEAM", ".BEAM."),
                        Kind::Railing => ("IFCRAILING", ".GUARDRAIL."),
                        Kind::Footing => match footing(p, e.type_name()) {
                            Sort::Pad => ("IFCFOOTING", ".PAD_FOOTING."),
                            Sort::Strip => ("IFCFOOTING", ".STRIP_FOOTING."),
                            Sort::Raft => ("IFCSLAB", ".BASESLAB."),
                        },
                        Kind::Ramp if it.slope.as_ref().is_some_and(|s| s.line.arc.is_some()) => {
                            ("IFCRAMP", ".SPIRAL_RAMP.")
                        }
                        Kind::Ramp => ("IFCRAMP", ".STRAIGHT_RUN_RAMP."),
                        _ if matches!(&e.data, ElementData::Stair(s) if s.back.is_some()) => {
                            ("IFCSTAIR", ".HALF_TURN_STAIR.")
                        }
                        _ => ("IFCSTAIR", ".STRAIGHT_RUN_STAIR."),
                    };
                    // ObjectType tells our own import that it is a balcony or a raft
                    let sort = match (balcony, pt) {
                        (true, _) => "'BALCONY'",
                        (_, ".BASESLAB.") => "'RAFT'",
                        _ => "$",
                    };
                    let r = self.st.add(
                        ent,
                        &format!("{gid},$,{name},$,{sort},{pl},{shape},{tag},{pt}"),
                    );
                    products.insert(id.to_string(), r);
                    contained[li].push(r);
                    if matches!(e.kind(), Kind::Wall | Kind::Slab) {
                        hosts.insert((e.level.clone(), e.name.clone()), r);
                    }
                    if let Some(t) = e.type_name() {
                        let key = (e.kind(), t.to_string(), "");
                        if let Some((_, sense, start)) = laid {
                            let of = self.laid.entry((e.kind(), t.to_string())).or_default();
                            of.entry((sense, real(start))).or_default().push(r);
                        }
                        typed.entry(key).or_default().push(r);
                    }
                }
                ElementData::Run(r) => {
                    let pl = self.placement(Some(pl_storey), 0.0);
                    let shape = self.run(r, it, base);
                    let (ent, sort) = super::runs::class(r.kind);
                    let r = self.st.add(
                        ent,
                        &format!("{gid},$,{name},$,$,{pl},{shape},{tag},{sort}"),
                    );
                    products.insert(id.to_string(), r);
                    contained[li].push(r);
                    let ty = e.type_name().unwrap_or_default().to_string();
                    typed.entry((e.kind(), ty, "")).or_default().push(r);
                }
                ElementData::Piece(x) => {
                    // one without a place has no body to write
                    let Some(t) = p
                        .types
                        .piece(&x.piece_type)
                        .filter(|_| !it.parts.is_empty())
                    else {
                        continue;
                    };
                    // from the middle of its back, its front along Y
                    let Some(f) = spots.get(&i) else {
                        continue;
                    };
                    let line = Track::line(f.back, f.at(1000.0, 0.0));
                    let pl = self.along(pl_storey, &line);
                    let bodies: Vec<&Prism> = match self.detail {
                        true => it.parts.iter().flat_map(|x| &x.solids).collect(),
                        false => it.solids.iter().collect(),
                    };
                    let bodies: Vec<Prism> = bodies.iter().map(|s| own(s, &line)).collect();
                    let shape = self.shape(&bodies, &[], base);
                    let (ent, sort) = super::runs::piece(t.shape);
                    let what = s(t.shape);
                    let r = self.st.add(
                        ent,
                        &format!("{gid},$,{name},$,{what},{pl},{shape},{tag},{sort}"),
                    );
                    products.insert(id.to_string(), r);
                    contained[li].push(r);
                    self.spot(&id, r, f, t.width);
                    let key = (Kind::Piece, x.piece_type.clone(), "");
                    typed.entry(key).or_default().push(r);
                }
                ElementData::Drain(x) => {
                    let pl = self.placement(Some(pl_storey), 0.0);
                    let shape = self.way(x, it, base);
                    let (class, sort, part) = super::runs::rain(x.part);
                    // read back by our own import
                    let side = x
                        .side
                        .map_or("$".into(), |w| s(&format!("side {}", w.name())));
                    let r = self.st.add(
                        class,
                        &format!("{gid},$,{name},{side},'{part}',{pl},{shape},{tag},{sort}"),
                    );
                    products.insert(id.to_string(), r);
                    contained[li].push(r);
                    let ty = e.type_name().unwrap_or_default().to_string();
                    typed.entry((Kind::Drain, ty, part)).or_default().push(r);
                }
                ElementData::Lift(_) => {
                    let pl = self.placement(Some(pl_storey), 0.0);
                    let shape = self.shape(&it.solids, &it.arcs, base);
                    let r = self.st.add(
                        "IFCTRANSPORTELEMENT",
                        &format!("{gid},$,{name},$,$,{pl},{shape},{tag},.ELEVATOR."),
                    );
                    products.insert(id.to_string(), r);
                    contained[li].push(r);
                    let ty = e.type_name().unwrap_or_default().to_string();
                    typed.entry((Kind::Lift, ty, "")).or_default().push(r);
                }
                ElementData::Parking(x) => {
                    let pl = self.placement(Some(pl_storey), 0.0);
                    let shape = self.shape(&it.solids, &it.arcs, base);
                    // read back by our own import
                    let what = s(&format!(
                        "bays {}x{} aisle {} {}",
                        x.bay.0,
                        x.bay.1,
                        x.aisle.name(),
                        x.aisle_width
                    ));
                    let bays = s(&format!("{} parking bays", it.solids.len()));
                    let r = self.st.add(
                        "IFCSPACE",
                        &format!(
                            "{gid},$,{name},{what},$,{pl},{shape},{bays},.ELEMENT.,.PARKING.,$"
                        ),
                    );
                    products.insert(id.to_string(), r);
                    spaces[li].push(r);
                }
                ElementData::Space(sp) => {
                    let pl = self.placement(Some(pl_storey), 0.0);
                    let shape = match it.loft.is_empty() {
                        true => self.shape(&it.solids, &it.arcs, base),
                        false => self.loft(&it.loft, base),
                    };
                    let r = self.st.add(
                        "IFCSPACE",
                        &format!(
                            "{gid},$,{name},$,$,{pl},{shape},{},.ELEMENT.,.SPACE.,$",
                            opt(&sp.usage)
                        ),
                    );
                    products.insert(id.to_string(), r);
                    spaces[li].push(r);
                    let finish = p.worn(e);
                    if let Some(f) = finish {
                        self.coverings((id.as_str(), r), f, it, (pl_storey, base));
                    }
                }
                _ => pending.push((li, e, it)),
            }
        }
        // openings, doors and windows, after their hosts exist
        for (li, e, it) in pending {
            let (_, pl_storey) = self.storeys[li];
            let base = p.levels[li].elevation;
            let id = e.id();
            let host_name = match &e.data {
                ElementData::Door(d) => d.wall.clone(),
                ElementData::Window(w) => match &w.lies {
                    Some(l) => l.slab.clone(),
                    None => w.wall.clone(),
                },
                ElementData::Opening(o) => match &o.host {
                    OpeningHost::Wall { wall, .. } => wall.clone(),
                    OpeningHost::Slab { slab, .. } => slab.clone(),
                },
                _ => continue,
            };
            let Some(&host) = hosts.get(&(e.level.clone(), host_name)) else {
                continue;
            };
            let is_fill = matches!(e.kind(), Kind::Door | Kind::Window);
            let opath = if is_fill {
                format!("{id}/opening")
            } else {
                id.to_string()
            };
            let pl = self.placement(Some(pl_storey), 0.0);
            let shape = match &it.rake {
                Some(r) => self.raking(r, base),
                None => self.shape(&it.solids, &it.arcs, base),
            };
            let og = self.gid(&opath);
            let oname = if is_fill {
                s(&format!("{} opening", e.name))
            } else {
                s(&e.name)
            };
            let opening = self.st.add(
                "IFCOPENINGELEMENT",
                &format!("{og},$,{oname},$,$,{pl},{shape},{},.OPENING.", s(&opath)),
            );
            self.rel(
                "IFCRELVOIDSELEMENT",
                &format!("rel/voids/{opath}"),
                host,
                opening,
            );
            if !is_fill {
                self.shaft(e, opening);
                continue;
            }
            let t = &p.types;
            // a door stands in a place of its own: y is the way it opens
            let swing = match &e.data {
                ElementData::Door(d) => swing(t, d, it),
                _ => None,
            };
            let (pl, shape) = match &swing {
                Some(x) => (self.placed(pl_storey, x), self.detailed(&x.local(it), base)),
                None => (
                    self.placement(Some(pl_storey), 0.0),
                    self.detailed(it, base),
                ),
            };
            let gid = s(&ifc_global_id(&ns, &id));
            let tn = e.type_name().unwrap_or_default().to_string();
            let turns = opens(t, &tn, swing);
            let r = if e.kind() == Kind::Door {
                let (w, h) = t.door.get(&tn).map_or((0.0, 0.0), |d| (d.width, d.height));
                self.st.add(
                    "IFCDOOR",
                    &format!(
                        "{gid},$,{},$,$,{pl},{shape},{},{},{},.DOOR.,{},$",
                        s(&e.name),
                        s(id.as_str()),
                        real(h),
                        real(w),
                        turns
                    ),
                )
            } else {
                let (w, h) = t
                    .window
                    .get(&tn)
                    .map_or((0.0, 0.0), |d| (d.width, d.height));
                self.st.add(
                    "IFCWINDOW",
                    &format!(
                        "{gid},$,{},$,$,{pl},{shape},{},{},{},.WINDOW.,.NOTDEFINED.,$",
                        s(&e.name),
                        s(id.as_str()),
                        real(h),
                        real(w)
                    ),
                )
            };
            self.rel("IFCRELFILLSELEMENT", &format!("rel/fills/{id}"), opening, r);
            products.insert(id.to_string(), r);
            contained[li].push(r);
            let turns = if e.kind() == Kind::Door { turns } else { "" };
            typed.entry((e.kind(), tn, turns)).or_default().push(r);
        }
        // holes for runs; ObjectType tells our own import that no line of the model asks for them
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for x in &g.passes {
            let e = &p.elements[x.wall];
            let li = p.levels.iter().position(|l| l.name == e.level).unwrap_or(0);
            let Some(&host) = hosts.get(&(e.level.clone(), e.name.clone())) else {
                continue;
            };
            let run = &p.elements[x.runs[0]];
            let mut path = format!("{}/hole/{}/{}", e.id(), run.kind(), run.name);
            let n = seen.entry(path.clone()).or_default();
            *n += 1;
            if *n > 1 {
                path = format!("{path}.{n}");
            }
            let pl = self.placement(Some(self.storeys[li].1), 0.0);
            let shape = self.shape(&x.bodies, &[], p.levels[li].elevation);
            let og = self.gid(&path);
            let name = s(&format!("{} hole", run.name));
            let opening = self.st.add(
                "IFCOPENINGELEMENT",
                &format!(
                    "{og},$,{name},$,'SLEEVE',{pl},{shape},{},.OPENING.",
                    s(&path)
                ),
            );
            let rel = format!("rel/voids/{path}");
            self.rel("IFCRELVOIDSELEMENT", &rel, host, opening);
        }
        let points = self.fitted(g, &mut contained);
        let heating = self.heating(g, &mut contained, &mut products);
        self.extract(g, &mut contained, &mut products);
        for li in 0..p.levels.len() {
            let (storey, _) = self.storeys[li];
            let lname = p.levels[li].name.clone();
            if !contained[li].is_empty() {
                let g = self.gid(&format!("rel/contains/{lname}"));
                self.st.add(
                    "IFCRELCONTAINEDINSPATIALSTRUCTURE",
                    &format!("{g},$,$,$,{},{storey}", list(&contained[li])),
                );
            }
            if !spaces[li].is_empty() {
                let g = self.gid(&format!("rel/spaces/{lname}"));
                self.st.add(
                    "IFCRELAGGREGATES",
                    &format!("{g},$,$,$,{storey},{}", list(&spaces[li])),
                );
            }
        }
        let columns: Vec<Ref> = typed
            .iter()
            .filter(|((k, ..), _)| *k == Kind::Column)
            .flat_map(|(_, v)| v.iter().copied())
            .collect();
        // with works they get it together with their status
        if self.p.works.is_none() {
            self.bearing(&columns);
        }
        self.types(typed);
        self.systems(&products, &heating);
        self.circuits(g, &points, &products);
        products
    }

    /// The placement of a wall in its storey: x along its centre line, y to its left.
    fn along(&mut self, storey: Ref, line: &Track) -> Ref {
        let (o, u) = line.at(0.0, 0.0);
        let pt = self
            .st
            .add("IFCCARTESIANPOINT", &list([o.x, o.y, 0.0].map(real)));
        let x = self
            .st
            .add("IFCDIRECTION", &list([u.x, u.y, 0.0].map(real)));
        let up = self.up();
        let at = self
            .st
            .add("IFCAXIS2PLACEMENT3D", &format!("{pt},{up},{x}"));
        self.st.add("IFCLOCALPLACEMENT", &format!("{storey},{at}"))
    }

    /// What a room wears, as coverings of its space: the ceiling with its body, floor and walls
    /// by their area only (`quantities`).
    fn coverings(
        &mut self,
        (room, space): (&str, Ref),
        finish: &RoomFinish,
        it: &Item,
        (storey, base): (Ref, f64),
    ) {
        let each = [
            ("floor", &finish.floor, ".FLOORING."),
            ("walls", &finish.walls, ".CLADDING."),
            ("ceiling", &finish.ceiling, ".CEILING."),
            ("skirting", &finish.skirting, ".SKIRTINGBOARD."),
        ];
        let mut made = Vec::new();
        for (on, material, sort) in each {
            let Some(material) = material else { continue };
            let path = format!("{room}/{on}");
            let g = self.gid(&path);
            let body = it.parts.first().filter(|_| on == "ceiling");
            let (pl, shape) = match body {
                Some(b) => {
                    let pl = self.placement(Some(storey), 0.0).to_string();
                    let shape = match b.faces.is_empty() {
                        true => self.shape(&b.solids, &it.arcs, base),
                        false => self.loft(&b.faces, base),
                    };
                    (pl, shape.to_string())
                }
                None => ("$".to_string(), "$".to_string()),
            };
            let r = self.st.add(
                "IFCCOVERING",
                &format!("{g},$,{},$,$,{pl},{shape},{},{sort}", s(on), s(&path)),
            );
            self.worn.entry(material.clone()).or_default().push(r);
            if let Some(every) = finish.warm.filter(|_| on == "floor") {
                let one = self.measure("PipesEvery", every);
                let g = self.gid(&format!("{path}/warm"));
                let set = format!("{g},$,'Bimowl_WarmFloor',$,({one})");
                let set = self.st.add("IFCPROPERTYSET", &set);
                let rel = format!("{path}/warm/rel");
                self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[r], set);
            }
            self.covers.insert(path, r);
            made.push(r);
        }
        if !made.is_empty() {
            let g = self.gid(&format!("rel/covers/{room}"));
            self.st.add(
                "IFCRELCOVERSSPACES",
                &format!("{g},$,$,$,{space},{}", list(&made)),
            );
            let g = self.gid(&format!("rel/contains/{room}"));
            self.st.add(
                "IFCRELCONTAINEDINSPATIALSTRUCTURE",
                &format!("{g},$,$,$,{},{space}", list(&made)),
            );
        }
    }

    /// Base quantities (`Qto_*BaseQuantities`) of every product, from the takeoff: lengths
    /// in mm (project unit), areas in m2, volumes in m3.
    pub fn quantities(&mut self, t: &Takeoff, products: &BTreeMap<String, Ref>) {
        use Measure::*;
        for r in &t.rows {
            let Some(&product) = products.get(r.id.as_str()) else {
                continue;
            };
            let (set, names): (&str, &[(Measure, &str)]) = match r.kind {
                Kind::Wall => (
                    "Qto_WallBaseQuantities",
                    &[
                        (Length, "Length"),
                        (Height, "Height"),
                        (GrossSideArea, "GrossSideArea"),
                        (NetSideArea, "NetSideArea"),
                        (Volume, "NetVolume"),
                    ],
                ),
                Kind::Slab => (
                    "Qto_SlabBaseQuantities",
                    &[
                        (Area, "NetArea"),
                        (Perimeter, "Perimeter"),
                        (Volume, "NetVolume"),
                    ],
                ),
                Kind::Column => (
                    "Qto_ColumnBaseQuantities",
                    &[(Length, "Length"), (Volume, "NetVolume")],
                ),
                Kind::Beam => (
                    "Qto_BeamBaseQuantities",
                    &[(Length, "Length"), (Volume, "NetVolume")],
                ),
                Kind::Door => ("Qto_DoorBaseQuantities", &[(Area, "Area")]),
                Kind::Window => ("Qto_WindowBaseQuantities", &[(Area, "Area")]),
                Kind::Piece | Kind::Lift | Kind::Cable | Kind::Lamp => continue,
                Kind::Drain => ("Qto_PipeSegmentBaseQuantities", &[(Length, "Length")]),
                Kind::Footing if r.get(Length).is_none() && raft(self.p, &r.type_name) => (
                    "Qto_SlabBaseQuantities",
                    &[(Area, "NetArea"), (Volume, "NetVolume")],
                ),
                Kind::Footing => (
                    "Qto_FootingBaseQuantities",
                    &[(Length, "Length"), (Volume, "NetVolume")],
                ),
                Kind::Parking => ("Qto_SpaceBaseQuantities", &[(Area, "GrossFloorArea")]),
                Kind::Space => (
                    "Qto_SpaceBaseQuantities",
                    &[
                        (Area, "GrossFloorArea"),
                        (NetArea, "NetFloorArea"),
                        (Perimeter, "GrossPerimeter"),
                        (Volume, "GrossVolume"),
                    ],
                ),
                Kind::Stair => (
                    "Qto_StairBaseQuantities",
                    &[
                        (Length, "Length"),
                        (Risers, "NumberOfRiser"),
                        (Volume, "NetVolume"),
                    ],
                ),
                // the standard has a set for ramp flights only
                Kind::Ramp => (
                    "Bimowl_RampQuantities",
                    &[(Length, "Length"), (Area, "NetArea"), (Volume, "NetVolume")],
                ),
                Kind::Railing => ("Qto_RailingBaseQuantities", &[(Length, "Length")]),
                Kind::Duct => (
                    "Qto_DuctSegmentBaseQuantities",
                    &[(Length, "Length"), (Surface, "OuterSurfaceArea")],
                ),
                Kind::Pipe => (
                    "Qto_PipeSegmentBaseQuantities",
                    &[(Length, "Length"), (Surface, "OuterSurfaceArea")],
                ),
                // the standard set has no length
                Kind::Tray => ("Bimowl_TrayQuantities", &[(Length, "Length")]),
                Kind::Opening => continue,
            };
            let mut qs = Vec::new();
            for &(m, name) in names {
                let Some(v) = r.get(m) else { continue };
                let (ent, v) = match m.unit() {
                    "m" => ("IFCQUANTITYLENGTH", v * 1000.0),
                    "m2" => ("IFCQUANTITYAREA", v),
                    "m3" => ("IFCQUANTITYVOLUME", v),
                    _ => ("IFCQUANTITYCOUNT", v),
                };
                qs.push(self.st.add(ent, &format!("{},$,$,{},$", s(name), real(v))));
            }
            // an outlet has a count and nothing else
            if qs.is_empty() {
                continue;
            }
            let id = r.id.as_str();
            let g = self.gid(&format!("{id}/qto"));
            let q = self.st.add(
                "IFCELEMENTQUANTITY",
                &format!("{g},$,{},$,'BaseQuantities',{}", s(set), list(&qs)),
            );
            self.rel_many(
                "IFCRELDEFINESBYPROPERTIES",
                &format!("rel/qto/{id}"),
                &[product],
                q,
            );
        }
        // the standard has no word for what is high enough under a slope
        for r in &t.rows {
            let (Some(&product), Some(v)) = (products.get(r.id.as_str()), r.get(HighArea)) else {
                continue;
            };
            let (id, v) = (r.id.as_str(), real(v));
            let args = format!("'HighFloorArea',$,$,{v},$");
            let q = self.st.add("IFCQUANTITYAREA", &args);
            let g = self.gid(&format!("{id}/qto/high"));
            let args = format!("{g},$,'Bimowl_SpaceQuantities',$,$,({q})");
            let q = self.st.add("IFCELEMENTQUANTITY", &args);
            let rel = format!("rel/qto/high/{id}");
            self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[product], q);
        }
        for (face, r) in &t.layers {
            let path = format!("{}/{}", r.id.as_str(), face.name());
            let (Some(&product), Some(area)) = (self.covers.get(&path), r.get(Area)) else {
                continue;
            };
            let args = format!("'NetArea',$,$,{},$", real(area));
            let q = self.st.add("IFCQUANTITYAREA", &args);
            let g = self.gid(&format!("{path}/qto"));
            let q = self.st.add(
                "IFCELEMENTQUANTITY",
                &format!("{g},$,'Qto_CoveringBaseQuantities',$,'BaseQuantities',({q})"),
            );
            let rel = format!("rel/qto/{path}");
            self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[product], q);
        }
    }

    /// One property set for all columns: they bear. Without it Revit takes them for
    /// architectural columns (D-093).
    fn bearing(&mut self, columns: &[Ref]) {
        if columns.is_empty() {
            return;
        }
        let v = self.st.add(
            "IFCPROPERTYSINGLEVALUE",
            "'LoadBearing',$,IFCBOOLEAN(.T.),$",
        );
        let g = self.gid("pset/columns");
        let set = self.st.add(
            "IFCPROPERTYSET",
            &format!("{g},$,'Pset_ColumnCommon',$,({v})"),
        );
        self.rel_many(
            "IFCRELDEFINESBYPROPERTIES",
            "rel/pset/columns",
            columns,
            set,
        );
    }

    /// The colour of a material: that of its `look`, as in the GLB.
    fn colour(&mut self, material: Ref, word: &str) {
        let f = self.p.types.finish(word);
        let [r, g, b] = f
            .colour
            .map(|c| real((f64::from(c) / 255.0 * 1e4).round() / 1e4));
        let rgb = self.st.add("IFCCOLOURRGB", &format!("$,{r},{g},{b}"));
        let clear = real(((1.0 - f.opacity) * 1e4).round() / 1e4);
        let shade = self
            .st
            .add("IFCSURFACESTYLESHADING", &format!("{rgb},{clear}"));
        let style = self
            .st
            .add("IFCSURFACESTYLE", &format!("{},.BOTH.,({shade})", s(word)));
        let item = self.st.add("IFCSTYLEDITEM", &format!("$,({style}),$"));
        let rep = self.st.add(
            "IFCSTYLEDREPRESENTATION",
            &format!("{},'Style','Material',({item})", self.body),
        );
        self.st.add(
            "IFCMATERIALDEFINITIONREPRESENTATION",
            &format!("$,$,({rep}),{material}"),
        );
    }

    /// The material of a name, written once, with its colour.
    fn matter(&mut self, word: &str, materials: &mut BTreeMap<String, Ref>) -> Ref {
        if let Some(&m) = materials.get(word) {
            return m;
        }
        let m = self.st.add("IFCMATERIAL", &format!("{},$,$", s(word)));
        self.colour(m, word);
        materials.insert(word.to_string(), m);
        m
    }

    /// Property set of a type with the looks it asks for, each a material; doors and windows have a
    /// `Finish` for it.
    fn looks(
        &mut self,
        kind: Kind,
        name: &str,
        path: &str,
        materials: &mut BTreeMap<String, Ref>,
    ) -> Option<Ref> {
        let worn = self.p.types.worn.get(&(kind, name.to_string()))?;
        if matches!(kind, Kind::Door | Kind::Window) {
            return None;
        }
        let said = [
            ("Look", &worn.look),
            ("OutsideLook", &worn.outside),
            ("InsideLook", &worn.inside),
        ];
        let mut all = Vec::new();
        for (what, word) in said {
            if let Some(w) = word {
                let m = self.matter(w, materials);
                let args = format!("'{what}',$,$,{m}");
                all.push(self.st.add("IFCPROPERTYREFERENCEVALUE", &args));
            }
        }
        if all.is_empty() {
            return None;
        }
        let g = self.gid(&format!("{path}/looks"));
        let args = format!("{g},$,'Bimowl_Looks',$,{}", list(&all));
        Some(self.st.add("IFCPROPERTYSET", &args))
    }

    /// Property set list of a type of stair: what it says besides its material.
    fn steps(&mut self, name: &str, path: &str, materials: &mut BTreeMap<String, Ref>) -> String {
        let Some(x) = self.p.types.stair.get(name) else {
            return "$".into();
        };
        let value = |w: &mut Self, what: &str, v: String| {
            let args = format!("'{what}',$,{v},$");
            w.st.add("IFCPROPERTYSINGLEVALUE", &args)
        };
        let thick = format!("IFCPOSITIVELENGTHMEASURE({})", real(x.thickness));
        let mut all = vec![value(self, "Thickness", thick)];
        if !x.cast() {
            let open = if x.open { ".T." } else { ".F." };
            all.push(value(self, "Open", format!("IFCBOOLEAN({open})")));
            let m = self.matter(&x.strings, materials);
            let args = format!("'Strings',$,$,{m}");
            all.push(self.st.add("IFCPROPERTYREFERENCEVALUE", &args));
        }
        let g = self.gid(&format!("{path}/stair"));
        let args = format!("{g},$,'Bimowl_Stair',$,{}", list(&all));
        format!("({})", self.st.add("IFCPROPERTYSET", &args))
    }

    /// Property set list of a window or door type: the share of glass in it; `$` if none.
    fn glazing(&mut self, kind: Kind, name: &str, path: &str) -> String {
        let t = &self.p.types;
        let (set, w, h, glass) = match kind {
            Kind::Door => match t.door.get(name) {
                Some(d) => {
                    let glass = d.frame.glass_area(d.width, d.height, false);
                    ("Pset_DoorCommon", d.width, d.height, glass)
                }
                None => return "$".into(),
            },
            Kind::Window => match t.window.get(name) {
                Some(d) => {
                    let glass = d.frame.glass_area(d.width, d.height, true);
                    ("Pset_WindowCommon", d.width, d.height, glass)
                }
                None => return "$".into(),
            },
            _ => return "$".into(),
        };
        if glass <= 0.0 {
            return "$".into();
        }
        let share = glass / (w * h);
        let v = self.st.add(
            "IFCPROPERTYSINGLEVALUE",
            &format!("'GlazingAreaFraction',$,IFCPOSITIVERATIOMEASURE({share:.9}),$"),
        );
        let g = self.gid(&format!("{path}/pset"));
        let set = self
            .st
            .add("IFCPROPERTYSET", &format!("{g},$,'{set}',$,({v})"));
        format!("({set})")
    }

    /// How many a lift carries, and its car.
    fn lift(&mut self, name: &str) -> String {
        let Some(t) = self.p.types.lift.get(name).cloned() else {
            return "$".into();
        };
        let people = format!("IFCCOUNTMEASURE({})", t.persons);
        let long = |v: f64| format!("IFCPOSITIVELENGTHMEASURE({})", real(v));
        let sets = [
            ("Common", vec![("CapacityPeople", people)]),
            (
                "Elevator",
                vec![
                    ("ClearWidth", long(t.width)),
                    ("ClearDepth", long(t.depth)),
                    ("ClearHeight", long(t.height)),
                ],
            ),
        ];
        let mut all = Vec::new();
        for (set, said) in sets {
            let one = said.iter().map(|(n, v)| {
                let line = format!("'{n}',$,{v},$");
                self.st.add("IFCPROPERTYSINGLEVALUE", &line).to_string()
            });
            let one: Vec<String> = one.collect();
            let g = self.gid(&format!("type/lift/{name}/{set}"));
            let line = format!("{g},$,'Pset_TransportElement{set}',$,({})", one.join(","));
            all.push(self.st.add("IFCPROPERTYSET", &line).to_string());
        }
        format!("({})", all.join(","))
    }

    /// Who makes a piece, and what they call it.
    fn product(&mut self, name: &str) -> String {
        let Some(x) = self.p.types.products.get(name) else {
            return "$".into();
        };
        let said = [
            ("ArticleNumber", "IFCIDENTIFIER", x.code.as_deref()),
            ("ModelLabel", "IFCLABEL", Some(name)),
            ("Manufacturer", "IFCLABEL", x.maker.as_deref()),
        ];
        if x.code.is_none() && x.maker.is_none() {
            return "$".into();
        }
        let mut all = Vec::new();
        for (what, class, v) in said {
            if let Some(v) = v {
                let v = format!("'{what}',$,{class}({}),$", s(v));
                all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &v));
            }
        }
        let g = self.gid(&format!("type/piece/{name}/pset"));
        let set = format!("{g},$,'Pset_ManufacturerTypeInformation',$,{}", list(&all));
        format!("({})", self.st.add("IFCPROPERTYSET", &set))
    }

    /// Shape and size of a type of pieces, for our own import and whoever asks.
    fn measures(&mut self, name: &str) -> Ref {
        let t = self.p.types.piece(name);
        let mut all = Vec::new();
        if let Some(t) = t {
            let shape = format!("'Shape',$,IFCLABEL({}),$", s(t.shape));
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &shape));
            for (word, v) in [
                ("NominalLength", t.width),
                ("NominalDepth", t.depth),
                ("NominalHeight", t.height),
            ] {
                all.push(self.measure(word, v));
            }
        }
        if let Some(m3) = self.p.types.moves.get(name) {
            let v = format!("{:.6}", m3 / 3600.0);
            let v = format!("'AirFlowRate',$,IFCVOLUMETRICFLOWRATEMEASURE({v}),$");
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &v));
        }
        if let Some(v) = self.p.types.recovers.get(name) {
            let v = format!("'HeatRecovery',$,IFCNORMALISEDRATIOMEASURE({}),$", real(*v));
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &v));
        }
        // as the model says it: IFC4 has no other place for the price of a type
        if let Some(v) = (self.p.types.products.get(name)).and_then(|x| x.price) {
            let v = format!("'Price',$,IFCMONETARYMEASURE({}),$", real(v));
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &v));
        }
        let g = self.gid(&format!("type/piece/{name}/size"));
        let set = format!("{g},$,'Bimowl_Piece',$,{}", list(&all));
        self.st.add("IFCPROPERTYSET", &set)
    }

    fn measure(&mut self, word: &str, v: f64) -> Ref {
        let args = format!("'{word}',$,IFCPOSITIVELENGTHMEASURE({}),$", real(v));
        self.st.add("IFCPROPERTYSINGLEVALUE", &args)
    }

    /// The hole of a shaft tells its media and foot, for our own import: what they feed is found from it.
    fn shaft(&mut self, e: &Element, opening: Ref) {
        let of = |s: &&Shaft| e.name == s.name && s.levels[1..].contains(&e.level);
        let Some(shaft) = self.p.shafts.iter().find(of) else {
            return;
        };
        let mut words = vec![
            ("Shaft", shaft.name.clone()),
            ("Foot", shaft.levels[0].clone()),
            ("Media", shaft.media.join(" ")),
        ];
        if shaft.media.iter().any(|m| m == "air") {
            // what its ducts are found by, as `bath 60;wc 20` (`*`: all rooms)
            for (word, kind, measure) in bimowl_core::model::AIR_RULES {
                let of = |r: &&bimowl_core::model::Rule| r.kind == kind && r.measure == measure;
                let said = self.p.rules.iter().filter(of).filter_map(|r| {
                    let of = if r.types.is_empty() {
                        "*".into()
                    } else {
                        r.types.join(" ")
                    };
                    Some(format!("{of} {}", r.min.or(r.max)?))
                });
                let said: Vec<String> = said.collect();
                if !said.is_empty() {
                    words.push((word, said.join(";")));
                }
            }
        }
        let all = words.into_iter().map(|(word, v)| {
            let args = format!("'{word}',$,IFCLABEL({}),$", s(&v));
            self.st.add("IFCPROPERTYSINGLEVALUE", &args)
        });
        let all: Vec<Ref> = all.collect();
        let id = e.id();
        let g = self.gid(&format!("{id}/shaft"));
        let set = format!("{g},$,'Bimowl_Shaft',$,{}", list(&all));
        let set = self.st.add("IFCPROPERTYSET", &set);
        let rel = format!("{id}/shaft/rel");
        self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[opening], set);
    }

    /// What one piece has other than its type: as long as its wall, its short arm at the left.
    fn spot(&mut self, id: &ElementId, piece: Ref, f: &Frame, width: f64) {
        let mut all = Vec::new();
        if (f.width - width).abs() > 0.01 {
            all.push(self.measure("NominalLength", f.width));
        }
        if f.left {
            let left = "'ShortArm',$,IFCLABEL('left'),$";
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", left));
        }
        if all.is_empty() {
            return;
        }
        let g = self.gid(&format!("{id}/spot"));
        let set = format!("{g},$,'Bimowl_Place',$,{}", list(&all));
        let set = self.st.add("IFCPROPERTYSET", &set);
        self.rel_many(
            "IFCRELDEFINESBYPROPERTIES",
            &format!("{id}/spot/rel"),
            &[piece],
            set,
        );
    }

    fn types(&mut self, typed: Typed) {
        let t = &self.p.types;
        let mut materials: BTreeMap<String, Ref> = BTreeMap::new();
        for ((kind, name, turns), occ) in typed {
            // one type for each way its doors open, all of one name
            let way = match turns {
                "" | SLIDES | UNSAID => String::new(),
                x => format!("/{}", x.trim_matches('.').to_lowercase()),
            };
            let path = format!("type/{kind}/{name}{way}");
            let g = self.gid(&path);
            let looks = self.looks(kind, &name, &path, &mut materials);
            let sets = match kind {
                Kind::Piece => match (self.product(&name), self.measures(&name)) {
                    (x, size) if x == "$" => format!("({size})"),
                    (x, size) => format!("({size},{}", &x[1..]),
                },
                Kind::Lift => self.lift(&name),
                Kind::Stair => self.steps(&name, &path, &mut materials),
                Kind::Drain => self.rain_size(&name, turns),
                k if k.is_run() => self.section(kind, &name),
                _ => self.glazing(kind, &name, &path),
            };
            let sets = match (looks, sets.as_str()) {
                (None, _) => sets,
                (Some(l), "$") => format!("({l})"),
                (Some(l), x) => format!("({l},{}", &x[1..]),
            };
            let head = format!("{g},$,{},$,$,{sets},$,$,$", s(&name));
            let place;
            let (ent, rest, mat, layer): (&str, &str, String, Option<f64>) = match kind {
                Kind::Wall => (
                    "IFCWALLTYPE",
                    ".STANDARD.",
                    t.wall
                        .get(&name)
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    t.wall.get(&name).map(|x| x.thickness),
                ),
                Kind::Slab => (
                    "IFCSLABTYPE",
                    ".FLOOR.",
                    t.slab
                        .get(&name)
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    t.slab.get(&name).map(|x| x.thickness),
                ),
                Kind::Column => (
                    "IFCCOLUMNTYPE",
                    ".COLUMN.",
                    t.column
                        .get(&name)
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    None,
                ),
                Kind::Beam => (
                    "IFCBEAMTYPE",
                    ".BEAM.",
                    t.beam
                        .get(&name)
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    None,
                ),
                Kind::Footing => (
                    match footing(self.p, Some(&name)) {
                        Sort::Raft => "IFCSLABTYPE",
                        _ => "IFCFOOTINGTYPE",
                    },
                    match footing(self.p, Some(&name)) {
                        Sort::Pad => ".PAD_FOOTING.",
                        Sort::Strip => ".STRIP_FOOTING.",
                        Sort::Raft => ".BASESLAB.",
                    },
                    t.footing
                        .get(&name)
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    None,
                ),
                Kind::Stair => (
                    "IFCSTAIRTYPE",
                    ".NOTDEFINED.",
                    (t.stair.get(&name)).map_or(String::new(), |x| x.material.clone()),
                    None,
                ),
                Kind::Railing => (
                    "IFCRAILINGTYPE",
                    ".GUARDRAIL.",
                    t.railing
                        .get(&name)
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    None,
                ),
                Kind::Door => (
                    "IFCDOORTYPE",
                    {
                        place = format!(".DOOR.,{turns},$,$");
                        place.as_str()
                    },
                    t.door
                        .get(&name)
                        .map_or(String::new(), |x| x.frame.material.clone()),
                    None,
                ),
                Kind::Window => (
                    "IFCWINDOWTYPE",
                    ".WINDOW.,.NOTDEFINED.,$,$",
                    t.window
                        .get(&name)
                        .map_or(String::new(), |x| x.frame.material.clone()),
                    None,
                ),
                Kind::Duct | Kind::Pipe | Kind::Tray => (
                    match kind {
                        Kind::Duct => "IFCDUCTSEGMENTTYPE",
                        Kind::Pipe => "IFCPIPESEGMENTTYPE",
                        _ => "IFCCABLECARRIERSEGMENTTYPE",
                    },
                    super::runs::class(kind).1,
                    t.run
                        .get(&(kind, name.clone()))
                        .map(|x| x.material.clone())
                        .unwrap_or_default(),
                    None,
                ),
                Kind::Drain => (
                    match turns {
                        "GUTTER" | "DOWNPIPE" => "IFCPIPESEGMENTTYPE",
                        _ => "IFCWASTETERMINALTYPE",
                    },
                    match turns {
                        "GUTTER" => ".GUTTER.",
                        "DOWNPIPE" => ".RIGIDSEGMENT.",
                        _ => ".ROOFDRAIN.",
                    },
                    (t.drain.get(&name)).map_or(String::new(), |x| x.material.clone()),
                    None,
                ),
                Kind::Piece => {
                    let shape = t.piece(&name).map_or("", |x| x.shape);
                    let (ent, sort) = match super::runs::piece(shape) {
                        ("IFCFURNITURE", sort) => ("IFCFURNITURETYPE", {
                            place = format!(".NOTDEFINED.,{sort}");
                            place.as_str()
                        }),
                        ("IFCSPACEHEATER", sort) => ("IFCSPACEHEATERTYPE", sort),
                        ("IFCPIPEFITTING", sort) => ("IFCPIPEFITTINGTYPE", sort),
                        ("IFCTANK", sort) => ("IFCTANKTYPE", sort),
                        ("IFCBOILER", sort) => ("IFCBOILERTYPE", sort),
                        ("IFCUNITARYEQUIPMENT", sort) => ("IFCUNITARYEQUIPMENTTYPE", sort),
                        ("IFCFLOWMETER", sort) => ("IFCFLOWMETERTYPE", sort),
                        ("IFCELECTRICDISTRIBUTIONBOARD", sort) => {
                            ("IFCELECTRICDISTRIBUTIONBOARDTYPE", sort)
                        }
                        (_, sort) => ("IFCSANITARYTERMINALTYPE", sort),
                    };
                    let of = bimowl_geom::furniture::material(t, &name);
                    (ent, sort, of.to_string(), None)
                }
                Kind::Lift => (
                    "IFCTRANSPORTELEMENTTYPE",
                    ".ELEVATOR.",
                    "steel".into(),
                    None,
                ),
                _ => continue,
            };
            let ty = self.st.add(ent, &format!("{head},{rest}"));
            self.rel_many(
                "IFCRELDEFINESBYTYPE",
                &format!("rel/type/{kind}/{name}{way}"),
                &occ,
                ty,
            );
            if mat.is_empty() {
                continue;
            }
            let mut named = |w: &mut Self, mat: &str| w.matter(mat, &mut materials);
            let m = named(self, &mat);
            let layers: &[Layer] = match kind {
                Kind::Wall => t.wall.get(&name).map_or(&[], |x| &x.layers),
                Kind::Slab => t.slab.get(&name).map_or(&[], |x| &x.layers),
                _ => &[],
            };
            let assoc = match layer {
                Some(_) if !layers.is_empty() => {
                    let heart = core(layers);
                    let order = match kind {
                        Kind::Slab => "'from the top down'",
                        _ => "'from outside to inside'",
                    };
                    let mut all = Vec::new();
                    for (i, l) in layers.iter().enumerate() {
                        let m = match l.material.as_str() {
                            "air" => "$".to_string(),
                            w => named(self, w).to_string(),
                        };
                        let fill = l.fill.as_ref().map_or("$".to_string(), |w| s(w));
                        let role = match heart == Some(i) {
                            true => "'LoadBearing'",
                            false => "$",
                        };
                        let studs = l.studs.as_ref().map_or("$".to_string(), |w| s(w));
                        let args = format!("{m},{},$,{fill},{studs},{role},$", real(l.thickness));
                        for _ in 0..l.count {
                            all.push(self.st.add("IFCMATERIALLAYER", &args));
                        }
                    }
                    self.st.add(
                        "IFCMATERIALLAYERSET",
                        &format!("{},{},{order}", list(&all), s(&name)),
                    )
                }
                Some(th) => {
                    let l = self
                        .st
                        .add("IFCMATERIALLAYER", &format!("{m},{},$,$,$,$,$", real(th)));
                    self.st
                        .add("IFCMATERIALLAYERSET", &format!("({l}),{},$", s(&name)))
                }
                None if matches!(kind, Kind::Door | Kind::Window) => {
                    // the pane, and what one sees of the rest
                    let glass = match kind {
                        Kind::Door => t.door.get(&name).is_some_and(|x| x.frame.glass),
                        _ => true,
                    };
                    let look = t.worn.get(&(kind, name.clone()));
                    let look = look.and_then(|w| w.look.as_deref());
                    let mut said = vec![("Framing", m)];
                    if glass {
                        said.push(("Glazing", named(self, "glass")));
                    }
                    if let Some(w) = look {
                        said.push(("Finish", named(self, w)));
                    }
                    let all: Vec<Ref> = (said.into_iter())
                        .map(|(part, m)| {
                            let args = format!("'{part}',$,{m},$,$");
                            self.st.add("IFCMATERIALCONSTITUENT", &args)
                        })
                        .collect();
                    self.st.add(
                        "IFCMATERIALCONSTITUENTSET",
                        &format!("{},$,{}", s(&name), list(&all)),
                    )
                }
                None => m,
            };
            let g = self.gid(&format!("rel/material/{kind}/{name}{way}"));
            self.st.add(
                "IFCRELASSOCIATESMATERIAL",
                &format!("{g},$,$,$,({ty}),{assoc}"),
            );
            // where the layers lie in each element
            let laid = self.laid.remove(&(kind, name.clone())).unwrap_or_default();
            for (i, ((sense, start), on)) in laid.into_iter().enumerate() {
                let axis = match kind {
                    Kind::Slab => ".AXIS3.",
                    _ => ".AXIS2.",
                };
                let usage = self.st.add(
                    "IFCMATERIALLAYERSETUSAGE",
                    &format!("{assoc},{axis},{sense},{start},$"),
                );
                let rel = format!("rel/material/{kind}/{name}/{i}");
                self.rel_many("IFCRELASSOCIATESMATERIAL", &rel, &on, usage);
            }
        }
        self.wear(&mut materials);
    }

    /// The materials of the coverings.
    fn wear(&mut self, materials: &mut BTreeMap<String, Ref>) {
        for (word, on) in std::mem::take(&mut self.worn) {
            let m = self.matter(&word, materials);
            let rel = format!("rel/material/finish/{word}");
            self.rel_many("IFCRELASSOCIATESMATERIAL", &rel, &on, m);
        }
    }

    /// `r` is of this material.
    pub(crate) fn wears(&mut self, material: &str, r: Ref) {
        self.worn.entry(material.to_string()).or_default().push(r);
    }

    /// `IfcRelDefinesByType(…, (objects), type)`: the related objects come first.
    pub(crate) fn rel_many(&mut self, entity: &str, path: &str, objects: &[Ref], target: Ref) {
        let g = self.gid(path);
        self.st
            .add(entity, &format!("{g},$,$,$,{},{target}", list(objects)));
    }
}

/// Occurrences by kind, type name and the way doors open.
type Typed = BTreeMap<(Kind, String, &'static str), Vec<Ref>>;

const SLIDES: &str = ".DOUBLE_DOOR_SLIDING.";
const UNSAID: &str = ".NOTDEFINED.";

/// How the leaves of a door move, as the standard says it.
fn opens(t: &bimowl_core::model::Types, name: &str, swing: Option<Swing>) -> &'static str {
    match swing.map(|x| x.hung) {
        _ if t.door.get(name).is_some_and(|d| d.slides) => SLIDES,
        Some(Hung::Left) => ".SINGLE_SWING_LEFT.",
        Some(Hung::Right) => ".SINGLE_SWING_RIGHT.",
        Some(Hung::Two) => ".DOUBLE_DOOR_SINGLE_SWING.",
        None => UNSAID,
    }
}

pub(crate) enum Sort {
    Pad,
    Strip,
    Raft,
}

/// What a footing is by its type: one with a size, a width or neither.
pub(crate) fn footing(p: &Project, name: Option<&str>) -> Sort {
    match name.and_then(|n| p.types.footing.get(n)) {
        Some(t) if t.size.is_some() => Sort::Pad,
        Some(t) if t.width.is_some() => Sort::Strip,
        _ => Sort::Raft,
    }
}

fn raft(p: &Project, name: &str) -> bool {
    matches!(footing(p, Some(name)), Sort::Raft)
}
