//! The layout primitives (`ark_app::view::layout`, ui/docs/primitives.md)
//! in the DOM: a stack a flex box (`.ark-stack`), a spacer what is left of
//! it, a scroll an overflowing box, words a block in a type style's class
//! (`.ark-type-*`, over `[layout]`'s `type-*`), a glyph the Lucide shape at
//! the words' size, and each modifier a class over the theme's variables
//! (`--ark-space-*`, `--ark-corner`, the containers). Leading and trailing
//! are the flex box's start and end, so a right-to-left page flips them.

use ark_app::view::{Align, Axis, Corner, Edges, Ink, Layout, Modifier, Part, Prim, View};
use leptos::html;
use leptos::prelude::*;

use crate::figures::Tint;
use crate::glyph;
use crate::parts::{flatten, part};

/// `l` drawn, or nothing (words with `if_any` and none).
pub(crate) fn layout<M: Clone + std::fmt::Debug + 'static>(l: Layout<M>) -> Option<AnyView> {
    if !l.shown() {
        return None;
    }
    // Every button it holds without a style of its own drawn in its button
    // style (`Modifier::ButtonStyle`), while what it holds is drawn.
    let style = l.mods.iter().rev().find_map(|m| match m {
        Modifier::ButtonStyle(b) => Some(*b),
        _ => None,
    });
    crate::button::in_style(style, || drawn(l))
}

fn drawn<M: Clone + std::fmt::Debug + 'static>(l: Layout<M>) -> Option<AnyView> {
    let mut class = vec![];
    let mut group = false;
    for m in &l.mods {
        match m {
            Modifier::Padding(e, s) => class.push(format!("ark-pad-{}-{}", edges(*e), s.case())),
            Modifier::FillWidth(a) => class.push(format!("ark-fill-w ark-fill-{}", align(*a))),
            Modifier::FillHeight => class.push("ark-fill-h".into()),
            Modifier::Background(s) => class.push(format!("ark-surface-{}", s.case())),
            Modifier::Wash(t) => class.push(format!("ark-wash ark-wash-{}", t.get())),
            Modifier::Corner(Corner::Card) => class.push("ark-corner-card".into()),
            Modifier::Corner(Corner::Small) => class.push("ark-corner-small".into()),
            Modifier::Corner(Corner::Circle) => class.push("ark-corner-circle".into()),
            Modifier::Combine => group = true,
            Modifier::Width(m) => class.push(format!("ark-w-{}", m.token())),
            Modifier::Bleed(s) => class.push(format!("ark-bleed-{}", s.case())),
            Modifier::MaxWidth(m) => class.push(format!("ark-max-w-{}", m.token())),
            Modifier::Side(m) => class.push(format!("ark-side-{}", m.token())),
            Modifier::Square => class.push("ark-square".into()),
            Modifier::Grow => class.push("ark-grow".into()),
            // Said to what it holds as it is drawn (`layout`).
            Modifier::ButtonStyle(_) => {}
        }
    }
    let role = group.then_some("group");
    let with = |class: &mut Vec<String>, more: String| {
        class.push(more);
        class.join(" ")
    };
    Some(match l.prim {
        Prim::Stack {
            axis,
            align: a,
            spacing,
            content,
        } => {
            let gap = spacing.map(|s| format!(" ark-gap-{}", s.case())).unwrap_or_default();
            let c = with(&mut class, format!("ark-stack ark-{} ark-align-{}{gap}", axis_class(axis), align(a)));
            html::div().class(c).attr("role", role).child(held(*content)).into_any()
        }
        Prim::Spacer { min } => {
            let least = min.map(|s| format!(" ark-min-{}", s.case())).unwrap_or_default();
            html::div().class(with(&mut class, format!("ark-spacer{least}"))).into_any()
        }
        Prim::Scroll { axis, content } => {
            let c = with(&mut class, format!("ark-stack ark-{} ark-scroll", axis_class(axis)));
            html::div().class(c).attr("role", role).child(held(*content)).into_any()
        }
        Prim::Text(w) => {
            let mut c = format!("ark-text ark-type-{} {}", w.style.token().trim_start_matches("type-"), ink(&w.ink));
            if w.style == ark_app::view::TextStyle::MonoBold {
                c.push_str(" ark-bold");
            }
            if w.lines == Some(1) {
                c.push_str(" ark-one-line");
            }
            if w.centred {
                c.push_str(" ark-centred");
            }
            html::div().class(with(&mut class, c)).attr("role", role).child(w.text.get()).into_any()
        }
        Prim::Glyph { name, style, ink: i } => {
            let c = with(
                &mut class,
                format!("ark-glyphed ark-type-{} {}", style.token().trim_start_matches("type-"), ink(&i)),
            );
            html::span().class(c).attr("aria-hidden", "true").child(glyph(&name.get(), 16)).into_any()
        }
        // Exactly its box, the picture covering it and cut to it; nothing
        // until it has come (or when it cannot be had), what is under it showing.
        Prim::Image { url, label, fill: true, .. } => {
            let url = url.get();
            let c = with(&mut class, "ark-picture".into());
            match url.is_empty() {
                true => html::div().class(c).attr("aria-label", label.get()).into_any(),
                false => picture(url, label.get(), &c),
            }
        }
        // The theme's square for `seed`, picked as every toolkit's
        // `Art.pick` picks (`.ark-swatch-<n>`, the theme's CSS's).
        Prim::Swatch { seed } => {
            let c = with(&mut class, format!("ark-swatch ark-square-{}", hash(&seed.get()) % SQUARES));
            html::div().class(c).attr("aria-hidden", "true").into_any()
        }
        // A CSS grid of as many columns as fit at least the measure.
        Prim::Grid { min, across, down, content } => {
            let c = with(
                &mut class,
                format!("ark-grid ark-grid-{} ark-gap-{} ark-line-gap-{}", min.token(), across.case(), down.case()),
            );
            html::div().class(c).attr("role", role).child(held(*content)).into_any()
        }
        Prim::Image { url, label, .. } => {
            let photo = part(View::<M>::Part(Part::Photo { url, label, zoom: false }))?;
            match class.is_empty() {
                true => photo,
                false => html::div().class(class.join(" ")).attr("role", role).child(photo).into_any(),
            }
        }
    })
}

