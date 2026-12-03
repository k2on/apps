//! The default theme's colours: a white page and a charcoal one, greys that
//! are grey (no tint, so the one colour on a screen is the app's accent),
//! the signals every app shares, and the system blue as the accent until an
//! app gives its own ([`crate::Theme::accent`]).

use crate::{Colors, Rgb, Side, Squares, Wash};

pub(crate) const COLORS: Colors = Colors {
    light: Side {
        background: Rgb(0xFFFFFF),
        surface: Rgb(0xFFFFFF),
        container_lowest: Rgb(0xFFFFFF),
        container_low: Rgb(0xF7F7F7),
        container: Rgb(0xF2F2F2),
        container_high: Rgb(0xECECEC),
        container_highest: Rgb(0xE5E5E5),
        glass: Rgb(0xFFFFFF),
        outline: Rgb(0x878787),
        hairline: Rgb(0xE3E3E3),
        ink: Rgb(0x1C1C1C),
        quiet: Rgb(0x5E5E5E),
        disabled: Rgb(0x9E9E9E),
        scrim: Rgb(0x000000),
        paper: Rgb(0xFFFFFF),
        on_paper: Rgb(0x1C1C1C),
        inverse_surface: Rgb(0x2E2E2E),
        inverse_ink: Rgb(0xF2F2F2),
        error: Rgb(0xB3261E),
        on_error: Rgb(0xFFFFFF),
        error_container: Rgb(0xF9DEDC),
        on_error_container: Rgb(0x410E0B),
        caution: Rgb(0x8A5100),
        on_caution: Rgb(0xFFFFFF),
        caution_container: Rgb(0xFFE3C4),
        on_caution_container: Rgb(0x3A1F00),
        positive: Rgb(0x186A3B),
        accent: Rgb(0x005AD2),
        on_accent: Rgb(0xFFFFFF),
        accent_text: Rgb(0x005AD2),
        accent_container: Rgb(0xDCE8FA),
        on_accent_container: Rgb(0x06264F),
    },
    dark: Side {
        background: Rgb(0x1C1C1C),
        surface: Rgb(0x1C1C1C),
        container_lowest: Rgb(0x161616),
        container_low: Rgb(0x212121),
        container: Rgb(0x262626),
        container_high: Rgb(0x2E2E2E),
        container_highest: Rgb(0x363636),
        glass: Rgb(0x3A3A3A),
        outline: Rgb(0x7A7A7A),
        hairline: Rgb(0x333333),
        ink: Rgb(0xE8E8E8),
        quiet: Rgb(0xB0B0B0),
        disabled: Rgb(0x6E6E6E),
        scrim: Rgb(0x000000),
        paper: Rgb(0xFFFFFF),
        on_paper: Rgb(0x1C1C1C),
        inverse_surface: Rgb(0xE8E8E8),
        inverse_ink: Rgb(0x262626),
        error: Rgb(0xF2B8B5),
        on_error: Rgb(0x601410),
        error_container: Rgb(0x5A1E1A),
        on_error_container: Rgb(0xF9DEDC),
        caution: Rgb(0xFFB86E),
        on_caution: Rgb(0x3D2200),
        caution_container: Rgb(0x5A3A12),
        on_caution_container: Rgb(0xFFDCBC),
        positive: Rgb(0x5FCF8E),
        accent: Rgb(0x6CB4FF),
        on_accent: Rgb(0x0A1F38),
        accent_text: Rgb(0x6CB4FF),
        accent_container: Rgb(0x1E3A5C),
        on_accent_container: Rgb(0xD2E6FF),
    },
};

/// A chart's colours, the largest part first: hues beside an accent rather
/// than fighting it, none of them the error's red (a part is not wrong for
/// being large), each at 3:1 on every ground a chart is drawn on.
pub(crate) const CHART: [[Rgb; 6]; 2] = [
    [Rgb(0x17734A), Rgb(0x2F6DB5), Rgb(0xA86A00), Rgb(0x7A55C4), Rgb(0xB8457E), Rgb(0x0E7C7B)],
    [Rgb(0x5FD394), Rgb(0x7FB2F0), Rgb(0xF0B85A), Rgb(0xB9A0F5), Rgb(0xF29AC6), Rgb(0x4FCDC9)],
];

pub(crate) const WASH: Wash = Wash {
    cover: Rgb(0xBA9F77),
    light: 0.25,
    dark: 0.25,
};

/// No accent's squares: greys, one cool, one warm.
pub(crate) const SQUARES: Squares = Squares {
    light: [
        [Rgb(0xE4E4E6), Rgb(0xBCBCC0)],
        [Rgb(0xDDE2EA), Rgb(0xAEB8C6)],
        [Rgb(0xE6E1DC), Rgb(0xC0B6AC)],
    ],
    dark: [
        [Rgb(0x5A5A5E), Rgb(0x18181A)],
        [Rgb(0x4E5866), Rgb(0x14171B)],
        [Rgb(0x605850), Rgb(0x1A1714)],
    ],
};
