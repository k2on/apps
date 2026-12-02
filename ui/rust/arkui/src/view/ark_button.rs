//! A button (`Part::Button`) as iced draws it.

use iced::widget::{button, container, row};
use iced::{Alignment, Length};

use super::{shape, Element};
use crate::text::text;
use crate::{glyphs, icon, style};

/// A button (`Part::Button`): its glyph and its title, in the accent's
/// words (`Plain`), a capsule on the card's ground (`Bordered`), filled in
/// the accent (`Prominent`) or in the danger colour's words
/// (`Destructive`); as wide as its column while `wide`; a spinner's glyph
/// before its title and no press while `busy`.
pub(super) fn ark_button<M: Clone + 'static>(
    title: String,
    glyph: Option<String>,
    look: ark_app::view::ButtonLook,
    wide: bool,
    enabled: bool,
    busy: bool,
    tap: M,
) -> Element<'static, M> {
    use crate::layout_tokens::{SPACE_L, SPACE_M, SPACE_S, TYPE_BODY};
    use ark_app::view::ButtonLook;
    let mark = match busy {
        true => Some(shape("refresh-cw")),
        false => glyph.and_then(|g| glyphs::named(&g)),
    };
    let label = row![]
        .push_maybe(mark.map(|g| icon::plain(g, true)))
        .push(text(title).size(TYPE_BODY).font(crate::hero::BOLD))
        .spacing(SPACE_S)
        .align_y(Alignment::Center);
    let label: Element<'static, M> = match wide {
        true => container(label).center_x(Length::Fill).into(),
        false => label.into(),
    };
    let b = button(label).padding([if wide { SPACE_M } else { SPACE_S }, SPACE_L]);
    let b = match look {
        ButtonLook::Plain => b.style(style::action),
        ButtonLook::Bordered => b.style(style::wide(false)),
        ButtonLook::Prominent => b.style(style::wide(true)),
        ButtonLook::Destructive => b.style(style::destructive),
    };
    b.width(if wide { Length::Fill } else { Length::Shrink })
        .on_press_maybe((enabled && !busy).then_some(tap))
        .into()
}
