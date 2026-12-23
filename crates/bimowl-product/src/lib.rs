// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-product: products of real makers in a model (`type piece … model "togo.glb"`). It reads
//! how large the thing in a glTF file is and compares that with what the model says; pictures show
//! the file, everything else the plain piece. The files are the user's own and are never copied.

use bimowl_core::diag::Diagnostic;
use bimowl_core::json::{Json, parse};
use bimowl_core::model::{PieceType, Product, Project};
use std::path::Path;

/// A file may differ from the model by this much (mm) or this share, whichever is more.
const LOOSE: (f64, f64) = (10.0, 0.02);
/// Units files are drawn in by mistake, in metres; the format wants metres.
const UNITS: [(f64, &str); 4] = [
    (0.001, "millimetres"),
    (0.01, "centimetres"),
    (0.0254, "inches"),
    (0.3048, "feet"),
];

/// A matrix by columns, as glTF writes it.
type Matrix = [f64; 16];

const ONE: Matrix = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn times(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| (0..4).map(|k| a[k * 4 + i % 4] * b[i / 4 * 4 + k]).sum())
}

fn list<'a>(j: &'a Json, key: &str) -> &'a [Json] {
    match j.get(key) {
        Some(Json::Arr(all)) => all,
        _ => &[],
    }
}

fn num(j: &Json) -> Option<f64> {
    match j {
        Json::Num(v) => Some(*v),
        _ => None,
    }
}

fn index(j: &Json) -> Option<usize> {
    num(j).filter(|v| *v >= 0.0).map(|v| v as usize)
}

fn nums<const N: usize>(j: &Json, key: &str) -> Option<[f64; N]> {
    let all: Vec<f64> = list(j, key).iter().filter_map(num).collect();
    all.try_into().ok()
}

/// How a node lies in its parent.
fn own(node: &Json) -> Matrix {
    if let Some(m) = nums::<16>(node, "matrix") {
        return m;
    }
    let [tx, ty, tz] = nums(node, "translation").unwrap_or([0.0; 3]);
    let [x, y, z, w] = nums(node, "rotation").unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let [a, b, c] = nums(node, "scale").unwrap_or([1.0; 3]);
    [
        a * (1.0 - 2.0 * (y * y + z * z)),
        a * 2.0 * (x * y + z * w),
        a * 2.0 * (x * z - y * w),
        0.0,
        b * 2.0 * (x * y - z * w),
        b * (1.0 - 2.0 * (x * x + z * z)),
        b * 2.0 * (y * z + x * w),
        0.0,
        c * 2.0 * (x * z + y * w),
        c * 2.0 * (y * z - x * w),
        c * (1.0 - 2.0 * (x * x + y * y)),
        0.0,
        tx,
        ty,
        tz,
        1.0,
    ]
}

/// The JSON of a `.gltf` file or in a `.glb` container.
fn json(bytes: &[u8]) -> Result<&str, String> {
    let bad = || "it is no glTF 2.0 file".to_string();
    let part = match bytes.strip_prefix(b"glTF") {
        Some(rest) => {
            let word = |i: usize| {
                let b = rest.get(i..i + 4)?;
                Some(u32::from_le_bytes(b.try_into().ok()?) as usize)
            };
            if word(0) != Some(2) || rest.get(12..16) != Some(b"JSON") {
                return Err(bad());
            }
            let long = word(8).ok_or_else(bad)?;
            rest.get(16..16 + long).ok_or("it is cut short")?
        }
        None => bytes,
    };
    std::str::from_utf8(part).map_err(|_| bad())
}

/// Width (x), height (y) and depth (z) of the scene in a glTF file, in its own units.
pub fn extent(bytes: &[u8]) -> Result<[f64; 3], String> {
    let j = parse(json(bytes)?.trim()).map_err(|e| format!("it is no glTF file: {e}"))?;
    let (nodes, meshes, accessors) = (list(&j, "nodes"), list(&j, "meshes"), list(&j, "accessors"));
    let scenes = list(&j, "scenes");
    let first = j.get("scene").and_then(index).unwrap_or(0);
    let mut open: Vec<(usize, Matrix)> = match scenes.get(first) {
        Some(s) => list(s, "nodes")
            .iter()
            .filter_map(|n| Some((index(n)?, ONE)))
            .collect(),
        None => (0..nodes.len()).map(|n| (n, ONE)).collect(),
    };
    let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut seen = 0;
    while let Some((n, above)) = open.pop() {
        seen += 1;
        // a tree has no node twice; a ring would never end
        if seen > nodes.len() {
            return Err("its nodes are no tree".into());
        }
        let Some(node) = nodes.get(n) else { continue };
        let m = times(&above, &own(node));
        open.extend(
            list(node, "children")
                .iter()
                .filter_map(|c| Some((index(c)?, m))),
        );
        let mesh = node.get("mesh").and_then(index).and_then(|i| meshes.get(i));
        for x in mesh.map_or(&[][..], |x| list(x, "primitives")) {
            let at = x.get("attributes").and_then(|a| a.get("POSITION"));
            let Some(at) = at.and_then(index).and_then(|i| accessors.get(i)) else {
                continue;
            };
            let (Some(a), Some(b)) = (nums::<3>(at, "min"), nums::<3>(at, "max")) else {
                return Err("a mesh in it does not say how large it is".into());
            };
            for k in 0..8 {
                let c: [f64; 3] =
                    std::array::from_fn(|i| if k >> i & 1 == 0 { a[i] } else { b[i] });
                for i in 0..3 {
                    let v = m[i] * c[0] + m[4 + i] * c[1] + m[8 + i] * c[2] + m[12 + i];
                    (low[i], high[i]) = (low[i].min(v), high[i].max(v));
                }
            }
        }
    }
    match low[0] <= high[0] {
        true => Ok(std::array::from_fn(|i| high[i] - low[i])),
        false => Err("there is nothing in it".into()),
    }
}

