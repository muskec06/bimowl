// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pre-sizing: rules of thumb that say early that a concrete member is far too slim or far too
//! thick. A quiet result says nothing about strength; that is an engineer's work (D-009).
//!
//! - W0518 member slimmer than its rule allows
//! - W0519 every member of a type thicker than its rule needs
//! - W0550 a footing that presses the soil harder than the `rule` of the model allows
//! - W0558 a footing so near a deeper one that it presses on the soil beside it
//! - W0551 a column or bearing wall on the ground without a footing, in a model that has some

use crate::loads::{TILE, away_from, pieces};
use crate::punch;
use crate::soil::{bare, pressed, steps};
use crate::transfer::{Beams, moments};
use crate::{Body, Earth, On, Path, STEP, TakeDown, body};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::kin;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Section, density};
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::{BTreeMap, HashMap, HashSet};

/// A limit bimowl starts from; a `rule` line in the model replaces it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Default {
    pub kind: Kind,
    /// Of this material; `timber` is wood as well.
    pub of: &'static str,
    pub measure: &'static str,
    pub max: f64,
    pub min: f64,
    pub source: &'static str,
}

/// Rules of thumb for members of concrete, timber and masonry. The lower limits are bimowl's own guess at waste.
pub const DEFAULTS: [Default; 17] = [
    Default {
        kind: Kind::Beam,
        of: "concrete",
        measure: "span/depth",
        max: 14.0,
        min: 5.0,
        source: "EN 1992-1-1 table 7.4N, highly stressed, simply supported; whole depth taken",
    },
    Default {
        kind: Kind::Slab,
        of: "concrete",
        measure: "span/thickness",
        max: 30.0,
        min: 12.0,
        source: "EN 1992-1-1 table 7.4N, lightly stressed, interior span; whole thickness taken",
    },
    Default {
        kind: Kind::Column,
        of: "concrete",
        measure: "stress",
        max: 10.0,
        min: 1.0,
        source: "0.4 of 25 N/mm2 concrete, unfactored load",
    },
    // only for columns that lean
    Default {
        kind: Kind::Column,
        of: "concrete",
        measure: "push",
        max: 0.35,
        min: 0.0,
        source: "bimowl's own guess: about 19 degrees off upright",
    },
    // only for beams that carry a column or bearing wall
    Default {
        kind: Kind::Beam,
        of: "concrete",
        measure: "bending",
        max: 2.4,
        min: 0.0,
        source: "0.167 of 25 N/mm2 concrete (tension steel only) at 0.9 of the depth, by 1.4 for the loads",
    },
    // only for floors that lie on a column without a beam
    Default {
        kind: Kind::Slab,
        of: "concrete",
        measure: "punching",
        max: 0.6,
        min: 0.0,
        source: "EN 1992-1-1 6.4.4 for 25 N/mm2 concrete with 0.5 % of steel, by 1.5 for links or studs, by 1.4 for the loads",
    },
    Default {
        kind: Kind::Footing,
        of: "concrete",
        measure: "slope",
        max: 58.0,
        min: 0.0,
        source: "IBC 1809.6: a line between the lower edges at 30 degrees at most, in per cent",
    },
    Default {
        kind: Kind::Beam,
        of: "timber",
        measure: "span/depth",
        max: 13.0,
        min: 5.0,
        source: "bimowl's own: a deflection of 1/300 after creep (by 1.8) under 5 kN/m2, 11,000 N/mm2, joists 60 wide each 600 mm or beams 200 wide each 3 m",
    },
    Default {
        kind: Kind::Slab,
        of: "timber",
        measure: "span/thickness",
        max: 28.0,
        min: 12.0,
        source: "bimowl's own: a deflection of 1/300 after creep (by 1.8) under 5 kN/m2, 11,000 N/mm2, boards laid crosswise at 0.85 of that",
    },
    Default {
        kind: Kind::Column,
        of: "timber",
        measure: "stress",
        max: 6.0,
        min: 0.0,
        source: "bimowl's own: 24 N/mm2 along the grain by 0.8 and 1.25, by 1.4 for the loads, 0.55 left for slender ones",
    },
    Default {
        kind: Kind::Column,
        of: "timber",
        measure: "height/thickness",
        max: 25.0,
        min: 0.0,
        source: "bimowl's own: a slenderness of 87",
    },
    Default {
        kind: Kind::Wall,
        of: "timber",
        measure: "stress",
        max: 3.0,
        min: 0.0,
        source: "half of a column of timber: boards across do not carry",
    },
    Default {
        kind: Kind::Wall,
        of: "timber",
        measure: "height/thickness",
        max: 25.0,
        min: 0.0,
        source: "bimowl's own: a slenderness of 87",
    },
    Default {
        kind: Kind::Wall,
        of: "stud",
        measure: "stress",
        max: 6.0,
        min: 0.0,
        source: "as a column of timber, on studs 60 wide each 600 mm",
    },
    Default {
        kind: Kind::Wall,
        of: "stud",
        measure: "height/thickness",
        max: 25.0,
        min: 0.0,
        source: "bimowl's own: a slenderness of 87; sheets keep the studs from going sideways",
    },
    Default {
        kind: Kind::Wall,
        of: "masonry",
        measure: "stress",
        max: 1.0,
        min: 0.0,
        source: "bimowl's own: 5 N/mm2 by 2.5, by 1.4 for the loads, 0.7 left for slender ones",
    },
    Default {
        kind: Kind::Wall,
        of: "masonry",
        measure: "height/thickness",
        max: 27.0,
        min: 0.0,
        source: "EN 1996-1-1 5.5.1.4",
    },
];

