//! `qr_picture`: a QR code's modules as a picture, a `data:` URL of a PNG
//! any toolkit's `image` draws: so the code is the `image` primitive on
//! every toolkit, not a drawing of each one's own.

/// How many pixels a module is, and the quiet zone a scanner needs, in
/// modules.
const MODULE: usize = 8;
const QUIET: usize = 4;

/// `size` modules a side, row by row from the top left, each dark or not, as
/// a black on white PNG with its quiet zone: `data:image/png;base64,…`.
pub fn qr_picture(size: usize, dark: &[bool]) -> String {
    let side = (size + 2 * QUIET) * MODULE;
    // One byte a pixel (greyscale), each row led by its filter byte (none).
    let mut raw = Vec::with_capacity((side + 1) * side);
    for y in 0..side {
        raw.push(0u8);
        for x in 0..side {
            let (mx, my) = ((x / MODULE).wrapping_sub(QUIET), (y / MODULE).wrapping_sub(QUIET));
            let on = mx < size && my < size && dark.get(my * size + mx).copied().unwrap_or(false);
            raw.push(if on { 0 } else { 255 });
        }
    }
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend((side as u32).to_be_bytes());
    ihdr.extend((side as u32).to_be_bytes());
    ihdr.extend([8, 0, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &ihdr);
    chunk(&mut png, b"IDAT", &zlib_stored(&raw));
    chunk(&mut png, b"IEND", &[]);
    format!("data:image/png;base64,{}", base64(&png))
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend((data.len() as u32).to_be_bytes());
    let mut crc_of = kind.to_vec();
    crc_of.extend_from_slice(data);
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    png.extend(crc32(&crc_of).to_be_bytes());
}

/// `data` in zlib's wrapping, deflated as stored blocks (no compression:
/// a code's picture is a few kilobytes either way).
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = data.chunks(65_535).collect();
    for (i, b) in blocks.iter().enumerate() {
        out.push(u8::from(i + 1 == blocks.len()));
        out.extend((b.len() as u16).to_le_bytes());
        out.extend((!(b.len() as u16)).to_le_bytes());
        out.extend_from_slice(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    out.extend(((b << 16) | a).to_be_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &x in data {
        c ^= u32::from(x);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            out.push(if i <= c.len() {
                A[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PNG a decoder reads: its signature, its size and the known CRC of an
    /// empty IEND.
    #[test]
    fn a_code_is_a_png() {
        let url = qr_picture(21, &vec![true; 21 * 21]);
        let png = url.strip_prefix("data:image/png;base64,").unwrap();
        assert!(png.starts_with("iVBORw0KGgo"), "{}", &png[..20]);
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
    }
}
