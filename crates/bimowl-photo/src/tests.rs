// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use std::f64::consts::PI;

fn rad(d: f64) -> f64 {
    d.to_radians()
}

type Formula = fn(f64) -> f64;

/// Even in all directions, by the cosine, a narrow beam: candela for each angle up and the lumens of it.
fn formulas() -> Vec<(Formula, f64)> {
    vec![
        (|_| 100.0, 400.0 * PI),
        (
            |g| {
                if g > 90.0 {
                    0.0
                } else {
                    500.0 * rad(g).cosine()
                }
            },
            500.0 * PI,
        ),
        // cos^40: 2 pi / 41
        (
            |g| {
                if g > 90.0 {
                    0.0
                } else {
                    3000.0 * (0..40).fold(1.0, |v, _| v * rad(g).cosine())
                }
            },
            3000.0 * 2.0 * PI / 41.0,
        ),
    ]
}

fn list(all: impl Iterator<Item = f64>) -> String {
    let all: Vec<String> = all.map(|v| format!("{v:.4}")).collect();
    all.chunks(10)
        .map(|c| c.join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn ies(f: impl Fn(f64, f64) -> f64, around: &[f64], size: &str) -> String {
    let up: Vec<f64> = (0..=72).map(|k| f64::from(k) * 2.5).collect();
    let rows = around
        .iter()
        .map(|a| list(up.iter().map(|g| f(*a, *g))) + "\n");
    format!(
        "IESNA:LM-63-2002\n[TEST] none\n[LUMINAIRE] Of a formula\nTILT=NONE\n1 -1 1 {} {} 1 2 {size}\n1 1 12.5\n{}\n{}\n{}",
        up.len(),
        around.len(),
        list(up.iter().copied()),
        list(around.iter().copied()),
        rows.collect::<String>()
    )
}

/// `same`: the symmetry; planes every 30 degrees.
fn ldt(f: impl Fn(f64, f64) -> f64, lumens: f64, same: usize, share: f64) -> String {
    let up: Vec<f64> = (0..=72).map(|k| f64::from(k) * 2.5).collect();
    let around: Vec<f64> = (0..12).map(|k| f64::from(k) * 30.0).collect();
    let kept: Vec<usize> = match same {
        0 => (0..12).collect(),
        1 => vec![0],
        2 => (0..=6).collect(),
        3 => (9..=15).map(|k| k % 12).collect(),
        _ => (0..=3).collect(),
    };
    let mut out: Vec<String> = ["bimowl", "2", &same.to_string(), "12", "30", "73", "2.5"]
        .map(String::from)
        .into();
    out.extend(["1", "Of a formula", "F1", "f.ldt", "2026"].map(String::from));
    out.extend(["1200", "100", "80", "1100", "60", "0", "0", "0", "0", "100"].map(String::from));
    out.extend([share.to_string(), "1".into(), "0".into(), "1".into()]);
    out.extend([
        "2".into(),
        "LED".into(),
        lumens.to_string(),
        "3000".into(),
        "80".into(),
        "12,5".into(),
    ]);
    out.extend((0..10).map(|_| "1".to_string()));
    out.extend(around.iter().chain(&up).map(f64::to_string));
    for k in kept {
        out.extend(
            up.iter()
                .map(|g| (f(around[k], *g) * 1000.0 / lumens).to_string()),
        );
    }
    out.join("\r\n") + "\r\n"
}

#[test]
fn lumens_of_formulas_come_back() {
    for (f, lumens) in formulas() {
        let p = read(ies(|_, g| f(g), &[0.0], "0.1 1.2 0").as_bytes()).unwrap();
        assert!(
            (p.summed / lumens - 1.0).abs() < 0.01,
            "{} {lumens}",
            p.summed
        );
        assert_eq!((p.lumens, p.bare, p.watts), (p.summed, None, Some(12.5)));
        assert_eq!(
            (p.opening.long, p.opening.wide, p.name.as_str()),
            (1200.0, 100.0, "Of a formula")
        );
        assert!(p.even() && (p.candela(217.0, 30.0) - f(30.0)).abs() < 1e-3);
        for same in 0..=4 {
            let p = read(ldt(|_, g| f(g), lumens, same, 100.0).as_bytes()).unwrap();
            assert!(
                (p.summed / p.lumens - 1.0).abs() < 0.01,
                "{same}: {}",
                p.summed
            );
            assert_eq!(
                (p.lumens, p.bare, p.watts),
                (lumens, Some(lumens), Some(12.5))
            );
            assert_eq!((p.opening.long, p.opening.wide), (1100.0, 60.0));
        }
    }
    let p = read(ies(|_, g| formulas()[2].0(g), &[0.0], "-0.1 -0.1 0").as_bytes()).unwrap();
    assert_eq!((p.opening.long.round(), p.opening.wide), (100.0, 0.0));
    // cos^40 is a half at 10.6 degrees
    let [a, b] = p.beam().map(Option::unwrap);
    assert!((a - 21.2).abs() < 0.3 && a == b, "{a}");
    assert_eq!(p.down(), 1.0);
    let even = read(ies(|_, _| 100.0, &[0.0], "0 0 0").as_bytes()).unwrap();
    assert!((even.down() - 0.5).abs() < 1e-9 && even.beam() == [None, None]);
}

/// What a file leaves out is the mirror of what it has; both formats say the same of one lamp.
#[test]
fn symmetries_unfold() {
    // different along and across, and to both sides; `a` from the length of the lamp
    let light = |a: f64, g: f64| match g <= 90.0 {
        true => 300.0 + 100.0 * rad(2.0 * a).cosine() + g,
        false => 0.0,
    };
    let sides = |a: f64, g: f64| light(a, g) * (1.0 + 0.2 * rad(a).cosine());
    let ends = |a: f64, g: f64| light(a, g) * (1.0 + 0.2 * rad(a).sine());
    let to =
        |n: i32, from: f64| -> Vec<f64> { (0..=n).map(|k| from + f64::from(k) * 30.0).collect() };
    let near = |p: &Photo, f: &dyn Fn(f64, f64) -> f64| {
        for a in 0..12 {
            let a = f64::from(a) * 30.0;
            assert!(
                (p.candela(a, 40.0) - f(a, 40.0)).abs() < 0.01,
                "{a}: {} {}",
                p.candela(a, 40.0),
                f(a, 40.0)
            );
        }
    };
    let of = |s: String| read(s.as_bytes()).unwrap();
    near(&of(ies(light, &to(3, 0.0), "0 0 0")), &light);
    near(&of(ies(sides, &to(6, 0.0), "0 0 0")), &sides);
    near(&of(ies(ends, &to(6, 90.0), "0 0 0")), &ends);
    near(&of(ies(ends, &to(12, 0.0), "0 0 0")), &ends);
    near(&of(ies(ends, &to(11, 0.0), "0 0 0")), &ends);
    // planes of EULUMDAT count from across the lamp
    near(
        &of(ldt(|c, g| light(c + 90.0, g), 1000.0, 4, 100.0)),
        &light,
    );
    near(&of(ldt(|c, g| ends(c + 90.0, g), 1000.0, 2, 100.0)), &ends);
    near(
        &of(ldt(|c, g| sides(c + 90.0, g), 1000.0, 3, 100.0)),
        &sides,
    );
    near(
        &of(ldt(|c, g| sides(c + 90.0, g), 1000.0, 0, 100.0)),
        &sides,
    );
    // a lamp keeps a part of its light
    assert_eq!(of(ldt(light, 1000.0, 4, 70.0)).lumens, 700.0);
}

#[test]
fn a_bad_file_is_an_error_with_its_line() {
    let good = ies(|_, _| 123.0, &[0.0], "0 0 0");
    let told = |s: &str| read(s.as_bytes()).unwrap_err().to_string();
    let with = |a: &str, b: &str| told(&good.replace(a, b));
    assert_eq!(
        with("TILT=NONE", "TILT=lamp.tlt"),
        "line 4: TILT names another file; only NONE and INCLUDE are read"
    );
    assert_eq!(
        with("1 73 1 1 2", "1 73 1 2 2"),
        "line 5: its angles are of type B; only type C is read"
    );
    assert_eq!(
        with("1 73 1 1 2", "1 -73 1 1 2"),
        "line 5: the number of vertical angles: -73 is not between 1 and 1500"
    );
    assert!(
        with("1 73 1 1 2", "1 1400 1400 1 2")
            .contains("the file ends before the vertical angles: 1400 are due")
    );
    assert!(with("123.0000", "x").contains("candela: a number is due, not \"x\""));
    assert!(with("123.0000", "nan").contains("candela: a number is due"));
    assert!(
        with("5.0000 7.5000", "7.5000 5.0000").contains("the vertical angles grow: 5 after 7.5")
    );
    assert!(told("").contains("empty") && told("GIF89a\nxyz").contains("neither IES"));
    // tilts are passed over, words come with commas too
    let tilted = good.replace("TILT=NONE", "TILT=INCLUDE\n1\n2\n0,90\n1.0, 0.9");
    assert_eq!(read(tilted.as_bytes()), read(good.as_bytes()));
    let ldt = ldt(|_, _| 100.0, 1000.0, 4, 100.0);
    assert!(read(ldt.as_bytes()).is_ok());
    let odd = ldt.replacen("\r\n12\r\n", "\r\n13\r\n", 1);
    assert!(told(&odd).starts_with("line "), "{}", told(&odd));
    // names in the letters of their time
    let mut old = ldt.clone().into_bytes();
    old[0] = 0xe4;
    assert!(read(&old).is_ok());
    // cut anywhere, or with any piece gone, it ends in words
    for s in [&good, &ldt] {
        for k in (0..s.len()).step_by(7) {
            let _ = read(&s.as_bytes()[..k]);
            let _ = read(&s.as_bytes()[k..]);
            let mut other = s.clone().into_bytes();
            other[k] = b'9';
            let _ = read(&other);
            other[k] = b'-';
            let _ = read(&other);
        }
        assert!(read(&s.as_bytes()[..s.len() / 2]).is_err());
    }
}