/// The other side of a slab's span is looked for this many times as far as the near one.
const WIDER: f64 = 1.2;

/// Sizes of beams and columns go in steps of this, slabs in steps of 10 mm.
const SIZE: Mm = 50.0;
/// An overhang counts as a span of this many times its length.
const CANTILEVER: f64 = 2.0;

/// One member against its rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    pub element: usize,
    /// The column a floor is punched by, the deeper footing beside one.
    pub by: Option<usize>,
    /// What the rule limits: `span/depth`, `stress`, …
    pub measure: &'static str,
    /// Span by depth or thickness, or stress in N/mm².
    pub value: f64,
    /// Clear span in mm, load in kN, or moment in kNm.
    pub from: f64,
    pub max: f64,
    pub min: f64,
    /// Underside of a footing beside a deeper one.
    pub z0: Option<Mm>,
}

fn type_of(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Beam(b) => &b.beam_type,
        ElementData::Slab(s) => &s.slab_type,
        ElementData::Column(c) => &c.column_type,
        ElementData::Wall(w) => &w.wall_type,
        ElementData::Footing(x) => &x.footing_type,
        _ => "",
    }
}

/// Kind and type of a member.
pub fn type_name(p: &Project, i: usize) -> (Kind, &str) {
    (p.elements[i].kind(), type_of(p, i))
}

/// Material word of a type of beam, column, slab or wall.
pub fn material<'a>(p: &'a Project, kind: Kind, name: &str) -> &'a str {
    match kind {
        Kind::Wall => p.types.wall.get(name).map(|t| &t.material),
        Kind::Slab => p.types.slab.get(name).map(|t| &t.material),
        Kind::Column => p.types.column.get(name).map(|t| &t.material),
        Kind::Beam => p.types.beam.get(name).map(|t| &t.material),
        Kind::Footing => p.types.footing.get(name).map(|t| &t.material),
        _ => None,
    }
    .map_or("", |m| m.as_str())
}

/// Limits for a type; `None`: no rule speaks about it. A rule without types is for concrete and makes the
/// limits of other materials tighter, never wider.
fn limits(
    p: &Project,
    kind: Kind,
    measure: &str,
    name: &str,
    material: &str,
) -> Option<(f64, f64)> {
    let class = kin(material);
    let same = |d: &&Default| d.kind == kind && d.measure == measure;
    let own_default = DEFAULTS.iter().filter(same).find(|d| d.of == class);
    let d = own_default.or_else(|| DEFAULTS.iter().find(same))?;
    let of = |own: bool| {
        p.rules.iter().find(|r| {
            r.kind == kind
                && r.measure == measure
                && match own {
                    true => r.types.iter().any(|t| t == name),
                    false => r.types.is_empty(),
                }
        })
    };
    let own = of(true);
    let r = own.or_else(|| of(false).filter(|_| class == "concrete"));
    if r.is_none() {
        let d = own_default?;
        let tighter = of(false)
            .and_then(|r| r.max)
            .map_or(d.max, |m| m.min(d.max));
        return Some((tighter, d.min.min(tighter)));
    }
    // a limit the line leaves out is the default one, unless they would cross
    let max = r.and_then(|r| r.max);
    let min = r.and_then(|r| r.min);
    Some((
        max.unwrap_or(d.max.max(min.unwrap_or(0.0))),
        min.unwrap_or(d.min.min(max.unwrap_or(f64::MAX))),
    ))
}

