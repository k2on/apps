//! How a window is laid out: the size classes, every gap, corner and
//! measure a primitive or a part takes, each with its default.

crate::tokens! {
    /// How a window is laid out: every gap, corner and measure (ui/docs/design.md). Widths are dp on Android, pt on Apple's and logical px on the desktop.
    Layout {
        /// Narrower than this (dp, pt or logical px) a window is compact: the sidebar is a tab bar, the split view a stack, the inspector a sheet.
        compact_width: f32 = 600.0,
        /// At least this wide a window is expanded: the split view shows its sidebar, its content and its detail at once.
        expanded_width: f32 = 840.0,
        /// At least this wide the sections are a sidebar; narrower but regular, a tab bar at the top (an iPad upright).
        sidebar_min_width: f32 = 1200.0,
        /// A split view's sidebar, at rest.
        sidebar_width: f32 = 200.0,
        /// A split view's content column beside a detail, at rest.
        content_width: f32 = 360.0,
        /// An inspector at the trailing edge, at rest.
        inspector_width: f32 = 300.0,
        /// A page's readable column on a wide window, centred: its cards, shelves and forms no wider.
        page_width: f32 = 960.0,
        /// A sheet on the Mac, a window over the one that opened it: a grouped form's labels and fields side by side.
        sheet_width: f32 = 520.0,
        /// A sheet on the Mac at its least: it grows to what it holds, up to its window.
        sheet_height: f32 = 560.0,
        /// A dialog in the middle of a wide window: a question, a notice, a form's sheet on the desktop and in the browser.
        dialog_width: f32 = 420.0,
        /// How much of the scrim's colour lies over the page under an overlay, where the toolkit draws its own.
        scrim_opacity: f32 = 0.32,
        /// How much of a tint lies behind what wears it: a tile's ground, a badge's.
        wash_opacity: f32 = 0.16,
        /// A window's toolbar row.
        toolbar_height: f32 = 52.0,
        /// The search field at a toolbar's trailing end.
        search_width: f32 = 320.0,
        /// A column of figures in a table or a budget's row.
        amount_column_width: f32 = 112.0,
        /// A table's column of one mark: a row's cleared mark, a receipt's.
        mark_column_width: f32 = 28.0,
        /// The bar under a row's name that fills toward its goal, beside columns.
        progress_width: f32 = 220.0,
        /// How thick that bar is: a slim line, on every toolkit.
        progress_height: f32 = 4.0,
        /// A line of text as tall as this many times its size (the desktop's: iced's).
        line_height: f32 = 1.3,
        /// The least gap: a figure from its label.
        space_xs: f32 = 4.0,
        /// A small gap: a glyph from its words, chips from each other.
        space_s: f32 = 8.0,
        /// A row's inset above and below its words, and a picture from them.
        space_m: f32 = 12.0,
        /// A card's inset: from its edges to its rows' words.
        space_l: f32 = 16.0,
        /// A large gap: inside a header card, a sheet's sides.
        space_xl: f32 = 24.0,
        /// The largest gap: a first-run page's mark from its words.
        space_xxl: f32 = 32.0,
        /// From a page's edges to its cards (the iPhone's inset grouped list).
        page_margin: f32 = 16.0,
        /// A card's corners.
        card_corner: f32 = 20.0,
        /// A cover's corners, a sheet's row's.
        corner: f32 = 8.0,
        /// The least a card's row is tall.
        row_height: f32 = 44.0,
        /// A page's large title's line, under its toolbar's buttons.
        large_title_height: f32 = 52.0,
        /// From a large title's foot to the page's first card.
        title_below: f32 = 8.0,
        /// Above a section's heading, from the card before it.
        section_gap: f32 = 24.0,
        /// A wide button's height: Continue, Sign In, a form's confirm.
        wide_button_height: f32 = 50.0,
        /// A sheet's bar: its close, its title, its confirm.
        sheet_bar_height: f32 = 56.0,
        /// A searchable dropdown's panel: its search field over its list.
        dropdown_width: f32 = 320.0,
        /// The tallest a searchable dropdown's list grows before it scrolls.
        dropdown_height: f32 = 360.0,
        /// Artwork beside a row's words: a track's cover, a person's face.
        art_row: f32 = 48.0,
        /// Artwork on a shelf's tile; a grid's columns are at least this wide.
        art_shelf: f32 = 148.0,
        /// Artwork beside a page's title: a record's cover.
        art_header: f32 = 132.0,
        /// A glyph's tile: a row's mark, a header card's.
        tile_side: f32 = 32.0,
        /// A trend beside a figure's facts: a summary card's sparkline.
        sparkline_width: f32 = 140.0,
        /// How tall a sparkline is, wherever it is.
        sparkline_height: f32 = 34.0,
        /// A code to scan: Add a Device's QR code, a side.
        code_side: f32 = 220.0,
        /// The most a page's row of wide buttons is across: an album's Play and Shuffle on a wide window.
        actions_width: f32 = 360.0,
        /// The desktop's large title (the phones take the style by name, so Dynamic Type and the font scale grow it).
        type_large_title: f32 = 28.0,
        /// The desktop's title.
        type_title: f32 = 20.0,
        /// The desktop's headline: a card's title, bold.
        type_headline: f32 = 15.0,
        /// The desktop's body text.
        type_body: f32 = 13.0,
        /// The desktop's subheadline: a line under a title.
        type_subheadline: f32 = 12.0,
        /// The desktop's footnote: a note under a part.
        type_footnote: f32 = 12.0,
        /// The desktop's caption: the smallest words.
        type_caption: f32 = 11.0,
        /// The desktop's large figure: a card's amount, bold.
        type_figure: f32 = 28.0,
        /// The desktop's monospaced words: a receipt as it was printed.
        type_mono: f32 = 12.0,
        /// The desktop's and the browser's least step: a line from the next.
        pointer_space_xxs: f32 = 2.0,
        /// The desktop's step between space-xs and space-s: a control's inset.
        pointer_space_s: f32 = 6.0,
        /// The desktop's step between space-s and space-m: a row's inset.
        pointer_space_m: f32 = 10.0,
        /// The desktop's step between space-m and space-l: a card's inset.
        pointer_space_l: f32 = 14.0,
        /// The desktop's step between space-l and space-xl: a summary's figures apart.
        pointer_space_xl: f32 = 18.0,
        /// A hairline: a divider, a field's edge, a table's rule.
        hairline_width: f32 = 1.0,
        /// A focus ring's width.
        focus_width: f32 = 2.0,
        /// A control's corner on the desktop and in the browser: a button, a field.
        control_corner: f32 = 6.0,
        /// The desktop's smallest words: a count in a badge.
        type_caption2: f32 = 10.0,
        /// The desktop's row title.
        type_row: f32 = 14.0,
        /// The desktop's sheet or dialog title.
        type_sheet_title: f32 = 18.0,
        /// A panel's corner on the desktop: a menu, a keys panel, a figure's card.
        panel_corner: f32 = 10.0,
        /// A small thing's corner on the desktop: a bar, a code block.
        inset_corner: f32 = 4.0,
        /// A hairline thing's corner: a slider's rail, a focus ring's.
        hairline_corner: f32 = 2.0,
        /// A toast's corner, a capsule group's.
        large_corner: f32 = 16.0,
        /// A slider's handle.
        handle_radius: f32 = 7.0,
        /// A glyph at a row's start on the desktop.
        row_glyph_size: f32 = 16.0,
        /// A dot: a legend's swatch, a row's unread mark.
        dot_size: f32 = 8.0,
        /// A text caret.
        caret_height: f32 = 16.0,
        /// How soft a raised thing's shadow is: a toast, a dragged row.
        shadow_blur: f32 = 12.0,
        /// A toast at its widest.
        toast_max_width: f32 = 560.0,
        /// From a window's top to its first words where nothing sits above them.
        window_top_inset: f32 = 48.0,
        /// A hero banner's name on the desktop.
        type_hero: f32 = 40.0,
        /// A quote's bar in long-form writing.
        quote_bar_width: f32 = 3.0,
        /// A list's mark in long-form writing.
        list_mark_width: f32 = 22.0,
        /// A rule's room in long-form writing.
        writing_rule_height: f32 = 20.0,
        /// The desktop's hero banner at its tallest.
        hero_tallest: f32 = 486.0,
        /// The desktop's hero banner's column of words.
        hero_column: f32 = 280.0,
        /// A clock's column: a track's length, a scrubber's time.
        clock_width: f32 = 48.0,
        /// The command box, as wide as it is.
        command_width: f32 = 512.0,
        /// The command box's list, at its tallest before it scrolls.
        command_list_height: f32 = 300.0,
        /// The command box's field.
        command_input_height: f32 = 48.0,
        /// A heading among the command box's rows.
        command_heading_height: f32 = 28.0,
        /// A row of the command box.
        command_row_height: f32 = 34.0,
        /// The command box with nothing found.
        command_empty_height: f32 = 68.0,
        /// A toolbar's glyph on the desktop.
        bar_glyph_size: f32 = 17.0,
        /// A toolbar's button on the desktop.
        bar_button_size: f32 = 30.0,
        /// A goal's bar's column beside a row's figures on the desktop.
        meter_column_width: f32 = 96.0,
        /// How far a scrolled edge fades on the desktop.
        edge_fade: f32 = 28.0,
        /// A figure on a tile on the desktop.
        tile_figure_size: f32 = 22.0,
        /// How far a row is swiped to do what it offers, on the desktop.
        swipe_far: f32 = 160.0,
        /// How far a swipe stretches past its action before it holds.
        swipe_stretch: f32 = 180.0,
        /// How far a two-finger swipe goes back a page.
        swipe_line: f32 = 40.0,
        /// A glyph beside words on the desktop.
        glyph_size: f32 = 15.0,
        /// The account's face in a toolbar.
        account_size: f32 = 28.0,
        /// A sheet along a narrow window's foot, at its widest.
        compact_sheet_width: f32 = 384.0,
        /// A sheet's header: its grabber, its title and their gaps.
        sheet_header_height: f32 = 48.0,
        /// A menu at its narrowest.
        menu_min_width: f32 = 198.0,
        /// A menu at its widest.
        menu_max_width: f32 = 420.0,
        /// A scrollbar on the desktop.
        scrollbar_width: f32 = 10.0,
        /// The keys' column of the panel of what a key does next.
        keys_width: f32 = 56.0,
        /// The now-playing bar's cover on a narrow window.
        compact_art: f32 = 28.0,
        /// A dialog's inset on the desktop.
        dialog_padding: f32 = 20.0,
        /// A dialog's corner on the desktop.
        dialog_corner: f32 = 12.0,
        /// A search field on the desktop.
        search_height: f32 = 34.0,
        /// How far a row moves before a drag starts.
        drag_threshold: f32 = 4.0,
        /// A picker's list at its narrowest.
        picker_min_width: f32 = 180.0,
        /// A picker's list at its widest.
        picker_max_width: f32 = 340.0,
        /// A picker's list at its tallest before it scrolls.
        picker_max_height: f32 = 420.0,
        /// Long-form writing's column at its widest.
        writing_measure: f32 = 680.0,
        /// Long-form writing's words on the desktop.
        type_writing: f32 = 15.0,
        /// A line chart's title figure on the desktop.
        type_line_title: f32 = 22.0,
        /// How much of the words' colour quiet words are on the desktop.
        quiet_opacity: f32 = 0.65,
        /// The words' colour behind what the pointer is over.
        hover_opacity: f32 = 0.05,
        /// The words' colour behind what is held down.
        press_opacity: f32 = 0.1,
    }
}

impl Layout {
    /// Refuse a layout whose size classes cannot be.
    pub fn check(&self) -> Result<(), &'static str> {
        if !(self.compact_width < self.expanded_width && self.expanded_width <= self.sidebar_min_width) {
            return Err("compact-width < expanded-width ≤ sidebar-min-width");
        }
        Ok(())
    }
}
