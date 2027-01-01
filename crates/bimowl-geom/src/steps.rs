// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

//! What a `type stair` is made of: steps on a leaning slab if it is cast, else treads between two
//! strings, with boards under their fronts unless they are open.

use bimowl_core::math::Exact;
use bimowl_core::model::{
    Climb, Element, ElementData, Mm, Point2, Project, Stair, StairType, Track,
};

use crate::{Part, Prism, Profile, Rake};

/// How far a string goes above the fronts of the treads and below the treads.
const OVER: Mm = 40.0;
const UNDER: Mm = 60.0;
/// The board under the front of a tread.
const BOARD: Mm = 20.0;
/// The frame under a landing.
const FRAME: Mm = 200.0;

/// One flight: `n` steps from `a` towards `b`.
struct Flight {
    pub line: (Point2, Point2),
    pub steps: usize,
    pub tread: Mm,
    pub riser: Mm,
    pub z: Mm,
    /// It begins on a floor, not on the edge of a landing.
    pub grounded: bool,
    /// From its last step up to the floor or the landing it comes to.
    pub over: Mm,
}

/// A landing, and the top of the flight that comes up to it.
struct Landing {
    pub ring: Vec<Point2>,
    pub z: Mm,
}

/// An upright face seen from the side: along the flight, and up from its foot.
type Side = Vec<(Mm, Mm)>;

/// What of `side` lies where `over` is not below 0.
fn keep(side: &[(Mm, Mm)], over: impl Fn((Mm, Mm)) -> Mm) -> Side {
    let mut out = Vec::new();
    for (i, a) in side.iter().enumerate() {
        let b = side[(i + 1) % side.len()];
        let (x, y) = (over(*a), over(b));
        if x >= 0.0 {
            out.push(*a);
        }
        if x * y < 0.0 {
            let k = x / (x - y);
            out.push((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k));
        }
    }
    out
}

/// How a level line goes through a side without hollows.
fn across(side: &[(Mm, Mm)], z: Mm) -> Option<(Mm, Mm)> {
    let (mut lo, mut hi) = (Mm::MAX, Mm::MIN);
    for (i, a) in side.iter().enumerate() {
        let b = side[(i + 1) % side.len()];
        if (a.1 - z) * (b.1 - z) > 0.0 {
            continue;
        }
        let ends = match (a.1 - b.1).abs() < 1e-9 {
            true => [a.0, b.0],
            false => [a.0 + (b.0 - a.0) * (z - a.1) / (b.1 - a.1); 2],
        };
        for u in ends {
            (lo, hi) = (lo.min(u), hi.max(u));
        }
    }
    (lo <= hi).then_some((lo, hi))
}

impl Flight {
    fn length(&self) -> Mm {
        self.steps as Mm * self.tread
    }

    fn strip(&self, across: (Mm, Mm), u: (Mm, Mm)) -> Vec<Point2> {
        let line = Track::line(self.line.0, self.line.1);
        line.strip(across, u.0, u.1).0
    }

    /// The body of a side between two lines beside the walking line.
    fn body(&self, side: &[(Mm, Mm)], wide: (Mm, Mm)) -> Vec<Rake> {
        let mut at: Vec<Mm> = side.iter().map(|q| q.1).collect();
        at.sort_by(Mm::total_cmp);
        at.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        let piece = |w: &[Mm]| {
            let (low, high) = (across(side, w[0] + 1e-6)?, across(side, w[1] - 1e-6)?);
            // a point would be no outline
            let some = |(a, b): (Mm, Mm)| (a, b.max(a + 0.05));
            Some(Rake {
                foot: Profile::poly(self.strip(wide, some(low))),
                lean: Point2::new(0.0, 0.0),
                head: Some(self.strip(wide, some(high))),
                z0: self.z + w[0],
                z1: self.z + w[1],
            })
        };
        at.windows(2).filter_map(piece).collect()
    }

