// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-changes: what is different between two states of a building (D-182). Elements are the same
//! by their stable id (D-011); one that stands where another stood, of the same kind and type, is that
//! one under a new name. Only what one would see or count is a change: a place written another way is
//! none. Heights count from the level, so a taller storey does not move all that is above it.

pub mod electric;
pub mod works;

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, ElementId, Kind, Mm, Point2, Project};
use bimowl_geom::doors::{Leaf, leaves};
use bimowl_geom::poly::shared;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use bimowl_qto::{Measure, Row, Takeoff};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Less is no difference (mm).
const TOL: Mm = 0.5;
/// The same for measures, in m, m2 and m3.
const EPS: f64 = 0.0005;

/// One state of the building.
#[derive(Clone, Copy)]
pub struct State<'a> {
    pub p: &'a Project,
    pub g: &'a Geometry,
    pub t: &'a Takeoff,
}

/// One difference of an element that is in both states.
#[derive(Debug, Clone, PartialEq)]
pub enum Note {
    /// Another type, or another use of a room.
    Type(String, String),
    /// Its type, or the finish of its use, is not what it was; its size may follow from that.
    Defined,
    /// East, north and up, in mm.
    Moved([Mm; 3]),
    /// Measures before and after.
    Size(Vec<(Measure, f64, f64)>),
    /// Another shape with the same measures.
    Shape,
    /// The leaf turns to another side.
    Leaf,
    /// Holes of a wall for pipes and ducts: how many before and after; as many elsewhere or larger.
    Holes(usize, usize),
    /// A slab that is a balcony now, or no longer.
    Balcony(bool),
}

/// An element that is new, gone or different: its place in the elements of each state.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub was: Option<usize>,
    pub now: Option<usize>,
    /// The name it had, if it has another now.
    pub renamed: Option<String>,
    pub notes: Vec<Note>,
}

impl Change {
    /// Nothing but its type is different.
    pub fn by_type(&self) -> bool {
        self.renamed.is_none() && self.notes == [Note::Defined]
    }
}

/// A level that is new, gone, renamed or at another height: name and elevation.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelChange {
    pub was: Option<(String, Mm)>,
    pub now: Option<(String, Mm)>,
}

/// A sum over the elements of a kind and type.
#[derive(Debug, Clone, PartialEq)]
pub struct Quantity {
    pub kind: Kind,
    pub type_name: String,
    pub elements: (usize, usize),
    /// Only those that differ.
    pub measures: Vec<(Measure, f64, f64)>,
}

/// A finish or layer, as `carpet on floor`, and its measures before and after.
pub type Layer = (String, Vec<(Measure, f64, f64)>);

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Changes {
    pub levels: Vec<LevelChange>,
    /// Axes that are new, gone or elsewhere: name, position before and after.
    pub axes: Vec<(String, Option<Mm>, Option<Mm>)>,
    /// What is defined anew, such as `door D90`, `finish bath`, `look oak`; and how many elements in
    /// both states have it.
    pub defined: Vec<(String, usize)>,
    /// In the order of the new state; those that are gone at the end.
    pub elements: Vec<Change>,
    pub same: usize,
    pub quantities: Vec<Quantity>,
    /// Finishes and layers that differ: `carpet on floor`.
    pub layers: Vec<Layer>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
            && self.axes.is_empty()
            && self.defined.is_empty()
            && self.elements.is_empty()
            && self.quantities.is_empty()
            && self.layers.is_empty()
    }
}

/// What stands where: the corners of its bodies, and how many each has.
#[derive(Debug, Clone, PartialEq, Default)]
struct Body {
    points: Vec<[Mm; 3]>,
    counts: Vec<usize>,
}

impl Body {
    /// `z`: of its level, which its heights count from.
    fn of(it: &Item, z: Mm) -> Body {
        let mut b = Body::default();
        // a piece is its parts; a lift and a hole have a body too
        let parts: Vec<&Prism> = match it.solids.is_empty() {
            true => it.parts.iter().flat_map(|x| &x.solids).collect(),
            false => it.solids.iter().collect(),
        };
        for s in parts {
            let mut ring = |r: &[Point2]| {
                b.counts.push(r.len());
                for q in r {
                    b.points.push([q.x, q.y, s.z0 - z]);
                    b.points.push([q.x, q.y, s.z1 - z]);
                }
            };
            match &s.profile {
                Profile::Polygon { outer, holes } => {
                    ring(outer);
                    holes.iter().for_each(|h| ring(h));
                }
                Profile::Circle { center, radius } => {
                    ring(&[*center, Point2::new(center.x + radius, center.y)]);
                }
            }
        }
        b
    }

