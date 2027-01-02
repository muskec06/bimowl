// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the packs of `rules` ask, in one line under the page of `forms` one reads before drawing.

use bimowl_core::model::PACKS;

/// The kinds of rules a page is about.
fn kinds(topic: &str) -> &'static [&'static str] {
    match topic {
        "stairs" => &["stair", "railing", "door"],
        "homes" => &["room", "door"],
        "cars" => &["parking", "ramp"],
        "lifts" => &["lift", "stair", "door"],
        "access" => &["door", "ramp"],
        "roofs" => &["room"],
        _ => &[],
    }
}

/// `stair width min 1200, min 1000 for home; …`, one line for each pack that says something of it.
pub fn lines(topic: &str) -> Vec<String> {
    let kinds = kinds(topic);
    let of = |text: &str| {
        // kind and measure, and its limits in the order of the pack
        let mut all: Vec<(String, Vec<String>)> = vec![];
        for l in text.lines().filter_map(|l| l.strip_prefix("rule ")) {
            let l = l.split(" by \"").next().unwrap_or(l).trim();
            let mut words = l.splitn(3, ' ');
            let (Some(kind), Some(measure), Some(rest)) =
                (words.next(), words.next(), words.next())
            else {
                continue;
            };
            // fire and sound have pages of their own; under a roof it is the height that counts
            let other = ["fire", "sound", "sun", "lux", "way", "steps", "extract"]
                .contains(&measure)
                || topic == "roofs" && measure != "height";
            if !kinds.contains(&kind) || other {
                continue;
            }
            // of words that mean the same the first
            let rest = match rest.split_once(" for ") {
                Some((n, whom)) if kind == "room" && measure != "height" => {
                    let whom = whom.split(',').next().unwrap_or(whom);
                    format!("{n} {}", whom.trim_start_matches("one "))
                }
                _ => rest.to_string(),
            };
            let head = format!("{kind} {measure}");
            match all.iter_mut().find(|a| a.0 == head) {
                Some(a) => a.1.push(rest),
                None => all.push((head, vec![rest])),
            }
        }
        let parts: Vec<String> = all
            .iter()
            .map(|(h, r)| format!("{h} {}", r.join(", ")))
            .collect();
        parts.join("; ")
    };
    let all = PACKS.iter().map(|p| (p.name, of(p.text)));
    let all = all.filter(|(_, l)| !l.is_empty());
    all.map(|(name, l)| format!("`rules {name}` asks: {l}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_ends_with_what_the_packs_ask() {
        let all = lines("stairs").join("\n");
        assert!(
            all.contains("stair riser max 180, max 160 without lift"),
            "{all}"
        );
        assert!(all.contains("door width min 900"), "{all}");
        assert!(!all.contains("fire") && !all.contains("PAİY"), "{all}");
        let all = lines("homes").join("\n");
        assert!(
            all.contains("room area min 12 living, min 9 bedroom"),
            "{all}"
        );
        assert!(lines("light").is_empty());
        // short enough to be read
        for t in ["stairs", "homes", "cars", "lifts", "access", "roofs"] {
            let n: usize = lines(t).iter().map(String::len).sum();
            assert!(n < 1100, "{t}: {n}");
        }
    }
}
