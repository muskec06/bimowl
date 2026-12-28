// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Other words for pieces, rooms and materials (assets/words.txt).

use std::sync::LazyLock;

const WORDS: &str = include_str!("../../../../assets/words.txt");

type Row = [&'static str; 3];

/// The rows of a group; the table is cut up once, layouts ask very often.
fn lines(group: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
    static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
        let row = |l: &'static str| {
            let mut f = l.splitn(3, " | ");
            Some([f.next()?, f.next()?, f.next()?])
        };
        WORDS.lines().filter_map(row).collect()
    });
    let of = ROWS.iter().filter(move |r| r[0] == group);
    of.map(|r| (r[1], r[2]))
}

fn has(all: &str, word: &str) -> bool {
    all.contains(word) && all.split(", ").any(|w| w == word)
}

/// What bimowl calls a `piece`, `room`, `point` or `material`; the word itself if the table lacks it.
pub fn usual<'a>(group: &str, word: &'a str) -> &'a str {
    let hit = lines(group).find(|(_, others)| has(others, word));
    hit.map_or(word, |h| h.0)
}

/// What to write for a thing that is no piece of its own.
pub fn part(word: &str) -> Option<&'static str> {
    lines("part").find(|(w, _)| has(w, word)).map(|x| x.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{PIECES, POINTS, room_group};
    use std::collections::BTreeSet;

    #[test]
    fn every_word_leads_to_one_bimowl_knows() {
        for (group, known) in [
            (
                "piece",
                (|w| PIECES.iter().any(|p| p.0 == w)) as fn(&str) -> bool,
            ),
            ("room", |w| room_group(w).is_some()),
            ("point", |w| POINTS.contains(&w)),
            ("material", |_| true),
        ] {
            let mut seen = BTreeSet::new();
            for (to, others) in lines(group) {
                assert!(known(to), "{to}");
                for w in others.split(", ") {
                    assert!(group == "material" || !known(w), "{w} is a word already");
                    assert!(seen.insert(w), "{w} twice");
                }
            }
            assert!(seen.len() > 5);
        }
        assert_eq!(usual("piece", "washing-machine"), "washer");
        assert_eq!(usual("piece", "ufo"), "ufo");
        assert_eq!(usual("point", "fused"), "power");
        assert!(part("oven").is_some_and(|h| h.contains("kitchen")));
    }
}
