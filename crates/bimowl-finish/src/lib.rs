// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-finish: a finished picture through an image model of the user, only when asked for by
//! name (D-125). One picture and one fixed text leave the machine, nothing of the model; the answer is
//! compared with ours thing by thing and is a picture only: nothing is measured or drawn from it.

pub mod guard;

use bimowl_render::{Scratch, Things, blender};
use std::path::Path;

/// Google's own name for it. Never an argument: those are seen by others.
pub const KEY: &str = "GEMINI_API_KEY";
const URL: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";
const SCRIPT: &str = include_str!("finish.py");
const SHAPES: &str = r#"["1:1","2:3","3:2","3:4","4:3","4:5","5:4","9:16","16:9","21:9"]"#;

/// An image model one can ask.
#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    /// What the user writes.
    pub name: &'static str,
    pub id: &'static str,
    /// List price of a picture of 2K in dollars.
    pub price: &'static str,
}

/// The day the prices were read.
pub const PRICED: &str = "2026-12-23";
pub const MODELS: [Model; 2] = [
    Model {
        name: "fast",
        id: "gemini-nano-banana-3",
        price: "0.05",
    },
    Model {
        name: "fine",
        id: "gemini-3-pro-image",
        price: "0.13",
    },
];

/// What is in the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Room,
    Outside,
    Plan,
}

impl Kind {
    /// What the model is told. It names nothing of the building.
    fn prompt(self) -> String {
        let (what, better) = match self {
            Kind::Room => (
                "This is a render of an interior from an architectural model. Finish it as a photograph for an \
                 architecture magazine.",
                "the weave and soft creases of cloth, the grain of wood, the veins of stone, soft contact shadows, \
                 natural falloff of the light, reflections in glass",
            ),
            Kind::Outside => (
                "This is a render of a building from an architectural model. Finish it as a photograph for an \
                 architecture magazine.",
                "the surface of the materials, reflections in the glass, leaves and grass, soft contact shadows, \
                 natural light",
            ),
            Kind::Plan => (
                "This is a furnished floor plan seen straight from above, from an architectural model. Finish it as a \
                 premium coloured plan for a sales brochure. Furniture is drawn simply on purpose: do not design it \
                 anew. A beige chair stays beige, a blanket covers what it covers now.",
                "the grain and weave of the surfaces that are there, soft even daylight, gentle shadows",
            ),
        };
        format!(
            "{what}\nKeep exactly the same: camera, framing, every wall, opening, door, window and curtain, every \
             object with its place, size, shape and number of parts, and every material with its colour. A plain \
             surface stays plain: cloth stays cloth, a wall stays bare, nothing becomes slats, panels or tiles that \
             is not so already.\nImprove only: {better}.\nAdd, remove and move nothing. No people, no text."
        )
    }
}

/// The model of a name.
pub fn model(name: &str) -> Result<&'static Model, String> {
    let names: Vec<String> = (MODELS.iter())
        .map(|m| format!("{} ({}, ${} a picture)", m.name, m.id, m.price))
        .collect();
    let none = || {
        format!(
            "no finish \"{name}\"\n  hint: --finish {}",
            names.join(" or ")
        )
    };
    MODELS.iter().find(|m| m.name == name).ok_or_else(none)
}

/// Whether a call can be made, asked before anything is rendered. `var` reads the environment.
pub fn ready(var: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    if var("CI").is_some_and(|v| !v.is_empty() && v != "false") {
        return Err("no paid call in CI (the variable CI is set)".into());
    }
    match var(KEY) {
        Some(v) if !v.trim().is_empty() => Ok(()),
        _ => Err(format!(
            "no key for Google Gemini\n  hint: put your own in the environment as {KEY}; without --finish nothing is sent"
        )),
    }
}

/// What the user reads before the call.
pub fn notice(m: &Model) -> String {
    format!(
        "sending the picture and a fixed text to Google Gemini ({}), list price ${} on {PRICED}; no model data, no names",
        m.id, m.price
    )
}

/// An answer and what the guard has against it.
pub struct Finished {
    /// PNG, marked as made by an image model.
    pub picture: Vec<u8>,
    pub changed: Vec<guard::Change>,
}

