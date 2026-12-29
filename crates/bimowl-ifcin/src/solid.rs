// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Placements and swept solids of an IFC file, turned into vertical prisms in world
//! millimetres (D-048, D-050). What is not made of vertical prisms is cut into them:
//! other extrusions and faceted solids go through a mesh (`mesh`), a part taken off by a
//! sloped plane becomes a stack of voids. Layers are sampled at half height, which keeps the volume exact as long
//! as outlines change linearly. The rest is refused with a short reason.

use crate::mesh::{Mesh, V3, layers, signed_area};
use crate::step::{Entity, StepFile, Value};
use bimowl_core::math::Exact;
use bimowl_core::model::{Arc, Point2};
use bimowl_geom::site::Piece;
use bimowl_geom::{Prism, Profile};
use std::collections::HashMap;

/// Lengths closer than this are equal (mm).
const TOL: f64 = 0.01;
/// Direction components smaller than this are zero.
const DIR_TOL: f64 = 1e-6;
/// Placement chains longer than this are taken for a cycle.
const MAX_CHAIN: usize = 64;
/// Corners of the polygon standing for a full circle.
const ROUND: usize = 48;
/// Boolean results and mapped items nested deeper than this are refused.
const MAX_DEPTH: usize = 16;

/// Solids of a product, and what is taken off them.
#[derive(Debug, Clone, Default)]
pub(crate) struct Body {
    pub solids: Vec<Prism>,
    pub cuts: Vec<Prism>,
    /// Area of the largest flat side of a solid that went through a mesh.
    pub side: Option<f64>,
}

impl Body {
    fn mesh(&mut self, m: &Mesh) -> Result<(), String> {
        self.solids.extend(m.prisms()?);
        self.widen(Some(m.largest_side()));
        Ok(())
    }

    pub fn widen(&mut self, side: Option<f64>) {
        self.side = [self.side, side].into_iter().flatten().reduce(f64::max);
    }
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn minus(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn unit(a: V3) -> Option<V3> {
    let l = dot(a, a).sqrt();
    (l > 1e-12).then(|| [a[0] / l, a[1] / l, a[2] / l])
}

/// Rigid frame: origin and unit axes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    pub o: V3,
    x: V3,
    y: V3,
    z: V3,
}

impl Frame {
    /// Its second axis.
    pub fn ahead(&self) -> V3 {
        self.y
    }
    pub const WORLD: Frame = Frame {
        o: [0.0; 3],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        z: [0.0, 0.0, 1.0],
    };
    fn dir(&self, v: V3) -> V3 {
        [0, 1, 2].map(|i| self.x[i] * v[0] + self.y[i] * v[1] + self.z[i] * v[2])
    }
    fn point(&self, p: V3) -> V3 {
        let d = self.dir(p);
        [0, 1, 2].map(|i| self.o[i] + d[i])
    }
    /// The frame that undoes this one.
    fn inverse(&self) -> Frame {
        let row = |i: usize| [self.x[i], self.y[i], self.z[i]];
        let turn = Frame {
            o: [0.0; 3],
            x: row(0),
            y: row(1),
            z: row(2),
        };
        Frame {
            o: turn.dir(self.o).map(|c| -c),
            ..turn
        }
    }
    /// `inner`, given in this frame, in the frame this one is given in.
    fn then(&self, inner: &Frame) -> Frame {
        Frame {
            o: self.point(inner.o),
            x: self.dir(inner.x),
            y: self.dir(inner.y),
            z: self.dir(inner.z),
        }
    }
}

/// Reads placements and solids; lengths are scaled to millimetres.
pub(crate) struct Solids<'a> {
    pub f: &'a StepFile,
    /// Millimetres per file length unit.
    pub scale: f64,
    pub placements: HashMap<u64, Option<Frame>>,
}

const UNREADABLE: &str = "unreadable geometry";

/// The box round a piece: middle of its back and the way it looks, width and depth, heights.
pub(crate) type Around = ([Point2; 2], [f64; 2], (f64, f64));
/// The items of a body and where they stand.
type Items<'a> = (Vec<&'a Entity>, Frame);

impl<'a> Solids<'a> {
    /// The straight pieces of an `Axis` representation, in the world.
    pub fn axis(&mut self, e: &Entity) -> Option<Vec<(V3, V3)>> {
        let at = self.placement(e.arg(5))?;
        let reps = self.f.follow(e.arg(6))?.arg(2).as_list()?;
        let mut reps = reps.iter().filter_map(|r| self.f.follow(r));
        let lines = reps.find(|r| r.arg(1).as_str() == Some("Axis"))?.arg(3);
        let mut out = Vec::new();
        for l in lines.as_list()? {
            let l = self.f.follow(l).filter(|l| l.name == "IFCPOLYLINE")?;
            let pts = l.arg(0).as_list()?.iter();
            let pts: Option<Vec<V3>> = pts.map(|q| self.coords(q, self.scale)).collect();
            let pts = pts?;
            out.extend(pts.windows(2).map(|w| (at.point(w[0]), at.point(w[1]))));
        }
        Some(out).filter(|x| !x.is_empty())
    }

    fn coords(&self, v: &Value, scale: f64) -> Option<V3> {
        let l = self.f.follow(v)?.arg(0).as_list()?;
        let at = |i: usize| l.get(i).map_or(Some(0.0), Value::as_f64);
        Some([at(0)? * scale, at(1)? * scale, at(2)? * scale])
    }

