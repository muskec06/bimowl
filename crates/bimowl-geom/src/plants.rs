// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What grows on the plot, by kind: trees, hedges and beds with their plants and how many there are.

use bimowl_core::model::{Edging, EdgingKind, Kind, Mm, Point2, Project};

use crate::poly::{shared, signed, union, without};
use crate::site::outer;
use crate::terraces::{Part, Sort};
use crate::{Geometry, Profile};

/// One line of the list a gardener reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Planted {
    /// `T1`, `H2`, `B1`
    pub mark: String,
    /// `tree`, `hedge` or `bed`
    pub what: &'static str,
    /// In the words of the author; `None`: nobody says what it is.
    pub plant: Option<String>,
    pub height: Mm,
    /// Of a hedge or a bed only if the model says how many a metre or m2 takes.
    pub count: Option<usize>,
    /// In m and m2, of hedges and of beds.
    pub length: f64,
    pub area: f64,
    /// Trunks, or the strips of hedges and beds.
    pub places: Vec<Vec<Point2>>,
}

/// How many plants a row takes: each kind rounded up.
fn needs(x: &Edging, length: f64, area: f64) -> impl Iterator<Item = Option<usize>> + '_ {
    let of = if x.kind == EdgingKind::Bed {
        area
    } else {
        length
    };
    (x.plants.iter()).map(move |q| q.per.map(|n| (of * n - 1e-6).ceil().max(0.0) as usize))
}

/// All plants of a row that are counted.
pub(crate) fn total(x: &Edging, length: f64, area: f64) -> usize {
    needs(x, length, area).flatten().sum()
}

/// Whether the model names a plant.
pub fn named(p: &Project) -> bool {
    let rows = p.site.edgings.iter().any(|x| !x.plants.is_empty());
    rows || p.site.trees.iter().any(|t| t.plant.is_some())
}

/// Trees that have a name, to buy and to count; without one they are only drawn.
pub(crate) fn parts(p: &Project) -> Vec<Part> {
    let all = crate::site::trees(p)
        .into_iter()
        .filter(|t| t.plant.is_some());
    all.map(|t| {
        let pieces = t.bodies().map(|b| crate::site::Piece {
            solid: b.solid,
            lean: None,
            band: false,
        });
        let r = t.crown();
        Part {
            name: t.name.clone(),
            sort: Sort::Tree,
            look: "leaves".into(),
            strip: crate::site::rect(
                Point2::new(t.at.x - r, t.at.y - r),
                Point2::new(t.at.x + r, t.at.y + r),
            ),
            pieces: pieces.collect(),
            length: 0.0,
            area: 0.0,
            volume: 0.0,
            risers: 0,
            plants: 0,
        }
    })
    .collect()
}

/// The list: what is the same in kind, plant and height is one line.
pub fn planted(p: &Project) -> Vec<Planted> {
    let mut out: Vec<Planted> = Vec::new();
    let mut add = |x: Planted| {
        let same = |o: &&mut Planted| (o.what, &o.plant, o.height) == (x.what, &x.plant, x.height);
        match out.iter_mut().find(same) {
            Some(o) => {
                o.count = o.count.zip(x.count).map(|(a, b)| a + b);
                o.length += x.length;
                o.area += x.area;
                o.places.extend(x.places);
            }
            None => {
                let letter = match x.what {
                    "tree" => 'T',
                    "hedge" => 'H',
                    _ => 'B',
                };
                let n = out.iter().filter(|o| o.what == x.what).count() + 1;
                out.push(Planted {
                    mark: format!("{letter}{n}"),
                    ..x
                });
            }
        }
    };
    for t in crate::site::trees(p) {
        add(Planted {
            mark: String::new(),
            what: "tree",
            plant: t.plant.clone(),
            height: t.height,
            count: Some(1),
            length: 0.0,
            area: 0.0,
            places: vec![vec![t.at]],
        });
    }
    let rows = crate::borders::parts(p);
    for (kind, sort, what) in [
        (EdgingKind::Hedge, Sort::Hedge, "hedge"),
        (EdgingKind::Bed, Sort::Bed, "bed"),
    ] {
        for (i, x) in p.site.edgings.iter().filter(|x| x.kind == kind).enumerate() {
            let own = |r: &&Part| r.sort == sort && r.name == format!("{what}.{}", i + 1);
            let Some(r) = rows.iter().find(own) else {
                continue;
            };
            let one = |plant: Option<String>, count: Option<usize>| Planted {
                mark: String::new(),
                what,
                plant,
                height: x.height,
                count,
                length: r.length,
                area: r.area,
                places: vec![r.strip.clone()],
            };
            if x.plants.is_empty() {
                add(one(None, None));
            }
            let all: Vec<_> = needs(x, r.length, r.area).collect();
            for (q, n) in x.plants.iter().zip(all) {
                add(one(Some(q.name.clone()), n));
            }
        }
    }
    out
}

/// What the plot is covered with, in m2; what nothing covers is lawn, or whatever `site ground` looks like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cover {
    pub plot: f64,
    pub house: f64,
    pub water: f64,
    /// Terraces, paths and the rims of pools.
    pub paved: f64,
    /// Beds and hedges.
    pub planted: f64,
    pub lawn: f64,
}