fn area(s: Section) -> f64 {
    match s {
        Section::Rect { width, depth } => width * depth,
        Section::Circle { diameter } => std::f64::consts::PI * diameter * diameter / 4.0,
    }
}

/// `q` lies `d` beside the wall or beam `b`: how far it is to what carries the other side, square
/// to `b`. As far as `b` itself if nothing stands there.
fn across(q: Point2, d: Mm, b: &Body, all: &[&Body]) -> Mm {
    if !b.boxy {
        return d;
    }
    // how far a body lies from q, seen along +x, -x, +y, -y
    let ways = |o: &Body| [o.low.x - q.x, q.x - o.high.x, o.low.y - q.y, q.y - o.high.y];
    let Some(way) = ways(b).iter().position(|v| *v > 0.0) else {
        return d;
    };
    all.iter()
        .filter(|o| away_from(q, o) <= WIDER * d)
        .map(|o| ways(o)[way ^ 1])
        .filter(|v| *v > 0.0)
        .reduce(f64::min)
        .unwrap_or(d)
}

/// Every member a rule speaks about, in model order.
pub fn check(p: &Project, g: &Geometry, path: &Path, down: &TakeDown) -> Vec<Checked> {
    let mut out = Vec::new();
    let bodies: Vec<Option<Body>> = p
        .elements
        .iter()
        .zip(&g.items)
        .enumerate()
        .map(|(i, (_, it))| body(i, it))
        .collect();
    // a type that carries columns is deep for that, not for its span
    let carries: HashSet<&str> = down.on_beams.iter().map(|o| type_of(p, o.beam)).collect();
    let mut add = |i: usize, measure: &'static str, from: f64, value: f64| {
        let it = &g.items[i];
        let name = type_of(p, i);
        if let Some((max, min)) = limits(p, it.kind, measure, name, &it.material) {
            let deep = measure == "span/depth" && carries.contains(name);
            let min = if deep { 0.0 } else { min };
            out.push(Checked {
                element: i,
                by: None,
                measure,
                value,
                from,
                max,
                min,
                z0: None,
            });
        }
    };
    let posts: Vec<&Body> = path
        .columns
        .iter()
        .chain(&path.walls)
        .filter_map(|(i, _)| bodies[*i].as_ref())
        .collect();
    // the beams of a storey ask for the same posts
    let mut at_height: HashMap<u64, Vec<&Body>> = HashMap::new();
    for (i, ends) in &path.beams {
        let (ElementData::Beam(b), Some(me)) = (&p.elements[*i].data, &bodies[*i]) else {
            continue;
        };
        let Some(line) = p.beam_track(b) else {
            continue;
        };
        let depth = match p.types.beam.get(&b.beam_type).map(|t| t.section) {
            Some(Section::Rect { depth, .. }) => depth,
            Some(Section::Circle { diameter }) => diameter,
            None => continue,
        };
        // a beam on the ground, or one that ends on nothing, has no span to speak of
        if depth <= 0.0 || ends.iter().any(|on| on.is_empty() || on[0] == On::Ground) {
            continue;
        }
        let here = at_height.entry(me.z0.to_bits()).or_insert_with(|| {
            let all = posts.iter().copied();
            all.filter(|o| o.z0 < me.z0 - 1.0 && o.z1 >= me.z0 - 1.0)
                .collect()
        });
        let under: Vec<&&Body> = here.iter().filter(|o| o.meets(me)).collect();
        let place = line.places();
        let length = line.length();
        let n = (length / (STEP / 2.0)).ceil().max(1.0) as usize;
        let held = |v: Mm| {
            let q = place(v, 0.0);
            // the ends may rest on another beam
            let end = match () {
                _ if v < 1.0 => Some(&ends[0]),
                _ if v > length - 1.0 => Some(&ends[1]),
                _ => None,
            };
            under.iter().any(|o| o.near(q, 0.0))
                || end.into_iter().flatten().any(|x| match x {
                    On::Element(o) => bodies[*o].as_ref().is_some_and(|b| {
                        b.near(q, 50.0) || b.near(q, crate::LEDGE) && crate::ends_at(p, *o, q)
                    }),
                    On::Ground => true,
                })
        };
        // the face of a support between a free and a held point
        let face = |mut a: Mm, mut b: Mm| {
            let first = held(a);
            for _ in 0..12 {
                let m = (a + b) / 2.0;
                match held(m) == first {
                    true => a = m,
                    false => b = m,
                }
            }
            (a + b) / 2.0
        };
        // free stretches: where one begins, and whether nothing carries its start
        let mut span = 0.0f64;
        let mut free = (!held(0.0)).then_some((0.0, true));
        for k in 1..=n {
            let (a, b) = (
                length * (k - 1) as f64 / n as f64,
                length * k as f64 / n as f64,
            );
            match (free, held(b)) {
                (None, false) => free = Some((face(a, b), false)),
                (Some((from, open)), true) => {
                    let run = face(a, b) - from;
                    span = span.max(run * if open { CANTILEVER } else { 1.0 });
                    free = None;
                }
                _ => {}
            }
        }
        if let Some((from, _)) = free {
            span = span.max((length - from) * CANTILEVER);
        }
        // whole mm: equal beams get equal values
        let span = span.round();
        add(*i, "span/depth", span, span / depth);
    }
    // most storeys repeat: a slab over the same supports has the same span
    let mut known: HashMap<Vec<u64>, Mm> = HashMap::new();
    let earth = Earth::of(p, g);
    for s in &path.slabs {
        let ElementData::Slab(x) = &p.elements[s.slab].data else {
            continue;
        };
        let thick = p.types.slab.get(&x.slab_type).map_or(0.0, |t| t.core());
        let under: Vec<&Body> =
            s.on.iter()
                .filter_map(|x| match x {
                    On::Element(i) => bodies[*i].as_ref(),
                    On::Ground => None,
                })
                .collect();
        if thick <= 0.0 || under.is_empty() {
            continue;
        }
        let it = &g.items[s.slab];
        // a shell carries by its shape, not by its depth
        if it.pitched.as_ref().is_some_and(|r| r.curved) || x.dormer.is_some() {
            continue;
        }
        let plan = it.pitched.as_ref().map(|r| &r.plan);
        let Some(plan) = plan.or(it.solids.first().map(|s| &s.profile)) else {
            continue;
        };
        let mut key: Vec<u64> = vec![plan.area().to_bits(), plan.perimeter().to_bits()];
        for b in &under {
            let edge = [b.low.x, b.low.y, b.high.x, b.high.y];
            key.extend(edge.iter().map(|v| v.to_bits()));
            key.push(b.plan.len() as u64);
        }
        let top = it.solids.first().map_or(0.0, |s| s.z1);
        key.push(earth.key(top));
        let span = *known.entry(key).or_insert_with(|| {
            // per square of 2 m, only what can matter to a point in it
            let mut tiles: HashMap<(i64, i64), Vec<&Body>> = HashMap::new();
            pieces(plan)
                .iter()
                .filter(|(q, _)| !earth.holds(*q, top))
                .map(|(q, _)| {
                    let (tx, ty) = ((q.x / TILE).floor(), (q.y / TILE).floor());
                    let under = tiles.entry((tx as i64, ty as i64)).or_insert_with(|| {
                        let mid = Point2::new((tx + 0.5) * TILE, (ty + 0.5) * TILE);
                        let d: Vec<Mm> = under.iter().map(|b| away_from(mid, b)).collect();
                        let half = TILE * 0.7072;
                        let most = d.iter().copied().fold(f64::MAX, f64::min) + half;
                        let kept = under.iter().zip(&d);
                        kept.filter(|(_, d)| **d <= WIDER * most + half)
                            .map(|(b, _)| *b)
                            .collect()
                    });
                    let near = under
                        .iter()
                        .map(|b| (away_from(*q, b), *b))
                        .min_by(|a, b| a.0.total_cmp(&b.0));
                    match near {
                        // beside a wall or beam the span is twice the way to it; off a column
                        // or a wall's end the farthest point is on the diagonal of a bay
                        Some((d, b)) if b.kind != Kind::Column && b.beside(*q) => {
                            d + across(*q, d, b, under)
                        }
                        Some((d, _)) => d * std::f64::consts::SQRT_2,
                        None => 0.0,
                    }
                })
                .fold(0.0, f64::max)
        });
        add(s.slab, "span/thickness", span, span / thick);
    }
    for f in &down.feet {
        let it = &g.items[f.element];
        let (low, high) =
            (it.solids.iter()).fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s.z0), b.max(s.z1)));
        if let ElementData::Wall(w) = &p.elements[f.element].data
            && let Some(t) = p.types.wall.get(&w.wall_type)
            && f.area_above > 0.0
            && t.core() > 0.0
        {
            // under a slope as high as it is in the middle of its length
            let foot = (it.solids.iter().filter(|s| s.z0 - low < 1.0)).map(|s| s.profile.area());
            let high = match it.pitched {
                Some(_) => {
                    it.solids.iter().map(Prism::volume).sum::<Mm>() / foot.sum::<Mm>().max(1.0)
                }
                None => high - low,
            };
            add(f.element, "height/thickness", high, high / t.core());
            // studs carry with a part of their layer: of timber it is known, if the model says so
            let of = bimowl_core::model::core(&t.layers).and_then(|i| t.layers[i].studs());
            let part = match (t.material.as_str(), of) {
                ("stud", Some((w, _))) if kin(w) == "timber" => 60.0 / 600.0,
                ("stud", _) => 0.0,
                _ => 1.0,
            };
            let bears = between_holes(it, t.thickness) * t.core() * part;
            if bears > 0.0 {
                let kn = f.load.sum();
                add(f.element, "stress", kn, kn * 1000.0 / bears);
            }
        }
        if let ElementData::Column(c) = &p.elements[f.element].data
            && let Some(t) = p.types.column.get(&c.column_type)
            && t.material != "concrete"
        {
            let (w, d) = sides(t.section);
            let thin = w.min(d).max(1.0);
            add(
                f.element,
                "height/thickness",
                high - low,
                (high - low) / thin,
            );
        }
        if let ElementData::Column(c) = &p.elements[f.element].data
            && let Some(t) = p.types.column.get(&c.column_type)
            && area(t.section) > 0.0
        {
            let kn = f.load.sum();
            let far = c.lean.x.hypotenuse(c.lean.y);
            let up = g.items[f.element]
                .rake
                .as_ref()
                .map_or(0.0, |r| far / (r.z1 - r.z0));
            // along the axis the force is larger and the cut across it smaller
            let along = 1.0 + up * up;
            add(
                f.element,
                "stress",
                kn,
                kn * 1000.0 / area(t.section) * along,
            );
            if up > 0.0 {
                add(f.element, "push", kn * up, up);
            }
        }
    }
    if !down.on_beams.is_empty() {
        for (i, knm) in moments(&Beams::new(p, g, path), &down.on_beams) {
            if let ElementData::Beam(b) = &p.elements[i].data
                && let Some(t) = p.types.beam.get(&b.beam_type)
            {
                let (w, h) = sides(t.section);
                add(i, "bending", knm, knm * 1e6 / (w * h * h).max(1.0));
            }
        }
    }
    for x in punch::all(p, g, path, down) {
        let name = type_of(p, x.slab);
        let material = &g.items[x.slab].material;
        if let Some((max, min)) = limits(p, Kind::Slab, "punching", name, material) {
            out.push(Checked {
                element: x.slab,
                by: Some(x.column),
                measure: "punching",
                value: x.stress,
                from: x.load,
                max,
                min,
                z0: None,
            });
        }
    }
    for x in steps(p, g) {
        let name = type_of(p, x.upper);
        // soil, whatever the footing is made of
        if let Some((max, min)) = limits(p, Kind::Footing, "slope", name, "concrete") {
            out.push(Checked {
                element: x.upper,
                by: Some(x.lower),
                measure: "slope",
                value: x.drop / x.away.max(1.0) * 100.0,
                from: x.drop,
                max,
                min,
                z0: g.items[x.upper].soles().next().map(|s| s.z0),
            });
        }
    }
    // no rule of thumb knows the soil: only the model does
    let all = pressed(p, g, down);
    for x in &all {
        let name = type_of(p, x.footing);
        let rule = |own: bool| {
            let of = p.rules.iter().filter(|r| r.kind == Kind::Footing);
            let mut of = of.filter(|r| r.measure == "pressure");
            of.find(|r| match own {
                true => r.types.iter().any(|t| t == name),
                false => r.types.is_empty(),
            })
        };
        let r = rule(true).or_else(|| rule(false));
        out.push(Checked {
            element: x.footing,
            by: None,
            measure: "pressure",
            value: x.pressure(),
            from: x.load + x.floor,
            max: r.and_then(|r| r.max).unwrap_or(f64::INFINITY),
            min: r.and_then(|r| r.min).unwrap_or(0.0),
            z0: None,
        });
    }
    out.extend(bare(p, g, down, &all).into_iter().map(|element| Checked {
        element,
        by: None,
        measure: BARE,
        value: 0.0,
        from: 0.0,
        max: f64::INFINITY,
        min: 0.0,
        z0: None,
    }));
    out
}