    /// `IfcAxis2Placement3D`; `$` is the identity.
    fn axis3(&self, v: &Value) -> Option<Frame> {
        if *v == Value::Null {
            return Some(Frame::WORLD);
        }
        let e = self.f.follow(v)?;
        if e.name != "IFCAXIS2PLACEMENT3D" {
            return None;
        }
        let dir = |i: usize, default: V3| match e.arg(i) {
            Value::Null => Some(default),
            v => unit(self.coords(v, 1.0)?),
        };
        let z = dir(1, Frame::WORLD.z)?;
        let r = dir(
            2,
            if z[0].abs() > 0.999 {
                [0.0, 1.0, 0.0]
            } else {
                Frame::WORLD.x
            },
        )?;
        let k = dot(r, z);
        let x = unit([0, 1, 2].map(|i| r[i] - z[i] * k))?;
        Some(Frame {
            o: self.coords(e.arg(0), self.scale)?,
            x,
            y: cross(z, x),
            z,
        })
    }

    /// World frame of an object placement (`IfcLocalPlacement` chain); `$` is the world.
    pub fn placement(&mut self, v: &Value) -> Option<Frame> {
        // walk up to a known placement, then compose downwards
        let mut chain = Vec::new();
        let mut at = v.as_id();
        let mut frame = Some(Frame::WORLD);
        while let Some(id) = at {
            if let Some(known) = self.placements.get(&id) {
                frame = *known;
                break;
            }
            let e = self.f.get(id)?;
            if e.name != "IFCLOCALPLACEMENT" || chain.len() >= MAX_CHAIN {
                return None;
            }
            chain.push(id);
            at = e.arg(0).as_id();
        }
        for id in chain.into_iter().rev() {
            let rel = self.axis3(self.f.get(id)?.arg(1));
            frame = frame.zip(rel).map(|(a, b)| a.then(&b));
            self.placements.insert(id, frame);
        }
        frame
    }

    /// Points of a closed 2D curve, without the repeated last point.
    fn curve(&self, v: &Value) -> Result<Vec<Point2>, String> {
        let e = self.f.follow(v).ok_or(UNREADABLE)?;
        let pt = |l: &[Value]| -> Option<Point2> {
            Some(Point2::new(
                l.first()?.as_f64()? * self.scale,
                l.get(1)?.as_f64()? * self.scale,
            ))
        };
        let pts: Option<Vec<Point2>> = match e.name.as_str() {
            "IFCPOLYLINE" => e.arg(0).as_list().and_then(|l| {
                l.iter()
                    .map(|p| pt(self.f.follow(p)?.arg(0).as_list()?))
                    .collect()
            }),
            "IFCINDEXEDPOLYCURVE" => {
                let list = self
                    .f
                    .follow(e.arg(0))
                    .and_then(|l| l.arg(0).as_list())
                    .ok_or(UNREADABLE)?;
                match e.arg(1) {
                    Value::Null => list.iter().map(|p| pt(p.as_list()?)).collect(),
                    Value::List(segments) => {
                        let mut out = Vec::new();
                        for s in segments {
                            let Value::Typed(kind, ix) = s else {
                                return Err(UNREADABLE.into());
                            };
                            let mut run = Vec::new();
                            // `IFCLINEINDEX((1,2,3))`: 1-based point numbers
                            for i in ix.as_list().ok_or(UNREADABLE)? {
                                let p = match i {
                                    Value::Int(n) => usize::try_from(*n - 1)
                                        .ok()
                                        .and_then(|n| pt(list.get(n)?.as_list()?)),
                                    _ => None,
                                };
                                run.push(p.ok_or(UNREADABLE)?);
                            }
                            match (kind.as_str(), run.as_slice()) {
                                ("IFCLINEINDEX", _) => out.extend(run),
                                ("IFCARCINDEX", &[a, b, c]) => out.extend(arc(a, b, c)),
                                _ => return Err("curved profile".into()),
                            }
                        }
                        Some(out)
                    }
                    _ => None,
                }
            }
            n => return Err(format!("{n} profile")),
        };
        let mut pts = pts.ok_or(UNREADABLE)?;
        let near = |a: &Point2, b: &Point2| (a.x - b.x).hypotenuse(a.y - b.y) < TOL;
        pts.dedup_by(|a, b| near(a, b));
        while pts.len() > 1 && near(&pts[0], &pts[pts.len() - 1]) {
            pts.pop();
        }
        if pts.len() < 3 {
            return Err(UNREADABLE.into());
        }
        Ok(pts)
    }