    fn bounds(&self) -> Option<[(Mm, Mm); 3]> {
        let first = self.points.first()?;
        let mut out = first.map(|v| (v, v));
        for q in &self.points {
            for (o, v) in out.iter_mut().zip(q) {
                *o = (o.0.min(*v), o.1.max(*v));
            }
        }
        Some(out)
    }

    /// How far all of it went, if it has the same shape.
    fn went(&self, other: &Body) -> Option<[Mm; 3]> {
        if self.counts != other.counts || self.points.len() != other.points.len() {
            return None;
        }
        let (Some(a), Some(b)) = (self.points.first(), other.points.first()) else {
            return Some([0.0; 3]);
        };
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let mut all = self.points.iter().zip(&other.points);
        all.all(|(a, b)| (0..3).all(|i| (b[i] - a[i] - d[i]).abs() < TOL))
            .then_some(d)
    }

    /// One edge or the middle of it is where it was, along both axes: it has another size there.
    fn stays(&self, other: &Body) -> bool {
        let (Some(a), Some(b)) = (self.bounds(), other.bounds()) else {
            return true;
        };
        (0..2).all(|i| {
            let (l, r) = (b[i].0 - a[i].0, b[i].1 - a[i].1);
            l.abs() < TOL || r.abs() < TOL || (l + r).abs() < TOL
        })
    }

    /// Words that are equal for bodies in the same place.
    fn key(&self) -> String {
        let q = self.points.iter().flatten();
        let q = q.map(|v| ((v * 10.0).round() as i64).to_string());
        format!("{:?} {}", self.counts, q.collect::<Vec<_>>().join(" "))
    }
}

/// All that is said about a type, a use or a look.
fn defined(p: &Project, kind: Kind, name: &str) -> String {
    let t = &p.types;
    let own = match kind {
        Kind::Wall => format!("{:?}", t.wall.get(name)),
        Kind::Slab => format!("{:?}", t.slab.get(name)),
        Kind::Column => format!("{:?}", t.column.get(name)),
        Kind::Beam => format!("{:?}", t.beam.get(name)),
        Kind::Door => format!("{:?}", t.door.get(name)),
        Kind::Window => format!("{:?}", t.window.get(name)),
        Kind::Railing => format!("{:?}", t.railing.get(name)),
        Kind::Lift => format!("{:?}", t.lift.get(name)),
        Kind::Stair => t
            .stair
            .get(name)
            .map_or(String::new(), |x| format!("{x:?}")),
        Kind::Footing => format!("{:?}", t.footing.get(name)),
        Kind::Drain => format!("{:?}", t.drain.get(name)),
        Kind::Duct | Kind::Pipe | Kind::Tray => {
            format!("{:?}", t.run.get(&(kind, name.to_string())))
        }
        Kind::Piece => format!("{:?} {:?}", t.piece(name), t.products.get(name)),
        // what rooms wear is told by room
        Kind::Space | Kind::Opening | Kind::Ramp | Kind::Parking | Kind::Cable | Kind::Lamp => {
            String::new()
        }
    };
    let key = (kind, name.to_string());
    let bears = (kind == Kind::Wall).then(|| t.bears.get(name)).flatten();
    let bears = bears.map_or(String::new(), |b| format!(" bears {b}"));
    format!(
        "{own} {:?} {:?}{bears}",
        t.worn.get(&key),
        t.density.get(&key)
    )
}

struct Side<'a> {
    s: State<'a>,
    bodies: Vec<Body>,
    /// Type of each, or the use of a room.
    types: Vec<String>,
    rows: HashMap<&'a ElementId, &'a Row>,
    zs: Vec<Mm>,
}

fn side(s: State) -> Side {
    let items: HashMap<&ElementId, &Item> = s.g.items.iter().map(|i| (&i.id, i)).collect();
    let z = |level: &str| s.p.level(level).map_or(0.0, |l| l.elevation);
    let zs: Vec<Mm> = s.p.elements.iter().map(|e| z(&e.level)).collect();
    let bodies = s.p.elements.iter().zip(&zs).map(|(e, z)| {
        items
            .get(&e.id())
            .map_or_else(Body::default, |i| Body::of(i, *z))
    });
    let types = s.p.elements.iter().map(|e| match &e.data {
        ElementData::Space(x) => x.usage.clone(),
        _ => e.type_name().unwrap_or("").to_string(),
    });
    Side {
        s,
        bodies: bodies.collect(),
        types: types.collect(),
        rows: s.t.rows.iter().map(|r| (&r.id, r)).collect(),
        zs,
    }
}

