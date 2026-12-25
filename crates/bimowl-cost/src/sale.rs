// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What homes are offered for: the `price home` lines of the price book (docs/PRICEBOOK.md).
//! An estimate from the owner's numbers, no valuation.

use crate::book::{glob, hundredths};
use crate::{Book, amount, mul_div};
use bimowl_core::diag::Diagnostic;

/// What a line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Say {
    /// Minor units for a m2 of gross area, or of net area.
    Gross(i64),
    Net(i64),
    /// Minor units for a m2 of balcony or terrace.
    Balcony(i64),
    /// Hundredths of a per cent more or less.
    More(i64),
    /// So much for each storey over the lowest one with homes.
    Storey(i64),
}

/// One `price home` line and the homes it is for.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub say: Say,
    pub kind: Option<String>,
    pub level: Option<String>,
    pub rooms: Option<String>,
    pub looks: Option<String>,
    pub file: String,
    pub line: u32,
}

/// A home as the price book sees it. Areas in thousandths of a m2.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Unit {
    pub name: String,
    pub kind: String,
    /// `2+1`.
    pub rooms: String,
    pub levels: Vec<String>,
    /// Storeys over the lowest one with homes.
    pub storey: i64,
    pub gross: i64,
    pub net: i64,
    pub balcony: i64,
    /// `s`, `sw`.
    pub looks: Vec<String>,
}

/// How the price of a home comes about.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    /// The area that counts, and minor units for a m2 of it.
    pub area: i64,
    pub rate: i64,
    pub balcony: i64,
    pub balcony_rate: i64,
    /// Hundredths of a per cent, all together.
    pub more: i64,
    /// Minor units.
    pub price: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sale {
    /// As the homes came; `None`: no line has a price for a m2 of it.
    pub offers: Vec<Option<Offer>>,
    pub total: i64,
}

impl Rule {
    fn fits(&self, u: &Unit) -> bool {
        let any = |pat: &Option<String>, v: &[String]| {
            pat.as_ref().is_none_or(|p| v.iter().any(|x| glob(p, x)))
        };
        any(&self.kind, std::slice::from_ref(&u.kind))
            && any(&self.rooms, std::slice::from_ref(&u.rooms))
            && any(&self.level, &u.levels)
            && any(&self.looks, &u.looks)
    }
}

/// `price home …` without its first two words. `Err`: which word, and what is wrong with it.
pub(crate) fn rule(w: &[&str], file: &str, line: u32) -> Result<Rule, (usize, String)> {
    let first = w.first().copied().unwrap_or("");
    let (say, mut i) = match first.strip_suffix('%') {
        Some(v) => {
            let sign = if v.starts_with('-') { -1 } else { 1 };
            let v = v.strip_prefix(['+', '-']).and_then(hundredths);
            let Some(v) = v else {
                return Err((0, format!("{first} is not more or less, as +2% or -1.5%")));
            };
            match w.get(1) {
                Some(&"storey") => (Say::Storey(sign * v), 2),
                _ => (Say::More(sign * v), 1),
            }
        }
        None => {
            let Some(v) = hundredths(first) else {
                return Err((
                    0,
                    format!("\"{first}\" is no price of a m2 and no per cent"),
                ));
            };
            let say = match w.get(1) {
                Some(&"gross") => Say::Gross(v),
                Some(&"net") => Say::Net(v),
                Some(&"balcony") => Say::Balcony(v),
                _ => return Err((1, "a price is for a m2 gross, net or balcony".into())),
            };
            (say, 2)
        }
    };
    let mut r = Rule {
        say,
        kind: None,
        level: None,
        rooms: None,
        looks: None,
        file: file.into(),
        line,
    };
    while let Some(key) = w.get(i) {
        let to = match *key {
            "type" => &mut r.kind,
            "level" => &mut r.level,
            "rooms" => &mut r.rooms,
            "looks" => &mut r.looks,
            _ => return Err((i, format!("unknown clause \"{key}\""))),
        };
        let Some(v) = w.get(i + 1) else {
            return Err((i + 1, format!("{key} needs a value")));
        };
        *to = Some(v.to_string());
        i += 2;
    }
    Ok(r)
}

/// The price of every home. Of the lines for a m2 the last that fits a home counts; all that say
/// more or less add up.
pub fn sale(book: &Book, units: &[Unit]) -> (Sale, Vec<Diagnostic>) {
    let mut out = Sale::default();
    let mut used = vec![false; book.sales.len()];
    for u in units {
        let (mut base, mut open, mut more) = (None, 0, 0);
        for (r, used) in book.sales.iter().zip(&mut used).filter(|x| x.0.fits(u)) {
            *used = true;
            match r.say {
                Say::Gross(v) => base = Some((u.gross, v)),
                Say::Net(v) => base = Some((u.net, v)),
                Say::Balcony(v) => open = v,
                Say::More(v) => more += v,
                Say::Storey(v) => more += v * u.storey,
            }
        }
        let offer = base.map(|(area, rate)| {
            let plain = amount(area, rate) + amount(u.balcony, open);
            let price = mul_div(plain, 10_000 + more, 10_000);
            let price = match book.round {
                Some(to) => mul_div(price, 1, to) * to,
                None => price,
            };
            Offer {
                area,
                rate,
                balcony: u.balcony,
                balcony_rate: open,
                more,
                price,
            }
        });
        out.total += offer.as_ref().map_or(0, |o| o.price);
        out.offers.push(offer);
    }
    let mut diags = Vec::new();
    let bare = units.iter().zip(&out.offers).filter(|x| x.1.is_none());
    let bare: Vec<&str> = bare.map(|x| x.0.name.as_str()).collect();
    if let (Some(first), false) = (bare.first(), book.sales.is_empty()) {
        let msg = match bare.len() {
            1 => format!("home {first} has no price"),
            n => format!("{n} homes have no price, {first} the first"),
        };
        diags.push(
            Diagnostic::warning(&book.file, 1, 1, "W0204", msg)
                .with_hint("price home 60000 gross [type A]"),
        );
    }
    for (r, _) in book.sales.iter().zip(used).filter(|x| !x.1) {
        let msg = "this line fits no home".to_string();
        diags.push(Diagnostic::warning(&r.file, r.line, 1, "W0205", msg));
    }
    (out, diags)
}