    /// Offset and x direction of an `IfcAxis2Placement2D`; `$` is the identity.
    fn axis2(&self, v: &Value) -> Option<(Point2, Point2)> {
        if *v == Value::Null {
            return Some((Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)));
        }
        let e = self.f.follow(v)?;
        let o = self.coords(e.arg(0), self.scale)?;
        let x = match e.arg(1) {
            Value::Null => [1.0, 0.0, 0.0],
            d => unit(self.coords(d, 1.0)?)?,
        };
        Some((Point2::new(o[0], o[1]), Point2::new(x[0], x[1])))
    }

    fn profile(&self, v: &Value) -> Result<Profile, String> {
        let e = self.f.follow(v).ok_or(UNREADABLE)?;
        let len = |i: usize| e.arg(i).as_f64().map(|x| x * self.scale).ok_or(UNREADABLE);
        let radius = |i: usize| e.arg(i).as_f64().map_or(0.0, |x| x * self.scale);
        // corners (x, y, fillet radius) around the profile's own centre
        let placed = |outer: &[(f64, f64, f64)], holes: &[Vec<(f64, f64, f64)>]| {
            let (o, x) = self.axis2(e.arg(2)).ok_or(UNREADABLE)?;
            let ring = |r: &[(f64, f64, f64)]| -> Vec<Point2> {
                rounded(r)
                    .iter()
                    .map(|p| Point2::new(o.x + p.x * x.x - p.y * x.y, o.y + p.x * x.y + p.y * x.x))
                    .collect()
            };
            Ok(Profile::Polygon {
                outer: ring(outer),
                holes: holes.iter().map(|h| ring(h)).collect(),
            })
        };
        let rect = |a: f64, b: f64, r: f64| vec![(-a, -b, r), (a, -b, r), (a, b, r), (-a, b, r)];
        match e.name.as_str() {
            "IFCRECTANGLEPROFILEDEF" => placed(&rect(len(3)? / 2.0, len(4)? / 2.0, 0.0), &[]),
            "IFCROUNDEDRECTANGLEPROFILEDEF" => {
                placed(&rect(len(3)? / 2.0, len(4)? / 2.0, len(5)?), &[])
            }
            "IFCRECTANGLEHOLLOWPROFILEDEF" => {
                let (a, b, t) = (len(3)? / 2.0, len(4)? / 2.0, len(5)?);
                placed(&rect(a, b, radius(7)), &[rect(a - t, b - t, radius(6))])
            }
            "IFCISHAPEPROFILEDEF" => {
                let (a, b) = (len(3)? / 2.0, len(4)? / 2.0);
                let (w, h, r) = (len(5)? / 2.0, b - len(6)?, radius(7));
                placed(
                    &[
                        (-a, -b, 0.0),
                        (a, -b, 0.0),
                        (a, -h, 0.0),
                        (w, -h, r),
                        (w, h, r),
                        (a, h, 0.0),
                        (a, b, 0.0),
                        (-a, b, 0.0),
                        (-a, h, 0.0),
                        (-w, h, r),
                        (-w, -h, r),
                        (-a, -h, 0.0),
                    ],
                    &[],
                )
            }
            "IFCTSHAPEPROFILEDEF" => {
                let (b, a) = (len(3)? / 2.0, len(4)? / 2.0);
                let (w, h, r) = (len(5)? / 2.0, b - len(6)?, radius(7));
                placed(
                    &[
                        (-w, -b, 0.0),
                        (w, -b, 0.0),
                        (w, h, r),
                        (a, h, 0.0),
                        (a, b, 0.0),
                        (-a, b, 0.0),
                        (-a, h, 0.0),
                        (-w, h, r),
                    ],
                    &[],
                )
            }
            "IFCUSHAPEPROFILEDEF" => {
                let (b, a) = (len(3)? / 2.0, len(4)? / 2.0);
                let (w, h, r) = (len(5)? - a, b - len(6)?, radius(7));
                placed(
                    &[
                        (-a, -b, 0.0),
                        (a, -b, 0.0),
                        (a, -h, 0.0),
                        (w, -h, r),
                        (w, h, r),
                        (a, h, 0.0),
                        (a, b, 0.0),
                        (-a, b, 0.0),
                    ],
                    &[],
                )
            }
            "IFCLSHAPEPROFILEDEF" => {
                let b = len(3)? / 2.0;
                let a = e.arg(4).as_f64().map_or(b, |w| w * self.scale / 2.0);
                let (t, r) = (len(5)?, radius(6));
                placed(
                    &[
                        (-a, -b, 0.0),
                        (a, -b, 0.0),
                        (a, t - b, 0.0),
                        (t - a, t - b, r),
                        (t - a, b, 0.0),
                        (-a, b, 0.0),
                    ],
                    &[],
                )
            }
            "IFCCIRCLEPROFILEDEF" => Ok(Profile::Circle {
                center: self.axis2(e.arg(2)).ok_or(UNREADABLE)?.0,
                radius: len(3)?,
            }),
            "IFCCIRCLEHOLLOWPROFILEDEF" => {
                let c = self.axis2(e.arg(2)).ok_or(UNREADABLE)?.0;
                let r = len(3)?;
                Ok(Profile::Polygon {
                    outer: circle(c, r),
                    holes: vec![circle(c, r - len(4)?)],
                })
            }
            "IFCARBITRARYCLOSEDPROFILEDEF" => Ok(Profile::Polygon {
                outer: self.curve(e.arg(2))?,
                holes: Vec::new(),
            }),
            "IFCARBITRARYPROFILEDEFWITHVOIDS" => Ok(Profile::Polygon {
                outer: self.curve(e.arg(2))?,
                holes: e
                    .arg(3)
                    .as_list()
                    .ok_or(UNREADABLE)?
                    .iter()
                    .map(|c| self.curve(c))
                    .collect::<Result<_, _>>()?,
            }),
            n => Err(n.to_string()),
        }
    }

    /// One `IfcExtrudedAreaSolid` placed by `at`.
    fn extrusion(&self, e: &Entity, at: &Frame, out: &mut Body) -> Result<(), String> {
        let profile = self.profile(e.arg(0))?;
        let frame = at.then(&self.axis3(e.arg(1)).ok_or(UNREADABLE)?);
        let dir = self
            .coords(e.arg(2), 1.0)
            .and_then(unit)
            .ok_or(UNREADABLE)?;
        let depth = e.arg(3).as_f64().ok_or(UNREADABLE)? * self.scale;
        let d = frame.dir(dir).map(|c| c * depth);
        let world = |p: &Point2| frame.point([p.x, p.y, 0.0]);
        let flat = |r: &[Point2]| -> Vec<Point2> {
            let v = r.iter().map(world).map(|q| Point2::new(q[0], q[1]));
            ccw(v.collect())
        };
        let eps = DIR_TOL * depth.abs().max(1.0);
        let up = d[0].abs() < eps && d[1].abs() < eps;
        if up && frame.z[2].abs() > 1.0 - DIR_TOL {
            let z = frame.o[2];
            let profile = match profile {
                Profile::Circle { center, radius } => {
                    let c = world(&center);
                    Profile::Circle {
                        center: Point2::new(c[0], c[1]),
                        radius,
                    }
                }
                Profile::Polygon { outer, holes } => Profile::Polygon {
                    outer: flat(&outer),
                    holes: holes.iter().map(|h| flat(h)).collect(),
                },
            };
            out.solids.push(Prism {
                profile,
                z0: z.min(z + d[2]),
                z1: z.max(z + d[2]),
            });
            return Ok(());
        }
        let rings: Vec<Vec<V3>> = match &profile {
            Profile::Circle { center, radius } => {
                vec![circle(*center, *radius).iter().map(world).collect()]
            }
            Profile::Polygon { outer, holes } => std::iter::once(outer)
                .chain(holes)
                .map(|r| r.iter().map(world).collect())
                .collect(),
        };
        out.mesh(&Mesh::pushed(&rings, d))
    }

    /// One representation item, placed by `at`, added to `out`.
    fn item(&self, e: &Entity, at: &Frame, out: &mut Body, depth: usize) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err("geometry nested too deep".into());
        }
        let f = self.f;
        match e.name.as_str() {
            "IFCEXTRUDEDAREASOLID" => self.extrusion(e, at, out)?,
            "IFCFACETEDBREP"
            | "IFCFACETEDBREPWITHVOIDS"
            | "IFCTRIANGULATEDFACESET"
            | "IFCPOLYGONALFACESET"
            | "IFCFACEBASEDSURFACEMODEL"
            | "IFCSHELLBASEDSURFACEMODEL" => out.mesh(&self.faces(e, at).ok_or(UNREADABLE)?)?,
            "IFCMAPPEDITEM" => {
                let map = f.follow(e.arg(0)).ok_or(UNREADABLE)?;
                let origin = self.axis3(map.arg(0)).ok_or(UNREADABLE)?;
                let target = self.operator(e.arg(1))?;
                let at = at.then(&target).then(&origin.inverse());
                let items = f.follow(map.arg(1)).and_then(|r| r.arg(3).as_list());
                for i in items.ok_or(UNREADABLE)? {
                    self.item(f.follow(i).ok_or(UNREADABLE)?, &at, out, depth + 1)?;
                }
            }
            "IFCBOOLEANCLIPPINGRESULT" | "IFCBOOLEANRESULT" => {
                if e.arg(0).as_enum() != Some("DIFFERENCE") {
                    return Err(e.name.clone());
                }
                let mut b = Body::default();
                let first = f.follow(e.arg(1)).ok_or(UNREADABLE)?;
                self.item(first, at, &mut b, depth + 1)?;
                let second = f.follow(e.arg(2)).ok_or(UNREADABLE)?;
                if second.name.contains("HALFSPACE") {
                    self.half_space(second, at, &mut b)?;
                } else {
                    let mut off = Body::default();
                    self.item(second, at, &mut off, depth + 1)?;
                    if !off.cuts.is_empty() {
                        return Err("boolean of booleans".into());
                    }
                    for (o, s) in off
                        .solids
                        .iter()
                        .flat_map(|o| b.solids.iter().map(move |s| (o, s)))
                    {
                        let c = inside(o, s).map_err(|()| "boolean too complex")?;
                        b.cuts.extend(c);
                    }
                }
                out.solids.append(&mut b.solids);
                out.cuts.append(&mut b.cuts);
                out.widen(b.side);
            }
            n => return Err(n.to_string()),
        }
        Ok(())
    }

    /// Faces of a brep, a surface model or a tessellation.
    fn faces(&self, e: &Entity, at: &Frame) -> Option<Mesh> {
        let f = self.f;
        let mut m = Mesh::default();
        if let "IFCTRIANGULATEDFACESET" | "IFCPOLYGONALFACESET" = e.name.as_str() {
            let points: Option<Vec<V3>> = f
                .follow(e.arg(0))?
                .arg(0)
                .as_list()?
                .iter()
                .map(|p| {
                    let c = |i: usize| Some(p.as_list()?.get(i)?.as_f64()? * self.scale);
                    Some(at.point([c(0)?, c(1)?, c(2)?]))
                })
                .collect();
            let points = points?;
            let ring = |v: &Value| -> Option<Vec<V3>> {
                let l = v.as_list()?.iter();
                l.map(|i| points.get((i.as_f64()? as usize).checked_sub(1)?).copied())
                    .collect()
            };
            // indices may point into the point list through PnIndex: rare, not supported
            let last = if e.name == "IFCPOLYGONALFACESET" {
                3
            } else {
                4
            };
            if *e.arg(last) != Value::Null && e.args.len() > last {
                return None;
            }
            for t in e.arg(if last == 4 { 3 } else { 2 }).as_list()? {
                if last == 4 {
                    m.face([ring(t)?.as_slice()]);
                    continue;
                }
                let t = f.follow(t)?;
                let mut rings = vec![ring(t.arg(0))?];
                for h in t.arg(1).as_list().unwrap_or_default() {
                    rings.push(ring(h)?);
                }
                m.face(rings.iter().map(Vec::as_slice));
            }
            return Some(m);
        }
        // shells: one reference, or a list of them
        let mut shells = Vec::new();
        for v in &e.args {
            match v.as_list() {
                Some(l) => shells.extend(l.iter().filter_map(|s| f.follow(s))),
                None => shells.extend(f.follow(v)),
            }
        }
        for s in shells {
            for face in s.arg(0).as_list()? {
                let mut rings = Vec::new();
                for b in f.follow(face)?.arg(0).as_list()? {
                    let l = f.follow(f.follow(b)?.arg(0))?;
                    if l.name != "IFCPOLYLOOP" {
                        return None;
                    }
                    let p = l.arg(0).as_list()?.iter();
                    let ring: Option<Vec<V3>> = p
                        .map(|p| Some(at.point(self.coords(p, self.scale)?)))
                        .collect();
                    rings.push(ring?);
                }
                m.face(rings.iter().map(Vec::as_slice));
            }
        }
        Some(m)
    }

    /// `IfcCartesianTransformationOperator3D` without scaling or mirroring.
    fn operator(&self, v: &Value) -> Result<Frame, String> {
        let e = self.f.follow(v).ok_or(UNREADABLE)?;
        let scaled = |i: usize| e.arg(i).as_f64().is_some_and(|s| (s - 1.0).abs() > 1e-6);
        // Scale; Scale2 and Scale3 of the non-uniform one
        if scaled(3) || scaled(5) || scaled(6) {
            return Err("scaled mapped item".into());
        }
        let dir = |i: usize| match e.arg(i) {
            Value::Null => Ok(None),
            v => self
                .coords(v, 1.0)
                .and_then(unit)
                .map(Some)
                .ok_or(UNREADABLE),
        };
        let o = self.coords(e.arg(2), self.scale).ok_or(UNREADABLE)?;
        let (x, y, z) = (dir(0)?, dir(1)?, dir(4)?);
        let z = z.unwrap_or_else(|| match (x, y) {
            (Some(x), Some(y)) => cross(x, y),
            _ => Frame::WORLD.z,
        });
        let x = x.unwrap_or(match y {
            Some(y) => cross(y, z),
            None => Frame::WORLD.x,
        });
        let own = cross(z, x);
        if dot(x, z).abs() > 1e-6 || y.is_some_and(|y| dot(y, own) < 1.0 - 1e-6) {
            return Err("mirrored mapped item".into());
        }
        Ok(Frame { o, x, y: own, z })
    }

    /// Takes a half space off the solids of `b`.
    fn half_space(&self, e: &Entity, at: &Frame, b: &mut Body) -> Result<(), String> {
        let plane = self.f.follow(e.arg(0)).ok_or(UNREADABLE)?;
        if plane.name != "IFCPLANE" {
            return Err(format!("cut by {}", plane.name));
        }
        let p = at.then(&self.axis3(plane.arg(0)).ok_or(UNREADABLE)?);
        // the removed side: against the normal when the agreement flag is true
        let n = if e.arg(1).as_enum() == Some("T") {
            p.z.map(|c| -c)
        } else {
            p.z
        };
        let bound = if e.name == "IFCPOLYGONALBOUNDEDHALFSPACE" {
            let to = at.then(&self.axis3(e.arg(2)).ok_or(UNREADABLE)?);
            if to.z[2].abs() < 1.0 - DIR_TOL {
                return Err("cut bounded sideways".into());
            }
            let ring = self.curve(e.arg(3))?;
            let q = ring.iter().map(|c| to.point([c.x, c.y, 0.0]));
            Some(ccw(q.map(|q| Point2::new(q[0], q[1])).collect()))
        } else {
            None
        };
        // signed distance beyond the plane, at height z
        let beyond = |q: Point2, z: f64| dot(minus([q.x, q.y, z], p.o), n);
        let (up, side) = (n[2].abs() > 1.0 - DIR_TOL, n[2].abs() < DIR_TOL);
        let mut kept = Vec::new();
        for mut s in std::mem::take(&mut b.solids) {
            if up && bound.is_none() {
                if n[2] > 0.0 {
                    s.z1 = s.z1.min(p.o[2]);
                } else {
                    s.z0 = s.z0.max(p.o[2]);
                }
                if s.z1 - s.z0 > TOL {
                    kept.push(s);
                }
                continue;
            }
            let ring = match &s.profile {
                Profile::Polygon { outer, .. } => outer.clone(),
                Profile::Circle { center, radius } => circle(*center, *radius),
            };
            let far = ring
                .iter()
                .flat_map(|q| [beyond(*q, s.z0), beyond(*q, s.z1)])
                .fold(f64::MIN, f64::max);
            if far <= TOL {
                kept.push(s); // the plane misses it
                continue;
            }
            let holes = match &s.profile {
                Profile::Polygon { holes, .. } => holes.clone(),
                Profile::Circle { .. } => Vec::new(),
            };
            let part = |sign: f64, z: f64| -> Option<Profile> {
                let outer = half_plane(&ring, |q| beyond(q, z) * sign);
                let hole = |h: &Vec<Point2>| half_plane(h, |q| beyond(q, z) * sign);
                (outer.len() > 2 && signed_area(&outer).abs() > 1.0).then(|| Profile::Polygon {
                    outer,
                    holes: holes.iter().map(hole).filter(|h| h.len() > 2).collect(),
                })
            };
            if side && bound.is_none() {
                if let Some(profile) = part(-1.0, s.z0) {
                    kept.push(Prism { profile, ..s });
                }
                continue;
            }
            // heights where the plane passes a corner of the outline
            let mut stops = Vec::new();
            if !side {
                stops.extend(ring.iter().map(|q| p.o[2] - beyond(*q, p.o[2]) / n[2]));
            }
            let lowest = stops.iter().copied().fold(f64::MAX, f64::min);
            let highest = stops.iter().copied().fold(f64::MIN, f64::max);
            stops.retain(|z| *z > s.z0 && *z < s.z1);
            stops.extend([s.z0, s.z1]);
            let passing = |a: f64, b: f64| a < highest - TOL && b > lowest + TOL;
            for (z0, z1) in layers(stops, passing) {
                let Some(mut profile) = part(1.0, (z0 + z1) / 2.0) else {
                    continue;
                };
                if let (Some(c), Profile::Polygon { outer, holes }) = (&bound, &mut profile) {
                    if !holes.is_empty() {
                        return Err("boolean too complex".into());
                    }
                    *outer = if convex(c) {
                        clip_convex(outer, c)
                    } else if convex(outer) {
                        clip_convex(c, outer)
                    } else {
                        return Err("boolean too complex".into());
                    };
                    if outer.len() < 3 || signed_area(outer).abs() < 1.0 {
                        continue;
                    }
                }
                b.cuts.push(Prism { profile, z0, z1 });
            }
            kept.push(s);
        }
        b.solids = kept;
        Ok(())
    }

    /// The items of the `Body` of a product, and where it stands.
    fn items(&mut self, product: &Entity) -> Result<Option<Items<'a>>, String> {
        let f = self.f;
        let Some(shape) = f.follow(product.arg(6)) else {
            return Ok(None);
        };
        let reps = shape.arg(2).as_list().unwrap_or_default();
        let mut reps = reps.iter().filter_map(|r| f.follow(r));
        let Some(body) = reps.find(|r| r.arg(1).as_str() == Some("Body")) else {
            return Ok(None);
        };
        let at = self
            .placement(product.arg(5))
            .ok_or("unsupported placement")?;
        let items = body.arg(3).as_list().unwrap_or_default();
        let items: Option<Vec<_>> = items.iter().map(|i| f.follow(i)).collect();
        Ok(Some((items.ok_or(UNREADABLE)?, at)))
    }

    /// Volume of a product by its own faces, without cutting it into layers.
    pub fn volume(&mut self, product: &Entity) -> Result<f64, String> {
        let mut sum = 0.0;
        let Some((items, at)) = self.items(product)? else {
            return Ok(0.0);
        };
        for i in items {
            if i.name.ends_with("FACESET") {
                sum += self.faces(i, &at).ok_or(UNREADABLE)?.volume();
                continue;
            }
            let mut out = Body::default();
            self.item(i, &at, &mut out, 0)?;
            sum += out.solids.iter().map(Prism::volume).sum::<f64>();
        }
        Ok(sum)
    }

    /// The bodies of a part of a terrace, sloped ones as they are: we write such a one as the ring
    /// of its foot and, corner for corner, that of its top.
    pub fn pieces(&mut self, product: &Entity) -> Result<Vec<Piece>, String> {
        let Some((items, at)) = self.items(product)? else {
            return Ok(Vec::new());
        };
        let mut all = Vec::new();
        for i in items {
            if let Some(b) = self.under_plane(i, &at).or_else(|| self.clipped(i, &at)) {
                all.push(b);
                continue;
            }
            let mut out = Body::default();
            self.item(i, &at, &mut out, 0)?;
            all.extend(out.solids.into_iter().map(|solid| Piece {
                solid,
                lean: None,
                band: false,
            }));
        }
        Ok(all)
    }

    /// An upright body cut off by one plane, as we write ground that falls and has holes.
    fn clipped(&mut self, e: &Entity, at: &Frame) -> Option<Piece> {
        if e.name != "IFCBOOLEANCLIPPINGRESULT" {
            return None;
        }
        let first = self.f.follow(e.arg(1))?;
        let second = self.f.follow(e.arg(2))?;
        if first.name != "IFCEXTRUDEDAREASOLID" || second.name != "IFCHALFSPACESOLID" {
            return None;
        }
        let plane = self.f.follow(second.arg(0))?;
        if plane.name != "IFCPLANE" || second.arg(1).as_enum() != Some("F") {
            return None;
        }
        let q = at.then(&self.axis3(plane.arg(0))?);
        if q.z[2] < 0.1 {
            return None;
        }
        let mut out = Body::default();
        self.item(first, at, &mut out, 0).ok()?;
        let [solid] = out.solids.as_slice() else {
            return None;
        };
        let climb = Point2::new(-q.z[0] / q.z[2], -q.z[1] / q.z[2]);
        let mut solid = solid.clone();
        solid.z1 = q.o[2];
        Some(Piece {
            solid,
            lean: Some((Point2::new(q.o[0], q.o[1]), climb)),
            band: false,
        })
    }

    /// A tessellated body between two rings that lie over each other, each in one plane, the foot
    /// level or along the top.
    fn under_plane(&self, e: &Entity, at: &Frame) -> Option<Piece> {
        if e.name != "IFCPOLYGONALFACESET" {
            return None;
        }
        let points = self.f.follow(e.arg(0))?.arg(0).as_list()?;
        let points: Option<Vec<V3>> = (points.iter())
            .map(|p| {
                let c = |i: usize| Some(p.as_list()?.get(i)?.as_f64()? * self.scale);
                Some(at.point([c(0)?, c(1)?, c(2)?]))
            })
            .collect();
        let points = points?;
        let n = points.len() / 2;
        if n < 3 || points.len() % 2 != 0 {
            return None;
        }
        let (low, high) = points.split_at(n);
        let over = |(a, b): (&V3, &V3)| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < TOL;
        if !low.iter().zip(high).all(over) {
            return None;
        }
        // the plane of the top, by the two edges at a corner that is one
        let corner = |i: usize| {
            let (o, a, b) = (high[i], high[(i + 1) % n], high[(i + n - 1) % n]);
            let (a, b) = (
                [0, 1, 2].map(|k| a[k] - o[k]),
                [0, 1, 2].map(|k| b[k] - o[k]),
            );
            (a[0] * b[1] - a[1] * b[0], o, a, b)
        };
        let widest = (0..n)
            .map(corner)
            .max_by(|x, y| x.0.abs().total_cmp(&y.0.abs()));
        let (det, o, a, b) = widest.filter(|x| x.0.abs() > 1.0)?;
        let climb = Point2::new(
            (a[2] * b[1] - b[2] * a[1]) / det,
            (a[0] * b[2] - b[0] * a[2]) / det,
        );
        let up = |q: &V3| climb.x * (q[0] - o[0]) + climb.y * (q[1] - o[1]);
        let flat = |v: &V3, z: f64| (v[2] - z).abs() < 1.0;
        let foot = low[high.iter().position(|q| *q == o)?][2];
        let level = low.iter().all(|q| flat(q, foot));
        let along = low.iter().all(|q| flat(q, foot + up(q)));
        if !(high.iter().all(|q| flat(q, o[2] + up(q))) && (level || along)) {
            return None;
        }
        let ring = high.iter().map(|q| Point2::new(q[0], q[1])).collect();
        Some(Piece {
            solid: Prism {
                profile: Profile::Polygon {
                    outer: ccw(ring),
                    holes: Vec::new(),
                },
                z0: foot,
                z1: o[2],
            },
            lean: (climb.x.abs() + climb.y.abs() > 1e-9)
                .then_some((Point2::new(o[0], o[1]), climb)),
            band: !level,
        })
    }

    /// Corners of an item, whatever it is made of, as far as its box needs them.
    fn corners(&self, e: &Entity, at: &Frame, out: &mut Vec<V3>, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        match e.name.as_str() {
            "IFCMAPPEDITEM" => {
                let map = self.f.follow(e.arg(0))?;
                let target = self.operator(e.arg(1)).ok()?;
                let at = at.then(&target).then(&self.axis3(map.arg(0))?.inverse());
                for i in self.f.follow(map.arg(1))?.arg(3).as_list()? {
                    self.corners(self.f.follow(i)?, &at, out, depth + 1);
                }
            }
            "IFCBOOLEANCLIPPINGRESULT" | "IFCBOOLEANRESULT" => {
                self.corners(self.f.follow(e.arg(1))?, at, out, depth + 1)?;
            }
            "IFCEXTRUDEDAREASOLID" => {
                let mut b = Body::default();
                self.extrusion(e, at, &mut b).ok()?;
                for s in &b.solids {
                    let flat = match &s.profile {
                        Profile::Polygon { outer, .. } => outer.clone(),
                        Profile::Circle { center, radius } => circle(*center, *radius),
                    };
                    let ends = [s.z0, s.z1];
                    out.extend(flat.iter().flat_map(|q| ends.map(|z| [q.x, q.y, z])));
                }
            }
            n if n.ends_with("FACESET") => out.extend(self.faces(e, at)?.corners()),
            // faces of any other kind: by their corners
            _ => {
                let (mut next, mut seen) = (vec![e.id], std::collections::HashSet::new());
                while let Some(id) = next.pop() {
                    let Some(x) = self.f.get(id).filter(|_| seen.insert(id)) else {
                        continue;
                    };
                    let points: Vec<&Value> = match x.name.as_str() {
                        "IFCVERTEXPOINT" => vec![x.arg(0)],
                        "IFCPOLYLOOP" => x.arg(0).as_list()?.iter().collect(),
                        _ => {
                            x.args.iter().for_each(|v| v.refs(&mut next));
                            continue;
                        }
                    };
                    for q in points {
                        out.push(at.point(self.coords(q, self.scale)?));
                    }
                }
            }
        }
        Some(())
    }

    /// The box round a product along the axes of its placement: its middle at the back, the way
    /// it looks, its width, depth and heights.
    pub fn round(&mut self, product: &Entity) -> Result<Around, String> {
        let Some((items, at)) = self.items(product)? else {
            return Err("no body geometry".into());
        };
        let mut all = Vec::new();
        let mut unread = None;
        for i in &items {
            // a leg one cannot read does not matter if the seat is there
            if self.corners(i, &at, &mut all, 0).is_none() {
                unread = unread.or(Some(i.name.as_str()));
            }
        }
        if all.is_empty() {
            return Err(unread.unwrap_or("no body geometry").into());
        }
        // one that lies on its side goes by the axes of the world
        let l = at.y[0].hypotenuse(at.y[1]);
        let front = match l > 0.9 {
            true => Point2::new(at.y[0] / l, at.y[1] / l),
            false => Point2::new(0.0, 1.0),
        };
        let right = Point2::new(front.y, -front.x);
        let span = |of: &dyn Fn(&V3) -> f64| {
            let it = all.iter().map(of);
            it.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
        };
        let x = span(&|q| q[0] * right.x + q[1] * right.y);
        let y = span(&|q| q[0] * front.x + q[1] * front.y);
        let mid = f64::midpoint(x.0, x.1);
        let back = Point2::new(right.x * mid + front.x * y.0, right.y * mid + front.y * y.0);
        Ok(([back, front], [x.1 - x.0, y.1 - y.0], span(&|q| q[2])))
    }

    /// Where a product stands and the way its second axis goes, on the floor.
    pub fn stands(&mut self, product: &Entity) -> Option<[Point2; 2]> {
        let at = self.placement(product.arg(5))?;
        let l = at.y[0].hypotenuse(at.y[1]);
        let front = Point2::new(at.y[0] / l, at.y[1] / l);
        (l > 0.9).then(|| [Point2::new(at.o[0], at.o[1]), front])
    }

    /// The `Body` solids of a product. Empty: it has no body representation.
    pub fn body(&mut self, product: &Entity) -> Result<Body, String> {
        let mut out = Body::default();
        if let Some((items, at)) = self.items(product)? {
            for i in items {
                self.item(i, &at, &mut out, 0)?;
            }
        }
        Ok(out)
    }
}