/// The image primitive's picture (`image(url, label)`, and a photo's):
/// one `<img>` that a redraw keeps — its `src` set again only when it
/// changes, so the browser neither fetches nor decodes it again — decoded
/// off the main thread when it comes near the window, and shown when it
/// has loaded (`data-ark-shown`,
/// faded in on the theme's fade, which reduced motion keeps and a
/// screenshot's page puts at its end: ui/docs/motion.md). One that will
/// not load is hidden in place (`data-ark-failed`) rather than taken out
/// of the page under the draw that holds it, and a new `src` that loads
/// shows again. Whatever a depth stack draws under a shown picture (its
/// placeholder square) is put away (arkui.css), so no edge of it shows
/// round the picture's.
pub(crate) fn picture(url: String, label: String, class: &str) -> AnyView {
    html::img()
        .class(format!("ark-image {class}"))
        .attr("onload", "delete this.dataset.arkFailed; this.dataset.arkShown = ''")
        .attr("onerror", "delete this.dataset.arkShown; this.dataset.arkFailed = ''")
        .attr("loading", "lazy")
        .attr("decoding", "async")
        .attr("alt", label)
        .attr("src", url)
        .into_any()
}

fn held<M: Clone + std::fmt::Debug + 'static>(content: View<M>) -> Vec<AnyView> {
    flatten(content).into_iter().filter_map(part).collect()
}

fn axis_class(a: Axis) -> &'static str {
    match a {
        Axis::Vertical => "v",
        Axis::Horizontal => "h",
        Axis::Depth => "z",
    }
}

fn align(a: Align) -> &'static str {
    match a {
        Align::Start => "start",
        Align::Center => "center",
        Align::End => "end",
    }
}

fn edges(e: Edges) -> &'static str {
    match e {
        Edges::All => "all",
        Edges::Horizontal => "h",
        Edges::Vertical => "v",
        Edges::Top => "top",
        Edges::Bottom => "bottom",
        Edges::Leading => "start",
        Edges::Trailing => "end",
    }
}

fn ink(i: &Ink) -> String {
    match i {
        Ink::Ink => "ark-ink".into(),
        Ink::Quiet => "ark-ink-quiet".into(),
        Ink::Accent => "ark-ink-accent".into(),
        Ink::Tint(t) => format!("ark-ink-tint {}", Tint::named(&t.get()).class()),
        Ink::Figure(t) => format!("ark-ink-figure {}", Tint::named(&t.get()).class()),
        Ink::OnPaper => "ark-ink-on-paper".into(),
        Ink::OnAccent => "ark-ink-on-accent".into(),
    }
}

/// FNV-1a over UTF-16, as `arkui::art::hash`.
fn hash(seed: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for unit in seed.encode_utf16() {
        h ^= u32::from(unit);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// How many square classes the theme's CSS writes.
const SQUARES: u32 = crate::theme_css::SQUARES as u32;