/// Sends `picture` once. `paper` lies under what it leaves open. The error is one line.
pub fn finish(
    picture: &[u8],
    things: &Things,
    kind: Kind,
    paper: [u8; 3],
    m: &Model,
    program: &Path,
) -> Result<Finished, String> {
    let tmp = Scratch::new("finish")?;
    let text = bimowl_render::text;
    let (w, h) = (things.width, things.height);
    let (out, small) = (tmp.name("out.png"), tmp.name("small"));
    let job = format!(
        "{{\"url\":{},\"key\":{},\"model\":{},\"prompt\":{},\"shapes\":{SHAPES},\"paper\":{paper:?},\"size\":[{w},{h}],\
         \"picture\":{},\"sent\":{},\"answer\":{},\"out\":{},\"small\":{}}}",
        text(URL),
        text(KEY),
        text(m.id),
        text(&kind.prompt()),
        text(&tmp.write("ours.png", picture)?),
        text(&tmp.name("sent.png")),
        text(&tmp.name("answer.jpg")),
        text(&out),
        text(&small),
    );
    let job = tmp.write("job.json", job.as_bytes())?;
    let script = tmp.write("finish.py", SCRIPT.as_bytes())?;
    blender(program, &script, &job)
        .map_err(|e| e.replace("Blender failed: Error", "Google Gemini"))?;
    let read = |f: &str| std::fs::read(f).map_err(|e| format!("no picture came back: {e}"));
    let both = read(&small)?;
    let (ours, theirs) = both
        .split_at_checked(w * h * 3)
        .ok_or("no picture came back")?;
    Ok(Finished {
        picture: marked(&read(&out)?, m),
        changed: guard::changes(ours, theirs, things),
    })
}

/// The checksum of a PNG chunk.
fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |c, b| {
        (0..8).fold(c ^ u32::from(*b), |c, _| {
            (c >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(c & 1))
        })
    })
}

/// A PNG that says in its data how it was made: in words, and as the IPTC wants it from pictures a
/// model had a hand in.
pub fn marked(png: &[u8], m: &Model) -> Vec<u8> {
    const HEAD: usize = 8 + 25;
    let Some((head, rest)) = png.split_at_checked(HEAD) else {
        return png.to_vec();
    };
    let words = format!(
        "Comment\0Finished by an image model ({}) from a render of bimowl. Nothing may be measured or built from it.",
        m.id
    );
    let xmp = "XML:com.adobe.xmp\0\0\0\0\0<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF \
        xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"><rdf:Description rdf:about=\"\" \
        xmlns:Iptc4xmpExt=\"http://iptc.org/std/Iptc4xmpExt/2008-02-29/\" Iptc4xmpExt:DigitalSourceType=\
        \"http://cv.iptc.org/newscodes/digitalsourcetype/compositeWithTrainedAlgorithmicMedia\"/></rdf:RDF></x:xmpmeta>";
    let mut out = head.to_vec();
    for (kind, data) in [(b"tEXt", words.as_str()), (b"iTXt", xmp)] {
        let body = [&kind[..], data.as_bytes()].concat();
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(&body);
        out.extend(crc(&body).to_be_bytes());
    }
    out.extend(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_needs_a_name_a_key_and_no_ci() {
        assert_eq!(model("fast").unwrap().id, "gemini-nano-banana-3");
        assert!(
            model("best")
                .unwrap_err()
                .contains("fine (gemini-3-pro-image, $0.13")
        );
        let env = |all: &'static [(&str, &str)]| {
            move |k: &str| {
                all.iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| v.to_string())
            }
        };
        assert!(ready(env(&[])).unwrap_err().contains(KEY));
        assert!(ready(env(&[(KEY, " ")])).is_err());
        assert_eq!(ready(env(&[(KEY, "k")])), Ok(()));
        assert!(ready(env(&[(KEY, "k"), ("CI", "true")])).is_err());
        assert!(notice(&MODELS[0]).contains("$0.05"));
    }

    #[test]
    fn the_picture_says_who_finished_it() {
        assert_eq!(crc(b"IEND"), 0xAE42_6082);
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend([0; 17]);
        png.extend(b"rest");
        let out = marked(&png, &MODELS[0]);
        let s = String::from_utf8_lossy(&out);
        assert!(out.starts_with(&png[..33]) && out.ends_with(b"rest"));
        assert!(s.contains("tEXtComment\0Finished by an image model (gemini-nano-banana-3)"));
        assert!(s.contains("digitalsourcetype/compositeWithTrainedAlgorithmicMedia"));
    }
}
