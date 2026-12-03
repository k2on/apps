//! The watch's own measures: in pixels, but the line's height.

crate::tokens! {
    $
    /// A Pebble Time 2's own layout (ui/docs/pebble.md): its 200 by 228 pixels.
    Pebble pebble_accessors {
        /// The least gap: a figure from its label.
        space_xs: f32,
        /// A small gap: a glyph from its words.
        space_s: f32,
        /// A row's inset above and below its words.
        space_m: f32,
        /// A card's inset.
        space_l: f32,
        /// A large gap.
        space_xl: f32,
        /// The largest gap.
        space_xxl: f32,
        /// From the window's edges to its words.
        page_margin: f32,
        /// One part from the next.
        section_gap: f32,
        /// A card's corners.
        card_corner: f32,
        /// A small thing's corners: a meter's bar.
        corner: f32,
        /// A line of Gothic, as a multiple of its size.
        line_height: f32,
        /// How far Gothic draws below its frame's top: a row lifts its words by it.
        text_lift: f32,
        /// A list's row: its title over the line under it.
        row_height: f32,
        /// A list's section heading.
        header_height: f32,
        /// A meter's bar.
        progress_height: f32,
        /// A meter's track, under its bar.
        track_height: f32,
        /// An action bar's glyph, a side.
        action_glyph: f32,
        /// A glyph's stroke, in eighths of Lucide's units of its 24 (16 is Lucide's own).
        glyph_stroke: f32,
        /// Gothic's size for `large-title` words (snapped to the sizes it comes in).
        type_large_title: f32,
        /// Gothic's size for `title` words (snapped to the sizes it comes in).
        type_title: f32,
        /// Gothic's size for `headline` words (snapped to the sizes it comes in).
        type_headline: f32,
        /// Gothic's size for `body` words (snapped to the sizes it comes in).
        type_body: f32,
        /// Gothic's size for `subheadline` words (snapped to the sizes it comes in).
        type_subheadline: f32,
        /// Gothic's size for `footnote` words (snapped to the sizes it comes in).
        type_footnote: f32,
        /// Gothic's size for `caption` words (snapped to the sizes it comes in).
        type_caption: f32,
        /// Gothic's size for `figure` words (snapped to the sizes it comes in).
        type_figure: f32,
    }
}
