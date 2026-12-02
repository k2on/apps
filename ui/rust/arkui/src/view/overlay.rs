//! What goes over the window (`Part::Overlay`) as iced draws it: one
//! panel, its face as it was composed.

use iced::widget::{column, container, scrollable};
use iced::Length;

use super::{nodes, Element};
use crate::style;
use ark_app::view::{Part, View};

/// What goes over the window (`Part::Overlay`) and what puts it away: its
/// face as it was composed (`ark_app::view::dialog_face`) on a card in the
/// middle of the window, `DIALOG_WIDTH` wide; never taller than the window,
/// what it holds scrolls. An overlay over this one (a receipt typed over its
/// transaction) is the one drawn while it is up, and this one again once it
/// is put away.
pub fn overlay<M: Clone + 'static>(p: Part<M>) -> Option<(M, Element<'static, M>)> {
    let Part::Overlay { dismiss, content, .. } = p else { return None };
    let (face, over) = ark_app::view::lift_overlays(*content);
    if let Some(View::Part(top)) = over.into_iter().last() {
        return overlay(top);
    }
    let panel = container(scrollable(column(nodes(face))).height(Length::Shrink))
        .width(crate::layout_tokens::dialog_width())
        .style(style::overlay);
    // A margin to the window's edges, so a tall one is never cut at them.
    Some((dismiss, container(panel).padding(crate::layout_tokens::space_l()).into()))
}
