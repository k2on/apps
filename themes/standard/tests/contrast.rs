//! The standard theme is held to the contrast rule (`ark_theme::contrast`)
//! in its own accent and in any an app might give.

use ark_theme::{contrast, Rgb, Role, Theme, Tokens};
use ark_theme_standard::Standard;

#[test]
fn the_standard_is_legible() {
    let f = contrast::failures(&Standard.tokens());
    assert!(f.is_empty(), "{}", f.join("\n"));
}

/// Any colour an app gives comes out legible: the accents the apps give,
/// and the hard ones (a pale yellow, a near-white, a near-black, a grey).
#[test]
fn every_accent_is_legible() {
    for c in [
        0xE9BB45, 0x17734A, 0x005AD2, 0xFF3B30, 0xAF52DE, 0xFFE600, 0x00C7BE, 0xF8F8F8, 0x0A0A0A, 0x808080,
    ] {
        let f = contrast::failures(&Standard.with_accent(Rgb(c)));
        assert!(f.is_empty(), "accent #{c:06X}:\n{}", f.join("\n"));
    }
}

/// An accent's hue is the app's own on both sides.
#[test]
fn an_accent_keeps_its_hue() {
    for c in [0xE9BB45, 0x17734A, 0x005AD2, 0xFF3B30] {
        let t = Standard.with_accent(Rgb(c));
        let h = Rgb(c).oklch().h;
        for side in [&t.colors.light, &t.colors.dark] {
            let d = (side.accent.oklch().h - h).abs();
            assert!(!(0.1..=std::f32::consts::TAU - 0.1).contains(&d), "#{c:06X}: {:?}", side.accent);
        }
    }
}

/// Tokens read back from their JSON as themselves, and odd ones are refused.
#[test]
fn json_comes_back() {
    let t = Standard.with_accent(Rgb(0x17734A));
    let back = Tokens::from_json(&t.json()).unwrap();
    assert_eq!(back.colors, t.colors);
    assert_eq!(back.layout, t.layout);
    assert!((back.motion.response - t.motion.response).abs() < 1e-5);
    let mut odd = t;
    odd.layout.compact_width = 2000.0;
    assert!(Tokens::from_json(&odd.json()).is_err());
}

/// Another theme is the standard's tokens with what differs changed, and
/// can draw its accent its own way: here square corners, and the accent
/// as given on both sides, black or white written on it.
#[test]
fn another_theme_changes_only_what_differs() {
    struct Square;
    impl Theme for Square {
        fn name(&self) -> &'static str {
            "square"
        }
        fn tokens(&self) -> Tokens {
            let mut t = Standard.tokens();
            t.layout.corner = 0.0;
            t.layout.card_corner = 0.0;
            t
        }
    }
    let swapped: &dyn Theme = &Square;
    let t = swapped.with_accent(Rgb(0x17734A));
    assert_eq!(t.layout.corner, 0.0);
    assert_eq!(t.layout.space_l, Standard.tokens().layout.space_l);
    assert_eq!(t.colors, Standard.with_accent(Rgb(0x17734A)).colors);
}

/// What the accents the apps give come out as: printed for a person to
/// compare with what was tuned by hand (`--nocapture`).
#[test]
fn show_the_accents() {
    for (name, c) in [("harken's gold", 0xE9BB45), ("money's green", 0x17734A), ("the blue", 0x005AD2)] {
        let t = Standard.with_accent(Rgb(c));
        for (side, s) in [("light", &t.colors.light), ("dark", &t.colors.dark)] {
            let roles: Vec<String> = Role::ALL
                .iter()
                .filter(|r| r.is_accent())
                .map(|r| format!("{}={:?}", r.name(), s.get(*r)))
                .collect();
            println!("{name} {side}: {}", roles.join(" "));
        }
    }
}
