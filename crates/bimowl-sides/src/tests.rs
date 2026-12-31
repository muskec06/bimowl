// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load};

fn all(p: &Project) -> (Vec<Piece>, Vec<Sum>) {
    let g = bimowl_geom::build(p);
    let t = bimowl_qto::takeoff(p, &g);
    let pieces = pieces(p, &g, &t);
    let sums = sums(p, &g, &t, &pieces, &bimowl_homes::homes(p, &g));
    (pieces, sums)
}

fn read(src: &str) -> Project {
    let files = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let (p, d) = load("m.bimowl", &files);
    p.unwrap_or_else(|| panic!("{d:?}"))
}

fn of<'a>(sums: &'a [Sum], a: &str, b: &str, kind: Kind) -> Vec<&'a Sum> {
    let same = |s: &&Sum| s.between == [a, b] && s.kind == kind;
    sums.iter().filter(same).collect()
}

/// Two flats of a storey 3 m high beside each other, a stair between them on the north.
const FLATS: &str = "building \"B\"\n\
grid x A B C D at 0 5000 8000 13000\ngrid y 1 2 at 0 6000\n\
level L00 at 0 use low\nlevel L01 at 3000 use low\nlevel RF at 6000 use roof\n\
type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
type door D90 size 900x2100\ntype window F18 size 1800x1500 sill 900\n\
template low\n  slab S20 within A/1 .. D/2\n  wall W20 along 1, 2\n  wall W20 along A, B, C, D\n\
\x20 space living within A/1 .. B/2 as flat-1.living\n  space stairwell within B/1 .. C/2 as stair\n\
\x20 space living within C/1 .. D/2 as flat-2.living\n  door D90 on B between 1 and 2 as d1\n\
\x20 window F18 on A between 1 and 2\n\
template roof\n  slab S20 within A/1 .. D/2\n";

#[test]
fn a_home_and_the_stair_by_hand() {
    let p = read(FLATS);
    let (pieces, sums) = all(&p);
    // 6000 long, 2800 high under the slab, both sides of the stair, two storeys, two doors out
    let shared = of(&sums, "home", "stairwell", Kind::Wall);
    assert_eq!(shared.len(), 1, "{sums:#?}");
    let hand = 2.0 * 2.0 * 6.0 * 2.8 - 2.0 * 0.9 * 2.1;
    let off = (shared[0].area - hand).abs();
    assert!(off < 0.04 * hand, "{} {hand}", shared[0].area);
    let doors = of(&sums, "home", "stairwell", Kind::Door);
    assert!((doors[0].area - 3.78).abs() < 1e-6 && doors[0].elements == 2);
    // the floor between two storeys: each flat over another
    let floor = of(&sums, "home", "home", Kind::Slab);
    assert!((floor[0].area - 60.0).abs() < 1e-6, "{sums:#?}");
    let ground = of(&sums, "earth", "living", Kind::Slab);
    assert!((ground[0].area - 60.0).abs() < 1e-6, "{sums:#?}");
    let roof = of(&sums, "living", "outside", Kind::Slab);
    assert!((roof[0].area - 60.0).abs() < 1e-6, "{sums:#?}");
    // a window has its room and the open air
    let glass = of(&sums, "living", "outside", Kind::Window);
    assert!((glass[0].area - 5.4).abs() < 1e-6, "{sums:#?}");
    assert!(pieces.iter().filter(|x| x.host.is_some()).count() == 4);
}

/// Walls add up to what `qto` measures, and what faces outside is what `heat` counts.
#[test]
fn nothing_is_lost() {
    for model in [
        "examples/office",
        "examples/residential-6",
        "examples/villa",
    ] {
        let path = format!("{}/../../{model}/main.bimowl", env!("CARGO_MANIFEST_DIR"));
        let (p, d) = load(&path, &FsLoader);
        let p = p.unwrap_or_else(|| panic!("{model}: {d:?}"));
        let g = bimowl_geom::build(&p);
        let t = bimowl_qto::takeoff(&p, &g);
        let pieces = pieces(&p, &g, &t);
        let mine: f64 = (pieces.iter())
            .filter(|x| p.elements[x.element].kind() == Kind::Wall)
            .map(|x| x.area)
            .sum();
        let walls = t.rows.iter().filter(|r| r.kind == Kind::Wall);
        let whole: f64 = walls.filter_map(|r| r.get(Measure::NetSideArea)).sum();
        assert!(
            (mine - whole).abs() < 0.005 * whole,
            "{model}: {mine} {whole}"
        );
        // `heat` asks for itself, as it knows of cold rooms: both have to say the same
        let warm = |s: &Side| match s {
            Side::Room(r) => match &p.elements[*r].data {
                ElementData::Space(s) => !bimowl_heat::COLD.contains(&s.usage.as_str()),
                _ => false,
            },
            _ => false,
        };
        let open = |s: &Side| matches!(s, Side::Out | Side::Earth);
        let mine: f64 = (pieces.iter())
            .filter(|x| p.elements[x.element].kind() == Kind::Wall)
            .filter(|x| x.sides.iter().any(warm) && x.sides.iter().any(open))
            .map(|x| x.area)
            .sum();
        let heat = bimowl_heat::envelope_of(&p, &g, &t);
        let outer = |l: &&bimowl_heat::Line| {
            use bimowl_heat::Part;
            [Part::Wall, Part::Buried, Part::Glass].contains(&l.part)
                && p.types.wall.contains_key(&l.type_name)
        };
        let heat: f64 = heat.lines.iter().filter(outer).map(|l| l.area).sum();
        assert!((mine - heat).abs() < 0.02 * heat, "{model}: {mine} {heat}");
    }
}
