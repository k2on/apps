//! A button (`Part::Button`) as iced draws it.

use iced::widget::{button, container, row};
use iced::{Alignment, Length};

use super::{shape, Element};
use crate::text::text;
use crate::{glyphs, icon, style};

/// A button (`Part::Button`): its glyph and its title, in its style — the
/// accent's words (`Borderless`, and `Automatic`), a capsule on the card's
/// ground (`Bordered`), filled in the accent (`BorderedProminent`) — or,
/// whatever its style, in the danger colour's words when its role is
/// destructive; as wide as its column while `wide`; a spinner's glyph
/// before its title and no press while `busy`.
#[allow(clippy::too_many_arguments)]
pub(super) fn ark_button<M: Clone + 'static>(
    title: String,
    glyph: Option<String>,
    role: Option<ark_app::view::ButtonRole>,
    style: ark_app::view::ButtonStyle,
    wide: bool,
    enabled: bool,
    busy: bool,
    tap: M,
) -> Element<'static, M> {
    use crate::layout_tokens::{space_l, space_m, space_s, type_body};
    use ark_app::view::{ButtonRole, ButtonStyle};
    let mark = match busy {
        true => Some(shape("refresh-cw")),
        false => glyph.and_then(|g| glyphs::named(&g)),
    };
    let label = row![]
        .push_maybe(mark.map(|g| icon::plain(g, true)))
        .push(text(title).size(type_body()).font(crate::hero::BOLD))
        .spacing(space_s())
        .align_y(Alignment::Center);
    let label: Element<'static, M> = match wide {
        true => container(label).center_x(Length::Fill).into(),
        false => label.into(),
    };
    let b = button(label).padding([if wide { space_m() } else { space_s() }, space_l()]);
    let b = match (role, style.resolved()) {
        (Some(ButtonRole::Destructive), _) => b.style(style::destructive),
        (_, ButtonStyle::Bordered) => b.style(style::wide(false)),
        (_, ButtonStyle::BorderedProminent) => b.style(style::wide(true)),
        _ => b.style(style::action),
    };
    b.width(if wide { Length::Fill } else { Length::Shrink })
        .on_press_maybe((enabled && !busy).then_some(tap))
        .into()
}
