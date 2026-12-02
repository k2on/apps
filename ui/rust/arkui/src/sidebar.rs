//! The sidebar: a column of places down the left of a window, grouped under
//! headings, one of them the page beside it.
//!
//! Lifted from harken's, where the rules were paid for. **One highlight, not
//! two**: the sidebar's cursor *is* what the page is showing, so the row
//! under it is marked whether or not the sidebar has the keyboard: the
//! focus's rounded ground ([`style::entry`]), fainter while it has not. A heading is drawn when
//! the group changes rather than stored as a row, so the cursor's row `n`
//! and the reader's are the same and the keyboard walks a plain column
//! ([`crate::vim::Grid::column`]).
//!
//! What hangs off a row's right is the app's: harken's tally ([`count`]),
//! money's balance. It is drawn on the row's ground, so it asks
//! [`style::entry_text`] with the same `lit` the row was drawn with
//! ([`lit`]).
use crate::text::text;
use iced::widget::{column, container, mouse_area, row, scrollable};
use iced::{Alignment, Element, Length, Padding};

use crate::fit::Cut;
use crate::line::Line;
use crate::{icon, style};

/// What a window that has a sidebar usually makes it, edge included.
pub fn width() -> f32 {
    crate::layout_tokens::sidebar_width()
}

/// One place in the sidebar.
pub struct Item<'a, M> {
    pub glyph: &'static [u8],
    pub label: String,
    /// The group it is under. A heading is drawn above the first item of a
    /// run with the same one; `None` draws none.
    pub heading: Option<&'static str>,
    /// Whatever is drawn on the right, where there is something to draw.
    pub trailing: Option<Element<'a, M>>,
    /// What choosing it does.
    pub press: M,
}

/// Whether row `i` is lit: under the cursor while the sidebar has the
/// keyboard. What an app draws on a row's right asks this, as the row does.
pub fn lit(i: usize, cursor: usize, focused: bool) -> bool {
    i == cursor && focused
}

/// A tally on a row's right: how many are in the place, in a quiet
/// capsule as a Mac's sidebar draws one.
pub fn count<'a, M: 'a>(n: i64, _lit: bool) -> Element<'a, M> {
    crate::parts::count_badge(n)
}

/// The sidebar `width` wide, edge included, with the cursor on `cursor`.
///
/// `focused` is whether it has the keyboard. `padding` is above the first
/// item and below the last — a window's chrome padding, so the first place
/// lines up with whatever starts the page. `id` is its scrollable's, for
/// [`crate::scroll::reveal`].
pub fn view<'a, M: Clone + 'a>(items: Vec<Item<'a, M>>, cursor: usize, focused: bool, width: f32, padding: f32, id: &'static str) -> Element<'a, M> {
    view_with_footer(items, cursor, focused, width, padding, id, None)
}

/// [`view`], with `footer` at its foot under the places: who is signed in,
/// the household (a Mac's sidebar's bottom bar).
pub fn view_with_footer<'a, M: Clone + 'a>(
    items: Vec<Item<'a, M>>,
    cursor: usize,
    focused: bool,
    width: f32,
    padding: f32,
    id: &'static str,
    footer: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let mut side = column![].spacing(crate::layout_tokens::hairline_width()).padding(Padding {
        top: padding,
        right: 10.0,
        bottom: padding,
        left: 10.0,
    });
    let mut under: Option<&str> = None;
    for (i, item) in items.into_iter().enumerate() {
        if item.heading.is_some() && item.heading != under {
            side = side.push(
                container(
                    text(item.heading.unwrap_or_default())
                        .size(crate::layout_tokens::type_caption())
                        .font(crate::hero::BOLD)
                        .style(style::faint(0.45)),
                )
                .padding(Padding {
                    top: 14.0,
                    right: 10.0,
                    bottom: 4.0,
                    left: 10.0,
                }),
            );
        }
        under = item.heading;
        let on_cursor = i == cursor;
        let lit = lit(i, cursor, focused);
        // The label takes what the trailing leaves and is cut to it, from
        // the middle, so a card's mask is kept (`Chase Sap…••4417`): a
        // `Wrapping::None` text would draw at full length, under the balance.
        let label = Line::new(item.label, 13.0, Cut::Middle, move |theme| style::entry_text(theme, lit));
        let mut line = row![icon::line(item.glyph, lit), container(label).width(Length::Fill)]
            .spacing(crate::layout_tokens::pointer_space_s())
            .align_y(Alignment::Center);
        if let Some(trailing) = item.trailing {
            line = line.push(container(trailing).padding(Padding::ZERO.left(4)));
        }
        side = side.push(
            mouse_area(
                container(line)
                    .width(Length::Fill)
                    .padding([crate::layout_tokens::space_xs(), crate::layout_tokens::pointer_space_m()])
                    .style(move |theme| style::entry(theme, on_cursor, focused)),
            )
            .on_press(item.press),
        );
    }
    let places: Element<'a, M> = crate::scroll::elastic(scrollable(side).id(id).style(style::bars).height(Length::Fill));
    let body: Element<'a, M> = match footer {
        Some(f) => column![
            places,
            container(f).padding([crate::layout_tokens::space_s(), crate::layout_tokens::pointer_space_m()])
        ]
        .into(),
        None => places,
    };
    container(body)
        // Its edge, a pixel, is part of its width (drawn by the window beside
        // it, `style::edge`), so the page is as wide as the window less this.
        .width(Length::Fixed(width - crate::layout_tokens::hairline_width()))
        .height(Length::Fill)
        .style(style::surface)
        .into()
}