/// Measures of two rows, or sums, that differ.
fn measures(a: &BTreeMap<Measure, f64>, b: &BTreeMap<Measure, f64>) -> Vec<(Measure, f64, f64)> {
    let all: BTreeSet<Measure> = a.keys().chain(b.keys()).copied().collect();
    let of = |m: &BTreeMap<Measure, f64>, k| m.get(&k).copied().unwrap_or(0.0);
    let all = all.into_iter().map(|k| (k, of(a, k), of(b, k)));
    all.filter(|(_, x, y)| (x - y).abs() > EPS).collect()
}

/// The first leaf of a door, and how many it has.
fn leaf(s: &State, i: usize) -> Option<(Leaf, usize)> {
    let ElementData::Door(d) = &s.p.elements[i].data else {
        return None;
    };
    let all = leaves(&s.p.types, d, s.g.items.get(i)?);
    Some((*all.first()?, all.len()))
}

/// The holes for runs in a wall, each as words that say where it is.
fn holes(s: &State, i: usize, z: Mm) -> Vec<String> {
    let of = s.g.passes.iter().filter(|x| x.wall == i);
    let all = of.map(|x| {
        let it = Item {
            solids: x.bodies.clone(),
            ..s.g.items[i].clone()
        };
        Body::of(&it, z).key()
    });
    all.collect()
}

/// How much of the smaller of two rooms is in both.
fn overlap(a: &State, i: usize, b: &State, j: usize) -> f64 {
    let ring = |s: &State, i: usize| match s.g.items[i].solids.first().map(|x| &x.profile) {
        Some(Profile::Polygon { outer, .. }) => outer.clone(),
        _ => Vec::new(),
    };
    let (x, y) = (ring(a, i), ring(b, j));
    let least = shared(&x, &x).min(shared(&y, &y));
    if least < 1.0 {
        0.0
    } else {
        shared(&x, &y) / least
    }
}

/// What is different between the element `i` of the old state and `j` of the new one.
fn notes(a: &Side, b: &Side, i: usize, j: usize) -> Vec<Note> {
    let (e, f) = (&a.s.p.elements[i], &b.s.p.elements[j]);
    let (x, y) = (&a.bodies[i], &b.bodies[j]);
    let mut out = Vec::new();
    let retyped = a.types[i] != b.types[j];
    if retyped {
        out.push(Note::Type(a.types[i].clone(), b.types[j].clone()));
    }
    let anew = !retyped
        && (defined(a.s.p, e.kind(), &a.types[i]) != defined(b.s.p, f.kind(), &b.types[j])
            || a.s.p.worn(e) != b.s.p.worn(f));
    if anew {
        out.push(Note::Defined);
    }
    match x.went(y) {
        Some(d) if d.iter().all(|v| v.abs() < TOL) => {}
        Some(d) => out.push(Note::Moved(d)),
        // the size its type gives it
        None if anew && e.kind() != Kind::Space && x.stays(y) => {}
        None => {
            let sum = |s: &Side, e: ElementId| -> BTreeMap<Measure, f64> {
                s.rows
                    .get(&e)
                    .map_or_else(BTreeMap::new, |r| r.q.iter().copied().collect())
            };
            let m = measures(&sum(a, e.id()), &sum(b, f.id()));
            out.push(match m.is_empty() {
                true => Note::Shape,
                false => Note::Size(m),
            });
        }
    }
    let against = |a: Point2, b: Point2| a.x * b.x + a.y * b.y < -0.5;
    let turned = match (leaf(&a.s, i), leaf(&b.s, j)) {
        (Some((u, n)), Some((v, m))) => {
            against(u.open, v.open) || (n == 1 && m == 1 && against(u.shut, v.shut))
        }
        _ => false,
    };
    if turned {
        out.push(Note::Leaf);
    }
    let (u, v) = (holes(&a.s, i, a.zs[i]), holes(&b.s, j, b.zs[j]));
    if u != v {
        out.push(Note::Holes(u.len(), v.len()));
    }
    if let (ElementData::Slab(u), ElementData::Slab(v)) = (&e.data, &f.data)
        && u.balcony != v.balcony
    {
        out.push(Note::Balcony(v.balcony));
    }
    out
}

