//! The watch's own measures: in pixels, but the line's height.

crate::tokens! {
    /// A Pebble Time 2's own layout (ui/docs/pebble.md): its 200 by 228 pixels.
    Pebble {
        /// The least gap: a figure from its label.
        space_xs: f32 = 2.0,
        /// A small gap: a glyph from its words.
        space_s: f32 = 4.0,
        /// A row's inset above and below its words.
        space_m: f32 = 6.0,
        /// A card's inset.
        space_l: f32 = 8.0,
        /// A large gap.
        space_xl: f32 = 12.0,
        /// The largest gap.
        space_xxl: f32 = 16.0,
        /// From the window's edges to its words.
        page_margin: f32 = 6.0,
        /// One part from the next.
        section_gap: f32 = 4.0,
        /// A card's corners.
        card_corner: f32 = 4.0,
        /// A small thing's corners: a meter's bar.
        corner: f32 = 2.0,
        /// A line of Gothic, as a multiple of its size.
        line_height: f32 = 1.25,
        /// How far Gothic draws below its frame's top: a row lifts its words by it.
        text_lift: f32 = 4.0,
        /// A list's row: its title over the line under it.
        row_height: f32 = 34.0,
        /// A list's section heading.
        header_height: f32 = 18.0,
        /// A meter's bar.
        progress_height: f32 = 6.0,
        /// A meter's track, under its bar.
        track_height: f32 = 2.0,
        /// An action bar's glyph, a side.
        action_glyph: f32 = 18.0,
        /// A glyph's stroke, in eighths of Lucide's units of its 24 (16 is Lucide's own).
        glyph_stroke: f32 = 2.5,
        /// Gothic's size for `large-title` words (snapped to the sizes it comes in).
        type_large_title: f32 = 28.0,
        /// Gothic's size for `title` words (snapped to the sizes it comes in).
        type_title: f32 = 24.0,
        /// Gothic's size for `headline` words (snapped to the sizes it comes in).
        type_headline: f32 = 18.0,
        /// Gothic's size for `body` words (snapped to the sizes it comes in).
        type_body: f32 = 18.0,
        /// Gothic's size for `subheadline` words (snapped to the sizes it comes in).
        type_subheadline: f32 = 18.0,
        /// Gothic's size for `footnote` words (snapped to the sizes it comes in).
        type_footnote: f32 = 14.0,
        /// Gothic's size for `caption` words (snapped to the sizes it comes in).
        type_caption: f32 = 14.0,
        /// Gothic's size for `figure` words (snapped to the sizes it comes in).
        type_figure: f32 = 28.0,
    }
}
