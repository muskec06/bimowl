// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pictures: a PDF takes the data of a JPEG or of a PNG without alpha as they are.

/// The object of a picture, and its size in pixels.
pub struct Picture {
    pub object: Vec<u8>,
    pub size: (u32, u32),
}

fn long(b: &[u8], at: usize) -> Option<u32> {
    let v = b.get(at..at + 4)?;
    Some(u32::from_be_bytes([v[0], v[1], v[2], v[3]]))
}

fn short(b: &[u8], at: usize) -> Option<u32> {
    let v = b.get(at..at + 2)?;
    Some(u32::from(v[0]) << 8 | u32::from(v[1]))
}

fn object((w, h): (u32, u32), more: &str, data: &[u8]) -> Picture {
    let head = format!(
        "<</Type/XObject/Subtype/Image/Width {w}/Height {h}/BitsPerComponent 8{more}/Length {}>>\nstream\n",
        data.len()
    );
    let object = [head.as_bytes(), data, b"\nendstream"].concat();
    Picture {
        object,
        size: (w, h),
    }
}

/// `None` for anything else than an 8 bit picture without alpha.
pub fn picture(b: &[u8]) -> Option<Picture> {
    if b.starts_with(&[0xff, 0xd8]) {
        return jpeg(b);
    }
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return png(b);
    }
    None
}

fn jpeg(b: &[u8]) -> Option<Picture> {
    let mut at = 2;
    loop {
        if *b.get(at)? != 0xff {
            return None;
        }
        let mark = *b.get(at + 1)?;
        if mark == 0xff {
            at += 1;
            continue;
        }
        // the frame, but not the tables whose numbers lie between
        if matches!(mark, 0xc0..=0xc2) {
            let size = (short(b, at + 7)?, short(b, at + 5)?);
            let space = match (*b.get(at + 4)?, *b.get(at + 9)?) {
                (8, 1) => "Gray",
                (8, 3) => "RGB",
                _ => return None,
            };
            if size.0 == 0 || size.1 == 0 {
                return None;
            }
            let more = format!("/ColorSpace/Device{space}/Filter/DCTDecode");
            return Some(object(size, &more, b));
        }
        if matches!(mark, 0xc3 | 0xc5..=0xc7 | 0xc9..=0xcf | 0xd8..=0xda) {
            return None;
        }
        at += 2 + short(b, at + 2)? as usize;
    }
}

fn png(b: &[u8]) -> Option<Picture> {
    let size = (long(b, 16)?, long(b, 20)?);
    let (depth, colour, lines) = (*b.get(24)?, *b.get(25)?, *b.get(28)?);
    if depth != 8 || lines != 0 || size.0 == 0 || size.1 == 0 {
        return None;
    }
    let mut at = 8;
    let (mut data, mut table) = (Vec::new(), String::new());
    while let Some(n) = long(b, at) {
        let kind = b.get(at + 4..at + 8)?;
        let own = b.get(at + 8..(at + 8).checked_add(n as usize)?)?;
        match kind {
            b"IDAT" => data.extend_from_slice(own),
            b"PLTE" => table = own.iter().map(|v| format!("{v:02X}")).collect(),
            // some of it can be seen through
            b"tRNS" => return None,
            b"IEND" => break,
            _ => {}
        }
        at += 12 + n as usize;
    }
    let (space, parts) = match colour {
        0 => ("/DeviceGray".to_string(), 1),
        2 => ("/DeviceRGB".to_string(), 3),
        3 if !table.is_empty() => {
            let last = table.len() / 6 - 1;
            (format!("[/Indexed/DeviceRGB {last}<{table}>]"), 1)
        }
        _ => return None,
    };
    let more = format!(
        "/ColorSpace{space}/Filter/FlateDecode/DecodeParms<</Predictor 15/Colors {parts}/BitsPerComponent 8/Columns {}>>",
        size.0
    );
    Some(object(size, &more, &data))
}
