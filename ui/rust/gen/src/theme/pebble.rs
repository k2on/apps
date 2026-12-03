//! The watch's tokens: ui/pebble/host/rust/src/tokens.rs, what a
//! generated screen is laid out and drawn by, in pixels and `GColor8`
//! bytes. The colours are the dark side's, each the one of the Time 2's 64
//! that looks nearest on its display.

use ark_theme::{Rgb, Role, Value};

use super::{screaming, Set, HEADER};

/// What each of the Time 2's 64 colours (two bits a channel) looks like on
/// its display, as the SDK's screenshots show it (pebble-tool's colour
/// correction): a colour is chosen by what it looks like, not its numbers.
const SHOWN: [([u8; 3], Rgb); 64] = [
    ([0, 0, 0], Rgb(0x000000)),
    ([0, 0, 1], Rgb(0x001E41)),
    ([0, 0, 2], Rgb(0x004387)),
    ([0, 0, 3], Rgb(0x0068CA)),
    ([0, 1, 0], Rgb(0x2B4A2C)),
    ([0, 1, 1], Rgb(0x27514F)),
    ([0, 1, 2], Rgb(0x16638D)),
    ([0, 1, 3], Rgb(0x007DCE)),
    ([0, 2, 0], Rgb(0x5E9860)),
    ([0, 2, 1], Rgb(0x5C9B72)),
    ([0, 2, 2], Rgb(0x57A5A2)),
    ([0, 2, 3], Rgb(0x4CB4DB)),
    ([0, 3, 0], Rgb(0x8EE391)),
    ([0, 3, 1], Rgb(0x8EE69E)),
    ([0, 3, 2], Rgb(0x8AEBC0)),
    ([0, 3, 3], Rgb(0x84F5F1)),
    ([1, 0, 0], Rgb(0x4A161B)),
    ([1, 0, 1], Rgb(0x482748)),
    ([1, 0, 2], Rgb(0x40488A)),
    ([1, 0, 3], Rgb(0x2F6BCC)),
    ([1, 1, 0], Rgb(0x564E36)),
    ([1, 1, 1], Rgb(0x545454)),
    ([1, 1, 2], Rgb(0x4F6790)),
    ([1, 1, 3], Rgb(0x4180D0)),
    ([1, 2, 0], Rgb(0x759A64)),
    ([1, 2, 1], Rgb(0x759D76)),
    ([1, 2, 2], Rgb(0x71A6A4)),
    ([1, 2, 3], Rgb(0x69B5DD)),
    ([1, 3, 0], Rgb(0x9EE594)),
    ([1, 3, 1], Rgb(0x9DE7A0)),
    ([1, 3, 2], Rgb(0x9BECC2)),
    ([1, 3, 3], Rgb(0x95F6F2)),
    ([2, 0, 0], Rgb(0x99353F)),
    ([2, 0, 1], Rgb(0x983E5A)),
    ([2, 0, 2], Rgb(0x955694)),
    ([2, 0, 3], Rgb(0x8F74D2)),
    ([2, 1, 0], Rgb(0x9D5B4D)),
    ([2, 1, 1], Rgb(0x9D6064)),
    ([2, 1, 2], Rgb(0x9A7099)),
    ([2, 1, 3], Rgb(0x9587D5)),
    ([2, 2, 0], Rgb(0xAFA072)),
    ([2, 2, 1], Rgb(0xAEA382)),
    ([2, 2, 2], Rgb(0xABABAB)),
    ([2, 2, 3], Rgb(0xA7BAE2)),
    ([2, 3, 0], Rgb(0xC9E89D)),
    ([2, 3, 1], Rgb(0xC9EAA7)),
    ([2, 3, 2], Rgb(0xC7F0C8)),
    ([2, 3, 3], Rgb(0xC3F9F7)),
    ([3, 0, 0], Rgb(0xE35462)),
    ([3, 0, 1], Rgb(0xE25874)),
    ([3, 0, 2], Rgb(0xE16AA3)),
    ([3, 0, 3], Rgb(0xDE83DC)),
    ([3, 1, 0], Rgb(0xE66E6B)),
    ([3, 1, 1], Rgb(0xE6727C)),
    ([3, 1, 2], Rgb(0xE37FA7)),
    ([3, 1, 3], Rgb(0xE194DF)),
    ([3, 2, 0], Rgb(0xF1AA86)),
    ([3, 2, 1], Rgb(0xF1AD93)),
    ([3, 2, 2], Rgb(0xEFB5B8)),
    ([3, 2, 3], Rgb(0xECC3EB)),
    ([3, 3, 0], Rgb(0xFFEEAB)),
    ([3, 3, 1], Rgb(0xFFF1B5)),
    ([3, 3, 2], Rgb(0xFFF6D3)),
    ([3, 3, 3], Rgb(0xFFFFFF)),
];

