//! The contrast rule, WCAG 2's ratio: every text colour legible on every
//! ground it is drawn on, in the default theme and in any accent an app
//! might give. Each text role on each ground at 4.5:1, each `on` pair at
//! 4.5:1, each chart colour and a control's edge at 3:1.

use ark_theme::{Rgb, Role, Theme};

const GROUNDS: [Role; 8] = [
    Role::Background,
    Role::Surface,
    Role::ContainerLowest,
    Role::ContainerLow,
    Role::Container,
    Role::ContainerHigh,
    Role::ContainerHighest,
    Role::Glass,
];
const TEXT: [Role; 7] = [
    Role::Ink,
    Role::Quiet,
    Role::Accent,
    Role::AccentText,
    Role::Error,
    Role::Caution,
    Role::Positive,
];
/// Read on the player's wash: the title, its album, the accent of what plays.
const ON_WASH: [Role; 3] = [Role::Ink, Role::Quiet, Role::AccentText];
const ON: [(Role, Role); 9] = [
    (Role::OnAccent, Role::Accent),
    (Role::OnAccentContainer, Role::AccentContainer),
    (Role::AccentText, Role::AccentContainer),
    (Role::OnError, Role::Error),
    (Role::OnErrorContainer, Role::ErrorContainer),
    (Role::OnCaution, Role::Caution),
    (Role::OnCautionContainer, Role::CautionContainer),
    (Role::InverseInk, Role::InverseSurface),
    (Role::Quiet, Role::AccentContainer),
];
const LARGE: [(Role, Role); 2] = [(Role::Outline, Role::Background), (Role::Outline, Role::Container)];

/// Every pair under its ratio, said.
fn failures(t: &Theme) -> Vec<String> {
    let mut out = vec![];
    for dark in [false, true] {
        let s = t.colors.side(dark);
        let side = if dark { "dark" } else { "light" };
        let mut need = |what: String, fg: Rgb, bg: Rgb, floor: f32| {
            let r = fg.contrast(bg);
            if r < floor {
                out.push(format!("{side} {what}: {fg:?} on {bg:?} is {r:.2}:1, needs {floor}:1"));
            }
        };
        for fg in TEXT {
            for bg in GROUNDS {
                need(format!("{} on {}", fg.name(), bg.name()), s.get(fg), s.get(bg), 4.5);
            }
        }
        let wash = t.wash.over(s, dark);
        for fg in ON_WASH {
            need(format!("{} on the wash", fg.name()), s.get(fg), wash, 4.5);
        }
        for (fg, bg) in ON {
            need(format!("{} on {}", fg.name(), bg.name()), s.get(fg), s.get(bg), 4.5);
        }
        for (fg, bg) in LARGE {
            need(format!("{} on {}", fg.name(), bg.name()), s.get(fg), s.get(bg), 3.0);
        }
        for (i, c) in t.chart(dark).iter().enumerate() {
            for bg in GROUNDS {
                need(format!("chart {i} on {}", bg.name()), *c, s.get(bg), 3.0);
            }
        }
    }
    out
}

#[test]
fn the_default_is_legible() {
    let f = failures(&Theme::default());
    assert!(f.is_empty(), "{}", f.join("\n"));
}

/// Any colour an app gives comes out legible: the accents the apps give,
/// and the hard ones (a pale yellow, a near-white, a near-black, a grey).
#[test]
fn every_accent_is_legible() {
    for c in [
        0xE9BB45, 0x17734A, 0x005AD2, 0xFF3B30, 0xAF52DE, 0xFFE600, 0x00C7BE, 0xF8F8F8, 0x0A0A0A, 0x808080,
    ] {
        let f = failures(&Theme::default().accent(Rgb(c)));
        assert!(f.is_empty(), "accent #{c:06X}:\n{}", f.join("\n"));
    }
}

/// An accent's hue is the app's own on both sides.
#[test]
fn an_accent_keeps_its_hue() {
    for c in [0xE9BB45, 0x17734A, 0x005AD2, 0xFF3B30] {
        let t = Theme::default().accent(Rgb(c));
        let h = Rgb(c).oklch().h;
        for side in [&t.colors.light, &t.colors.dark] {
            let d = (side.accent.oklch().h - h).abs();
            assert!(!(0.1..=std::f32::consts::TAU - 0.1).contains(&d), "#{c:06X}: {:?}", side.accent);
        }
    }
}

/// A theme reads back from its JSON as itself.
#[test]
fn json_comes_back() {
    let t = Theme::default().accent(Rgb(0x17734A));
    let back = Theme::from_json(&t.json()).unwrap();
    assert_eq!(back.colors, t.colors);
    assert_eq!(back.layout, t.layout);
    assert!((back.motion.response - t.motion.response).abs() < 1e-5);
    let mut odd = t;
    odd.layout.compact_width = 2000.0;
    assert!(Theme::from_json(&odd.json()).is_err());
}

/// What the accents the apps give come out as, beside what was tuned by
/// hand before: printed for a person to compare (`--nocapture`).
#[test]
fn show_the_accents() {
    for (name, c) in [("harken's gold", 0xE9BB45), ("money's green", 0x17734A), ("the blue", 0x005AD2)] {
        let t = Theme::default().accent(Rgb(c));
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
