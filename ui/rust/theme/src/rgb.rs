//! A colour: its hex, WCAG 2's contrast between two, one laid over another,
//! and OKLCH (lightness, chroma, hue), what an accent is worked out in.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A colour in sRGB, `0xRRGGBB`. Written and read as `"#RRGGBB"`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb(pub u32);

impl Rgb {
    pub const WHITE: Rgb = Rgb(0xFFFFFF);
    pub const BLACK: Rgb = Rgb(0x000000);

    /// Its red, green and blue, 0 to 255.
    pub const fn channels(self) -> [u8; 3] {
        [(self.0 >> 16) as u8, (self.0 >> 8) as u8, self.0 as u8]
    }

    pub const fn from_channels([r, g, b]: [u8; 3]) -> Rgb {
        Rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32)
    }

    /// Its red, green and blue, 0 to 1.
    pub fn unit(self) -> [f32; 3] {
        self.channels().map(|c| c as f32 / 255.0)
    }

    /// `#RRGGBB`.
    pub fn hex(self) -> String {
        format!("#{:06X}", self.0)
    }

    /// From `#RRGGBB` (or `RRGGBB`).
    pub fn parse(hex: &str) -> Option<Rgb> {
        let h = hex.strip_prefix('#').unwrap_or(hex);
        (h.len() == 6).then(|| u32::from_str_radix(h, 16).ok()).flatten().map(Rgb)
    }

    /// Relative luminance, as WCAG 2 has it.
    pub fn luminance(self) -> f32 {
        let [r, g, b] = self.unit().map(to_linear);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// WCAG 2's contrast ratio with another: 1 to 21.
    pub fn contrast(self, other: Rgb) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// This laid over `under` at `alpha`.
    pub fn over(self, under: Rgb, alpha: f32) -> Rgb {
        let (t, u) = (self.channels(), under.channels());
        Rgb::from_channels([0, 1, 2].map(|i| (alpha * t[i] as f32 + (1.0 - alpha) * u[i] as f32).round() as u8))
    }

    /// Its lightness (0 to 1), chroma and hue (radians), in OKLCH.
    pub fn oklch(self) -> Oklch {
        let [r, g, b] = self.unit().map(to_linear);
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let lab_l = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
        let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
        let bb = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
        Oklch {
            l: lab_l,
            c: a.hypot(bb),
            h: bb.atan2(a),
        }
    }
}

/// A colour in OKLCH: lightness 0 to 1, chroma, hue in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}

impl Oklch {
    /// The sRGB colour, its chroma cut until it is one sRGB can show.
    pub fn rgb(self) -> Rgb {
        let mut c = self.c;
        loop {
            if let Some(rgb) = (Oklch { c, ..self }).exact() {
                return rgb;
            }
            c *= 0.97;
            if c < 1e-4 {
                return (Oklch { c: 0.0, ..self })
                    .exact()
                    .unwrap_or(if self.l > 0.5 { Rgb::WHITE } else { Rgb::BLACK });
            }
        }
    }

    fn exact(self) -> Option<Rgb> {
        let (a, b) = (self.c * self.h.cos(), self.c * self.h.sin());
        let l = (self.l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m = (self.l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s = (self.l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        let rgb = [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ];
        rgb.iter()
            .all(|c| (-1e-4..=1.0001).contains(c))
            .then(|| Rgb::from_channels(rgb.map(|c| (to_gamma(c.clamp(0.0, 1.0)) * 255.0).round() as u8)))
    }
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_gamma(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

impl std::fmt::Debug for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.hex())
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.hex())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Rgb, D::Error> {
        let s = String::deserialize(d)?;
        Rgb::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("{s} is not #RRGGBB")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklch_comes_back() {
        for c in [0x17734A, 0xE9BB45, 0x005AD2, 0xFFFFFF, 0x1C1C1C, 0xBA9F77] {
            let back = Rgb(c).oklch().rgb().channels();
            for (a, b) in back.iter().zip(Rgb(c).channels()) {
                assert!(a.abs_diff(b) <= 1, "{:06X} came back {:?}", c, back);
            }
        }
    }

    #[test]
    fn contrast_is_wcag() {
        assert!((Rgb::WHITE.contrast(Rgb::BLACK) - 21.0).abs() < 0.01);
        assert_eq!(Rgb::parse("#17734a"), Some(Rgb(0x17734A)));
    }
}