/// Width, depth and height (mm) the file of a product has as it is turned and scaled; `None`
/// without a file.
pub fn size(x: &Product) -> Option<Result<[f64; 3], String>> {
    let file = x.model.as_deref()?;
    let read = std::fs::read(Path::new(file)).map_err(|e| e.to_string());
    Some(read.and_then(|b| extent(&b)).map(|[w, h, d]| {
        let (w, d) = if x.turn.is_multiple_of(180) {
            (w, d)
        } else {
            (d, w)
        };
        [w, d, h].map(|v| v * 1000.0 * x.scale)
    }))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= LOOSE.0.max(LOOSE.1 * b)
}

/// What to change so that model and file say the same.
fn advice(x: &Product, t: &PieceType, [w, d, h]: [f64; 3]) -> String {
    let want = [t.width, t.depth, t.height];
    let same = |v: [f64; 3]| v.iter().zip(want).all(|(a, b)| close(*a, b));
    if same([d, w, h]) {
        let turn = (x.turn + 90) % 360;
        return format!(
            "the file lies across: turn {turn}, or the other way round {}",
            (turn + 180) % 360
        );
    }
    for (unit, name) in UNITS {
        let by = unit / x.scale;
        // files are often a little off, so only the order of size counts
        let near = [w, d, h]
            .iter()
            .zip(want)
            .all(|(a, b)| (0.5..2.0).contains(&(a * by / b)));
        if near {
            return format!("the file seems to be drawn in {name}: scale {unit}");
        }
    }
    let [w, d, h] = [w, d, h].map(f64::round);
    format!("if the file is right: size {w}x{d} height {h}")
}

/// W0545: a file is not as large as the model says; W0546: it cannot be read.
pub fn warnings(p: &Project) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (name, x) in &p.types.products {
        let (Some(t), Some(found), Some(file)) = (p.types.piece(name), size(x), &x.model) else {
            continue;
        };
        let (at, line, col) = &x.at;
        match found {
            Err(why) => {
                let msg = format!("cannot read \"{file}\" of {name}: {why}");
                let hint = "pictures show the plain piece instead; the file lies beside the model it is written in";
                out.push(Diagnostic::warning(at, *line, *col, "W0546", msg).with_hint(hint));
            }
            // a basin on a wall has nothing below it
            Ok([w, d, h])
                if close(w, t.width)
                    && close(d, t.depth)
                    && (close(h, t.height) || t.shape == "basin" && h < t.height) => {}
            Ok(is) => {
                let [w, d, h] = is.map(f64::round);
                let msg = format!(
                    "{name} is {}x{} height {}, but its file {w}x{d} height {h}",
                    t.width, t.depth, t.height
                );
                let hint = advice(x, &t, is);
                out.push(Diagnostic::warning(at, *line, *col, "W0545", msg).with_hint(hint));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block of 2 x 0.8 x 1 (x, y, z), turned a quarter about y in its node and moved.
    const BLOCK: &str = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[1]}],
        "nodes":[{"mesh":0,"rotation":[0,0.70710678,0,0.70710678]},{"children":[0],"translation":[5,0,0],"scale":[2,2,2]}],
        "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
        "accessors":[{"min":[-0.5,0,-0.25],"max":[0.5,0.4,0.25]}]}"#;

    fn is(found: Result<[f64; 3], String>, want: [f64; 3]) {
        let found = found.unwrap();
        assert!(
            found.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6),
            "{found:?}"
        );
    }

    #[test]
    fn reads_the_size_of_a_file_through_its_nodes() {
        is(extent(BLOCK.as_bytes()), [1.0, 0.8, 2.0]);
        let mut text = BLOCK.as_bytes().to_vec();
        while !text.len().is_multiple_of(4) {
            text.push(b' ');
        }
        let n = (text.len() as u32).to_le_bytes();
        let glb = [
            &b"glTF"[..],
            &2u32.to_le_bytes(),
            &[0; 4],
            &n,
            b"JSON",
            &text,
        ]
        .concat();
        is(extent(&glb), [1.0, 0.8, 2.0]);
        assert_eq!(extent(&glb[..60]), Err("it is cut short".into()));
        for bad in [
            "",
            "hello",
            "{}",
            r#"{"nodes":[{"children":[0]}],"scenes":[{"nodes":[0]}]}"#,
        ] {
            assert!(extent(bad.as_bytes()).is_err(), "{bad}");
        }
    }

    #[test]
    fn says_what_to_change() {
        let t = PieceType {
            width: 2000.0,
            depth: 1000.0,
            height: 800.0,
            ..PieceType::built_in("sofa").unwrap()
        };
        let x = Product {
            scale: 1.0,
            ..Product::default()
        };
        for (size, want) in [
            ([1000.0, 2000.0, 800.0], "turn 90"),
            ([2_000_000.0, 1_000_000.0, 800_000.0], "scale 0.001"),
            ([1740.4, 1020.0, 700.0], "size 1740x1020 height 700"),
        ] {
            let said = advice(&x, &t, size);
            assert!(said.contains(want), "{said}");
        }
    }
}