    /// Between two lines as steep as the flight, `up` and `down` from its inner corners.
    fn leaning(&self, up: Mm, down: Mm) -> Side {
        let (l, k) = (self.length(), self.riser / self.tread);
        let top = l * k;
        let all = vec![(0.0, -down), (l, top - down), (l, top + up), (0.0, up)];
        // not into the floor it stands on, nor over the one it comes to
        let all = match self.grounded {
            true => keep(&all, |q| q.1),
            false => all,
        };
        keep(&all, |q| top + self.over - q.1)
    }
}

/// The steps of a stair, whose treads are `solids`, and what carries them.
fn parts(t: &StairType, width: Mm, flights: &[Flight], landing: Option<&Landing>) -> Vec<Part> {
    match t.cast() {
        true => cast(t, width, flights, landing),
        false => built(t, width, flights, landing),
    }
}

fn part(material: &str, solids: Vec<Prism>, rakes: Vec<Rake>) -> Part {
    Part {
        pane: false,
        glass: false,
        own: false,
        material: material.to_string(),
        look: None,
        solids,
        faces: Vec::new(),
        rakes,
    }
}

fn cast(t: &StairType, width: Mm, flights: &[Flight], landing: Option<&Landing>) -> Vec<Part> {
    let wide = (-width / 2.0, width / 2.0);
    let mut rakes = Vec::new();
    for f in flights {
        let (g, h) = (f.tread, f.riser);
        for i in 0..f.steps {
            let (u, z) = (i as Mm * g, i as Mm * h);
            rakes.extend(f.body(&[(u, z), (u + g, z + h), (u, z + h)], wide));
        }
        // the slab under them, as thick as it is at right angles
        let down = t.thickness * g.hypotenuse(h) / g;
        rakes.extend(f.body(&f.leaning(0.0, down), wide));
        // … and on below the landing until it meets its lower face
        if let (true, Some(l)) = (f.grounded, landing) {
            let (from, top) = (f.length(), l.z - t.thickness - f.z);
            let low = from * h / g - down;
            if top > low {
                let side = [(from, low), (from + (top - low) * g / h, top), (from, top)];
                rakes.extend(f.body(&side, wide));
            }
        }
    }
    let flat = landing.map(|l| Prism {
        profile: Profile::poly(l.ring.clone()),
        z0: l.z - t.thickness,
        z1: l.z,
    });
    vec![part(&t.material, flat.into_iter().collect(), rakes)]
}

fn built(t: &StairType, width: Mm, flights: &[Flight], landing: Option<&Landing>) -> Vec<Part> {
    let half = width / 2.0;
    // a plate, or a board as thick as a tread
    let side = match t.strings.as_str() {
        "steel" | "aluminium" => 12.0,
        _ => 45.0,
    };
    let (mut flat, mut frame, mut rakes) = (Vec::new(), Vec::new(), Vec::new());
    for f in flights {
        let (g, h) = (f.tread, f.riser);
        let between = (side - half, half - side);
        for i in 0..f.steps {
            let (u, top) = (i as Mm * g, f.z + (i + 1) as Mm * h);
            let mut lay = |u1: Mm, z0: Mm, z1: Mm| {
                flat.push(Prism {
                    profile: Profile::poly(f.strip(between, (u, u1))),
                    z0,
                    z1,
                });
            };
            lay(u + g, top - t.thickness, top);
            if !t.open && h > t.thickness + 1.0 {
                lay(u + BOARD, top - h, top - t.thickness);
            }
        }
        let lean = f.leaning(h + OVER, t.thickness + UNDER);
        for wide in [(-half, side - half), (half - side, half)] {
            rakes.extend(f.body(&lean, wide));
        }
    }
    if let Some(l) = landing {
        flat.push(Prism {
            profile: Profile::poly(l.ring.clone()),
            z0: l.z - t.thickness,
            z1: l.z,
        });
        frame.push(Prism {
            profile: Profile::Polygon {
                outer: l.ring.clone(),
                holes: vec![within(&l.ring, side)],
            },
            z0: l.z - t.thickness - FRAME,
            z1: l.z - t.thickness,
        });
    }
    let mut carries = part(&t.strings, frame, rakes);
    carries.own = t.strings != t.material;
    vec![part(&t.material, flat, Vec::new()), carries]
}

