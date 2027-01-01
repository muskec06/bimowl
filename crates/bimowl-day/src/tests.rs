// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load};

fn built(src: &str) -> (Project, Geometry) {
    let files = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let (p, d) = load("m.bimowl", &files);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn model(more: &str, wide: u32) -> (Project, Geometry) {
    let src = format!(
        "grid x A B at 0 6000\ngrid y 1 2 at 0 5000\nlevel L at 0 use t\nlevel R at 3000 use r\n\
         type wall W thickness 100 material concrete\ntype slab S thickness 200 material concrete\n\
         type window F size {wide}x1500 sill 750 frame 1 panes 1x1\n{more}\ntemplate t\n  \
         wall W along A, B from 1 to 2\n  wall W along 1, 2\n  window F on 1 between A and B as south\n  \
         space office within A/1 .. B/2 as office\n"
    );
    let src = match more.contains("template r") {
        true => src,
        false => src + "template r\n  slab S within A/1 .. B/2\n",
    };
    built(&src)
}

fn day(more: &str, wide: u32) -> Day {
    let (p, g) = model(more, wide);
    days(&p, &g, |_| true).remove(0)
}

/// What comes through a hole `wide` to one side and `high` over the table, seen from `far` before its corner,
/// in percent: the sum up its height is a formula, that along it is done in fine steps.
fn corner(wide: f64, high: f64, far: f64) -> f64 {
    let n = 2000;
    let of = |i: usize| {
        let x = wide * (i as f64 + 0.5) / f64::from(n);
        let a = x * x + far * far;
        let r = a + high * high;
        // sin and 2 sin² of the height over the ground, times the piece of the sky, from 0 to `high`
        let even = far * (1.0 / a - 1.0 / r) / 2.0;
        let more = 2.0 * far * high * high * high / (3.0 * a * r * r.sqrt());
        (even + more) / 3.0 * wide / f64::from(n)
    };
    100.0 * (0..n as usize).map(of).sum::<f64>() / (7.0 / 9.0 * PI)
}

/// The middle of the room, 2.45 m before the inner face, a hole in a wall that is nearly no wall.
#[test]
fn the_sky_in_a_window_by_hand() {
    // black surfaces throw nothing back
    let black = "look black colour \"000000\"\nfinish office floor black walls black ceiling black";
    let d = day(black, 2000);
    let mid = d
        .points
        .iter()
        .find(|x| (x.0.x - 3000.0).abs() < 1.0 && (x.0.y - 2500.0).abs() < 1.0);
    let got = mid.expect("a place in the middle").1;
    // the sides and the head of the hole are seen at the outer face
    let (out, glass) = (2.55, 0.7 * (1998.0 * 1498.0) / (2000.0 * 1500.0));
    let hand = 2.0 * corner(1.0, 1.5, out) * glass;
    assert!((got - hand).abs() < 0.03 * hand, "{got}, by hand {hand}");
    assert!((d.glass - 3.0).abs() < 1e-9);
    assert!(d.least() < d.median() && d.median() < 100.0 * d.over(0.0));
}

/// A neighbour as high as the window seems to be takes the sky and gives back a little, a roof over the window its upper part, and a
/// skylight gives most right under it.
#[test]
fn what_stands_in_the_way() {
    let free = day("", 2000);
    let wall = day(
        "site ground 20000 at 0\nsite neighbour south gap 1000 size 90000x5000 height 60000",
        2000,
    );
    assert!(
        wall.median() < 0.5 * free.median(),
        "{} {}",
        wall.median(),
        free.median()
    );
    let roof = day("template r\n  slab S within A/1+(0,-2000) .. B/2", 2000);
    assert!(roof.median() < free.median() && roof.median() > 0.2 * free.median());
    let over = day(
        "type window K size 1000x1000\ntemplate r\n  slab S within A/1 .. B/2\n  window K at A/1+(3000,3500)",
        2000,
    );
    let more = over.points.iter().zip(&free.points);
    let more = more.map(|(a, b)| (a.0, a.1 - b.1));
    let best = more.max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    assert!(
        (best.x - 3000.0).abs() < 501.0 && (best.y - 3500.0).abs() < 501.0,
        "{best:?}"
    );
}

/// What surfaces throw back reaches the back of the room most; a rule asks for it and its hint is right.
#[test]
fn light_thrown_back_and_a_rule() {
    let black = "look black colour \"000000\"\nfinish office floor black walls black ceiling black";
    let (dark, bright) = (day(black, 2000), day("", 2000));
    let by = |d: &Day| (d.least(), d.ranked(1.0));
    let ((a, b), (c, e)) = (by(&dark), by(&bright));
    assert!(c > 1.5 * a && e > b && e - b < 0.5 * b, "{a} {b} {c} {e}");
    let told = |wide: u32, asks: &str| {
        let (p, g) = model(asks, wide);
        let at = vec![("m".to_string(), 1, 1); p.elements.len()];
        warnings(&p, &g, &at)
    };
    let d = told(2000, "rule room daylight min 2 for office");
    assert!(d.len() == 1 && d[0].code == "W0632", "{d:?}");
    assert!(told(1000, "rule room daylight min 2 for living").is_empty());
    let hint = d[0].hint.clone().unwrap_or_default();
    let more: f64 = hint.split(' ').nth(1).unwrap().parse().expect(&hint);
    let wide = 2000.0 + more / 1.5 * 1000.0;
    let more = told(wide as u32 + 50, "rule room daylight min 2 for office");
    assert!(more.is_empty(), "{wide} {more:?}");
}

/// A wall of glass gives more the less of it is frame, and nothing where it is shut.
#[test]
fn walls_of_glass() {
    let wall = |words: &str| {
        let more = format!("type wall CW thickness 100 material glass {words}");
        let (p, g) = built(&format!(
            "grid x A B at 0 6000\ngrid y 1 2 at 0 5000\nlevel L at 0 use t\nlevel R at 3000\n\
                 type wall W thickness 100 material concrete\n{more}\ntemplate t\n  wall W along A, B, 2\n  \
                 wall CW along 1\n  space office within A/1 .. B/2 as office\n"
        ));
        days(&p, &g, |_| true).first().map_or(0.0, Day::median)
    };
    let (thin, thick) = (
        wall("mullion 50 every 1500"),
        wall("mullion 300 every 1500"),
    );
    assert!(thin > 4.0 && thick < 0.9 * thin, "{thin} {thick}");
    let head = wall("mullion 50 every 1500 spandrel 700");
    assert!(head < thin, "{head} {thin}");
}

/// On the day of equinox the sun goes from east to west: a window to the south has it all day long but for
/// its sides, one to the north never; a house before it takes it away and is named; a rule asks for hours.
#[test]
fn hours_of_sun() {
    use crate::sun;
    let place = "site latitude 41 longitude 30 zone 2\nsite ground 4000 at 0";
    let all = |more: &str| {
        let (p, g) = model(&format!("{place}\n{more}"), 2000);
        let s = sun::rooms(&p, &g, &[(3, 21)], |_| true).unwrap();
        let at = vec![("m".to_string(), 1, 1); p.elements.len()];
        (
            s[0].1[0].clone(),
            sun::warnings(&p, &g, &at),
            sun::grounds(&p, &g, &[(3, 21)]).unwrap(),
        )
    };
    let (s, w, _) = all("");
    assert!(
        s.hours > 9.0 && s.faces > 11.5 && s.faces < 12.5 && w.is_empty(),
        "{s:?}"
    );
    let sum: u32 = s.when.iter().map(|x| x.1 - x.0).sum();
    assert!((f64::from(sum) / 60.0 - s.hours).abs() < 1e-9);
    let house = "site neighbour south gap 1000 size 90000x5000 height 30000\nsite paving south size 4000x3000 level 0\n\
                 rule room sun min 3 on 03-21 for office";
    let (s, w, open) = all(house);
    assert!(
        s.hours < 1.5 && s.by.as_deref() == Some("neighbour.1"),
        "{s:?}"
    );
    assert!(
        w.len() == 1 && w[0].code == "W0633" && w[0].message.contains("on 03-21, min 3"),
        "{w:?}"
    );
    assert!(
        w[0].hint.as_deref().unwrap().contains("neighbour.1"),
        "{w:?}"
    );
    assert!(open.len() == 1 && open[0].days[0].0 < 3.0);
    // where nobody says where it stands the rule cannot be looked at
    let (p, g) = model("rule room sun min 3", 2000);
    let at = vec![("m".to_string(), 1, 1); p.elements.len()];
    assert!(
        sun::warnings(&p, &g, &at)[0]
            .message
            .contains("where it stands")
    );
}

/// One room, one month by hand: on a middling day of March the sky gives what the formula says at noon, falls
/// off as the sun goes down, and the hours in which that is enough follow from one cosine.
#[test]
fn lamps_by_day() {
    use crate::lamps::{self, Lacks};
    let words = "type lamp light lumens 1500 watts 20\nrule room light min 200 for office";
    let place = "site latitude 40 longitude 30 zone 2";
    let sun = "site sun 60 60 93 60 60 60 60 60 60 60 60 60";
    let (p, g) = model(&format!("{words}\n{place}\n{sun}"), 5000);
    let all = lamps::year(&p, &g, (0, 24)).unwrap();
    assert!(
        all.len() == 1 && all[0].watts == 20.0 && all[0].asked && all[0].enough == 200.0,
        "{all:?}"
    );
    // the 16th of March: tilt -2.4 degrees, 3 kWh/m2 a day, outside the air 7.60 x 1.367 kWh/m2
    let (tilt, lat) = ((-2.4177f64).to_radians(), 40f64.to_radians());
    let (a, b) = (lat.sine() * tilt.sine(), lat.cosine() * tilt.cosine());
    let half = (-a / b).arccosine();
    let long = 24.0 / std::f64::consts::PI * (b * half.sine() + a * half);
    let clear =
        3.0 / (long * 1.367 * (1.0 + 0.033 * (75.0f64 * std::f64::consts::TAU / 365.0).cosine()));
    let more = half.to_degrees() - 90.0;
    let share = 0.775 + 0.00653 * more
        - (0.505 + 0.00455 * more) * (115.0 * clear - 103.0).to_radians().cosine();
    let need = 200.0 / (all[0].percent / 100.0) / lamps::LUMENS;
    let high = need * long / (3000.0 * share);
    let hours = 24.0 / std::f64::consts::PI * ((high - a) / b).arccosine();
    let got = all[0].bright[2] / 31.0;
    assert!((got - hours).abs() <= 0.26, "{got}, by hand {hours}");
    let kwh = all[0].bright.iter().sum::<f64>() * 20.0 / 1000.0;
    assert!((all[0].saved() - kwh).abs() < 1e-9 && (all[0].all() - 175.2).abs() < 1e-6);
    // what the model does not say
    let lacks = |text: &str| {
        let (p, g) = model(text, 2000);
        lamps::year(&p, &g, (8, 18)).unwrap_err()
    };
    assert_eq!(lacks(words), Lacks::Place);
    assert_eq!(lacks(&format!("{words}\n{place}")), Lacks::Sun);
    assert_eq!(lacks(&format!("{place}\n{sun}")), Lacks::Watts);
}