/// A full circle as a polygon of the same area.
fn circle(c: Point2, r: f64) -> Vec<Point2> {
    let step = std::f64::consts::TAU / ROUND as f64;
    let r = r * (step / step.sine()).sqrt();
    (0..ROUND)
        .map(|i| (i as f64 * step).sine_cosine())
        .map(|(s, k)| Point2::new(c.x + r * k, c.y + r * s))
        .collect()
}

/// Points for the arc from `a` through `b` to `c`, ends included, with its area under them.
fn arc(a: Point2, b: Point2, c: Point2) -> Vec<Point2> {
    // the point given is anywhere on the arc: find its middle
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-9 {
        return vec![a, b, c]; // on one line
    }
    let q = |p: Point2| p.x * p.x + p.y * p.y;
    let o = Point2::new(
        (q(a) * (b.y - c.y) + q(b) * (c.y - a.y) + q(c) * (a.y - b.y)) / d,
        (q(a) * (c.x - b.x) + q(b) * (a.x - c.x) + q(c) * (b.x - a.x)) / d,
    );
    let tau = std::f64::consts::TAU;
    let angle = |p: Point2| (p.y - o.y).arctangent2(p.x - o.x);
    let r = (a.x - o.x).hypotenuse(a.y - o.y);
    // `d` is positive when a, b, c turn left
    let mut turn = (angle(c) - angle(a)).rem_euclid(tau);
    if d < 0.0 {
        turn -= tau;
    }
    let (s, k) = (angle(a) + turn / 2.0).sine_cosine();
    let mid = Point2::new(o.x + r * k, o.y + r * s);
    let mut out = vec![a];
    out.extend(Arc::through(a, mid, c).between());
    out.push(c);
    out
}

