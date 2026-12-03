//! A button (`Part::Button`) in the browser.

use leptos::html;
use leptos::prelude::*;

use crate::send;

use ark_app::view::{ButtonRole, ButtonStyle};

thread_local! {
    /// The style a button with none of its own is drawn in
    /// (`Modifier::ButtonStyle`): set by what holds it while it is drawn
    /// (`crate::layout`), the environment, as SwiftUI's.
    static HELD: std::cell::Cell<ButtonStyle> = const { std::cell::Cell::new(ButtonStyle::Automatic) };
}

/// `draw` with `style` the style of every button inside without its own.
pub(crate) fn in_style<T>(style: Option<ButtonStyle>, draw: impl FnOnce() -> T) -> T {
    let Some(s) = style else { return draw() };
    let before = HELD.with(|c| c.replace(s));
    let out = draw();
    HELD.with(|c| c.set(before));
    out
}

/// A button (`Part::Button`): its glyph and its title, in its style (else
/// the one it is held in), in the danger colour when its role is
/// destructive, as wide as its column while `wide`; a spinner before its
/// title and no press while `busy`.
#[allow(clippy::too_many_arguments)]
pub fn button<M: Clone + std::fmt::Debug + 'static>(
    title: &str,
    g: Option<&str>,
    role: Option<ButtonRole>,
    style: Option<ButtonStyle>,
    wide: bool,
    enabled: bool,
    busy: bool,
    tap: M,
) -> AnyView {
    let style = style.unwrap_or_else(|| HELD.with(|c| c.get()));
    let look = match (role, style.resolved()) {
        (Some(ButtonRole::Destructive), _) => "ark-push ark-destructive",
        (_, ButtonStyle::Bordered) => "ark-push",
        (_, ButtonStyle::BorderedProminent) => "ark-push ark-default",
        _ => "ark-push ark-plain",
    };
    crate::wired!(html::button(), crate::tapped(title, &tap))
        .class(if wide { format!("{look} ark-wide") } else { look.to_string() })
        .prop("disabled", !enabled || busy)
        .attr("aria-busy", busy.then_some("true"))
        .on(leptos::ev::click, move |_| send(tap.clone()))
        .child((g.map(|g| crate::glyph(g, 13)), title.to_string()))
        .into_any()
}
