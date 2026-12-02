//! What goes over the window (`Part::Overlay`) in the browser: a panel
//! over the dimmed window, its face as it was composed.

use std::rc::Rc;

use ark_app::view::{Part, View};
use leptos::html;
use leptos::prelude::*;

use crate::parts::nodes;
use crate::send;

/// What goes over the window (`Part::Overlay`): its face as it was
/// composed (`ark_app::view::dialog_face`), in a panel centred over the
/// dimmed page, or along the foot of a compact window as a sheet (a modal
/// belongs to the window, motion.md); pressing outside or Esc is its
/// dismissal. An overlay over this one is the one drawn while it is up.
pub(crate) fn dialog<M: Clone + std::fmt::Debug + 'static>(p: Part<M>) -> AnyView {
    let Part::Overlay { dismiss, content, .. } = p else {
        return ().into_any();
    };
    let (face, over) = ark_app::view::lift_overlays(*content);
    if let Some(View::Part(top)) = over.into_iter().last() {
        return dialog(top);
    }
    layer(nodes(face), Rc::new(move || send(dismiss.clone())))
}

/// A panel over the dimmed window holding `face`, put away by `dismiss`.
fn layer(face: Vec<AnyView>, dismiss: crate::Action) -> AnyView {
    let away = dismiss.clone();
    let esc = dismiss.clone();
    // In a specimen it is drawn in its frame: the window's keys stay the
    // window's, and it is there as written, so nothing moves in.
    let here = crate::in_specimen();
    if !here {
        crate::drawn(|d| d.modal = Some(dismiss.clone()));
    }
    let compact = crate::shell::size_class() == crate::shell::SizeClass::Compact;
    let motion = match (here, compact) {
        (true, _) => "none",
        (false, true) => "rise",
        (false, false) => "grow",
    };
    html::div()
        .class(if here { "ark-modal-layer ark-in-place" } else { "ark-modal-layer" })
        .child((
            html::div().class("ark-scrim").on(leptos::ev::mousedown, move |_| away()),
            html::div()
                .class(if compact { "ark-overlay ark-overlay-sheet" } else { "ark-overlay" })
                .role("dialog")
                .attr("aria-modal", (!here).then_some("true"))
                .attr("data-motion", motion)
                .on(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
                    if e.key() == "Escape" {
                        e.stop_propagation();
                        esc();
                    }
                })
                .child(face),
        ))
        .into_any()
}