/// Polygon with right-angled corners `(x, y, r)`, each rounded by its radius.
fn rounded(corners: &[(f64, f64, f64)]) -> Vec<Point2> {
    let n = corners.len();
    let mut out = Vec::new();
    for (i, &(x, y, r)) in corners.iter().enumerate() {
        if r <= 0.0 {
            out.push(Point2::new(x, y));
            continue;
        }
        let to = |j: usize| {
            let (dx, dy) = (corners[j].0 - x, corners[j].1 - y);
            let l = dx.hypotenuse(dy).max(1e-12);
            (dx / l * r, dy / l * r)
        };
        let (p, q) = (to((i + n - 1) % n), to((i + 1) % n));
        // point of the arc nearest to the corner
        let k = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
        out.extend(arc(
            Point2::new(x + p.0, y + p.1),
            Point2::new(x + (p.0 + q.0) * k, y + (p.1 + q.1) * k),
            Point2::new(x + q.0, y + q.1),
        ));
    }
    out
}

/// The part of a polygon where `side` is positive.
fn half_plane(poly: &[Point2], side: impl Fn(Point2) -> f64) -> Vec<Point2> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            out.push(p);
        }
        if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
            let t = sp / (sp - sq);
            out.push(Point2::new(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t));
        }
    }
    out
}

