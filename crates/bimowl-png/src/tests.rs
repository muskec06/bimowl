// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;

const WHITE: [u8; 3] = [255; 3];

/// A drawing of 100 by 50, a unit being a point.
fn look(inner: &str) -> (Points, Out) {
    drawn(&format!("<svg viewBox=\"0 0 100 50\">{inner}</svg>"), 100).unwrap()
}

fn at(p: &Points, x: i32, y: i32) -> [u8; 3] {
    p.rgb[(y * p.size.0 + x) as usize]
}

/// Points that are not white in a box.
fn marks(p: &Points, [x0, y0, x1, y1]: [i32; 4]) -> usize {
    let all = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y)));
    all.filter(|(x, y)| at(p, *x, *y) != WHITE).count()
}

#[test]
fn areas_lie_where_they_are_drawn() {
    let (p, _) = look(
        "<style>.a rect{fill:#f00}</style><g class=\"a\"><rect x=\"10\" y=\"10\" width=\"10.5\" height=\"10\"/></g>\
         <path fill=\"#00f\" fill-rule=\"evenodd\" d=\"M40,10H60V30H40ZM45,15H55V25H45Z\"/>\
         <rect x=\"70\" y=\"10\" width=\"10\" height=\"10\" fill=\"#000\" fill-opacity=\".5\"/>",
    );
    assert_eq!(p.size, (100, 50));
    assert_eq!((at(&p, 9, 12), at(&p, 10, 12)), (WHITE, [255, 0, 0]));
    // half a point is half red
    assert_eq!(at(&p, 20, 12), [255, 127, 127]);
    assert_eq!((at(&p, 42, 12), at(&p, 50, 20)), ([0, 0, 255], WHITE));
    assert_eq!(at(&p, 75, 15), [127; 3]);
}

#[test]
fn lines_have_their_width_dashes_and_corners() {
    let (p, _) = look(
        "<g fill=\"none\" stroke=\"#000\"><path stroke-width=\"4\" d=\"M10,10H30V30\"/>\
         <path stroke-width=\"2\" stroke-dasharray=\"5 5\" d=\"M50,10H90\"/>\
         <path stroke-width=\".01\" d=\"M50,20.2H90\"/></g>",
    );
    assert_eq!((at(&p, 9, 10), at(&p, 10, 8)), (WHITE, [0; 3]));
    // the outer corner is full
    assert_eq!((at(&p, 31, 8), at(&p, 32, 8)), ([0; 3], WHITE));
    assert_eq!((at(&p, 52, 10), at(&p, 57, 10)), ([0; 3], WHITE));
    // a hair line is still seen, in one row
    assert!(at(&p, 70, 20)[0] < 130);
    assert_eq!((at(&p, 70, 19), at(&p, 70, 21)), (WHITE, WHITE));
}

#[test]
fn patterns_clips_and_drawings_in_the_drawing() {
    let (p, _) = look(
        "<defs><pattern id=\"h\" width=\"4\" height=\"4\" patternUnits=\"userSpaceOnUse\"><rect width=\"2\" height=\"4\" fill=\"#0f0\"/></pattern>\
         <clipPath id=\"c\"><path d=\"M50,0H60V50H50Z\"/></clipPath></defs>\
         <rect x=\"0\" y=\"0\" width=\"20\" height=\"20\" fill=\"url(#h)\"/>\
         <g clip-path=\"url(#c)\"><rect x=\"40\" y=\"0\" width=\"40\" height=\"20\"/></g>\
         <image x=\"70\" y=\"30\" width=\"10\" height=\"10\" href=\"data:image/svg+xml;base64,PHN2ZyB2aWV3Qm94PSIwIDAgMSAxIj48cmVjdCB3aWR0aD0iMSIgaGVpZ2h0PSIxIiBmaWxsPSIjZjBmIi8+PC9zdmc+\"/>",
    );
    assert_eq!((at(&p, 9, 5), at(&p, 10, 5)), ([0, 255, 0], WHITE));
    assert_eq!((at(&p, 49, 5), at(&p, 50, 5)), (WHITE, [0; 3]));
    assert_eq!((at(&p, 59, 5), at(&p, 60, 5)), ([0; 3], WHITE));
    assert_eq!((at(&p, 75, 35), at(&p, 81, 35)), ([255, 0, 255], WHITE));
}

#[test]
fn every_letter_of_the_sheets_is_there() {
    let mut said: Vec<char> = (' '..='~').collect();
    said.extend(include_str!("../../../assets/sheets.txt").chars());
    said.extend("·Ø²°±×–—…“”„‘’éèêñåÅøß€".chars().filter(|c| *c != '€'));
    said.retain(|c| !c.is_control());
    said.sort_unstable();
    said.dedup();
    for c in &said {
        let sign = match c {
            '<' => "&lt;".to_string(),
            '&' => "&amp;".to_string(),
            c => c.to_string(),
        };
        let (p, out) = look(&format!(
            "<text x=\"50\" y=\"30\" font-size=\"20\" text-anchor=\"middle\">{sign}</text>"
        ));
        assert!(out.missing.is_empty(), "{c}");
        assert!(*c == ' ' || marks(&p, [30, 5, 70, 45]) > 1, "{c}");
        // it keeps to its place: only `@` and dashes are wide
        assert_eq!(marks(&p, [0, 0, 36, 50]), 0, "{c}");
    }
    let (_, out) = look("<text font-size=\"9\">本</text>");
    assert_eq!(out.missing, ['本']);
}

#[test]
fn a_file_has_its_parts_and_stays_the_same() {
    let svg = "<svg viewBox=\"0 0 20 10\"><rect width=\"9\" height=\"9\"/></svg>";
    let p = png(svg, 40).unwrap();
    assert_eq!(p.size, (40, 20));
    assert!(p.bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    // without colours: one byte for a point
    assert_eq!(p.bytes[16..26], [0, 0, 0, 40, 0, 0, 0, 20, 8, 0]);
    assert!(p.bytes.ends_with(b"IEND\xaeB`\x82"));
    assert_eq!(p, png(svg, 40).unwrap());
    assert!(png("<svg/>", 40).is_err() && png("no", 40).is_err());
}