/// Levels by name; one that is gone and one that is new at its height are the same.
fn levels(a: &Project, b: &Project) -> (Vec<LevelChange>, HashMap<String, String>) {
    let mut out = Vec::new();
    let mut names = HashMap::new();
    let is_gone = |z: Mm| {
        let mut gone = a.levels.iter().filter(|l| b.level(&l.name).is_none());
        gone.find(|l| (l.elevation - z).abs() < TOL)
    };
    for l in &b.levels {
        let was = a.level(&l.name).or_else(|| is_gone(l.elevation));
        if let Some(w) = was {
            names.insert(w.name.clone(), l.name.clone());
            if w.name == l.name && (w.elevation - l.elevation).abs() < TOL {
                continue;
            }
        }
        out.push(LevelChange {
            was: was.map(|w| (w.name.clone(), w.elevation)),
            now: Some((l.name.clone(), l.elevation)),
        });
    }
    let gone = a.levels.iter().filter(|l| !names.contains_key(&l.name));
    out.extend(gone.map(|l| LevelChange {
        was: Some((l.name.clone(), l.elevation)),
        now: None,
    }));
    (out, names)
}

/// Axes that are not where they were. Parts at an angle count from a point of their own.
fn axes(a: &Project, b: &Project) -> Vec<(String, Option<Mm>, Option<Mm>)> {
    let all = |p: &Project| -> Vec<(String, Mm)> {
        let turned = p.grid.turned.iter().flat_map(|t| t.x.iter().chain(&t.y));
        let all = p.grid.x.iter().chain(&p.grid.y).chain(turned);
        all.map(|x| (x.name.clone(), x.position)).collect()
    };
    let (a, b) = (all(a), all(b));
    let of = |v: &[(String, Mm)], n: &str| v.iter().find(|x| x.0 == n).map(|x| x.1);
    let gone = a.iter().filter(|x| of(&b, &x.0).is_none());
    let gone = gone.map(|x| (x.0.clone(), Some(x.1), None));
    let now = b.iter().map(|x| (x.0.clone(), of(&a, &x.0), Some(x.1)));
    now.chain(gone)
        .filter(|x| match (x.1, x.2) {
            (Some(u), Some(v)) => (u - v).abs() >= TOL,
            _ => true,
        })
        .collect()
}

fn quantities(a: &Takeoff, b: &Takeoff) -> Vec<Quantity> {
    type Sums = BTreeMap<(usize, String), (usize, BTreeMap<Measure, f64>)>;
    let sums = |t: &Takeoff| {
        let mut out = Sums::new();
        for r in &t.rows {
            let k = Kind::ALL.iter().position(|k| *k == r.kind).unwrap_or(0);
            let to = out.entry((k, r.type_name.clone())).or_default();
            to.0 += 1;
            for (m, v) in r.q.iter().filter(|x| x.0.additive()) {
                *to.1.entry(*m).or_insert(0.0) += v;
            }
        }
        out
    };
    let (a, b) = (sums(a), sums(b));
    let keys: BTreeSet<&(usize, String)> = a.keys().chain(b.keys()).collect();
    let none = (0, BTreeMap::new());
    let rows = keys.into_iter().map(|k| {
        let (x, y) = (a.get(k).unwrap_or(&none), b.get(k).unwrap_or(&none));
        Quantity {
            kind: Kind::ALL[k.0],
            type_name: k.1.clone(),
            elements: (x.0, y.0),
            measures: measures(&x.1, &y.1),
        }
    });
    rows.filter(|q| q.elements.0 != q.elements.1 || !q.measures.is_empty())
        .collect()
}

fn layers(a: &Takeoff, b: &Takeoff) -> Vec<Layer> {
    let sums = |t: &Takeoff| -> BTreeMap<String, BTreeMap<Measure, f64>> {
        let all = t.by_layer().into_iter();
        all.map(|((stuff, face), sum, _)| (format!("{stuff} on {}", face.name()), sum.q))
            .collect()
    };
    let (a, b) = (sums(a), sums(b));
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    let none = BTreeMap::new();
    let all = keys.into_iter().map(|k| {
        let of = measures(a.get(k).unwrap_or(&none), b.get(k).unwrap_or(&none));
        (k.clone(), of)
    });
    all.filter(|x| !x.1.is_empty()).collect()
}

