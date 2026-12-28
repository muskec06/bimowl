// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! DEFLATE (RFC 1951) with the fixed codes: what a browser unpacks with `DecompressionStream`.
//! Same bytes in, same bytes out.

const WINDOW: usize = 32768;
const LONGEST: usize = 258;
/// Places with the same three bytes that are tried.
const TRIES: usize = 48;

/// First length and extra bits of the codes 257 to 285.
const LENGTHS: [(usize, u32); 29] = [
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 0),
    (11, 1),
    (13, 1),
    (15, 1),
    (17, 1),
    (19, 2),
    (23, 2),
    (27, 2),
    (31, 2),
    (35, 3),
    (43, 3),
    (51, 3),
    (59, 3),
    (67, 4),
    (83, 4),
    (99, 4),
    (115, 4),
    (131, 5),
    (163, 5),
    (195, 5),
    (227, 5),
    (258, 0),
];

struct Bits {
    out: Vec<u8>,
    held: u64,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.held |= u64::from(v) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.n -= 8;
        }
    }

    /// A code of the table goes with its highest bit first.
    fn code(&mut self, v: u32, n: u32) {
        self.put(v.reverse_bits() >> (32 - n), n);
    }

    fn symbol(&mut self, s: u32) {
        match s {
            0..=143 => self.code(0x30 + s, 8),
            144..=255 => self.code(0x190 + s - 144, 9),
            256..=279 => self.code(s - 256, 7),
            _ => self.code(0xC0 + s - 280, 8),
        }
    }

    fn copy(&mut self, len: usize, back: usize) {
        let k = LENGTHS.iter().rposition(|l| l.0 <= len).unwrap_or(0);
        self.symbol(257 + k as u32);
        self.put((len - LENGTHS[k].0) as u32, LENGTHS[k].1);
        // two codes for each doubling of the distance
        let d = back as u32 - 1;
        let (code, more) = match d {
            0..=3 => (d, 0),
            _ => {
                let high = 31 - d.leading_zeros();
                (2 * high + (d >> (high - 1) & 1), high - 1)
            }
        };
        self.code(code, 5);
        self.put(d & ((1 << more) - 1), more);
    }
}

/// How long two places read the same, `most` at most.
fn alike(data: &[u8], a: usize, b: usize, most: usize) -> usize {
    let (x, y) = (&data[a..a + most], &data[b..b + most]);
    let mut n = 0;
    for (p, q) in x.as_chunks::<8>().0.iter().zip(y.as_chunks::<8>().0) {
        let differ = u64::from_le_bytes(*p) ^ u64::from_le_bytes(*q);
        if differ != 0 {
            return n + differ.trailing_zeros() as usize / 8;
        }
        n += 8;
    }
    let rest = x[n..].iter().zip(&y[n..]);
    n + rest.take_while(|(p, q)| p == q).count()
}

pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut b = Bits {
        out: Vec::new(),
        held: 0,
        n: 0,
    };
    b.put(0b011, 3); // the last block, fixed codes
    let hash = |i: usize| {
        let v = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], 0]);
        (v.wrapping_mul(0x9E37_79B1) >> 16) as usize
    };
    const NONE: usize = usize::MAX;
    // the place before each with the same hash, as far back as one may go
    let (mut head, mut before) = (vec![NONE; 1 << 16], vec![NONE; WINDOW]);
    let mut i = 0;
    while i < data.len() {
        let (mut len, mut back) = (0, 0);
        if i + 3 <= data.len() {
            let most = LONGEST.min(data.len() - i);
            let mut at = head[hash(i)];
            for _ in 0..TRIES {
                if at == NONE || i - at > WINDOW {
                    break;
                }
                // one that is longer must go on where the best ended
                let same = match len > 0 && data[at + len] != data[i + len] {
                    true => 0,
                    false => alike(data, at, i, most),
                };
                if same > len {
                    (len, back) = (same, i - at);
                    if same == most {
                        break;
                    }
                }
                let next = before[at % WINDOW];
                // the ring has a newer place there: the end
                if next != NONE && next >= at {
                    break;
                }
                at = next;
            }
        }
        let step = match len {
            0..=2 => {
                b.symbol(u32::from(data[i]));
                1
            }
            _ => {
                b.copy(len, back);
                len
            }
        };
        let last = (i + step).min(data.len().saturating_sub(2));
        for j in i..last {
            before[j % WINDOW] = std::mem::replace(&mut head[hash(j)], j);
        }
        i += step;
    }
    b.symbol(256);
    b.put(0, 7);
    b.out
}