/// Whether a floor is measured where a column stands under it.
fn what_of(c: &Checked) -> bool {
    c.measure == "punching"
}

/// Whether a wall or column is measured by its height.
fn what_is_high(c: &Checked) -> bool {
    c.measure == "height/thickness"
}

/// The measure of a column or wall that lacks a footing: there is nothing to compare.
const BARE: &str = "footing";

/// A footing that presses with `max` for the load of `c`, as wide as long as it is now.
fn wider(p: &Project, c: &Checked, max: f64) -> Option<String> {
    let ElementData::Footing(x) = &p.elements[c.element].data else {
        return None;
    };
    let t = p.types.footing.get(&x.footing_type)?;
    // its own weight grows with its area
    let area = c.from / c.value.max(1e-9);
    let own = density(&t.material).unwrap_or(0.0) * 9.81e-3 * t.thickness / 1000.0;
    let own = match p
        .types
        .density
        .get(&(Kind::Footing, x.footing_type.clone()))
    {
        Some(d) => d * 9.81e-3 * t.thickness / 1000.0,
        None => own,
    };
    let (room, now) = (max - own, c.value - own);
    let more = (area > 0.0 && room > 0.0).then_some(now / room)?;
    let up = |v: Mm| ((v / 100.0 - 1e-6).ceil() * 100.0).max(100.0);
    let said = match (t.size, t.width) {
        (Some((w, d)), _) => format!("size {}x{}", up(w * more.sqrt()), up(d * more.sqrt())),
        (_, Some(w)) => format!("width {}", up(w * more)),
        _ => format!(
            "a raft of {:.0} times this area, or piles",
            (more * 10.0).ceil() / 10.0
        ),
    };
    Some(said)
}

