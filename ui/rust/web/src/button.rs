//! A button (`Part::Button`) in the browser.

use leptos::html;
use leptos::prelude::*;

use crate::send;

/// A button (`Part::Button`): its glyph and its title, drawn as `look`
/// says, as wide as its column while `wide`; a spinner before its title and
/// no press while `busy`.
pub fn button<M: Clone + std::fmt::Debug + 'static>(
    title: &str,
    g: Option<&str>,
    look: ark_app::view::ButtonLook,
    wide: bool,
    enabled: bool,
    busy: bool,
    tap: M,
) -> AnyView {
    use ark_app::view::ButtonLook;
    let look = match look {
        ButtonLook::Plain => "ark-push ark-plain",
        ButtonLook::Bordered => "ark-push",
        ButtonLook::Prominent => "ark-push ark-default",
        ButtonLook::Destructive => "ark-push ark-destructive",
    };
    crate::wired!(html::button(), crate::tapped(title, &tap))
        .class(if wide { format!("{look} ark-wide") } else { look.to_string() })
        .prop("disabled", !enabled || busy)
        .attr("aria-busy", busy.then_some("true"))
        .on(leptos::ev::click, move |_| send(tap.clone()))
        .child((g.map(|g| crate::glyph(g, 13)), html::span().child(title.to_string())))
        .into_any()
}