/// A rectangle as far inside another one.
fn within(ring: &[Point2], by: Mm) -> Vec<Point2> {
    let n = ring.len();
    let way = |a: Point2, b: Point2| {
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        Point2::new((b.x - a.x) / l, (b.y - a.y) / l)
    };
    (0..n)
        .map(|i| {
            let q = ring[i];
            let (u, v) = (way(q, ring[(i + 1) % n]), way(q, ring[(i + n - 1) % n]));
            Point2::new(q.x + (u.x + v.x) * by, q.y + (u.y + v.y) * by)
        })
        .collect()
}

/// What the stair `e` is made of, if its type is known; `solids` are its steps.
pub fn made(p: &Project, e: &Element, solids: &[Prism]) -> Option<Vec<Part>> {
    let ElementData::Stair(s) = &e.data else {
        return None;
    };
    let t = p.types.stair.get(&s.stair_type)?;
    if s.back.is_some() {
        let (flights, landing) = turned(&p.climb(&e.level, s)?, solids)?;
        return Some(parts(t, s.width, &flights, Some(&landing)));
    }
    let (a, b) = (p.grid.resolve(&s.start)?, p.grid.resolve(&s.end)?);
    let up = |name: &str| {
        p.levels
            .iter()
            .find(|l| l.name == name)
            .map(|l| l.elevation)
    };
    let z = up(&e.level)?;
    let rise = up(&s.to_level)? - z;
    let steps = Stair::risers(rise, s.riser);
    let flight = Flight {
        line: (a, b),
        steps,
        tread: (b.x - a.x).hypotenuse(b.y - a.y) / steps as Mm,
        riser: rise / steps as Mm,
        z,
        grounded: true,
        over: 0.0,
    };
    Some(parts(t, s.width, &[flight], None))
}

/// A tread that is not cast is no higher than its board.
pub(crate) fn thin(t: &StairType, solids: &mut [Prism]) {
    for s in solids.iter_mut().filter(|_| !t.cast()) {
        s.z0 = s.z0.max(s.z1 - t.thickness);
    }
}

/// The ring of a landing and the flights of a stair that turns.
fn turned(climb: &Climb, solids: &[Prism]) -> Option<Split> {
    let (walk, tread, riser) = (&climb.walk, climb.tread, climb.riser);
    let n = solids.len() / 2;
    let (first, flat) = (solids.first()?, solids.get(n)?);
    let Profile::Polygon { outer, .. } = &flat.profile else {
        return None;
    };
    let flight = |line, z, grounded, over| Flight {
        line,
        steps: n,
        tread,
        riser,
        z,
        grounded,
        over,
    };
    let (a, b, c, d) = (walk[0], walk[1], walk[2], walk[3]);
    // the walking line goes to the middle of the landing
    let edge = |from: Point2, to: Point2, u: Mm| {
        let l = (to.x - from.x).hypotenuse(to.y - from.y).max(1e-9);
        let k = u / l;
        Point2::new(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k)
    };
    let far = n as Mm * tread;
    let end = (climb.risers as Mm - 2.0 * n as Mm - 1.0).max(0.0) * riser;
    Some((
        vec![
            flight((a, edge(a, b, far)), first.z0, true, riser),
            flight((edge(d, c, far), d), flat.z1, false, end),
        ],
        Landing {
            ring: outer.clone(),
            z: flat.z1,
        },
    ))
}

type Split = (Vec<Flight>, Landing);
