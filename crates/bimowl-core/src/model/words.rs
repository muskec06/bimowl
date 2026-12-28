// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Other words for pieces, rooms and materials (assets/words.txt).

const WORDS: &str = include_str!("../../../../assets/words.txt");

fn lines(group: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
    WORDS.lines().filter_map(move |l| {
        let mut f = l.splitn(3, " | ");
        (f.next() == Some(group)).then_some(())?;
        Some((f.next()?, f.next()?))
    })
}

fn has(all: &str, word: &str) -> bool {
    all.split(", ").any(|w| w == word)
}

/// What bimowl calls a `piece`, `room` or `material`; the word itself if the table lacks it.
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
    use crate::model::{PIECES, room_group};
    use std::collections::BTreeSet;

    #[test]
    fn every_word_leads_to_one_bimowl_knows() {
        for (group, known) in [
            (
                "piece",
                (|w| PIECES.iter().any(|p| p.0 == w)) as fn(&str) -> bool,
            ),
            ("room", |w| room_group(w).is_some()),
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
        assert!(part("oven").is_some_and(|h| h.contains("kitchen")));
    }
}