/// What is different in `new`.
pub fn changes(old: State, new: State) -> Changes {
    let (a, b) = (side(old), side(new));
    let (levels, names) = levels(old.p, new.p);
    let by_id: HashMap<ElementId, usize> = (old.p.elements.iter().enumerate())
        .filter_map(|(i, e)| {
            let level = names.get(&e.level)?;
            Some((ElementId::new(level, e.kind(), &e.name), i))
        })
        .collect();
    let mut pairs: Vec<Option<usize>> = (new.p.elements.iter())
        .map(|e| by_id.get(&e.id()).copied())
        .collect();
    let mut left = vec![true; old.p.elements.len()];
    pairs.iter().flatten().for_each(|i| left[*i] = false);
    // a new one that stands where one that is gone stood; the type may have a new name too
    let place = |s: &Side, i: usize| {
        let (kind, b) = (s.s.p.elements[i].kind(), &s.bodies[i]);
        // the level itself may be another
        let z = s.zs[i].round();
        (!b.points.is_empty()).then(|| format!("{} {z} {}", kind.as_str(), b.key()))
    };
    let mut free: HashMap<String, Vec<usize>> = HashMap::new();
    for i in (0..left.len()).rev().filter(|i| left[*i]) {
        if let Some(k) = place(&a, i) {
            free.entry(k).or_default().push(i);
        }
    }
    for (j, pair) in pairs.iter_mut().enumerate().filter(|x| x.1.is_none()) {
        let Some(all) = place(&b, j).and_then(|k| free.get_mut(&k)) else {
            continue;
        };
        let kind = new.p.elements[j].kind();
        let alike = |i: &usize| {
            let (s, t) = (&a.types[*i], &b.types[j]);
            s == t || (kind != Kind::Space && defined(old.p, kind, s) == defined(new.p, kind, t))
        };
        if let Some(k) = all.iter().rposition(alike) {
            let i = all.remove(k);
            left[i] = false;
            *pair = Some(i);
        }
    }
    // a room named by its corners that changes its size has another name: the one that has most of it
    for (j, pair) in pairs.iter_mut().enumerate().filter(|x| x.1.is_none()) {
        let e = &new.p.elements[j];
        if e.kind() != Kind::Space {
            continue;
        }
        let old_ones = (0..left.len()).filter(|i| {
            let o = &old.p.elements[*i];
            left[*i]
                && o.kind() == Kind::Space
                && a.types[*i] == b.types[j]
                && names.get(&o.level) == Some(&e.level)
        });
        let each = old_ones.map(|i| (overlap(&old, i, &new, j), i));
        let best = each.fold((0.5, None), |best, (v, i)| match v > best.0 {
            true => (v, Some(i)),
            false => best,
        });
        if let Some(i) = best.1 {
            left[i] = false;
            *pair = Some(i);
        }
    }

    let mut elements = Vec::new();
    let mut same = 0;
    let mut anew: BTreeMap<String, usize> = BTreeMap::new();
    for (j, was) in pairs.iter().enumerate() {
        let e = &new.p.elements[j];
        let notes = was.map_or_else(Vec::new, |i| notes(&a, &b, i, j));
        if notes.contains(&Note::Defined) {
            let what = match e.kind() {
                Kind::Space => "finish",
                k => k.as_str(),
            };
            *anew.entry(format!("{what} {}", b.types[j])).or_default() += 1;
        }
        let before = was.map(|i| &old.p.elements[i].name);
        let renamed = before.filter(|n| **n != e.name).cloned();
        if was.is_some() && notes.is_empty() && renamed.is_none() {
            same += 1;
            continue;
        }
        elements.push(Change {
            was: *was,
            now: Some(j),
            renamed,
            notes,
        });
    }
    let gone = (0..left.len()).filter(|i| left[*i]).map(|i| Change {
        was: Some(i),
        now: None,
        renamed: None,
        notes: Vec::new(),
    });
    elements.extend(gone);
    // a look is seen in pictures only: no element of its own
    for (name, look) in &new.p.types.looks {
        if old.p.types.looks.get(name).is_some_and(|l| l != look) {
            anew.insert(format!("look {name}"), 0);
        }
    }
    Changes {
        levels,
        axes: axes(old.p, new.p),
        defined: anew.into_iter().collect(),
        elements,
        same,
        quantities: quantities(old.t, new.t),
        layers: layers(old.t, new.t),
    }
}

/// How far something went in plan.
pub fn far(d: &[Mm; 3]) -> Mm {
    d[0].hypotenuse(d[1])
}