/// How long a wall is at the height where doors and windows leave the least of it, in mm.
fn between_holes(it: &Item, thick: Mm) -> Mm {
    // the long side of a plan that is about a rectangle
    let long = |x: &Profile| {
        let half = x.perimeter() / 2.0;
        (half + (half * half - 4.0 * x.area()).max(0.0).sqrt()) / 2.0
    };
    let at = |z: Mm, all: &[Prism]| -> Vec<Mm> {
        let cut = all.iter().filter(|s| s.z0 < z && z < s.z1);
        cut.map(|s| long(&s.profile)).collect()
    };
    let middle = |s: &Prism| (s.z0 + s.z1) / 2.0;
    let heights = it.voids.iter().chain(it.solids.first()).map(middle);
    let left = |z: Mm| {
        let all: Mm = (it.solids.iter().filter(|s| s.z0 < z && z < s.z1))
            .map(|s| s.profile.area() / thick.max(1.0))
            .sum();
        all - at(z, &it.voids).iter().sum::<Mm>()
    };
    heights.map(left).fold(f64::MAX, f64::min).max(0.0)
}

/// Width and depth.
fn sides(s: Section) -> (Mm, Mm) {
    match s {
        Section::Rect { width, depth } => (width, depth),
        Section::Circle { diameter } => (diameter, diameter),
    }
}

