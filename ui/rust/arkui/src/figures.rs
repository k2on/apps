//! The parts a page of figures is laid out of, the same in every toolkit
//! (ui/docs/parts.md, "Figures"): a figure in a capsule of its state, a
//! page's headline figure, a notice bar with its actions, a strip of
//! labelled figures, a stat tile, a chart's card, and the charts — bars
//! labelled over them, columns in groups, a line over its area, a
//! sparkline. Compose's `Figures.kt` and SwiftUI's `Figures.swift` have the
//! same names and inputs.
//!
//! Nothing here names anything an app is about: a figure is text the app
//! wrote, a state is a [`Tint`]. Every colour is the palette's.

use crate::text::{self, text};
use iced::widget::{column, container, row, svg, Space};
use iced::{Alignment, Background, Border, Element, Length, Theme};

use crate::layout_tokens::progress_width;
use crate::parts::{progress_bar, Tint};
use crate::theme::of;
use crate::{glyphs, icon, style};

/// The size of a page's headline figure, and of a tile's.
pub fn headline_size() -> f32 {
    crate::layout_tokens::type_figure()
}
pub fn tile_figure() -> f32 {
    crate::layout_tokens::tile_figure_size()
}
/// A slim bar under a row's name (`progress-height`).
pub fn goal_girth() -> f32 {
    crate::layout_tokens::progress_height()
}

/// A figure in a capsule of its state: wrong is filled in the error's
/// colour with its warning glyph, worth a look carries a clock, good and
/// nothing are washed in their tint. The one place a page shouts.
pub fn status_badge<'a, M: 'a>(figure: impl Into<String>, tint: Tint) -> Element<'a, M> {
    let glyph = match tint {
        Tint::Negative => Some(glyphs::ALERT),
        Tint::Caution => Some(glyphs::CLOCK),
        _ => None,
    };
    let ink = move |t: &Theme| match tint {
        Tint::Negative => of(t).danger.base.text,
        Tint::Neutral => of(t).background.base.text.scale_alpha(0.6),
        _ => tint.color(t),
    };
    let mut line = row![].spacing(crate::layout_tokens::space_xs()).align_y(Alignment::Center);
    if let Some(g) = glyph {
        line = line.push(icon::tinted(g, crate::layout_tokens::type_caption(), move |p| match tint {
            Tint::Negative => p.danger.base.text,
            _ => tint_of(p, tint),
        }));
    }
    // A figure is never broken across lines ("$805.86 of $1,030.00").
    line = line.push(
        text(figure.into())
            .size(crate::layout_tokens::type_body())
            .font(crate::hero::BOLD)
            .wrapping(text::Wrapping::None)
            .style(move |t| text::Style {
                color: Some(ink(t)),
                ..Default::default()
            }),
    );
    container(line)
        .padding([crate::layout_tokens::pointer_space_xxs(), crate::layout_tokens::space_s()])
        .style(move |t: &Theme| container::Style {
            background: Some(Background::Color(match tint {
                Tint::Negative => of(t).danger.base.color,
                Tint::Neutral => of(t).background.base.text.scale_alpha(0.07),
                _ => tint.color(t).scale_alpha(0.16),
            })),
            border: Border {
                radius: crate::layout_tokens::panel_corner().into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn tint_of(p: &iced::theme::palette::Extended, tint: Tint) -> iced::Color {
    match tint {
        Tint::Neutral => p.background.base.text.scale_alpha(0.35),
        Tint::Positive => p.success.base.color,
        Tint::Caution => p.warning.base.color,
        Tint::Negative => p.danger.base.color,
        Tint::Accent => p.primary.base.color,
    }
}

/// A slim bar toward a goal under a row's name, as wide as the theme says
/// beside columns (`progress-width`).
pub fn goal_bar<'a, M: 'a>(fraction: f32, tint: Tint) -> Element<'a, M> {
    container(progress_bar(fraction, tint, goal_girth())).width(progress_width()).into()
}

/// A page's headline figure: what it is (small, quiet), the figure large
/// and bold in its tint, and a caption under it; `trailing` (a menu, an
/// action) at its end.
pub fn headline<'a, M: 'a>(label: &str, figure: impl Into<String>, tint: Tint, caption: &str, trailing: Option<Element<'a, M>>) -> Element<'a, M> {
    let words = column![
        text(label.to_string()).size(crate::layout_tokens::type_footnote()).style(style::dim),
        text(figure.into())
            .size(headline_size())
            .font(crate::hero::BOLD)
            .style(move |t| text::Style {
                color: Some(match tint {
                    Tint::Neutral => of(t).background.base.text,
                    _ => tint.color(t),
                }),
                ..Default::default()
            }),
        text(caption.to_string()).size(crate::layout_tokens::type_caption()).style(style::dim),
    ]
    .spacing(crate::layout_tokens::hairline_width());
    let mut line = row![words, Space::new().width(Length::Fill)].align_y(Alignment::Center);
    if let Some(t) = trailing {
        line = line.push(t);
    }
    line.into()
}

/// A notice across the top of a list with what can be done about it: its
/// glyph in the accent, its sentence, and its actions at its end.
pub fn notice_bar<'a, M: 'a>(shape: &'static [u8], words: &str, actions: Vec<Element<'a, M>>) -> Element<'a, M> {
    container(
        row![
            icon::tinted(shape, crate::layout_tokens::row_glyph_size(), |p| p.primary.base.color),
            container(text(words.to_string()).size(crate::layout_tokens::type_footnote())).width(Length::Fill),
            row(actions).spacing(crate::layout_tokens::pointer_space_s()).align_y(Alignment::Center)
        ]
        .spacing(crate::layout_tokens::space_m())
        .align_y(Alignment::Center),
    )
    .padding([crate::layout_tokens::pointer_space_s(), crate::layout_tokens::pointer_space_l()])
    .width(Length::Fill)
    .style(style::surface)
    .into()
}

/// Figures side by side, each its label over it: an account's cleared,
/// uncleared and working balances. A figure below nothing is in the
/// error's colour.
pub fn figure_strip<'a, M: 'a>(items: Vec<(String, String, Tint)>) -> Element<'a, M> {
    row(items.into_iter().map(|(label, figure, tint)| {
        column![
            text(label).size(crate::layout_tokens::type_footnote()).style(style::dim),
            text(figure)
                .size(crate::layout_tokens::type_row())
                .font(crate::hero::BOLD)
                .style(move |t| text::Style {
                    color: Some(match tint {
                        Tint::Neutral => of(t).background.base.text,
                        _ => tint.color(t),
                    }),
                    ..Default::default()
                }),
        ]
        .spacing(crate::layout_tokens::hairline_width())
        .into()
    }))
    .spacing(crate::layout_tokens::space_xl())
    .into()
}

/// A tile with one figure: what it is, the figure large, a caption under
/// it while there is one.
pub fn stat_tile<'a, M: 'a>(label: &str, figure: impl Into<String>, caption: Option<&str>) -> Element<'a, M> {
    let mut c = column![
        text(label.to_string()).size(crate::layout_tokens::type_footnote()).style(style::dim),
        text(figure.into()).size(tile_figure()).font(crate::hero::BOLD),
    ]
    .spacing(crate::layout_tokens::pointer_space_xxs());
    // Every tile has the caption's line, so a row of them is one height
    // whether or not each says something there.
    c = c.push(
        text(caption.unwrap_or(" ").to_string())
            .size(crate::layout_tokens::type_caption())
            .style(style::dim),
    );
    container(c)
        .padding([crate::layout_tokens::pointer_space_m(), crate::layout_tokens::space_m()])
        .width(Length::Fill)
        .style(style::card)
        .into()
}

