// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The cameras of a `path`, picture by picture. Where nothing stands between two shots the camera
//! glides from one to the other; where something does, the film cuts. It never goes through a wall.

use crate::shots::{Camera, P3, camera};
use crate::site::site;
use crate::{Geometry, Prism, Profile, dist, poly};
use bimowl_core::math::Exact;
use bimowl_core::model::{Kind, Mm, Point2, Project, Shot, Stand, Tour};

/// The camera keeps this far from everything solid.
const CLEAR: Mm = 250.0;
/// Distance of the points looked at on a way.
const STEP: Mm = 100.0;
/// A shot on its own from outside turns this far around the building, in degrees.
const TURN: f64 = 10.0;
/// A shot on its own in a room goes this far ahead, at most.
const AHEAD: Mm = 1000.0;

/// One picture of a film.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub camera: Camera,
    /// Taken in a room or from a point of the grid, not from around the building.
    pub inside: bool,
}

/// A stretch without a cut: the shots it goes through.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub shots: Vec<String>,
    /// Pictures, counted from the start of the film.
    pub frames: std::ops::Range<usize>,
}

/// Everything a camera could run into.
struct Obstacles {
    solids: Vec<(Prism, Vec<Prism>)>,
}

fn reach(s: &Prism) -> (P3, P3) {
    let ends = |v: &mut dyn Iterator<Item = f64>| {
        v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let (x, y) = match &s.profile {
        Profile::Polygon { outer, .. } => (
            ends(&mut outer.iter().map(|q| q.x)),
            ends(&mut outer.iter().map(|q| q.y)),
        ),
        Profile::Circle { center: c, radius } => {
            ((c.x - radius, c.x + radius), (c.y - radius, c.y + radius))
        }
    };
    ([x.0, y.0, s.z0], [x.1, y.1, s.z1])
}

fn within(s: &Prism, q: P3) -> bool {
    let at = Point2::new(q[0], q[1]);
    let plan = || match &s.profile {
        Profile::Polygon { outer, holes } => {
            poly::inside(at, outer) && !holes.iter().any(|h| poly::inside(at, h))
        }
        Profile::Circle { center, radius } => dist(at, *center) < *radius,
    };
    s.z0 < q[2] && q[2] < s.z1 && plan()
}

impl Obstacles {
    fn new(p: &Project, g: &Geometry) -> Obstacles {
        let solid = |k: Kind| !matches!(k, Kind::Space | Kind::Opening);
        let items = g.items.iter().filter(|i| solid(i.kind));
        let built = items.flat_map(|i| i.solids.iter().map(|s| (s.clone(), i.voids.clone())));
        let around = site(p, g);
        let around = around.iter().flat_map(crate::site::Body::slices);
        let around = around.map(|s| (s, Vec::new()));
        Obstacles {
            solids: built.chain(around).collect(),
        }
    }

    /// Whether the camera can go straight from `a` to `b`.
    fn clear(&self, a: P3, b: P3) -> bool {
        let near: Vec<&(Prism, Vec<Prism>)> = (self.solids.iter())
            .filter(|(s, _)| {
                let (lo, hi) = reach(s);
                (0..3).all(|k| a[k].min(b[k]) - CLEAR < hi[k] && lo[k] < a[k].max(b[k]) + CLEAR)
            })
            .collect();
        let length = (0..3).map(|k| (b[k] - a[k]).powi(2)).sum::<f64>().sqrt();
        let n = (length / STEP).ceil().max(1.0) as usize;
        (0..=n).all(|i| {
            let q = mix(a, b, i as f64 / n as f64);
            let mut around = vec![q];
            for k in 0..3 {
                for d in [-CLEAR, CLEAR] {
                    let mut r = q;
                    r[k] += d;
                    around.push(r);
                }
            }
            let hit = |r: &P3| {
                near.iter()
                    .any(|(s, voids)| within(s, *r) && !voids.iter().any(|v| within(v, *r)))
            };
            !around.iter().any(hit)
        })
    }
}

fn mix(a: P3, b: P3, k: f64) -> P3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// Direction of view as angles: clockwise from +y, and up.
fn angles(c: &Camera) -> (f64, f64) {
    let f = c.forward;
    (f[0].arctangent2(f[1]), f[2].clamp(-1.0, 1.0).arcsine())
}

fn turned(c: &Camera, eye: P3, (yaw, pitch): (f64, f64)) -> Camera {
    let (s, k) = yaw.sine_cosine();
    let (u, l) = pitch.sine_cosine();
    Camera {
        eye,
        forward: [s * l, k * l, u],
        up: [-s * u, -k * u, l],
        ..c.clone()
    }
}

/// Between two cameras; the light stays that of the first.
fn between(a: &Camera, b: &Camera, k: f64) -> Camera {
    use std::f64::consts::{PI, TAU};
    let ((ya, pa), (yb, pb)) = (angles(a), angles(b));
    // the short way round, and no jerk at either end
    let way = (yb - ya + PI).rem_euclid(TAU) - PI;
    let soft = k * k * (3.0 - 2.0 * k);
    let to = |x: f64, y: f64| x + (y - x) * soft;
    let mut c = turned(a, mix(a.eye, b.eye, k), (ya + way * soft, to(pa, pb)));
    c.focal = to(a.focal, b.focal);
    c.shift = to(a.shift, b.shift);
    c
}

/// A shot on its own, `k` from 0 to 1 through its time.
fn drift(o: &Obstacles, c: &Camera, stand: &Stand, middle: Point2) -> impl Fn(f64) -> Camera {
    let around = matches!(stand, Stand::Around { .. });
    let (yaw, pitch) = angles(c);
    let c = c.clone();
    let place = {
        let c = c.clone();
        move |k: f64, much: f64| {
            if around {
                let a = (k - 0.5) * much * TURN.to_radians();
                let (s, l) = a.sine_cosine();
                let (x, y) = (c.eye[0] - middle.x, c.eye[1] - middle.y);
                // clockwise, as the direction of view
                let eye = [middle.x + x * l + y * s, middle.y - x * s + y * l, c.eye[2]];
                turned(&c, eye, (yaw + a, pitch))
            } else {
                let d = k * much * AHEAD;
                let eye = [
                    c.eye[0] + yaw.sine() * d,
                    c.eye[1] + yaw.cosine() * d,
                    c.eye[2],
                ];
                turned(&c, eye, (yaw, pitch))
            }
        }
    };
    // less far if something is in the way, or not at all
    let much = [1.0, 0.75, 0.5, 0.25].into_iter().find(|m| {
        let at: Vec<P3> = (0..=8).map(|i| place(f64::from(i) / 8.0, *m).eye).collect();
        at.windows(2).all(|w| o.clear(w[0], w[1]))
    });
    move |k| place(k, much.unwrap_or(0.0))
}

/// Every picture of `tour` at `fps` pictures a second, and its stretches. All have the size of
/// the first shot. Empty if a shot has nothing to look at.
pub fn film(p: &Project, g: &Geometry, tour: &Tour, fps: f64) -> (Vec<Frame>, Vec<Piece>) {
    let mut found: Vec<(Shot, Camera)> = Vec::new();
    for name in &tour.shots {
        let Some(mut s) = p.shots.iter().find(|s| s.name == *name).cloned() else {
            return Default::default();
        };
        if let Some((first, _)) = found.first() {
            s.lens.size = first.lens.size;
        }
        let Some(c) = camera(p, g, &s) else {
            return Default::default();
        };
        found.push((s, c));
    }
    let o = Obstacles::new(p, g);
    let inside = |s: &Shot| !matches!(s.stand, Stand::Around { .. });
    let mut runs: Vec<Vec<(Shot, Camera)>> = Vec::new();
    for (s, c) in found {
        match runs.last_mut() {
            Some(r)
                if r.last()
                    .is_some_and(|(t, b)| inside(t) == inside(&s) && o.clear(b.eye, c.eye)) =>
            {
                r.push((s, c));
            }
            _ => runs.push(vec![(s, c)]),
        }
    }
    let boxes = g.items.iter().flat_map(|i| &i.solids).map(reach);
    let all = boxes.fold(([f64::MAX; 3], [f64::MIN; 3]), |(a, b), (lo, hi)| {
        (
            std::array::from_fn(|k| a[k].min(lo[k])),
            std::array::from_fn(|k| b[k].max(hi[k])),
        )
    });
    let middle = Point2::new((all.0[0] + all.1[0]) / 2.0, (all.0[1] + all.1[1]) / 2.0);

    let total = (tour.seconds * fps).round().max(1.0);
    let shots = tour.shots.len() as f64;
    let (mut frames, mut pieces, mut done) = (Vec::new(), Vec::new(), 0.0);
    for run in runs {
        // every shot has its share of the time
        done += run.len() as f64;
        let (from, to) = (frames.len(), (total * done / shots).round() as usize);
        let at = |i: usize| i as f64 / (to - from).saturating_sub(1).max(1) as f64;
        let room = inside(&run[0].0);
        let ways: Vec<f64> = (run.windows(2))
            .map(|w| {
                let (a, b) = (w[0].1.eye, w[1].1.eye);
                (0..3).map(|k| (b[k] - a[k]).powi(2)).sum::<f64>().sqrt()
            })
            .collect();
        let length: f64 = ways.iter().sum();
        let alone = drift(&o, &run[0].1, &run[0].0.stand, middle);
        for i in 0..to.saturating_sub(from) {
            let camera = if ways.is_empty() {
                alone(at(i))
            } else {
                // the same speed all the way
                let (mut rest, mut leg) = (at(i) * length, 0);
                while leg + 1 < ways.len() && rest > ways[leg] {
                    rest -= ways[leg];
                    leg += 1;
                }
                let k = (rest / ways[leg].max(1e-9)).clamp(0.0, 1.0);
                between(&run[leg].1, &run[leg + 1].1, k)
            };
            frames.push(Frame {
                camera,
                inside: room,
            });
        }
        pieces.push(Piece {
            shots: run.iter().map(|(s, _)| s.name.clone()).collect(),
            frames: from..frames.len(),
        });
    }
    (frames, pieces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn run(lines: &str) -> (Vec<Frame>, Vec<Piece>) {
        let src = format!(
            "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n{lines}\n\
             type wall W thickness 200 material concrete\ntemplate t\n  \
             wall W along * height 3000\n  space living within A/1 .. B/2 as living\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        film(&p, &crate::build(&p), &p.tours[0], 10.0)
    }

    fn step(a: &Frame, b: &Frame) -> f64 {
        let (a, b) = (a.camera.eye, b.camera.eye);
        (0..3).map(|k| (b[k] - a[k]).powi(2)).sum::<f64>().sqrt()
    }

    #[test]
    fn it_glides_where_the_way_is_free_and_cuts_at_a_wall() {
        let (f, p) = run("shot a from s distance 9000 size 800x400\n\
                          shot b from sw distance 9000\n\
                          shot c in L/space/living look n\n\
                          path way through a, b, c seconds 6");
        assert_eq!(f.len(), 60);
        assert_eq!(p[0].shots, ["a", "b"]);
        assert_eq!(p[0].frames, 0..40);
        assert_eq!((p[1].shots.len(), p[1].frames.clone()), (1, 40..60));
        assert!(f.iter().all(|f| f.camera.size == (800, 400)));
        // constant speed, and the camera ends where shot b stands
        let v: Vec<f64> = f[..40].windows(2).map(|w| step(&w[0], &w[1])).collect();
        assert!(v.iter().all(|x| (x - v[0]).abs() < 1e-6), "{v:?}");
        let half = 0.5f64.sqrt();
        let last = f[39].camera.forward;
        assert!(
            (last[0] - half).abs() < 1e-9 && (last[1] - half).abs() < 1e-9,
            "{last:?}"
        );
        assert!(!f[39].inside && f[40].inside);
        // the camera in the room goes ahead and stays off the walls
        assert!(step(&f[40], &f[59]) > 200.0);
        assert!(f[59].camera.eye[1] < 5000.0 - 100.0 - CLEAR);
    }

    #[test]
    fn a_shot_on_its_own_turns_around_the_building_in_the_same_distance() {
        let (f, p) = run("shot a from s distance 9000\nshot b from n distance 9000\n\
                          path way through a, b seconds 2");
        // the building stands between them
        assert_eq!(p.len(), 2);
        let far = |f: &Frame| (f.camera.eye[0] - 6000.0).hypotenuse(f.camera.eye[1] - 2500.0);
        assert!(f[..10].iter().all(|x| (far(x) - far(&f[0])).abs() < 1e-6));
        assert!(step(&f[0], &f[9]) > 1000.0);
        // it keeps looking at the middle
        for x in &f[..10] {
            let (d, e) = (x.camera.forward, x.camera.eye);
            assert!((d[0] * (2500.0 - e[1]) - d[1] * (6000.0 - e[0])).abs() < 1e-3);
        }
    }
}
