// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Cold or hot water as a network for EPANET (`.inp`): junctions with heights and flows, pipes with length and
//! size, and where the water comes from as a reservoir with the pressure our own estimate asks for
//! (docs/PIPES.md). EPANET adds what its junctions take, so the tap that asks most runs and the others share the
//! rest of what runs at once. Bends are not in the file.

use bimowl_core::model::{Mm, Point2, Project};
use bimowl_pipes::press::{at_once, taps};
use bimowl_pipes::{Medium, Net, SIZES, Source};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Pa of a metre of water.
const METRE: f64 = 9810.0;
/// Two points this near are one (mm).
const ON: Mm = 1.0;
/// mm: plastic pipes are smooth.
const ROUGH: f64 = 0.0015;

struct Node {
    at: Point2,
    z: Mm,
    /// l/s it takes, and the tap it is.
    takes: f64,
    tap: Option<usize>,
}

struct Pipe {
    a: usize,
    b: usize,
    mm: Mm,
    size: usize,
}

#[derive(Default)]
struct Graph {
    nodes: Vec<Node>,
    pipes: Vec<Pipe>,
    /// Nodes that water comes in at.
    roots: Vec<usize>,
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

impl Graph {
    fn node(&mut self, at: Point2, z: Mm) -> usize {
        self.nodes.push(Node {
            at,
            z,
            takes: 0.0,
            tap: None,
        });
        self.nodes.len() - 1
    }

    fn pipe(&mut self, a: usize, b: usize, mm: Mm, size: usize) {
        self.pipes.push(Pipe { a, b, mm, size });
    }

