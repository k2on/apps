//! The contrast rule every theme is held to, WCAG 2's ratio: each text
//! role on each ground at 4.5:1, each `on` pair at 4.5:1, each chart colour
//! and a control's edge at 3:1, and the player's text on its wash. A
//! theme's tests read [`failures`] over its tokens, in its own accent and in
//! the accents apps might give.

use crate::{Rgb, Role, Tokens};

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

/// Every pair under its ratio, said: none, for a legible theme.
pub fn failures(t: &Tokens) -> Vec<String> {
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