/// The next size up that keeps `limit`, or the next one down (`up` false).
fn size(p: &Project, c: &Checked, limit: f64, up: bool) -> String {
    let step = |v: f64, by: f64| match up {
        true => ((v / by - 1e-6).ceil() * by).max(by),
        false => ((v / by + 1e-6).floor() * by).max(by),
    };
    match &p.elements[c.element].data {
        ElementData::Slab(x) if c.measure == "punching" => {
            let layered = p.types.slab.get(&x.slab_type);
            let layered = layered.filter(|t| !t.layers.is_empty());
            let word = layered.map_or("thickness", |t| t.material.as_str());
            let now = p.types.slab.get(&x.slab_type).map_or(0.0, |t| t.core());
            format!("{word} {}", step(punch::thick(p, c, now, limit), 10.0))
        }
        ElementData::Slab(x) => {
            let layered = p.types.slab.get(&x.slab_type);
            let layered = layered.filter(|t| !t.layers.is_empty());
            let word = layered.map_or("thickness", |t| t.material.as_str());
            format!("{word} {}", step(c.from / limit, 10.0))
        }
        ElementData::Beam(b) if c.measure == "bending" => {
            let depth = p
                .types
                .beam
                .get(&b.beam_type)
                .map_or(0.0, |t| sides(t.section).1);
            format!("depth {}", step(depth * (c.value / limit).sqrt(), SIZE))
        }
        ElementData::Beam(_) => format!("depth {}", step(c.from / limit, SIZE)),
        ElementData::Wall(w) => {
            let t = p.types.wall.get(&w.wall_type);
            let word = t.filter(|t| !t.layers.is_empty());
            let word = word.map_or("thickness", |t| t.material.as_str());
            let need = match c.measure {
                "stress" => t.map_or(0.0, |t| t.core()) * c.value / limit,
                _ => c.from / limit,
            };
            format!("{word} {}", step(need, 10.0))
        }
        ElementData::Column(x) if c.measure == "height/thickness" => {
            let t = p.types.column.get(&x.column_type);
            let (w, d) = t.map_or((0.0, 0.0), |t| sides(t.section));
            let need = step(c.from / limit, SIZE);
            format!("section {}x{}", need.max(w), need.max(d))
        }
        ElementData::Column(x) if c.measure == "push" => {
            let far = x.lean.x.hypotenuse(x.lean.y) * limit / c.value;
            format!("a lean of {:.0}", (far / 50.0 + 1e-6).floor() * 50.0)
        }
        ElementData::Column(x) => {
            let k = (c.value / limit).sqrt();
            match p.types.column.get(&x.column_type).map(|t| t.section) {
                Some(Section::Rect { width, depth }) => {
                    format!(
                        "section {}x{}",
                        step(width * k, SIZE),
                        step(depth * k, SIZE)
                    )
                }
                Some(Section::Circle { diameter }) => {
                    format!("diameter {}", step(diameter * k, SIZE))
                }
                None => String::new(),
            }
        }
        _ => String::new(),
    }
}

