// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::deflate;

/// Unpacks what `deflate` makes: fixed codes only (RFC 1951, 3.2.6).
fn inflate(data: &[u8]) -> Vec<u8> {
    let mut at = 0;
    let mut bit = || {
        let b = data[at / 8] >> (at % 8) & 1;
        at += 1;
        u32::from(b)
    };
    assert_eq!([bit(), bit(), bit()], [1, 1, 0]);
    let mut out: Vec<u8> = Vec::new();
    loop {
        let mut c = (0..7).fold(0, |c, _| c << 1 | bit());
        let s = if c < 24 {
            256 + c
        } else {
            c = c << 1 | bit();
            match c {
                0x30..=0xBF => c - 0x30,
                0xC0..=0xC7 => c - 0xC0 + 280,
                _ => (c << 1 | bit()) - 0x190 + 144,
            }
        };
        match s {
            0..=255 => out.push(s as u8),
            256 => return out,
            _ => {
                let k = s as usize - 257;
                let mut more = |n: u32| (0..n).fold(0, |v, i| v | bit() << i);
                // lengths by the rule of the table
                let len = match k {
                    0..=7 => 3 + k,
                    28 => 258,
                    _ => {
                        let n = k as u32 / 4 - 1;
                        3 + ((4 + k % 4) << n) + more(n) as usize
                    }
                };
                let d = (0..5).fold(0, |c, _| c << 1 | more(1)) as usize;
                let back = match d {
                    0..=3 => 1 + d,
                    _ => {
                        let n = d as u32 / 2 - 1;
                        1 + ((2 + d % 2) << n) + more(n) as usize
                    }
                };
                for _ in 0..len {
                    out.push(out[out.len() - back]);
                }
            }
        }
    }
}

#[test]
fn what_is_packed_comes_out_again() {
    let mut mixed: Vec<u8> = Vec::new();
    let mut v = 7u32;
    for i in 0..60_000u32 {
        v = v.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        mixed.push(if i % 700 < 400 {
            (i % 97) as u8
        } else {
            (v >> 16) as u8
        });
    }
    let long = vec![9u8; 70_000];
    for data in [&b""[..], b"a", b"abcabcabcabcabc", &long, &mixed] {
        let packed = deflate(data);
        assert!(inflate(&packed) == data, "{} bytes", data.len());
    }
    assert!(deflate(&long).len() < 500 && deflate(&mixed).len() < mixed.len());
}