/// A colour as CIE L*a*b* (D65): a space in which distance is what an eye
/// sees as difference.
fn lab(c: Rgb) -> [f64; 3] {
    let lin = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b] = c.channels().map(lin);
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let d: f64 = 6.0 / 29.0;
    let f = |t: f64| if t > d.powi(3) { t.cbrt() } else { t / (3.0 * d * d) + 4.0 / 29.0 };
    [116.0 * f(y) - 16.0, 500.0 * (f(x) - f(y)), 200.0 * (f(y) - f(z))]
}

/// The one of the Time 2's 64 colours that looks nearest `c` on its display
/// (by L*a*b*, of what the display shows: rounding each channel alone makes
/// harken's gold a peach there), as PebbleOS's `GColor8` byte: opaque, then
/// red, green, blue.
pub fn gcolor(c: Rgb) -> u8 {
    let want = lab(c);
    let dist = |s: Rgb| lab(s).iter().zip(want).map(|(p, q)| (p - q).powi(2)).sum::<f64>();
    let ([r, g, b], _) = SHOWN.iter().min_by(|a, b| dist(a.1).total_cmp(&dist(b.1))).expect("64 colours");
    0xC0 | r << 4 | g << 2 | b
}

/// The type styles, as ark_app::view::TextStyle has them, and whether each is bold.
const TYPE: [(&str, bool); 8] = [
    ("large_title", true),
    ("title", true),
    ("headline", true),
    ("body", false),
    ("subheadline", false),
    ("footnote", false),
    ("caption", false),
    ("figure", true),
];

/// The sizes Pebble's system face, Gothic, comes in.
const GOTHIC: [u32; 5] = [9, 14, 18, 24, 28];

pub fn tokens(set: &Set) -> String {
    let p = set.base.pebble;
    let mut out = vec![
        format!("//! {HEADER}"),
        "//!".into(),
        "//! Pebble's tokens (the theme's `pebble`, ui/docs/pebble.md): what a".into(),
        "//! generated screen is laid out and drawn by, in pixels and `GColor8` bytes. The colours".into(),
        "//! are the dark side's, each the one of the Time 2's 64 that looks nearest on its display.".into(),
        String::new(),
        "use crate::ui::Font;".into(),
        String::new(),
    ];
    for f in p.fields().into_iter().filter(|f| !f.name.starts_with("type_")) {
        let v = match f.value {
            Value::F32(v) => v,
            Value::U64(v) => v as f32,
        };
        let name = screaming(f.name);
        out.push(format!("/// {}", f.sentence()));
        match f.name {
            "line_height" => out.push(format!("pub const {name}: f32 = {v:?};")),
            "glyph_stroke" => out.push(format!("pub const {name}: i16 = {};", (super::wide(v) * 8.0).round_ties_even() as i64)),
            _ => {
                assert!(v.fract() == 0.0, "the watch's {} is a whole number of pixels, not {v}", f.name);
                out.push(format!("pub const {name}: i16 = {};", v as i64));
            }
        }
    }
    let size = |k: &str| {
        let f = p.fields().into_iter().find(|f| f.name == format!("type_{k}")).expect("a type size");
        let v = f.value.f32();
        assert!(
            GOTHIC.contains(&(v as u32)) && v.fract() == 0.0,
            "type_{k} is {v}: Gothic comes in {GOTHIC:?}"
        );
        v
    };
    for (k, bold) in TYPE {
        let s = size(k);
        let line = (super::wide(s) * super::wide(p.line_height)).round_ties_even() as i64;
        let name = screaming(k);
        let size = s as i64;
        out.push(format!(
            "/// The {} style: Gothic {size}{}.",
            k.replace('_', " "),
            if bold { ", bold" } else { "" }
        ));
        out.push(format!("pub const FONT_{name}: Font = Font {{ size: {size}, bold: {bold} }};"));
        out.push("/// A line of it: its frame's height.".into());
        out.push(format!("pub const LINE_{name}: i16 = {line};"));
        out.push("/// A glyph set in it: a side of its size.".into());
        out.push(format!("pub const SIDE_{name}: i16 = {size};"));
    }
    out.push("/// A list's section heading: the caption's size, bold.".into());
    out.push(format!(
        "pub const FONT_HEADER: Font = Font {{ size: {}, bold: true }};",
        size("caption") as i64
    ));
    let dark = &set.base.colors.dark;
    for r in Role::ALL.iter().filter(|r| !r.is_accent()) {
        out.push(format!("/// {}", r.doc()));
        out.push(format!("pub const {}: u8 = {:#04x};", screaming(r.name()), gcolor(dark.get(*r))));
    }
    for (a, t) in &set.accents {
        for r in Role::ALL.iter().filter(|r| r.is_accent()) {
            let doc = r.doc();
            let mut cs = doc.chars();
            let first = cs.next().map(|c| c.to_lowercase().collect::<String>()).unwrap_or_default();
            out.push(format!("/// {}'s {first}{}", capitalize(a), cs.as_str()));
            out.push(format!(
                "pub const {}_{}: u8 = {:#04x};",
                screaming(a),
                screaming(r.name()),
                gcolor(t.colors.dark.get(*r))
            ));
        }
    }
    out.join("\n") + "\n"
}

fn capitalize(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map(|c| c.to_uppercase().collect::<String>() + cs.as_str()).unwrap_or_default()
}