/// The size each type that is slim asks for, by its hardest-worked member, as a clause of its line.
pub fn wanted(p: &Project, all: &[Checked]) -> Vec<(Kind, String, String)> {
    let mut out: BTreeMap<(Kind, &str), &Checked> = BTreeMap::new();
    // what a lean pushes or the soil bears is no matter of this size
    let of = ["push", "pressure", "slope", BARE];
    let slim = all.iter().filter(|c| c.value > c.max * 1.0001);
    for c in slim.filter(|c| !of.contains(&c.measure)) {
        let most = out.entry(type_name(p, c.element)).or_insert(c);
        if c.value / c.max > most.value / most.max {
            *most = c;
        }
    }
    let size = |(k, c): ((Kind, &str), &Checked)| (k.0, k.1.to_string(), size(p, c, c.max, true));
    out.into_iter().map(size).collect()
}

/// The value of a measure as it is printed: a push is a share, with two digits.
pub fn shown(c: &Checked) -> String {
    match c.measure {
        "push" => format!("{:.2}", c.value),
        "pressure" | "slope" => format!("{:.0}", c.value),
        "punching" => format!("{:.2}", c.value),
        _ => format!("{:.1}", c.value),
    }
}

/// The hardest-worked member of each type, by kind, type and measure.
pub fn worst<'a>(
    p: &'a Project,
    all: &'a [Checked],
) -> BTreeMap<(Kind, &'a str, &'static str), &'a Checked> {
    let mut out: BTreeMap<(Kind, &str, &'static str), &Checked> = BTreeMap::new();
    for c in all.iter().filter(|c| c.measure != BARE) {
        let (kind, name) = type_name(p, c.element);
        let e = out.entry((kind, name, c.measure)).or_insert(c);
        if c.value > e.value {
            *e = c;
        }
    }
    out
}

