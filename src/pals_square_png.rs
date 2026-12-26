//! PNG centre-square crop for a Pal's avatar (v1
//! `6b5042c` `pals/squarePng.ts`, ported case for
//! case): decode 8-bit, non-interlaced grayscale,
//! RGB, palette or RGBA PNGs, keep the centred
//! square (at most 512 a side, nearest-neighbour),
//! write it back as an RGBA PNG. Other images
//! (JPEG, WebP, 16-bit or interlaced PNG) return
//! `None` and are sent as they are, drawn cropped
//! to a circle by the daemon/UI.

use std::io::{Read, Write};

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

fn crc32(bytes: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, slot) in table.iter_mut().enumerate() {
        let mut c = u32::try_from(n).unwrap_or(0);
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    let mut c = 0xffff_ffffu32;
    for &byte in bytes {
        let index = usize::try_from((c ^ u32::from(byte)) & 0xff).unwrap_or(0);
        c = table[index] ^ (c >> 8);
    }
    c ^ 0xffff_ffff
}

fn chunk(kind: &[u8; 4], data: &[u8], out: &mut Vec<u8>) {
    let len = u32::try_from(data.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

fn paeth(a: i32, b: i32, c: i32) -> i32 {
    let p = a + b - c;
    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

/// The image's pixels as RGBA, or `None` for a PNG
/// this decoder does not read (v1 `decodePng`).
pub fn decode_png(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if bytes.len() < 8 || bytes[..8] != SIGNATURE {
        return None;
    }
    let (mut width, mut height, mut depth, mut color, mut interlace) =
        (0usize, 0usize, 0u8, -1i32, 0u8);
    let (mut palette, mut alpha): (Option<&[u8]>, Option<&[u8]>) = (None, None);
    let mut data: Vec<u8> = Vec::new();
    let mut offset = 8usize;
    while offset + 8 <= bytes.len() {
        let length = usize::try_from(u32::from_be_bytes(
            bytes[offset..offset + 4].try_into().ok()?,
        ))
        .ok()?;
        let kind = &bytes[offset + 4..offset + 8];
        let body = bytes.get(offset + 8..offset + 8 + length)?;
        match kind {
            b"IHDR" => {
                width =
                    usize::try_from(u32::from_be_bytes(body.get(0..4)?.try_into().ok()?)).ok()?;
                height =
                    usize::try_from(u32::from_be_bytes(body.get(4..8)?.try_into().ok()?)).ok()?;
                depth = *body.get(8)?;
                color = i32::from(*body.get(9)?);
                interlace = *body.get(12)?;
            }
            b"PLTE" => palette = Some(body),
            b"tRNS" => alpha = Some(body),
            b"IDAT" => data.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        offset += 12 + length;
    }
    let channels = match color {
        0 | 3 => 1usize,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => 0,
    };
    if width == 0
        || height == 0
        || depth != 8
        || interlace != 0
        || channels == 0
        || (color == 3 && palette.is_none())
    {
        return None;
    }
    if width.checked_mul(height)? > 40_000_000 {
        return None;
    }
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(&data[..])
        .read_to_end(&mut raw)
        .ok()?;
    let stride = width * channels;
    if raw.len() < (stride + 1) * height {
        return None;
    }
    let mut pixels = vec![0u8; stride * height];
    for y in 0..height {
        let filter = raw[y * (stride + 1)];
        let src = y * (stride + 1) + 1;
        let row = y * stride;
        for x in 0..stride {
            let value = i32::from(raw[src + x]);
            let left = if x >= channels {
                i32::from(pixels[row + x - channels])
            } else {
                0
            };
            let up = if y > 0 {
                i32::from(pixels[row - stride + x])
            } else {
                0
            };
            let corner = if y > 0 && x >= channels {
                i32::from(pixels[row - stride + x - channels])
            } else {
                0
            };
            let predicted = match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => (left + up) >> 1,
                4 => paeth(left, up, corner),
                _ => return None,
            };
            pixels[row + x] = u8::try_from((value + predicted) & 0xff).unwrap_or(0);
        }
    }
    let mut rgba = vec![0u8; width * height * 4];
    for i in 0..width * height {
        let (j, p) = (i * 4, i * channels);
        match color {
            0 => {
                rgba[j] = pixels[p];
                rgba[j + 1] = pixels[p];
                rgba[j + 2] = pixels[p];
                rgba[j + 3] = 255;
            }
            4 => {
                rgba[j] = pixels[p];
                rgba[j + 1] = pixels[p];
                rgba[j + 2] = pixels[p];
                rgba[j + 3] = pixels[p + 1];
            }
            2 => {
                rgba[j] = pixels[p];
                rgba[j + 1] = pixels[p + 1];
                rgba[j + 2] = pixels[p + 2];
                rgba[j + 3] = 255;
            }
            6 => rgba[j..j + 4].copy_from_slice(&pixels[p..p + 4]),
            _ => {
                let palette = palette?;
                let index = usize::from(pixels[p]);
                rgba[j] = palette.get(index * 3).copied().unwrap_or(0);
                rgba[j + 1] = palette.get(index * 3 + 1).copied().unwrap_or(0);
                rgba[j + 2] = palette.get(index * 3 + 2).copied().unwrap_or(0);
                rgba[j + 3] = alpha.and_then(|a| a.get(index).copied()).unwrap_or(255);
            }
        }
    }
    Some((width, height, rgba))
}

/// An RGBA PNG of `rgba` (`width` x `height`, v1
/// `encodePng`).
pub fn encode_png(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let stride = width * 4;
    let mut raw = vec![0u8; (stride + 1) * height];
    for y in 0..height {
        raw[y * (stride + 1) + 1..y * (stride + 1) + 1 + stride]
            .copy_from_slice(&rgba[y * stride..y * stride + stride]);
    }
    let mut compressed = Vec::new();
    let mut encoder =
        flate2::write::ZlibEncoder::new(&mut compressed, flate2::Compression::default());
    // In-memory sink: write/finish cannot fail; on
    // the impossible error return empty and the
    // caller keeps the picked bytes as-is.
    if encoder.write_all(&raw).is_err() || encoder.finish().is_err() {
        return Vec::new();
    }
    let mut head = [0u8; 13];
    head[0..4].copy_from_slice(&u32::try_from(width).unwrap_or(u32::MAX).to_be_bytes());
    head[4..8].copy_from_slice(&u32::try_from(height).unwrap_or(u32::MAX).to_be_bytes());
    head[8] = 8;
    head[9] = 6;
    let mut out = Vec::new();
    out.extend_from_slice(&SIGNATURE);
    chunk(b"IHDR", &head, &mut out);
    chunk(b"IDAT", &compressed, &mut out);
    chunk(b"IEND", &[], &mut out);
    out
}

/// The centred square of a PNG, at most `max`
/// pixels a side (nearest-neighbour). `None` when
/// the PNG can't be read here (v1 `squarePng`).
pub fn square_png(bytes: &[u8], max: usize) -> Option<Vec<u8>> {
    let (width, height, rgba) = decode_png(bytes)?;
    let side = width.min(height);
    let left = (width - side) / 2;
    let top = (height - side) / 2;
    let out = side.min(max);
    let mut cropped = vec![0u8; out * out * 4];
    for y in 0..out {
        let sy = top + (y * side) / out;
        for x in 0..out {
            let sx = left + (x * side) / out;
            let from = (sy * width + sx) * 4;
            cropped[(y * out + x) * 4..(y * out + x) * 4 + 4]
                .copy_from_slice(&rgba[from..from + 4]);
        }
    }
    Some(encode_png(out, out, &cropped))
}

#[cfg(test)]
mod tests {
    use super::{decode_png, encode_png, square_png};

    /// A `width` x `height` RGBA image whose pixel
    /// (x, y) is (x, y, 7, 255) (v1 test fixture).
    fn gradient(width: usize, height: usize) -> Vec<u8> {
        let mut rgba = vec![0u8; width * height * 4];
        for y in 0..height {
            for x in 0..width {
                let at = (y * width + x) * 4;
                rgba[at] = u8::try_from(x).expect("small");
                rgba[at + 1] = u8::try_from(y).expect("small");
                rgba[at + 2] = 7;
                rgba[at + 3] = 255;
            }
        }
        rgba
    }

    #[test]
    fn encoded_png_decodes_back_to_its_pixels() {
        let rgba = gradient(5, 3);
        let (width, height, decoded) = decode_png(&encode_png(5, 3, &rgba)).expect("decoded");
        assert_eq!((width, height), (5, 3));
        assert_eq!(decoded, rgba);
    }

    #[test]
    fn wide_png_keeps_its_centred_square() {
        let png = encode_png(6, 2, &gradient(6, 2));
        let (width, height, rgba) =
            decode_png(&square_png(&png, 512).expect("square")).expect("decoded");
        assert_eq!((width, height), (2, 2));
        // Columns 2 and 3 of the original.
        assert_eq!(&rgba[0..4], &[2, 0, 7, 255]);
        assert_eq!(&rgba[4..8], &[3, 0, 7, 255]);
    }

    #[test]
    fn large_square_scales_down_to_the_limit() {
        let png = encode_png(40, 40, &gradient(40, 40));
        let (width, _, rgba) = decode_png(&square_png(&png, 10).expect("square")).expect("decoded");
        assert_eq!(width, 10);
        assert_eq!(&rgba[4..8], &[4, 0, 7, 255]);
    }

    #[test]
    fn non_png_is_left_alone() {
        assert_eq!(
            square_png(&[0xff, 0xd8, 0xff, 0xe0, 0, 0, 0, 0, 0], 512),
            None
        );
    }
}
