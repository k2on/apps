//! A dialog: a panel standing alone in the middle of the window, over the
//! page dimmed, for something done rather than chosen from — a search, a
//! form. A menu or a picker is about a thing on the page and opens at it;
//! this is about the page, so it takes the middle.
//!
//! **It moves on a spring** ([`spring()`]): it fades in and grows from 95% of
//! its size, as shadcn/ui's does, the page dimming a little ahead of it,
//! and back the same way when it closes — from wherever it had got to, so
//! closed as it opens it turns back without a jump ([`crate::motion`]).
//! Where the system asks for less motion it only fades. An app holds a
//! [`Shown`] for it, keeps a clock running while that is
//! [`Shown::moving`], draws each frame from [`open`] and [`dimmed`], and
//! stops drawing it once it is [`Shown::gone`].
//!
//! A click on the dimmed page closes it and the wheel there is swallowed, as
//! [`crate::layer::dimmed`] does for a picker. A click on the dialog itself,
//! anywhere on it, is the dialog's: it is opaque to the pointer, so a click
//! between its controls does not fall through to the page under it.
use crate::text::text;
use iced::time::Instant;
use iced::widget::{column, container, mouse_area, opaque, row, Space};
use iced::{Alignment, Background, Border, Element, Length, Vector};

use crate::motion::{self, Shown, Spring};
use crate::theme::of;

/// What it opens and closes on: the shared move ([`motion::smooth()`]),
/// critically damped, so it lands without a bounce — it was asked for, not
/// thrown.
pub fn spring() -> Spring {
    motion::smooth()
}

/// How far open it is when the page under it is all the way dimmed: the
/// dimming leads, as shadcn/ui's overlay's 150 ms does its dialog's 200.
pub fn dim_lead() -> f32 {
    crate::motion_tokens::dim_lead()
}

/// How small it starts and ends: `zoom-in-95`, `zoom-out-95`.
pub fn from() -> f32 {
    crate::motion_tokens::enter_scale()
}

/// Its padding and its corner.
fn padding() -> f32 {
    crate::layout_tokens::dialog_padding()
}
fn radius() -> f32 {
    crate::layout_tokens::dialog_corner()
}

/// A dialog coming into view at `now`.
pub fn shown(now: Instant) -> Shown {
    Shown::new(spring(), now)
}

/// How far open it is at `now`, 0 to 1, on its spring.
pub fn open(shown: &Shown, now: Instant) -> f32 {
    shown.at(now)
}

/// How far the page under something [`Shown`] is dimmed at `now`, 0 to 1:
/// all the way once it is [`dim_lead()`] open. Worked out from how far open
/// it is rather than on a spring of its own, so it turns back with it.
pub fn dimmed(shown: &Shown, now: Instant) -> f32 {
    (shown.at(now) / dim_lead()).min(1.0)
}

/// The page under it, dimmed `dim` of the way: a click closes, the wheel
/// is swallowed.
pub fn backdrop<'a, M: Clone + 'a>(close: M, swallow: M, dim: f32) -> Element<'a, M> {
    mouse_area(
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |theme| container::Style {
                background: Some(Background::Color(crate::theme::scrim(theme).scale_alpha(dim))),
                ..container::Style::default()
            }),
    )
    .on_press(close.clone())
    .on_right_press(close)
    .on_scroll(move |_| swallow.clone())
    .into()
}

/// The dialog, `width` wide and at most `height` tall: its title and its
/// close beside it over `body`, in the middle of the window, `open` of the
/// way grown to its size and faded in.
pub fn view<'a, M: Clone + 'a>(title: String, close: Element<'a, M>, body: Element<'a, M>, width: f32, height: f32, open: f32) -> Element<'a, M> {
    let head = row![
        text(title).size(crate::layout_tokens::type_sheet_title()).font(crate::hero::BOLD),
        Space::new().width(Length::Fill),
        close
    ]
    .align_y(Alignment::Center);
    let panel = container(column![head, body].spacing(crate::layout_tokens::pointer_space_l()))
        .width(Length::Fixed(width))
        .max_height(height)
        .padding(padding())
        .style(style);
    present(panel, open)
}

/// A dialog's ground and edge: what a panel in its place is drawn on.
pub fn style(theme: &iced::Theme) -> container::Style {
    let palette = of(theme);
    container::Style {
        background: Some(Background::Color(palette.background.weak.color)),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: radius().into(),
        },
        ..container::Style::default()
    }
}

/// `panel` where a dialog goes, as a dialog moves, `open` of the way in:
/// in the middle of the window, grown from 95% and faded in, taking every
/// click over it. What a panel that is not titled as [`view`] is, but
/// stands where a dialog does — [`crate::command`]'s — is drawn by.
pub fn present<'a, M: 'a>(panel: impl Into<Element<'a, M>>, open: f32) -> Element<'a, M> {
    let panel = panel.into();
    // Faded in under a veil of the page's ground, thinning as it opens
    // (`motion`: iced has no opacity for a group of widgets).
    let open = open.clamp(0.0, 1.0);
    // The dialog takes every click over it: a container lets one through,
    // and under it is the page, whose click closes. Inside the move, so
    // "over it" is where it is drawn, not where it will be.
    let panel = opaque(panel);
    // With less motion it only fades: at its size from the start.
    let scale = match motion::reduced() {
        true => 1.0,
        false => from() + (1.0 - from()) * open,
    };
    let drawn: Element<'a, M> = if open < 1.0 {
        motion::transformed(panel, Vector::ZERO, scale, 1.0 - open, radius())
    } else {
        panel
    };
    container(drawn).center_x(Length::Fill).center_y(Length::Fill).into()
}