    /// The node at a point of what lies since pipe `from`; a pipe is cut there if it has none.
    fn on(&mut self, from: usize, q: Point2) -> Option<usize> {
        let k = (from..self.pipes.len()).find(|k| {
            let x = &self.pipes[*k];
            let (a, b) = (self.nodes[x.a].at, self.nodes[x.b].at);
            far(a, q) + far(b, q) <= x.mm + ON
        })?;
        let (a, b, size) = (self.pipes[k].a, self.pipes[k].b, self.pipes[k].size);
        for end in [a, b] {
            if far(self.nodes[end].at, q) <= ON {
                return Some(end);
            }
        }
        let mid = self.node(q, self.nodes[a].z);
        let first = far(self.nodes[a].at, q);
        let rest = far(self.nodes[b].at, q);
        self.pipes[k] = Pipe {
            a,
            b: mid,
            mm: first,
            size,
        };
        self.pipe(mid, b, rest, size);
        Some(mid)
    }
}

/// What each tap takes: what comes to it less what goes on from its last leg.
fn takes(n: &Net) -> BTreeMap<usize, f64> {
    let mut out = BTreeMap::new();
    for l in &n.levels {
        for (k, b) in l.branches.iter().enumerate() {
            let Some(last) = b.legs.last() else {
                continue;
            };
            // what leaves at its start has left the leg before
            let on = |q: Point2| {
                far(last.a, q) > ON && far(last.a, q) + far(last.b, q) <= last.length() + ON
            };
            let more = l.branches[k + 1..].iter().filter_map(|x| x.legs.first());
            let more: f64 = more.filter(|x| on(x.a)).map(|x| x.watts).sum();
            out.insert(b.to, (last.watts - more).max(0.0));
        }
    }
    out
}

fn graph(p: &Project, n: &Net) -> Graph {
    let floor = |level: &str| p.level(level).map_or(0.0, |l| l.elevation);
    let mut g = Graph::default();
    let ground = n.risers.first().map(|r| r.from.clone());
    let mut foot: BTreeMap<String, usize> = BTreeMap::new();
    // the level it begins on first, for the risers stand on its pipes
    let mut order: Vec<usize> = (0..n.levels.len()).collect();
    order.sort_by_key(|i| Some(&n.levels[*i].level) != ground.as_ref());
    let own = takes(n);
    for (k, i) in order.into_iter().enumerate() {
        let level = &n.levels[i];
        let z = floor(&level.level);
        let from = g.pipes.len();
        let mut root = foot.get(&level.level).copied();
        for b in &level.branches {
            let Some(first) = b.legs.first() else {
                continue;
            };
            let known = g.on(from, first.a);
            let mut at = known.or(root).unwrap_or_else(|| {
                let new = g.node(first.a, z);
                g.roots.push(new);
                new
            });
            root = root.or(Some(at));
            for l in b.legs.iter().filter(|l| l.length() > ON) {
                let to = g.node(l.b, z);
                g.pipe(at, to, l.length(), l.size(n.medium));
                at = to;
            }
            if b.to < p.elements.len() {
                if b.up > ON {
                    let (q, size) = (
                        g.nodes[at].at,
                        b.legs.last().map_or(0, |l| l.size(n.medium)),
                    );
                    let tap = g.node(q, z + b.up);
                    g.pipe(at, tap, b.up, size);
                    at = tap;
                }
                g.nodes[at].takes += own.get(&b.to).copied().unwrap_or(0.0);
                g.nodes[at].tap = Some(b.to);
            } else {
                foot.insert(level.level.clone(), at);
            }
        }
        if k == 0
            && let Some(home) = &ground
        {
            let start = foot.get(home).copied().or(root);
            let start = start.unwrap_or_else(|| {
                let new = g.node(n.risers[0].at, z);
                g.roots.push(new);
                new
            });
            foot.insert(home.clone(), start);
            for r in &n.risers {
                let Some(a) = foot.get(&r.from).copied() else {
                    continue;
                };
                let top = g.node(r.at, floor(&r.to));
                g.pipe(a, top, r.height, r.size(n.medium));
                foot.insert(r.to.clone(), top);
            }
        }
    }
    g
}

/// The parts of a file, as they grow net by net.
#[derive(Default)]
struct Parts {
    said: String,
    junctions: String,
    reservoirs: String,
    pipes: String,
    places: String,
}

/// One net more, its names with `k` before them; how many taps it has.
fn add(o: &mut Parts, p: &Project, n: &Net, k: usize) -> usize {
    let g = graph(p, n);
    let ours = taps(p, n);
    let Some(worst) = ours.first() else {
        return 0;
    };
    // l/s that run of all, as the pipes were sized
    let all: f64 = g.nodes.iter().map(|x| x.takes).sum();
    // the one that asks most runs as it should, the others share what is left
    let full: f64 = (g.nodes.iter().filter(|x| x.tap == Some(worst.to)))
        .map(|x| x.takes)
        .sum();
    let share = (at_once(all) - full).max(0.0) / (all - full).max(1e-9);
    let name = |i: usize| match g.nodes[i].tap {
        Some(_) => format!("{k}T{i}"),
        None => format!("{k}J{i}"),
    };
    let id = |i: usize| p.elements[i].id().to_string();
    let from = match &n.source {
        Source::Piece(i) | Source::Run(i, _) => id(*i),
        Source::Shaft(i, _) => p.shafts.get(*i).map_or("shaft", |s| &s.name).to_string(),
    };
    let _ = writeln!(
        o.said,
        "; {k}: from {from}, {:.3} of {all:.2} l/s run at once: all of {} and {:.1} % of the others",
        at_once(all),
        id(worst.to),
        share * 100.0
    );
    for (i, x) in g.nodes.iter().enumerate() {
        let tap = x.tap.map_or(String::new(), |t| format!("  ;{}", id(t)));
        let runs = if x.tap == Some(worst.to) { 1.0 } else { share };
        let (z, takes) = (x.z / 1000.0, x.takes * runs);
        let _ = writeln!(o.junctions, "{}  {z:.3}  {takes:.4}{tap}", name(i));
        let (x, y) = (x.at.x / 1000.0, x.at.y / 1000.0);
        let _ = writeln!(o.places, "{}  {x:.3}  {y:.3}", name(i));
    }
    for (r, root) in g.roots.iter().enumerate() {
        let node = &g.nodes[*root];
        let head = node.z / 1000.0 + worst.all() / METRE;
        let kpa = worst.all() / 1000.0;
        let _ = writeln!(
            o.reservoirs,
            "{k}R{r}  {head:.3}  ;{kpa:.0} kPa where it begins"
        );
        let (x, y) = (node.at.x / 1000.0 - 0.5, node.at.y / 1000.0);
        let _ = writeln!(o.places, "{k}R{r}  {x:.3}  {y:.3}");
        // no pipe of the model: joins the source to where the net begins
        let to = name(*root);
        let _ = writeln!(
            o.pipes,
            "{k}S{r}  {k}R{r}  {to}  0.01  200  {ROUGH}  0  Open"
        );
    }
    for (i, x) in g.pipes.iter().enumerate() {
        let (outside, wall) = SIZES[x.size.min(SIZES.len() - 1)];
        let _ = writeln!(
            o.pipes,
            "{k}P{i}  {}  {}  {:.3}  {:.1}  {ROUGH}  0  Open",
            name(x.a),
            name(x.b),
            x.mm.max(1.0) / 1000.0,
            outside - 2.0 * wall
        );
    }
    ours.len()
}

/// All cold or all hot water in one file, and how many taps are in it; `None` where none is found.
pub fn file(p: &Project, nets: &[Net], medium: Medium) -> Option<(String, usize)> {
    // water of 20 C is 1: kinematic viscosity and weight at 10 and at 60 C
    let (thin, heavy) = match medium {
        Medium::Cold => (1.3, 1.0),
        Medium::Hot => (0.47, 0.983),
        _ => return None,
    };
    let mut o = Parts::default();
    let mut taps = 0;
    for (k, n) in nets.iter().filter(|n| n.medium == medium).enumerate() {
        taps += add(&mut o, p, n, k + 1);
    }
    let text = format!(
        "[TITLE]\n{}: {} water, a first estimate written by bimowl; do not edit, the model says it all\n\n\
         ; bends are not in here: bimowl adds half of the friction for them\n{}\n\
         [JUNCTIONS]\n;id  m  l/s\n{}\n[RESERVOIRS]\n;id  m of water\n{}\n\
         [PIPES]\n;id  from  to  m  mm inside  mm rough  minor  status\n{}\n[COORDINATES]\n;id  x  y\n{}\n\
         [TIMES]\nDuration  0\n\n[REPORT]\nStatus  No\nSummary  Yes\nNodes  All\nLinks  All\n\n\
         [OPTIONS]\nUnits  LPS\nHeadloss  D-W\nSpecific Gravity  {heavy}\nViscosity  {thin}\nTrials  200\nAccuracy  0.0001\n\n[END]\n",
        p.name,
        medium.word(),
        o.said,
        o.junctions,
        o.reservoirs,
        o.pipes,
        o.places
    );
    (taps > 0).then_some((text, taps))
}

#[cfg(test)]
mod tests;