/// `levels`: those the building stands on the ground with.
pub fn cover(p: &Project, g: &Geometry, levels: &[&str]) -> Option<Cover> {
    let (a, b) = p.plot()?;
    let plot = crate::site::rect(a, b);
    let on = p.elements.iter().zip(&g.items);
    let on = on.filter(|(e, _)| {
        matches!(e.kind(), Kind::Wall | Kind::Slab) && levels.contains(&e.level.as_str())
    });
    let on = on.filter(|(e, _)| match &e.data {
        bimowl_core::model::ElementData::Slab(s) => !s.balcony,
        _ => true,
    });
    let rings: Vec<&[Point2]> = (on.flat_map(|(_, it)| &it.solids))
        .filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => Some(outer.as_slice()),
            Profile::Circle { .. } => None,
        })
        .collect();
    let house = union(&rings).unwrap_or_default();
    // a place has one cover: water before paving, paving before plants
    let mut taken: Vec<Vec<Point2>> = Vec::new();
    let mut of = |ring: &[Point2]| -> f64 {
        let mut left = vec![crate::poly::both(&plot, ring)];
        for t in &taken {
            left = left.iter().flat_map(|q| without(q, t)).collect();
        }
        let free =
            |q: &Vec<Point2>| signed(q).abs() - house.iter().map(|h| shared(h, q)).sum::<f64>();
        let sum: f64 = left.iter().map(free).sum();
        taken.push(ring.to_vec());
        sum.max(0.0) / 1e6
    };
    let pools = || p.site.patches.iter().filter(|x| x.rim.is_some());
    let water = pools().filter_map(|x| p.patch(x));
    let water: f64 = water.map(|(c, d)| of(&crate::site::rect(c, d))).sum();
    let laid = p.site.patches.iter().filter_map(|x| outer(p, x));
    let laid: Vec<Vec<Point2>> = laid.collect();
    let paved: f64 = laid.iter().map(|r| of(r)).sum();
    let rows = crate::borders::parts(p);
    let rows = rows.iter().filter(|r| r.sort != Sort::Fence);
    let planted = rows
        .flat_map(|r| &r.pieces)
        .filter_map(|x| match &x.solid.profile {
            Profile::Polygon { outer, .. } => Some(of(outer)),
            Profile::Circle { .. } => None,
        })
        .sum::<f64>();
    let whole = signed(&plot).abs() / 1e6;
    let built = house.iter().map(|h| shared(h, &plot)).sum::<f64>() / 1e6;
    Some(Cover {
        plot: whole,
        house: built,
        water,
        paved,
        planted,
        lawn: (whole - built - water - paved - planted).max(0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    /// A house of 6 x 5 m on a plot 4 m larger all round.
    fn of(lines: &str) -> Project {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite ground 4000 at -100\n{lines}\n\
             type slab S thickness 200 material concrete\ntemplate t\n  slab S within A/1 .. B/2\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        p.unwrap_or_else(|| panic!("{d:?}"))
    }

    #[test]
    fn the_list_counts_what_the_line_says() {
        let p = of(
            "site trees north every 5000 plant \"Acer\"\nsite hedge west plant \"Buxus\" 3 per m\n\
             site hedge east plant \"Buxus\" 3 per m\nsite bed south length 4000 thick 1000 plant \"Salvia\" 7 per m2 plant \"Stipa\"",
        );
        let all = planted(&p);
        let told: Vec<_> = (all.iter())
            .map(|x| (x.mark.as_str(), x.plant.as_deref().unwrap_or("-"), x.count))
            .collect();
        // 13 m less 300 at both ends are 38 a side; 4 m2 are 28
        let asked = [
            ("T1", "Acer", Some(2)),
            ("H1", "Buxus", Some(76)),
            ("B1", "Salvia", Some(28)),
            ("B2", "Stipa", None),
        ];
        assert_eq!(told, asked);
        // the same as in the quantities
        let g = crate::build(&p);
        let sum = |s: Sort| -> usize {
            let own = g.site.iter().filter(|x| x.sort == s);
            own.map(|x| x.plants).sum()
        };
        assert_eq!((sum(Sort::Hedge), sum(Sort::Bed)), (76, 28));
        assert_eq!(g.site.iter().filter(|x| x.sort == Sort::Tree).count(), 2);
        assert!(!named(&of("site trees north")));
    }

    #[test]
    fn what_covers_the_plot_adds_up() {
        let p = of(
            "site paving south size 6000x2000\nsite paving south gap 1000 size 2000x3000\n\
             site pool west gap 1000 size 2000x1000 rim 500\nsite bed north length 4000 thick 1000",
        );
        let c = cover(&p, &crate::build(&p), &["L"]).unwrap();
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{c:?}");
        near(c.plot, 14.0 * 13.0);
        near(c.house, 30.0);
        near(c.water, 2.0);
        // the two terraces share 2 m2; the rim has 4 m2
        near(c.paved, 12.0 + 4.0 + 4.0);
        near(c.planted, 4.0);
        near(c.lawn, 182.0 - 30.0 - 2.0 - 20.0 - 4.0);
    }
}