pub(crate) fn findings(
    p: &Project,
    all: &[Checked],
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut warn = |c: &Checked, code: &'static str, how: &str, limit: f64, up: bool| {
        let e = &p.elements[c.element];
        let (kind, name) = type_name(p, c.element);
        let from = match kind {
            _ if c.measure == "push" => format!(
                "pushes the floors at its head and foot {:.0} kN sideways",
                c.from
            ),
            _ if what_is_high(c) => format!("{:.1} m high", c.from / 1000.0),
            Kind::Column | Kind::Wall if p.loads.is_empty() => {
                format!("{:.0} kN of own weight only, no `load` lines", c.from)
            }
            Kind::Column | Kind::Wall => format!("{:.0} kN", c.from),
            _ if what_of(c) => format!("{:.0} kN of this floor", c.from),
            _ if c.measure == "bending" => {
                format!("{:.0} kNm from the columns or walls it carries", c.from)
            }
            _ => format!("clear span {:.1} m", c.from / 1000.0),
        };
        let what = c.measure;
        let unit = if what.contains('/') || what == "push" {
            ""
        } else {
            " N/mm2"
        };
        let word = if up { "max" } else { "min" };
        let msg = format!(
            "pre-sizing: {} {name} is {how}{}: {what} {}{unit}, {word} {limit} ({from})",
            e.id(),
            c.by.map_or(String::new(), |i| format!(" at {}", p.elements[i].id())),
            shown(c)
        );
        let next = size(p, c, limit, up);
        let idle = match c.measure == "span/thickness" && up {
            true => crate::idle(p, c.element),
            false => None,
        };
        let hint = format!(
            "try {next}{}, or set your own limit: rule {kind} {what} {word} … for {name}",
            match kind {
                _ if what_of(c) => ", a larger column or beams",
                Kind::Wall => "; `bears no` on its type if it is a partition",
                _ => "",
            }
        );
        let hint = match idle {
            Some(t) => format!("{hint}; {t}"),
            None => hint,
        };
        let (f, l, col) = origins.get(c.element).cloned().unwrap_or_default();
        out.push(Diagnostic::warning(f, l, col, code, msg).with_hint(hint));
    };
    let (mut hard, mut open, mut near) = (Vec::new(), Vec::new(), Vec::new());
    for c in all {
        match c.measure {
            "pressure" if c.value > c.max * 1.0001 => hard.push(c),
            BARE => open.push(c),
            "slope" if c.value > c.max * 1.0001 => near.push(c),
            _ => {}
        }
    }
    let members = all
        .iter()
        .filter(|c| !["pressure", "slope", BARE].contains(&c.measure));
    let members: Vec<Checked> = members.cloned().collect();
    let all = &members[..];
    // the worst first: lines of several members keep the first message
    let mut slim: Vec<&Checked> = all.iter().filter(|c| c.value > c.max * 1.0001).collect();
    slim.sort_by(|a, b| (b.value / b.max).total_cmp(&(a.value / a.max)));
    for c in slim {
        let how = if c.measure == "push" {
            "leaning far"
        } else {
            "slim"
        };
        warn(c, "W0518", how, c.max, true);
    }
    for c in worst(p, all).values() {
        if c.value < c.min * 0.9999 {
            warn(c, "W0519", "thick, as all of its type", c.min, false);
        }
    }
    let at = |i: usize| origins.get(i).cloned().unwrap_or_default();
    hard.sort_by(|a, b| (b.value / b.max).total_cmp(&(a.value / a.max)));
    for c in hard {
        let msg = format!(
            "pre-sizing: {} {} presses the soil with {:.0} kN/m2, max {} ({:.0} kN from above)",
            p.elements[c.element].id(),
            type_of(p, c.element),
            c.value,
            c.max,
            c.from
        );
        let next = wider(p, c, c.max);
        let next = next.unwrap_or("a larger one of less thickness, or piles".into());
        let hint = format!("try {next}; the soil report and an engineer have the last word");
        let (f, l, col) = at(c.element);
        out.push(Diagnostic::warning(f, l, col, "W0550", msg).with_hint(hint));
    }
    near.sort_by(|a, b| (b.value / b.max).total_cmp(&(a.value / a.max)));
    for c in near {
        let Some(lower) = c.by else { continue };
        let (x, m) = (&p.elements[c.element], |v: Mm| {
            format!("{:.1} m", v / 1000.0)
        });
        let away = c.from / c.value * 100.0;
        let msg = format!(
            "pre-sizing: {} presses on the soil beside {}: {} higher and {} away, slope {:.0} %, max {}",
            x.id(),
            p.elements[lower].id(),
            m(c.from),
            m(away),
            c.value.min(999.0),
            c.max
        );
        let deeper = c.from - away * c.max / 100.0;
        let now = match &x.data {
            ElementData::Footing(f) => f.deep.or_else(|| {
                let low = c.z0?;
                Some(p.level(&x.level)?.elevation - low)
            }),
            _ => None,
        };
        let by = ((now.unwrap_or(0.0) + deeper) / 100.0 - 1e-6).ceil() * 100.0;
        let hint = format!("put it as deep: footing … under … deep {by}, or farther away");
        let (f, l, col) = at(c.element);
        out.push(Diagnostic::warning(f, l, col, "W0558", msg).with_hint(hint));
    }
    for c in open {
        let msg = format!(
            "{} stands on the ground without a footing",
            p.elements[c.element].id()
        );
        let hint = "footing … under column * and under wall … on its level, or a raft within …";
        let (f, l, col) = at(c.element);
        out.push(Diagnostic::warning(f, l, col, "W0551", msg).with_hint(hint));
    }
    out
}