fn ccw(mut p: Vec<Point2>) -> Vec<Point2> {
    if signed_area(&p) < 0.0 {
        p.reverse();
    }
    p
}

fn convex(p: &[Point2]) -> bool {
    let n = p.len();
    (0..n).all(|i| {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x) >= -TOL
    })
}

/// Sutherland–Hodgman: `subject` inside the convex counter-clockwise `clip`.
fn clip_convex(subject: &[Point2], clip: &[Point2]) -> Vec<Point2> {
    let mut out = subject.to_vec();
    for i in 0..clip.len() {
        let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-12);
        let side = |p: Point2| ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / l;
        let input = std::mem::take(&mut out);
        for k in 0..input.len() {
            let (p, q) = (input[k], input[(k + 1) % input.len()]);
            let (sp, sq) = (side(p), side(q));
            if sp >= -TOL {
                out.push(p);
            }
            if (sp > TOL && sq < -TOL) || (sp < -TOL && sq > TOL) {
                let t = sp / (sp - sq);
                out.push(Point2::new(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t));
            }
        }
    }
    out
}

/// The part of `void` inside `host`. `Ok(None)`: they do not meet; `Err`: the shapes cannot
/// be intersected exactly (two concave outlines, or a circle cut by the host's edge).
pub(crate) fn inside(void: &Prism, host: &Prism) -> Result<Option<Prism>, ()> {
    let (z0, z1) = (void.z0.max(host.z0), void.z1.min(host.z1));
    if z1 - z0 < TOL {
        return Ok(None);
    }
    let Profile::Polygon { outer: h, .. } = &host.profile else {
        return Err(());
    };
    let profile = match &void.profile {
        Profile::Polygon { outer: v, holes } if holes.is_empty() => {
            let outer = if convex(h) {
                clip_convex(v, h)
            } else if convex(v) {
                clip_convex(h, v)
            } else {
                return Err(());
            };
            if outer.len() < 3 || signed_area(&outer).abs() < 1.0 {
                return Ok(None);
            }
            Profile::Polygon {
                outer,
                holes: Vec::new(),
            }
        }
        Profile::Circle { center, radius } if convex(h) => {
            let room = (0..h.len())
                .map(|i| {
                    let (a, b) = (h[i], h[(i + 1) % h.len()]);
                    let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-12);
                    ((b.x - a.x) * (center.y - a.y) - (b.y - a.y) * (center.x - a.x)) / l
                })
                .fold(f64::MAX, f64::min);
            if room <= -radius {
                return Ok(None);
            }
            if room < radius - TOL {
                return Err(());
            }
            void.profile.clone()
        }
        _ => return Err(()),
    };
    Ok(Some(Prism { profile, z0, z1 }))
}