/// A chart in its card under its title.
pub fn chart_card<'a, M: 'a>(title: &str, chart: impl Into<Element<'a, M>>) -> Element<'a, M> {
    column![
        text(title.to_string()).size(crate::layout_tokens::type_body()).font(crate::hero::BOLD),
        container(chart)
            .padding(crate::layout_tokens::pointer_space_m())
            .width(Length::Fill)
            .style(style::card)
    ]
    .spacing(crate::layout_tokens::pointer_space_s())
    .width(Length::Fill)
    .into()
}

/// Tiles or cards `columns` across, read across, `gap` between them both
/// ways; a short last row keeps its columns where the full ones have them
/// (SwiftUI's `LazyVGrid`, Compose's `FlowRow` of equal weights).
pub fn grid<'a, M: 'a>(items: Vec<Element<'a, M>>, columns: usize, gap: f32) -> Element<'a, M> {
    let columns = columns.max(1);
    let mut rows = column![].spacing(gap);
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        let chunk: Vec<_> = items.by_ref().take(columns).collect();
        let n = chunk.len();
        let mut line = row![].spacing(gap).align_y(Alignment::Start);
        for e in chunk {
            line = line.push(container(e).width(Length::Fill));
        }
        for _ in n..columns {
            line = line.push(Space::new().width(Length::Fill));
        }
        rows = rows.push(line);
    }
    rows.width(Length::Fill).into()
}

/// A series of [`column_chart`]: its name in the legend; it is drawn in
/// the chart's colour of its place (`theme::chart`).
pub struct Series {
    pub name: String,
}

/// Columns in groups side by side (a month's income beside its spending),
/// a legend over them and each group's label under it; `height` tall.
pub fn column_chart<'a, M: 'a>(series: &[Series], groups: &[(String, Vec<i64>)], height: f32) -> Element<'a, M> {
    let most = groups.iter().flat_map(|g| g.1.iter().copied()).max().unwrap_or(1).max(1) as f32;
    let legend = row(series.iter().enumerate().map(|(i, s)| {
        row![
            container(
                Space::new()
                    .width(crate::layout_tokens::dot_size())
                    .height(crate::layout_tokens::dot_size())
            )
            .style(move |t: &Theme| {
                container::Style {
                    background: Some(Background::Color(crate::theme::chart(t, i))),
                    border: Border {
                        radius: crate::layout_tokens::inset_corner().into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
            text(s.name.clone()).size(crate::layout_tokens::type_caption()).style(style::dim)
        ]
        .spacing(crate::layout_tokens::space_xs())
        .align_y(Alignment::Center)
        .into()
    }))
    .spacing(crate::layout_tokens::space_m());
    let columns = row(groups.iter().map(|(label, values)| {
        let bars = row(values.iter().enumerate().map(|(i, v)| {
            let h = (*v as f32 / most * height).max(1.0);
            container(Space::new().width(Length::Fill).height(h))
                .width(Length::Fill)
                .style(move |t: &Theme| container::Style {
                    background: Some(Background::Color(crate::theme::chart(t, i))),
                    border: Border {
                        radius: crate::layout_tokens::inset_corner().into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                })
                .into()
        }))
        .spacing(crate::layout_tokens::pointer_space_s())
        .height(height)
        .align_y(Alignment::End);
        column![
            container(bars).padding([0.0, crate::layout_tokens::pointer_space_m()]),
            container(text(label.clone()).size(crate::layout_tokens::type_caption()).style(style::dim)).center_x(Length::Fill)
        ]
        .spacing(crate::layout_tokens::space_xs())
        .width(Length::Fill)
        .into()
    }))
    .spacing(crate::layout_tokens::space_s());
    column![legend, columns].spacing(crate::layout_tokens::space_s()).into()
}

/// A line through `points` (oldest first) over a light area, in the
/// chart's first colour; `height` tall. The area runs down to the chart's
/// foot, whichever side of nothing the line is — never up to nothing from
/// below.
pub fn line_chart<'a, M: 'a>(points: &[i64], height: f32, area: bool) -> Element<'a, M> {
    let svg_doc = line_svg(points, area);
    svg(svg::Handle::from_memory(svg_doc.into_bytes()))
        .width(Length::Fill)
        .height(height)
        .content_fit(iced::ContentFit::Fill)
        .style(move |t, _| svg::Style {
            color: Some(crate::theme::chart(t, 0)),
        })
        .into()
}

/// A small line with no area: a trend beside a figure.
pub fn sparkline<'a, M: 'a>(points: &[i64], height: f32) -> Element<'a, M> {
    line_chart(points, height, false)
}

/// The line as SVG, 100 by 40 units, stretched to its box.
fn line_svg(points: &[i64], area: bool) -> String {
    let (w, h) = (100.0f32, 40.0f32);
    let lo = points.iter().copied().min().unwrap_or(0) as f32;
    let hi = points.iter().copied().max().unwrap_or(0) as f32;
    let span = (hi - lo).max(1.0);
    let n = points.len().max(2) as f32 - 1.0;
    let at: Vec<(f32, f32)> = points
        .iter()
        .enumerate()
        .map(|(i, p)| (i as f32 / n * w, h - 2.0 - (*p as f32 - lo) / span * (h - 4.0)))
        .collect();
    let line: String = at
        .iter()
        .enumerate()
        .map(|(i, (x, y))| format!("{}{x:.2} {y:.2}", if i == 0 { "M" } else { "L" }))
        .collect();
    let mut body = String::new();
    if area && !at.is_empty() {
        body += &format!(r#"<path d="{line}L{w} {h}L0 {h}Z" fill="currentColor" fill-opacity="0.16" stroke="none"/>"#);
    }
    body += &format!(r#"<path d="{line}" fill="none" stroke="currentColor" stroke-width="1.2" vector-effect="non-scaling-stroke"/>"#);
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" preserveAspectRatio="none">{body}</svg>"#)
}
