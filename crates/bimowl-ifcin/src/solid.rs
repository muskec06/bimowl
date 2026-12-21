// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Placements and swept solids of an IFC file, turned into vertical prisms in world
//! millimetres (D-048). A solid that is not a vertical prism, nor a box with one vertical
//! edge, is refused with a short reason.

use crate::step::{Entity, StepFile, Value};
use bimowl_core::model::Point2;
use bimowl_geom::{Prism, Profile};
use std::collections::HashMap;

type V3 = [f64; 3];
/// Lengths closer than this are equal (mm).
const TOL: f64 = 0.01;
/// Direction components smaller than this are zero.
const DIR_TOL: f64 = 1e-6;
/// Placement chains longer than this are taken for a cycle.
const MAX_CHAIN: usize = 64;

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

impl Solids<'_> {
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
                            if kind != "IFCLINEINDEX" {
                                return Err("curved profile".into());
                            }
                            // `IFCLINEINDEX((1,2,3))`: 1-based point numbers
                            for i in ix.as_list().ok_or(UNREADABLE)? {
                                let p = match i {
                                    Value::Int(n) => usize::try_from(*n - 1)
                                        .ok()
                                        .and_then(|n| pt(list.get(n)?.as_list()?)),
                                    _ => None,
                                };
                                out.push(p.ok_or(UNREADABLE)?);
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
        let near = |a: &Point2, b: &Point2| (a.x - b.x).hypot(a.y - b.y) < TOL;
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
        match e.name.as_str() {
            "IFCRECTANGLEPROFILEDEF" => {
                let (o, x) = self.axis2(e.arg(2)).ok_or(UNREADABLE)?;
                let (a, b) = (len(3)? / 2.0, len(4)? / 2.0);
                let outer = [(-a, -b), (a, -b), (a, b), (-a, b)]
                    .map(|(u, w)| Point2::new(o.x + u * x.x - w * x.y, o.y + u * x.y + w * x.x));
                Ok(Profile::Polygon {
                    outer: outer.to_vec(),
                    holes: Vec::new(),
                })
            }
            "IFCCIRCLEPROFILEDEF" => Ok(Profile::Circle {
                center: self.axis2(e.arg(2)).ok_or(UNREADABLE)?.0,
                radius: len(3)?,
            }),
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

    /// One `IfcExtrudedAreaSolid` placed by `at` as a vertical prism, or why it is not one.
    fn extrusion(&self, e: &Entity, at: &Frame) -> Result<Prism, String> {
        if e.name != "IFCEXTRUDEDAREASOLID" {
            return Err(e.name.clone());
        }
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
            return Ok(Prism {
                profile,
                z0: z.min(z + d[2]),
                z1: z.max(z + d[2]),
            });
        }
        // a box lying on its side (beams, wall openings): one of its edges is vertical
        let side = || "extrusion that is neither vertical nor an upright box".to_string();
        let Profile::Polygon { outer, holes } = &profile else {
            return Err(side());
        };
        if outer.len() != 4 || !holes.is_empty() {
            return Err(side());
        }
        let q: Vec<V3> = outer.iter().map(world).collect();
        let (a, b) = (minus(q[1], q[0]), minus(q[3], q[0]));
        let gap = minus(minus(q[2], q[1]), b);
        let square = |u: V3, v: V3| dot(u, v).abs() <= 1e-6 * (dot(u, u) * dot(v, v)).sqrt();
        let vertical = |v: V3| v[0].abs() < TOL && v[1].abs() < TOL;
        if dot(gap, gap).sqrt() > TOL || !square(a, b) || !square(a, d) || !square(b, d) {
            return Err(side());
        }
        let (h, w) = if vertical(a) {
            (a, b)
        } else if vertical(b) {
            (b, a)
        } else {
            return Err(side());
        };
        let p = |s: f64, t: f64| {
            Point2::new(q[0][0] + w[0] * s + d[0] * t, q[0][1] + w[1] * s + d[1] * t)
        };
        let z = q[0][2];
        Ok(Prism {
            profile: Profile::Polygon {
                outer: ccw(vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)]),
                holes: Vec::new(),
            },
            z0: z.min(z + h[2]),
            z1: z.max(z + h[2]),
        })
    }

    /// The `Body` solids of a product. `Ok(empty)`: it has no body representation.
    pub fn body(&mut self, product: &Entity) -> Result<Vec<Prism>, String> {
        let f = self.f;
        let Some(shape) = f.follow(product.arg(6)) else {
            return Ok(Vec::new());
        };
        let reps = shape.arg(2).as_list().unwrap_or_default();
        let Some(body) = reps
            .iter()
            .filter_map(|r| f.follow(r))
            .find(|r| r.arg(1).as_str() == Some("Body"))
        else {
            return Ok(Vec::new());
        };
        let at = self
            .placement(product.arg(5))
            .ok_or("unsupported placement")?;
        body.arg(3)
            .as_list()
            .unwrap_or_default()
            .iter()
            .map(|i| self.extrusion(f.follow(i).ok_or(UNREADABLE)?, &at))
            .collect()
    }
}

fn signed_area(p: &[Point2]) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum::<f64>()
        / 2.0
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
        let l = (b.x - a.x).hypot(b.y - a.y).max(1e-12);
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
                    let l = (b.x - a.x).hypot(b.y - a.y).max(1e-12);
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
