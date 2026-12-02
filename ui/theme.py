#!/usr/bin/env python3
# The theme's generator and its contrast check: ui/theme.toml, the one
# place a colour, a motion or a measure of a window is written down, said in each platform's language.
#
#   theme.py write [ROOT]   # the generated files, under ROOT (the repository's root by default)
#   theme.py contrast       # every text colour on every ground it is drawn on, at WCAG's ratio
#
# `nix run .#update-theme` is the first, from the repository's root;
# `checks.theme` runs it into a directory of its own and compares, and
# `checks.theme-contrast` is the second. Python's standard library only, so
# the checks need nothing but the interpreter. The browser's is CSS
# (ui/rust/web/theme.css): variables, springs as `linear()`, size classes.
import json
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = os.path.join(HERE, "theme.toml")

# Where each generated file goes, from the repository's root.
KOTLIN = "ui/kotlin/src/dev/arkui/Tokens.kt"
SWIFT_CORE = "ui/swift/Sources/ArkUICore/Tokens.swift"
SWIFT_UI = "ui/swift/Sources/ArkUI/Colors.swift"
RUST = "ui/rust/arkui/src/tokens.rs"
KOTLIN_MOTION = "ui/kotlin/static/dev/arkui/MotionTokens.kt"
SWIFT_MOTION = "ui/swift/Sources/ArkUICore/MotionTokens.swift"
RUST_MOTION = "ui/rust/arkui/src/motion_tokens.rs"
KOTLIN_LAYOUT = "ui/kotlin/static/dev/arkui/LayoutTokens.kt"
# The tokens are ArkUI's Kotlin beside ui/kotlin/src, one of two source sets:
# ui/kotlin/static (the `const val`s, every app's) or, for an app that takes
# the dynamic theme, ui/kotlin/dynamic (ui/docs/theme.md).
KOTLIN_DYNAMIC_MOTION = "ui/kotlin/dynamic/dev/arkui/MotionTokens.kt"
KOTLIN_DYNAMIC_LAYOUT = "ui/kotlin/dynamic/dev/arkui/LayoutTokens.kt"
SWIFT_LAYOUT = "ui/swift/Sources/ArkUICore/LayoutTokens.swift"
RUST_LAYOUT = "ui/rust/arkui/src/layout_tokens.rs"
CSS = "ui/rust/web/theme.css"
PEBBLE = "ui/pebble/host/rust/src/tokens.rs"

# The layout tokens, in the order they are written, and each one's sentence.
LAYOUT = {
    "compact-width": "Narrower than this (dp, pt or logical px) a window is compact: the sidebar is a tab bar, the split view a stack, the inspector a sheet.",
    "expanded-width": "At least this wide a window is expanded: the split view shows its sidebar, its content and its detail at once.",
    "sidebar-min-width": "At least this wide the sections are a sidebar; narrower but regular, a tab bar at the top (an iPad upright).",
    "sidebar-width": "A split view's sidebar, at rest.",
    "content-width": "A split view's content column beside a detail, at rest.",
    "inspector-width": "An inspector at the trailing edge, at rest.",
    "page-width": "A page's readable column on a wide window, centred: its cards, shelves and forms no wider.",
    "sheet-width": "A sheet on the Mac, a window over the one that opened it: a grouped form's labels and fields side by side.",
    "sheet-height": "A sheet on the Mac at its least: it grows to what it holds, up to its window.",
    "dialog-width": "A dialog in the middle of a wide window: a question, a notice, a form's sheet on the desktop and in the browser.",
    "scrim-opacity": "How much of the scrim's colour lies over the page under an overlay, where the toolkit draws its own.",
    "wash-opacity": "How much of a tint lies behind what wears it: a tile's ground, a badge's.",
    "toolbar-height": "A window's toolbar row.",
    "search-width": "The search field at a toolbar's trailing end.",
    "amount-column-width": "A column of figures in a table or a budget's row.",
    "mark-column-width": "A table's column of one mark: a row's cleared mark, a receipt's.",
    "progress-width": "The bar under a row's name that fills toward its goal, beside columns.",
    "progress-height": "How thick that bar is: a slim line, on every toolkit.",
    "line-height": "A line of text as tall as this many times its size (the desktop's: iced's).",
    "space-xs": "The least gap: a figure from its label.",
    "space-s": "A small gap: a glyph from its words, chips from each other.",
    "space-m": "A row's inset above and below its words, and a picture from them.",
    "space-l": "A card's inset: from its edges to its rows' words.",
    "space-xl": "A large gap: inside a header card, a sheet's sides.",
    "space-xxl": "The largest gap: a first-run page's mark from its words.",
    "page-margin": "From a page's edges to its cards (the iPhone's inset grouped list).",
    "card-corner": "A card's corners.",
    "corner": "A cover's corners, a sheet's row's.",
    "row-height": "The least a card's row is tall.",
    "large-title-height": "A page's large title's line, under its toolbar's buttons.",
    "title-below": "From a large title's foot to the page's first card.",
    "section-gap": "Above a section's heading, from the card before it.",
    "wide-button-height": "A wide button's height: Continue, Sign In, a form's confirm.",
    "sheet-bar-height": "A sheet's bar: its close, its title, its confirm.",
    "dropdown-width": "A searchable dropdown's panel: its search field over its list.",
    "dropdown-height": "The tallest a searchable dropdown's list grows before it scrolls.",
    "art-row": "Artwork beside a row's words: a track's cover, a person's face.",
    "art-shelf": "Artwork on a shelf's tile; a grid's columns are at least this wide.",
    "art-header": "Artwork beside a page's title: a record's cover.",
    "tile-side": "A glyph's tile: a row's mark, a header card's.",
    "sparkline-width": "A trend beside a figure's facts: a summary card's sparkline.",
    "sparkline-height": "How tall a sparkline is, wherever it is.",
    "code-side": "A code to scan: Add a Device's QR code, a side.",
    "actions-width": "The most a page's row of wide buttons is across: an album's Play and Shuffle on a wide window.",
    "type-large-title": "The desktop's large title (the phones take the style by name, so Dynamic Type and the font scale grow it).",
    "type-title": "The desktop's title.",
    "type-headline": "The desktop's headline: a card's title, bold.",
    "type-body": "The desktop's body text.",
    "type-subheadline": "The desktop's subheadline: a line under a title.",
    "type-footnote": "The desktop's footnote: a note under a part.",
    "type-caption": "The desktop's caption: the smallest words.",
    "type-figure": "The desktop's large figure: a card's amount, bold.",
    "type-mono": "The desktop's monospaced words: a receipt as it was printed.",
    "pointer-space-xxs": "The desktop's and the browser's least step: a line from the next.",
    "pointer-space-s": "The desktop's step between space-xs and space-s: a control's inset.",
    "pointer-space-m": "The desktop's step between space-s and space-m: a row's inset.",
    "pointer-space-l": "The desktop's step between space-m and space-l: a card's inset.",
    "pointer-space-xl": "The desktop's step between space-l and space-xl: a summary's figures apart.",
    "hairline-width": "A hairline: a divider, a field's edge, a table's rule.",
    "focus-width": "A focus ring's width.",
    "control-corner": "A control's corner on the desktop and in the browser: a button, a field.",
    "type-caption2": "The desktop's smallest words: a count in a badge.",
    "type-row": "The desktop's row title.",
    "type-sheet-title": "The desktop's sheet or dialog title.",
    "panel-corner": "A panel's corner on the desktop: a menu, a keys panel, a figure's card.",
    "inset-corner": "A small thing's corner on the desktop: a bar, a code block.",
    "hairline-corner": "A hairline thing's corner: a slider's rail, a focus ring's.",
    "large-corner": "A toast's corner, a capsule group's.",
    "handle-radius": "A slider's handle.",
    "row-glyph-size": "A glyph at a row's start on the desktop.",
    "dot-size": "A dot: a legend's swatch, a row's unread mark.",
    "caret-height": "A text caret.",
    "shadow-blur": "How soft a raised thing's shadow is: a toast, a dragged row.",
    "toast-max-width": "A toast at its widest.",
    "window-top-inset": "From a window's top to its first words where nothing sits above them.",
    "type-hero": "A hero banner's name on the desktop.",
    "quote-bar-width": "A quote's bar in long-form writing.",
    "list-mark-width": "A list's mark in long-form writing.",
    "writing-rule-height": "A rule's room in long-form writing.",
    "hero-tallest": "The desktop's hero banner at its tallest.",
    "hero-column": "The desktop's hero banner's column of words.",
    "clock-width": "A clock's column: a track's length, a scrubber's time.",
    "command-width": "The command box, as wide as it is.",
    "command-list-height": "The command box's list, at its tallest before it scrolls.",
    "command-input-height": "The command box's field.",
    "command-heading-height": "A heading among the command box's rows.",
    "command-row-height": "A row of the command box.",
    "command-empty-height": "The command box with nothing found.",
    "bar-glyph-size": "A toolbar's glyph on the desktop.",
    "bar-button-size": "A toolbar's button on the desktop.",
    "meter-column-width": "A goal's bar's column beside a row's figures on the desktop.",
    "edge-fade": "How far a scrolled edge fades on the desktop.",
    "tile-figure-size": "A figure on a tile on the desktop.",
    "swipe-far": "How far a row is swiped to do what it offers, on the desktop.",
    "swipe-stretch": "How far a swipe stretches past its action before it holds.",
    "swipe-line": "How far a two-finger swipe goes back a page.",
    "glyph-size": "A glyph beside words on the desktop.",
    "account-size": "The account's face in a toolbar.",
    "compact-sheet-width": "A sheet along a narrow window's foot, at its widest.",
    "sheet-header-height": "A sheet's header: its grabber, its title and their gaps.",
    "menu-min-width": "A menu at its narrowest.",
    "menu-max-width": "A menu at its widest.",
    "scrollbar-width": "A scrollbar on the desktop.",
    "keys-width": "The keys' column of the panel of what a key does next.",
    "compact-art": "The now-playing bar's cover on a narrow window.",
    "dialog-padding": "A dialog's inset on the desktop.",
    "dialog-corner": "A dialog's corner on the desktop.",
    "search-height": "A search field on the desktop.",
    "drag-threshold": "How far a row moves before a drag starts.",
    "picker-min-width": "A picker's list at its narrowest.",
    "picker-max-width": "A picker's list at its widest.",
    "picker-max-height": "A picker's list at its tallest before it scrolls.",
    "writing-measure": "Long-form writing's column at its widest.",
    "type-writing": "Long-form writing's words on the desktop.",
    "type-line-title": "A line chart's title figure on the desktop.",
    "quiet-opacity": "How much of the words' colour quiet words are on the desktop.",
    "hover-opacity": "The words' colour behind what the pointer is over.",
    "press-opacity": "The words' colour behind what is held down.",
}

# Pebble's own layout tokens ([layout]'s `pebble-*`), in the order they are
# written, and each one's sentence: what ark-pebble's generated screens are
# laid out by (ui/docs/pebble.md). In pixels, but the line's height.
PEBBLE_LAYOUT = {
    "pebble-space-xs": "The least gap: a figure from its label.",
    "pebble-space-s": "A small gap: a glyph from its words.",
    "pebble-space-m": "A row's inset above and below its words.",
    "pebble-space-l": "A card's inset.",
    "pebble-space-xl": "A large gap.",
    "pebble-space-xxl": "The largest gap.",
    "pebble-page-margin": "From the window's edges to its words.",
    "pebble-section-gap": "One part from the next.",
    "pebble-card-corner": "A card's corners.",
    "pebble-corner": "A small thing's corners: a meter's bar.",
    "pebble-line-height": "A line of Gothic, as a multiple of its size.",
    "pebble-text-lift": "How far Gothic draws below its frame's top: a row lifts its words by it.",
    "pebble-row-height": "A list's row: its title over the line under it.",
    "pebble-header-height": "A list's section heading.",
    "pebble-progress-height": "A meter's bar.",
    "pebble-track-height": "A meter's track, under its bar.",
    "pebble-action-glyph": "An action bar's glyph, a side.",
    "pebble-glyph-stroke": "A glyph's stroke, in eighths of Lucide's units of its 24 (16 is Lucide's own).",
}
# The type styles, as ark_app::view::TextStyle has them, and whether each
# is bold (`TextStyle::bold`).
PEBBLE_TYPE = {
    "large-title": True,
    "title": True,
    "headline": True,
    "body": False,
    "subheadline": False,
    "footnote": False,
    "caption": False,
    "figure": True,
}
# The sizes Pebble's system face, Gothic, comes in.
GOTHIC = (9, 14, 18, 24, 28)

# The motion tokens, in the order they are written, and each one's sentence.
MOTION = {
    "stiffness": "The one stiffness every move rides: a page, the player, a sheet, a row.",
    "move": "The damping of a move nothing threw: arrives and stops.",
    "momentum": "The damping of a move a flick threw: its momentum spending itself.",
    "size": "The damping of how large a thing is and what of it shows: never past its size.",
    "fade-stiffness": "The stiffness of a fade, a hover, and the stand-in when motion is reduced.",
    "rest": "Where a 0..1 progress counts as there.",
    "rest-px": "Where a move in pixels counts as there.",
    "cap-ms": "The most a settle may take, in milliseconds.",
    "flick": "A release at least this fast, a second, was a flick.",
    "deceleration": "How much of its speed a projected release keeps each millisecond.",
    "snappy": "The same, for a release that decides an act: a skip, going back.",
    "skip": "A sideways swipe at least this share of what was swiped, where it was going, skips.",
    "preview": "The most a back gesture's preview comes, as a share of what it previews.",
    "give": "How much of the gesture brings the preview 63% of the way.",
    "press": "How small a pressed cover or chip gives.",
    "enter-scale": "The least a thing scales from when it enters.",
    "rubber-band": "How hard a drag past its edge pulls back: Apple's rubber band's constant.",
    "lift": "How large a row held to be dragged grows.",
    "dim-lead": "How far open a dialog is when the page under it is all the way dimmed.",
    "zoom-max": "The most a pinched photo grows, as a multiple of the size it is fitted at.",
    "zoom-tap": "What a double tap zooms a photo to.",
    "shift": "How far a page or a step slides as it comes or goes, as a share of its width.",
    "paused-scale": "How small a cover is drawn while what it plays is paused.",
    "rise": "How far a thing that comes in where it stays rises as it comes: a nudge.",
    "band-resistance": "How hard a scroll past its end is pulled: Gecko's resistance, 1/this of a pixel at the edge.",
    "band-gain": "How many of Gecko's pixels of pull one trackpad pixel is.",
    "band-step": "The most one move draws a band further, in pixels.",
    "band-stiffness": "The stiffness a band springs back on: Firefox's overscroll spring.",
    "band-damping": "The damping a band springs back with: a touch over critically damped.",
    "band-throw": "The share of a release's speed a band springs back set off at.",
    "band-fling-max": "The fastest a band springs back set off, a second.",
    "band-rest": "Within this of the edge, in pixels, a band has sprung back.",
    "coast-stop": "A coast slower than this, a second, has stopped.",
    "coast-min": "A release slower than this, a second, does not coast.",
    "velocity-ms": "How far back a release's speed is read from its moves, in milliseconds.",
    "velocity-gap-ms": "A pause this long between a drag's moves, in milliseconds, means it had stopped.",
    "lift-ms": "With no word from the system, a trackpad still this long has been let go, in milliseconds.",
    "band-lift-ms": "The same, while it is pulled past an end, in milliseconds.",
    "coast-spent": "A lift seen only by its stillness, slower than this share of the gesture's fastest, has run down by itself: no coast after it.",
}

# The roles of one side, in the order they are written, and each one's
# sentence for the generated code's documentation.
NEUTRAL = {
    "background": "The page.",
    "surface": "A plane over the page: a sheet, a card, a bar.",
    "container-lowest": "The faintest step a container takes off the page.",
    "container-low": "A container one step off the page.",
    "container": "A container: a field, a grouped list's rows.",
    "container-high": "A container a step further: a chip, a track.",
    "container-highest": "The furthest step: a pressed row, a meter's track.",
    "glass": "The fill of a glass chip, menu and sheet.",
    "outline": "The edge of a control: a field, an unchecked box.",
    "hairline": "A divider, and a cover's edge.",
    "ink": "Text.",
    "quiet": "Secondary text: a subtitle, a count, a caption.",
    "disabled": "What cannot be pressed.",
    "scrim": "What dims the page under a dialog.",
    "paper": "A slip of paper (a receipt as it was printed): white on either side.",
    "on-paper": "What is printed on paper.",
    "inverse-surface": "A snackbar: the other side's surface.",
    "inverse-ink": "Text on the inverse surface.",
}
SIGNAL = {
    "error": "Wrong: an error, an overspent amount.",
    "on-error": "What is written on the error colour.",
    "error-container": "A quiet container for an error.",
    "on-error-container": "What is written on that.",
    "caution": "Worth a look: an amount short of its target.",
    "on-caution": "What is written on the caution colour.",
    "caution-container": "A quiet container for a caution.",
    "on-caution-container": "What is written on that.",
    "positive": "Good: money with a job, a goal met.",
}
ACCENT = {
    "accent": "The accent: a filled button, a slider, a selected tab.",
    "on-accent": "What is written on the accent.",
    "accent-text": "The accent as text: a link, the row playing.",
    "accent-container": "A quiet container in the accent.",
    "on-accent-container": "What is written on that.",
}
HEADER = "Generated by `nix run .#update-theme` from ui/theme.toml: edit that, then run it."


def load():
    with open(SOURCE, "rb") as f:
        t = tomllib.load(f)
    for side in ("light", "dark"):
        for name in NEUTRAL:
            assert name in t["neutral"][side], f"neutral.{side} has no {name}"
        for name in SIGNAL:
            assert name in t["signal"][side], f"signal.{side} has no {name}"
        for a, accent in t["accent"].items():
            for name in ACCENT:
                assert name in accent[side], f"accent.{a}.{side} has no {name}"
    for a, accent in t["accent"].items():
        assert accent["art"] in t["art"], f"accent.{a} names art {accent['art']}, which is not there"
    for art, sets in t["art"].items():
        for side in ("light", "dark"):
            assert SQUARES % len(sets[side]) == 0, f"art.{art}.{side} has {len(sets[side])} squares, which does not divide {SQUARES}"
    assert len(t["chart"]["light"]) == len(t["chart"]["dark"]), "chart has a different number of colours on each side"
    for side in ("light", "dark"):
        for c in t["chart"][side]:
            rgb(c)
    return t


def rgb(hex_):
    h = hex_.lstrip("#")
    assert len(h) == 6, f"{hex_} is not #RRGGBB"
    return tuple(int(h[i : i + 2], 16) for i in (0, 2, 4))


def camel(name):
    head, *rest = name.split("-")
    return head + "".join(w.capitalize() for w in rest)


def pascal(name):
    return "".join(w.capitalize() for w in name.split("-"))


def screaming(name):
    return name.upper().replace("-", "_")


def side_colors(t, side):
    """Every shared role of one side: the neutrals then the signals."""
    return {**t["neutral"][side], **t["signal"][side]}


def roles():
    return {**NEUTRAL, **SIGNAL}


# Contrast, as WCAG 2 has it: the relative luminance of each, and their ratio.
def luminance(hex_):
    def linear(c):
        c /= 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    r, g, b = (linear(c) for c in rgb(hex_))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(a, b):
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def over(top, bottom, alpha):
    """`top` laid over `bottom` at `alpha`, as the player's wash is."""
    return "#" + "".join(f"{round(alpha * x + (1 - alpha) * y):02X}" for x, y in zip(rgb(top), rgb(bottom)))


def wash(t, side):
    return over(t["wash"]["cover"], t["neutral"][side]["background"], t["wash"][side])


def contrast(t):
    """Every pair the rule names, as (side, accent, fg role, bg role, fg, bg, ratio, floor)."""
    rule = t["contrast"]
    pairs = []
    for side in ("light", "dark"):
        shared = side_colors(t, side)
        for a, accent in t["accent"].items():
            colors = {**shared, **accent[side], "wash": wash(t, side)}
            seen = set()

            def add(fg, bg, floor):
                key = (fg, bg)
                # The shared pairs are the same under every accent: read once, under the first.
                if key in seen or (a != next(iter(t["accent"])) and fg not in ACCENT and bg not in ACCENT and bg != "wash"):
                    return
                seen.add(key)
                shared_pair = fg not in ACCENT and bg not in ACCENT and bg != "wash"
                pairs.append((side, "shared" if shared_pair else a, fg, bg, colors[fg], colors[bg], ratio(colors[fg], colors[bg]), floor))

            for fg in rule["text"]:
                for bg in rule["grounds"]:
                    add(fg, bg, 4.5)
            for fg in rule["wash"]:
                add(fg, "wash", 4.5)
            for fg, bg in rule["on"]:
                add(fg, bg, 4.5)
            for fg, bg in rule["large"]:
                add(fg, bg, 3.0)
        # The chart's colours are every app's: read once, as shared pairs.
        for i, c in enumerate(t["chart"][side]):
            for bg in rule["chart"]:
                pairs.append((side, "shared", f"chart-{i}", bg, c, shared[bg], ratio(c, shared[bg]), 3.0))
    return pairs


def check_contrast():
    t = load()
    failed = 0
    for side, a, fg, bg, cf, cb, r, floor in contrast(t):
        bad = r < floor
        failed += bad
        mark = "FAIL" if bad else "ok  "
        print(f"{mark} {side:5} {a:6} {fg:21} {cf} on {bg:18} {cb}  {r:5.2f}:1 (needs {floor}:1)")
    if failed:
        print(f"{failed} pairs are under their ratio: change ui/theme.toml, then nix run .#update-theme", file=sys.stderr)
        sys.exit(1)
    print("every pair is legible")


# Kotlin: ui/kotlin, the Material scheme each app is drawn in.
def kotlin_color(hex_):
    return f"Color(0xFF{hex_.lstrip('#').upper()})"


def kotlin(t):
    shared = roles()
    out = [f"// {HEADER}", "//"]
    out += [
        "// The theme every app on Android is drawn in: the neutrals and signals all",
        "// share (`Tokens`), each app's accent (`Accent`), and the Material scheme",
        "// made of the two (`arkuiScheme`), which is the only scheme an app's",
        "// screens are drawn in. The roles are ui/README.md's.",
        "package dev.arkui",
        "",
        "import androidx.compose.material3.ColorScheme",
        "import androidx.compose.material3.darkColorScheme",
        "import androidx.compose.material3.lightColorScheme",
        "import androidx.compose.runtime.Immutable",
        "import androidx.compose.ui.graphics.Color",
        "",
        "/** One side of what every app shares: the neutrals and the signals. */",
        "@Immutable",
        "public class Neutrals internal constructor(",
    ]
    for name, doc in shared.items():
        out.append(f"    /** {doc} */")
        out.append(f"    public val {camel(name)}: Color,")
    out.append(")")
    out.append("")
    out.append("/** The shared colours, both sides. */")
    out.append("public object Tokens {")
    for side in ("light", "dark"):
        colors = side_colors(t, side)
        out.append(f"    public val {side.capitalize()}: Neutrals =")
        out.append("        Neutrals(")
        for name in shared:
            out.append(f"            {camel(name)} = {kotlin_color(colors[name])},")
        out.append("        )")
        out.append("")
    out.append("    /** The side asked for. */")
    out.append("    public fun of(dark: Boolean): Neutrals = if (dark) Dark else Light")
    out.append("")
    out.append("    /** How much of the cover shows through behind the full player. */")
    out.append(f"    public fun washOpacity(dark: Boolean): Float = if (dark) {t['wash']['dark']}f else {t['wash']['light']}f")
    out.append("}")
    out.append("")
    out.append("/** A chart's colours, in the order its parts take them: the largest first. */")
    out.append("public object ChartColors {")
    for side in ("light", "dark"):
        out.append(f"    public val {side.capitalize()}: List<Color> =")
        out.append("        listOf(")
        for c in t["chart"][side]:
            out.append(f"            {kotlin_color(c)},")
        out.append("        )")
        out.append("")
    out.append("    /** The side asked for. */")
    out.append("    public fun of(dark: Boolean): List<Color> = if (dark) Dark else Light")
    out.append("}")
    out.append("")
    out.append("/** One side of an app's accent. */")
    out.append("@Immutable")
    out.append("public class AccentColors internal constructor(")
    for name, doc in ACCENT.items():
        out.append(f"    /** {doc} */")
        out.append(f"    public val {camel(name)}: Color,")
    out.append(")")
    out.append("")
    out.append("/** The derived squares' gradients, as each one's two stops. */")
    out.append("internal object ArtSets {")
    for art, sets in t["art"].items():
        for side in ("light", "dark"):
            out.append(f"    val {pascal(art)}{side.capitalize()}: List<Pair<Color, Color>> =")
            out.append("        listOf(")
            for a, b in sets[side]:
                out.append(f"            {kotlin_color(a)} to {kotlin_color(b)},")
            out.append("        )")
    out.append("}")
    out.append("")
    out.append("/** An app's accent: the one colour that is the app's own, and the squares it draws. */")
    out.append("public enum class Accent {")
    names = list(t["accent"])
    for i, a in enumerate(names):
        out.append(f"    {pascal(a)}{',' if i < len(names) - 1 else ';'}")
    out.append("")
    out.append("    /** The accent for the side asked. */")
    out.append("    public fun colors(dark: Boolean): AccentColors =")
    out.append("        when (this) {")
    for a, accent in t["accent"].items():
        out.append(f"            {pascal(a)} -> if (dark) {pascal(a)}Dark else {pascal(a)}Light")
    out.append("        }")
    out.append("")
    out.append("    /** The derived squares' gradients for the side asked. */")
    out.append("    public fun art(dark: Boolean): List<Pair<Color, Color>> =")
    out.append("        when (this) {")
    for a, accent in t["accent"].items():
        art = pascal(accent["art"])
        out.append(f"            {pascal(a)} -> if (dark) ArtSets.{art}Dark else ArtSets.{art}Light")
    out.append("        }")
    out.append("}")
    out.append("")
    for a, accent in t["accent"].items():
        for side in ("light", "dark"):
            out.append(f"private val {pascal(a)}{side.capitalize()} =")
            out.append("    AccentColors(")
            for name in ACCENT:
                out.append(f"        {camel(name)} = {kotlin_color(accent[side][name])},")
            out.append("    )")
            out.append("")
    out.append("/**")
    out.append(" * The Material scheme an app is drawn in: the shared neutrals and signals, with `accent` in")
    out.append(" * the primary slots, a neutral grey in the secondary (so a tonal button on an accent card")
    out.append(" * still shows) and the caution in the tertiary. Nothing is tinted by elevation (`surfaceTint`")
    out.append(" * is the surface), and `surfaceBright` is the glass.")
    out.append(" */")
    out.append("public fun arkuiScheme(accent: Accent, dark: Boolean): ColorScheme {")
    out.append("    val n = Tokens.of(dark)")
    out.append("    val a = accent.colors(dark)")
    out.append("    val inverse = accent.colors(!dark).accent")
    out.append("    return if (dark) {")
    out.append("        darkColorScheme(")
    out += [f"            {k} = {v}," for k, v in scheme_args(dark=True)]
    out.append("        )")
    out.append("    } else {")
    out.append("        lightColorScheme(")
    out += [f"            {k} = {v}," for k, v in scheme_args(dark=False)]
    out.append("        )")
    out.append("    }")
    out.append("}")
    return "\n".join(out) + "\n"


def scheme_args(dark):
    """The arguments of Material's scheme, slot by slot."""
    args = [
        ("primary", "a.accent"),
        ("onPrimary", "a.onAccent"),
        ("primaryContainer", "a.accentContainer"),
        ("onPrimaryContainer", "a.onAccentContainer"),
        ("inversePrimary", "inverse"),
        ("secondary", "n.quiet"),
        ("onSecondary", "n.background"),
        ("secondaryContainer", "n.containerHighest"),
        ("onSecondaryContainer", "n.ink"),
        ("tertiary", "n.caution"),
        ("onTertiary", "n.onCaution"),
        ("tertiaryContainer", "n.cautionContainer"),
        ("onTertiaryContainer", "n.onCautionContainer"),
        ("background", "n.background"),
        ("onBackground", "n.ink"),
        ("surface", "n.surface"),
        ("onSurface", "n.ink"),
        ("surfaceVariant", "n.containerHigh"),
        ("onSurfaceVariant", "n.quiet"),
        ("surfaceTint", "n.surface"),
        ("inverseSurface", "n.inverseSurface"),
        ("inverseOnSurface", "n.inverseInk"),
        ("error", "n.error"),
        ("onError", "n.onError"),
        ("errorContainer", "n.errorContainer"),
        ("onErrorContainer", "n.onErrorContainer"),
        ("outline", "n.outline"),
        ("outlineVariant", "n.hairline"),
        ("scrim", "n.scrim"),
        ("surfaceBright", "n.glass"),
        ("surfaceDim", "n.background" if dark else "n.containerHighest"),
        ("surfaceContainer", "n.container"),
        ("surfaceContainerHigh", "n.containerHigh"),
        ("surfaceContainerHighest", "n.containerHighest"),
        ("surfaceContainerLow", "n.containerLow"),
        ("surfaceContainerLowest", "n.containerLowest"),
    ]
    return args


# Swift: ui/swift, its Foundation half and its SwiftUI half.
def swift_hex(hex_):
    return "0x" + hex_.lstrip("#").upper()


def swift_core(t):
    shared = roles()
    out = [f"// {HEADER}", "//"]
    out += [
        "// The theme's numbers, Foundation alone, so Linux builds them: the colours",
        "// every app shares, each app's accent and the derived squares, as",
        "// `0xRRGGBB` for each side. ArkUI's `Color` tokens are made of these.",
        "",
        "/// A colour for each side, as `0xRRGGBB`.",
        "public struct Sides: Equatable, Sendable {",
        "    public let light: UInt32",
        "    public let dark: UInt32",
        "",
        "    public init(light: UInt32, dark: UInt32) {",
        "        self.light = light",
        "        self.dark = dark",
        "    }",
        "",
        "    /// The colour for one side.",
        "    public func of(dark: Bool) -> UInt32 { dark ? self.dark : light }",
        "}",
        "",
        "/// The colours every app shares: the neutrals and the signals.",
        "public enum Tokens {",
    ]
    light, dark = side_colors(t, "light"), side_colors(t, "dark")
    for name, doc in shared.items():
        out.append(f"    /// {doc}")
        out.append(f"    public static let {camel(name)} = Sides(light: {swift_hex(light[name])}, dark: {swift_hex(dark[name])})")
    out.append("    /// How much of the cover shows through behind the full player.")
    out.append(f"    public static func washOpacity(dark: Bool) -> Double {{ dark ? {t['wash']['dark']} : {t['wash']['light']} }}")
    out.append("}")
    out.append("")
    out.append("/// A chart's colours, in the order its parts take them: the largest first.")
    out.append("public enum ChartTokens {")
    out.append("    public static let series: [Sides] = [")
    for lc, dc in zip(t["chart"]["light"], t["chart"]["dark"]):
        out.append(f"        Sides(light: {swift_hex(lc)}, dark: {swift_hex(dc)}),")
    out.append("    ]")
    out.append("}")
    out.append("")
    out.append("/// An app's accent: the one colour that is the app's own, and the squares it draws.")
    out.append("public struct AccentSet: Equatable, Sendable {")
    for name, doc in ACCENT.items():
        out.append(f"    /// {doc}")
        out.append(f"    public let {camel(name)}: Sides")
    out.append("    /// The derived squares it draws.")
    out.append("    public let squares: Squares")
    out.append("")
    for a, accent in t["accent"].items():
        out.append(f"    public static let {camel(a)} = AccentSet(")
        for name in ACCENT:
            out.append(f"        {camel(name)}: Sides(light: {swift_hex(accent['light'][name])}, dark: {swift_hex(accent['dark'][name])}),")
        out.append(f"        squares: .{camel(accent['art'])}")
        out.append("    )")
    out.append("}")
    out.append("")
    out.append("extension Squares {")
    for art, sets in t["art"].items():
        lights = ", ".join(swift_hex(a) for a, _ in sets["light"])
        darks = ", ".join(swift_hex(a) for a, _ in sets["dark"])
        out.append(f"    public static let {camel(art)} = Squares(light: [{lights}], dark: [{darks}])")
    out.append("}")
    return "\n".join(out) + "\n"


def swift_ui(t):
    shared = roles()
    out = [f"// {HEADER}", "//"]
    out += [
        "// The theme as SwiftUI colours: each shared role (`.ink`, `.quiet`, `.page`…)",
        "// and the app's accent (`.accent`, `.accentText`…), each following light",
        "// and dark by itself. They are `ShapeStyle`s where the style is a `Color`,",
        "// so `.foregroundStyle(.quiet)` and `Color.quiet` both read. An app names",
        "// its accent once, before its first view: `Accent.use(.gold)`.",
        "import SwiftUI",
        "",
        "extension Color {",
        "    /// A token's two sides as one colour, following the trait collection.",
        "    public init(_ sides: Sides) {",
        "        self.init(light: sides.light, dark: sides.dark)",
        "    }",
        "}",
        "",
        "/// The accent the app is drawn in. Read as each colour is drawn, so naming it",
        "/// before the first view is enough.",
        "public enum Accent {",
        "    public private(set) static var current: AccentSet = .blue",
        "",
        "    /// Names the app's accent: once, at launch.",
        "    public static func use(_ set: AccentSet) { current = set }",
        "",
        "    static func color(_ pick: @escaping (AccentSet) -> Sides) -> Color {",
        "        Color.dynamic { pick(current).of(dark: $0) }",
        "    }",
        "}",
        "",
        "/// The shared colours, made once.",
        "private enum Made {",
    ]
    for name in shared:
        out.append(f"    static let {camel(name)} = Color(Tokens.{camel(name)})")
    out.append("}")
    out.append("")
    out.append("extension ShapeStyle where Self == Color {")
    for name, doc in shared.items():
        swift_name = swift_role(name)
        out.append(f"    /// {doc}")
        out.append(f"    public static var {swift_name}: Color {{ Made.{camel(name)} }}")
    for name, doc in ACCENT.items():
        out.append(f"    /// {doc}")
        out.append(f"    public static var {camel(name)}: Color {{ Accent.color {{ $0.{camel(name)} }} }}")
    out.append("}")
    out.append("")
    out.append("extension Color {")
    out.append("    /// A chart's colours, in the order its parts take them: the largest first.")
    out.append("    public static let chart: [Color] = ChartTokens.series.map { Color($0) }")
    out.append("}")
    return "\n".join(out) + "\n"


def swift_role(name):
    """A role's Swift name: the page is `.page` and the glass `.glassFill`, since SwiftUI has a `.background` style and a `.glass` button."""
    return {"background": "page", "glass": "glassFill"}.get(name, camel(name))


# Rust: ui/rust/arkui, the desktop's palettes.
def rust_rgb(hex_):
    r, g, b = rgb(hex_)
    return f"rgb(0x{r:02X}, 0x{g:02X}, 0x{b:02X})"


def rust(t):
    out = [f"//! {HEADER}", "//!"]
    out += [
        "//! The theme's palettes for the desktop: one [`Palette`] per accent, each",
        "//! the shared page, ink and signals with that accent, and its squares. An",
        "//! app installs its own ([`crate::theme::install`]); [`BLUE`] is what is",
        "//! drawn when none is.",
        "use crate::theme::Palette;",
        "use iced::Color;",
        "",
        "const fn rgb(r: u8, g: u8, b: u8) -> Color {",
        "    Color::from_rgb8(r, g, b)",
        "}",
        "",
    ]
    for side in ("light", "dark"):
        colors = side_colors(t, side)
        out.append(f"/// The shared colours of the {side} side, by role: for what is drawn on one")
        out.append("/// side whatever the theme, as a receipt's paper is.")
        out.append(f"pub mod {side} {{")
        out.append("    use super::rgb;")
        out.append("    use iced::Color;")
        out.append("")
        for name, doc in roles().items():
            out.append(f"    /// {doc}")
            out.append(f"    pub const {screaming(name)}: Color = {rust_rgb(colors[name])};")
        out.append("}")
        out.append("")
    for side in ("light", "dark"):
        out.append(f"/// A chart's colours on the {side} side, in the order its parts take them: the largest first.")
        out.append(f"pub const CHART_{side.upper()}: [Color; {len(t['chart'][side])}] = [")
        for c in t["chart"][side]:
            out.append(f"    {rust_rgb(c)},")
        out.append("];")
        out.append("")
    for art, sets in t["art"].items():
        for side in ("light", "dark"):
            out.append(f"const {screaming(art)}_{side.upper()}_ART: [[Color; 2]; {len(sets[side])}] = [")
            for a, b in sets[side]:
                out.append(f"    [{rust_rgb(a)}, {rust_rgb(b)}],")
            out.append("];")
            out.append("")
    for a, accent in t["accent"].items():
        out.append(f"/// The {a} accent over the shared neutrals.")
        out.append(f"pub const {screaming(a)}: Palette = Palette {{")
        for side in ("light", "dark"):
            c = {**side_colors(t, side), **accent[side]}
            out.append(f"    {side}: iced::theme::Palette {{")
            for field, role in (("background", "background"), ("text", "ink"), ("primary", "accent"), ("success", "positive"), ("warning", "caution"), ("danger", "error")):
                out.append(f"        {field}: {rust_rgb(c[role])},")
            out.append("    },")
        art = screaming(accent["art"])
        out.append(f"    light_art: &{art}_LIGHT_ART,")
        out.append(f"    dark_art: &{art}_DARK_ART,")
        out.append("};")
        out.append("")
    return "\n".join(out).rstrip() + "\n"


def response(stiffness):
    """A spring's period at unit mass, Apple's `response`: 2π/√k."""
    import math
    return 2 * math.pi / math.sqrt(stiffness)


def motion_values(t):
    m = t["motion"]
    missing = [k for k in MOTION if k not in m]
    if missing:
        sys.exit(f"theme.toml [motion] lacks {', '.join(missing)}")
    return m


def motion_fields(t):
    """`[motion]` as (name, value, sentence), a value an int or a float."""
    m = motion_values(t)
    return [(k, m[k] if isinstance(m[k], int) and not isinstance(m[k], bool) else float(m[k]), doc) for k, doc in MOTION.items()]


def layout_fields(t):
    m = layout_values(t)
    return [(k, float(m[k]), doc) for k, doc in LAYOUT.items()]


# The springs' responses, Apple's period of the spring (2π/√stiffness, in
# seconds): worked out from their stiffness, in a dynamic theme as it is set.
RESPONSES = [("response", "stiffness", "A move's response, Apple's period of the spring: 2π/√stiffness, in seconds."),
             ("fade-response", "fade-stiffness", "A fade's response."),
             ("band-response", "band-stiffness", "A band's response as it springs back.")]


def kotlin_tokens(kind, title, fields, dynamic):
    """One section of the theme as Kotlin. Static: `const val`s, as every
    app has them. Dynamic (`ui/kotlin/dynamic`, ui/docs/theme.md): each a
    getter over the current theme (`CurrentTheme`), Compose state, so what reads
    one is drawn again when a theme is set; and the section as a class a
    theme's JSON is read into."""
    obj, cls = f"{kind.capitalize()}Tokens", f"{kind.capitalize()}Theme"
    kt = lambda v: "Int" if isinstance(v, int) else "Float"
    lit = lambda v: str(v) if isinstance(v, int) else f"{v!r}f"
    out = [f"// {HEADER}", "package dev.arkui", ""]
    if dynamic:
        out += ["import org.json.JSONObject", ""]
    out += [f"/** {title} */", f"public object {obj} {{"]
    for k, v, doc in fields:
        out.append(f"    /** {doc} */")
        if dynamic:
            out.append(f"    public val {screaming(k)}: {kt(v)} get() = CurrentTheme.{kind}.{camel(k)}")
        else:
            out.append(f"    public const val {screaming(k)}: {kt(v)} = {lit(v)}")
    out.append("}")
    if dynamic:
        out += ["", f"/** Every value of `[{kind}]`, as a theme gives them: the theme's own by default. */",
                f"public data class {cls}("]
        out += [f"    val {camel(k)}: {kt(v)} = {lit(v)}," for k, v, _ in fields]
        out += [") {", "    public companion object {",
                f"        /** The section of a theme's JSON (`ui/theme.py json`): each value by its Rust name. */",
                f"        public fun of(o: JSONObject): {cls} = {cls}("]
        for k, v, _ in fields:
            key = k.replace("-", "_")
            read = f'o.getInt("{key}")' if isinstance(v, int) else f'o.getDouble("{key}").toFloat()'
            out.append(f"            {camel(k)} = {read},")
        out += ["        )", "    }", "}"]
    return "\n".join(out) + "\n"


def kotlin_motion(t, dynamic=False):
    return kotlin_tokens("motion", "How everything moves (ui/theme.toml `[motion]`, ui/docs/motion.md).", motion_fields(t), dynamic)


def kotlin_layout(t, dynamic=False):
    return kotlin_tokens("layout", "How a window is laid out (ui/theme.toml `[layout]`, ui/docs/design.md).", layout_fields(t), dynamic)


def swift_tokens(kind, title, fields, responses=()):
    """One section of the theme as Swift: `static let`s, as every app has
    them, and under `ARK_DYNAMIC_THEME` (ArkUI built with its dynamic theme,
    ui/docs/theme.md) each a getter over the current theme (`CurrentTheme`), an
    observable, so what reads one is drawn again when a theme is set; with
    the section as a type a theme's JSON is read into."""
    enum, ty = f"{kind.capitalize()}Tokens", f"{kind.capitalize()}Theme"
    st = lambda v: "Int" if isinstance(v, int) else "Double"
    lit = lambda v: str(v) if isinstance(v, int) else repr(v)
    out = [f"// {HEADER}", "import Foundation", "", f"/// {title}", f"public enum {enum} {{", "#if ARK_DYNAMIC_THEME"]
    for k, v, doc in fields:
        out += [f"    /// {doc}", f"    public static var {camel(k)}: {st(v)} {{ CurrentTheme.shared.{kind}.{camel(k)} }}"]
    for k, of, doc, _ in responses:
        out += [f"    /// {doc}", f"    public static var {camel(k)}: Double {{ 2 * .pi / {camel(of)}.squareRoot() }}"]
    out.append("#else")
    for k, v, doc in fields:
        out += [f"    /// {doc}", f"    public static let {camel(k)}: {st(v)} = {lit(v)}"]
    for k, of, doc, v in responses:
        out += [f"    /// {doc}", f"    public static let {camel(k)}: Double = {v!r}"]
    out += ["#endif", "}", "", "#if ARK_DYNAMIC_THEME",
            f"/// Every value of `[{kind}]`, as a theme gives them.",
            f"public struct {ty}: Codable, Equatable, Sendable {{"]
    out += [f"    public var {camel(k)}: {st(v)}" for k, v, _ in fields]
    out += ["", "    enum CodingKeys: String, CodingKey {"]
    out += [f'        case {camel(k)} = "{k.replace("-", "_")}"' for k, _, _ in fields]
    out += ["    }", "", "    /// The theme's own (ui/theme.toml).", f"    public static let own = {ty}("]
    out += [f"        {camel(k)}: {lit(v)}{',' if i < len(fields) - 1 else ''}" for i, (k, v, _) in enumerate(fields)]
    out += ["    )", "}", "#endif"]
    return "\n".join(out) + "\n"


def swift_motion(t):
    m = motion_values(t)
    responses = [(k, of, doc, round(response(m[of]), 6)) for k, of, doc in RESPONSES]
    return swift_tokens("motion", "How everything moves (ui/theme.toml `[motion]`, ui/docs/motion.md).", motion_fields(t), responses)


def swift_layout(t):
    return swift_tokens("layout", "How a window is laid out (ui/theme.toml `[layout]`, ui/docs/design.md).", layout_fields(t))


def rust_tokens(kind, title, fields, docs, derived=()):
    """One section of the theme as Rust: a struct of its values, the theme's
    own (`DEFAULT`), and an accessor each. With arkui's `dynamic-theme`
    feature off (an app whose theme is static) an accessor reads the constant
    and is folded in where it is read: no lookup, and none of the dynamic
    theme's code is built. On, it reads the current theme (`crate::dynamic`):
    an atomic load and a field."""
    sname = kind.capitalize()
    raw = lambda n: "r#" + n if n in ("move", "type", "match", "loop", "ref", "box", "use", "static") else n
    fields = [(raw(n), ty, v, doc) for n, ty, v, doc in fields]
    out = [f"//! {HEADER}", "//!", f"//! {title}", "//!",
           "//! Each value is an accessor: the constant here (`DEFAULT`), folded in",
           "//! where it is read, unless the app took the dynamic theme (arkui's",
           "//! `dynamic-theme` feature), when it is the current theme's.", "",
           f"/// Every value of the section, as a theme gives them.",
           "#[derive(Clone, Copy, Debug, PartialEq)]",
           '#[cfg_attr(feature = "dynamic-theme", derive(serde::Serialize, serde::Deserialize))]',
           f"pub struct {sname} {{"]
    for name, ty, v, doc in fields:
        out.append(f"    /// {doc}")
        if name in derived:
            out.append('    #[cfg_attr(feature = "dynamic-theme", serde(default))]')
        out.append(f"    pub {name}: {ty},")
    out.append("}")
    out.append("")
    out.append("/// The theme's own (ui/theme.toml).")
    out.append(f"pub const DEFAULT: {sname} = {sname} {{")
    for name, ty, v, doc in fields:
        out.append(f"    {name}: {v},")
    out.append("};")
    out += ["", '#[cfg(not(feature = "dynamic-theme"))]', "#[inline(always)]", f"fn now() -> &'static {sname} {{", "    &DEFAULT", "}", "",
            '#[cfg(feature = "dynamic-theme")]', "#[inline(always)]", f"fn now() -> &'static {sname} {{", f"    &crate::dynamic::current().{kind}", "}"]
    for name, ty, v, doc in fields:
        out += ["", f"/// {doc}", "#[inline(always)]", f"pub fn {name}() -> {ty} {{", f"    now().{name}", "}"]
    return "\n".join(out) + "\n"


def rust_motion(t):
    m = motion_values(t)
    fields = []
    for k, doc in MOTION.items():
        v = m[k]
        if isinstance(v, int) and not isinstance(v, bool):
            fields.append((k.replace("-", "_"), "u64", str(v), doc))
        else:
            fields.append((k.replace("-", "_"), "f32", repr(float(v)), doc))
    fields.append(("response", "f32", repr(round(response(m["stiffness"]), 6)), "A move's response, Apple's period of the spring: 2π/√stiffness, in seconds."))
    fields.append(("fade_response", "f32", repr(round(response(m["fade-stiffness"]), 6)), "A fade's response."))
    fields.append(("band_response", "f32", repr(round(response(m["band-stiffness"]), 6)), "A band's response as it springs back."))
    return rust_tokens("motion", "How everything moves (ui/theme.toml `[motion]`, ui/docs/motion.md).", fields, None,
                       derived=("response", "fade_response", "band_response"))


def layout_values(t):
    m = t["layout"]
    missing = [k for k in LAYOUT if k not in m]
    if missing:
        sys.exit(f"theme.toml [layout] lacks {', '.join(missing)}")
    return m


def rust_layout(t):
    m = layout_values(t)
    fields = [(k.replace("-", "_"), "f32", repr(float(m[k])), doc) for k, doc in LAYOUT.items()]
    return rust_tokens("layout", "How a window is laid out (ui/theme.toml `[layout]`, ui/docs/design.md).", fields, None)


def theme_json(t):
    """The theme's own as the JSON a dynamic theme is set from
    (`ark_app::theme::set`, ui/docs/theme.md): each section's values by their
    Rust names. A theme of an app's own starts from this."""
    m, lay = motion_values(t), layout_values(t)
    return json.dumps({"layout": {k.replace("-", "_"): float(lay[k]) for k in LAYOUT},
                       "motion": {k.replace("-", "_"): m[k] if isinstance(m[k], int) and not isinstance(m[k], bool) else float(m[k]) for k in MOTION}},
                      indent=2)


# What each of the Time 2's 64 colours (two bits a channel) looks like on
# its display, as the SDK's screenshots show it (pebble-tool's colour
# correction): a colour is chosen by what it looks like, not its numbers.
SHOWN = {
    (0, 0, 0): "#000000",
    (0, 0, 1): "#001E41",
    (0, 0, 2): "#004387",
    (0, 0, 3): "#0068CA",
    (0, 1, 0): "#2B4A2C",
    (0, 1, 1): "#27514F",
    (0, 1, 2): "#16638D",
    (0, 1, 3): "#007DCE",
    (0, 2, 0): "#5E9860",
    (0, 2, 1): "#5C9B72",
    (0, 2, 2): "#57A5A2",
    (0, 2, 3): "#4CB4DB",
    (0, 3, 0): "#8EE391",
    (0, 3, 1): "#8EE69E",
    (0, 3, 2): "#8AEBC0",
    (0, 3, 3): "#84F5F1",
    (1, 0, 0): "#4A161B",
    (1, 0, 1): "#482748",
    (1, 0, 2): "#40488A",
    (1, 0, 3): "#2F6BCC",
    (1, 1, 0): "#564E36",
    (1, 1, 1): "#545454",
    (1, 1, 2): "#4F6790",
    (1, 1, 3): "#4180D0",
    (1, 2, 0): "#759A64",
    (1, 2, 1): "#759D76",
    (1, 2, 2): "#71A6A4",
    (1, 2, 3): "#69B5DD",
    (1, 3, 0): "#9EE594",
    (1, 3, 1): "#9DE7A0",
    (1, 3, 2): "#9BECC2",
    (1, 3, 3): "#95F6F2",
    (2, 0, 0): "#99353F",
    (2, 0, 1): "#983E5A",
    (2, 0, 2): "#955694",
    (2, 0, 3): "#8F74D2",
    (2, 1, 0): "#9D5B4D",
    (2, 1, 1): "#9D6064",
    (2, 1, 2): "#9A7099",
    (2, 1, 3): "#9587D5",
    (2, 2, 0): "#AFA072",
    (2, 2, 1): "#AEA382",
    (2, 2, 2): "#ABABAB",
    (2, 2, 3): "#A7BAE2",
    (2, 3, 0): "#C9E89D",
    (2, 3, 1): "#C9EAA7",
    (2, 3, 2): "#C7F0C8",
    (2, 3, 3): "#C3F9F7",
    (3, 0, 0): "#E35462",
    (3, 0, 1): "#E25874",
    (3, 0, 2): "#E16AA3",
    (3, 0, 3): "#DE83DC",
    (3, 1, 0): "#E66E6B",
    (3, 1, 1): "#E6727C",
    (3, 1, 2): "#E37FA7",
    (3, 1, 3): "#E194DF",
    (3, 2, 0): "#F1AA86",
    (3, 2, 1): "#F1AD93",
    (3, 2, 2): "#EFB5B8",
    (3, 2, 3): "#ECC3EB",
    (3, 3, 0): "#FFEEAB",
    (3, 3, 1): "#FFF1B5",
    (3, 3, 2): "#FFF6D3",
    (3, 3, 3): "#FFFFFF",
}


def lab(hex_):
    """A colour as CIE L*a*b* (D65): a space in which distance is what an
    eye sees as difference."""
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (lin(c) for c in rgb(hex_))
    x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047
    y = 0.2126 * r + 0.7152 * g + 0.0722 * b
    z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883
    f = lambda t: t ** (1 / 3) if t > (6 / 29) ** 3 else t / (3 * (6 / 29) ** 2) + 4 / 29
    return 116 * f(y) - 16, 500 * (f(x) - f(y)), 200 * (f(y) - f(z))


def gcolor(hex_):
    """The one of the Time 2's 64 colours that looks nearest `hex_` on its
    display (by L*a*b*, of what the display shows: rounding each channel
    alone makes harken's gold a peach there), as PebbleOS's `GColor8`
    byte: opaque, then red, green, blue."""
    want = lab(hex_)
    r, g, b = min(SHOWN, key=lambda c: sum((p - q) ** 2 for p, q in zip(lab(SHOWN[c]), want)))
    return 0xC0 | r << 4 | g << 2 | b


def pebble(t):
    m = t["layout"]
    missing = [k for k in PEBBLE_LAYOUT if k not in m] + [f"pebble-type-{k}" for k in PEBBLE_TYPE if f"pebble-type-{k}" not in m]
    if missing:
        sys.exit(f"theme.toml [layout] lacks {', '.join(missing)}")
    out = [
        f"//! {HEADER}",
        "//!",
        "//! Pebble's tokens (ui/theme.toml `[layout]`'s `pebble-*`, ui/docs/pebble.md): what a",
        "//! generated screen is laid out and drawn by, in pixels and `GColor8` bytes. The colours",
        "//! are the dark side's, each the one of the Time 2's 64 that looks nearest on its display.",
        "",
        "use crate::ui::Font;",
        "",
    ]
    for k, doc in PEBBLE_LAYOUT.items():
        name = screaming(k.removeprefix("pebble-"))
        out.append(f"/// {doc}")
        if k == "pebble-line-height":
            out.append(f"pub const {name}: f32 = {float(m[k])!r};")
        elif k == "pebble-glyph-stroke":
            out.append(f"pub const {name}: i16 = {round(m[k] * 8)};")
        else:
            v = m[k]
            assert float(v).is_integer(), f"[layout] {k} is a whole number of pixels, not {v}"
            out.append(f"pub const {name}: i16 = {int(v)};")
    for k, bold in PEBBLE_TYPE.items():
        size = m[f"pebble-type-{k}"]
        assert size in GOTHIC, f"[layout] pebble-type-{k} is {size}: Gothic comes in {GOTHIC}"
        line = round(size * m["pebble-line-height"])
        name = screaming(k)
        out.append(f"/// The {k.replace('-', ' ')} style: Gothic {int(size)}{', bold' if bold else ''}.")
        out.append(f"pub const FONT_{name}: Font = Font {{ size: {int(size)}, bold: {str(bold).lower()} }};")
        out.append(f"/// A line of it: its frame's height.")
        out.append(f"pub const LINE_{name}: i16 = {line};")
        out.append(f"/// A glyph set in it: a side of its size.")
        out.append(f"pub const SIDE_{name}: i16 = {int(size)};")
    out.append("/// A list's section heading: the caption's size, bold.")
    out.append(f"pub const FONT_HEADER: Font = Font {{ size: {int(m['pebble-type-caption'])}, bold: true }};")
    dark = side_colors(t, "dark")
    for name, doc in roles().items():
        out.append(f"/// {doc}")
        out.append(f"pub const {screaming(name)}: u8 = {gcolor(dark[name]):#04x};")
    for a, accent in t["accent"].items():
        for name, doc in ACCENT.items():
            out.append(f"/// {a.capitalize()}'s {doc[0].lower() + doc[1:]}")
            out.append(f"pub const {screaming(a)}_{screaming(name)}: u8 = {gcolor(accent['dark'][name]):#04x};")
    return "\n".join(out) + "\n"


def spring_curve(stiffness, damping, rest):
    """A spring from rest to rest as CSS has it: how long it takes to come
    within `rest` of where it goes, in ms, and `linear()` sampled along it.
    The same spring as every toolkit's (unit mass, critically damped or
    under): what the browser approximates, since CSS has no spring."""
    import math
    w = math.sqrt(stiffness)
    z = damping

    def x(t):
        if z >= 1.0:
            return 1 - (1 + w * t) * math.exp(-w * t)
        wd = w * math.sqrt(1 - z * z)
        return 1 - math.exp(-z * w * t) * (math.cos(wd * t) + z * w / wd * math.sin(wd * t))

    t, step, end = 0.0, 0.001, 0.0
    while t < 5.0:
        if abs(1 - x(t)) > rest:
            end = t
        t += step
    end += step
    n = 24
    points = ", ".join(f"{x(end * i / n):.4f}" for i in range(n)) + ", 1"
    return round(end * 1000), f"linear({points})"


# The browser's derived squares: a seed's FNV-1a modulo this picks one of
# `.ark-square-0` … (arkui-web's `swatch`), which each accent's set maps to
# its own square, `i` modulo its length; so every set's length divides it.
SQUARES = 12


def css_squares(sel, sets):
    """Each of the browser's square classes as `sets` draws it, under `sel`."""
    return [f"{sel} .ark-square-{i} {{ --ark-square-a: {sets[i % len(sets)][0]}; --ark-square-b: {sets[i % len(sets)][1]}; }}"
            for i in range(SQUARES)]


def css_px(v):
    return f"{float(v):g}px"


def css(t):
    m = motion_values(t)
    lay = layout_values(t)
    out = [f"/* {HEADER} */", "", "/* The theme as CSS variables for the browser (arkui-web): every role by",
           "   name, light by default, dark by the system's choice unless the page says",
           "   (`data-theme`), an app's accent by `data-accent`; the window's measures,",
           "   the springs as `linear()` curves sampled from the same stiffness and",
           "   damping every toolkit rides, and the size classes' breakpoints. */", ""]

    def block(sel, side, accent=None):
        lines = [f"{sel} {{"]
        if accent is None:
            colors = side_colors(t, side)
            for name in roles():
                lines.append(f"  --ark-{name}: {colors[name]};")
            for i, c in enumerate(t["chart"][side]):
                lines.append(f"  --ark-chart-{i}: {c};")
            lines.append(f"  --ark-wash: {wash(t, side)};")
            lines.append(f"  color-scheme: {side};")
        else:
            for name in ACCENT:
                lines.append(f"  --ark-{name}: {accent[side][name]};")
        lines.append("}")
        return lines

    out += [":root {"]
    for k in LAYOUT:
        v = lay[k]
        out.append(f"  --ark-{k}: {v if k in ('line-height', 'scrim-opacity', 'wash-opacity') else css_px(v)};")
    move_ms, move_curve = spring_curve(m["stiffness"], m["move"], m["rest"])
    size_ms, size_curve = spring_curve(m["stiffness"], m["size"], m["rest"])
    fade_ms, fade_curve = spring_curve(m["fade-stiffness"], m["move"], m["rest"])
    out += [f"  --ark-move-ms: {move_ms}ms;", f"  --ark-move: {move_curve};",
            f"  --ark-size-ms: {size_ms}ms;", f"  --ark-size: {size_curve};",
            f"  --ark-fade-ms: {fade_ms}ms;", f"  --ark-fade: {fade_curve};",
            f"  --ark-enter-scale: {m['enter-scale']};", f"  --ark-press: {m['press']};",
            f"  --ark-rise: {css_px(m['rise'])};", f"  --ark-shift: {m['shift']};", "}", ""]
    out += block(":root", "light")
    for a, accent in t["accent"].items():
        out += block(f':root[data-accent="{a}"]', "light", accent)
    out.append("")
    out.append("@media (prefers-color-scheme: dark) {")
    out += ["  " + l for l in block(':root:not([data-theme="light"])', "dark")]
    for a, accent in t["accent"].items():
        out += ["  " + l for l in block(f':root:not([data-theme="light"])[data-accent="{a}"]', "dark", accent)]
    out.append("}")
    out.append("")
    out += block(':root[data-theme="dark"]', "dark")
    for a, accent in t["accent"].items():
        out += block(f':root[data-theme="dark"][data-accent="{a}"]', "dark", accent)
    out.append("")
    out += ["/* The derived squares (a cover's, while none has come): a seed's square",
            "   class, each accent's set in light and dark, as every toolkit's `Art.pick`. */"]
    out += css_squares(":root", t["art"]["neutral"]["light"])
    for a, accent in t["accent"].items():
        out += css_squares(f':root[data-accent="{a}"]', t["art"][accent["art"]]["light"])
    out.append("@media (prefers-color-scheme: dark) {")
    out += ["  " + l for l in css_squares(':root:not([data-theme="light"])', t["art"]["neutral"]["dark"])]
    for a, accent in t["accent"].items():
        out += ["  " + l for l in css_squares(f':root:not([data-theme="light"])[data-accent="{a}"]', t["art"][accent["art"]]["dark"])]
    out.append("}")
    out += css_squares(':root[data-theme="dark"]', t["art"]["neutral"]["dark"])
    for a, accent in t["accent"].items():
        out += css_squares(f':root[data-theme="dark"][data-accent="{a}"]', t["art"][accent["art"]]["dark"])
    out.append("")
    out += ["/* Reduced motion: what travels fades in place (ui/docs/motion.md). The",
            "   page says so (`data-motion`), as `motion::reduced()` does, never the",
            "   system directly: arkui-web asks it only when the override is off. */",
            ':root[data-motion="reduced"] {',
            "  --ark-move-ms: var(--ark-fade-ms);", "  --ark-move: var(--ark-fade);",
            "  --ark-size-ms: var(--ark-fade-ms);", "  --ark-size: var(--ark-fade);",
            "  --ark-enter-scale: 1;", "  --ark-press: 1;", "  --ark-rise: 0px;", "  --ark-shift: 0;", "}", ""]
    below = lambda k: f"{float(lay[k]) - 0.02:g}px"
    c, s, e = css_px(lay["compact-width"]), css_px(lay["sidebar-min-width"]), css_px(lay["expanded-width"])
    out += ["/* The size classes (ui/docs/design.md), decided by the window's width as",
            "   every toolkit decides them: a sidebar from sidebar-min-width, a tab bar at",
            "   the top short of it, at the foot when compact. A part shows what is its",
            "   at a width by these classes alone. */",
            ".ark-window { container: ark-window / inline-size; }",
            f"@container ark-window (min-width: {s}) {{", "  .ark-unless-sidebar { display: none !important; }", "}",
            f"@container ark-window (max-width: {below('sidebar-min-width')}) {{", "  .ark-if-sidebar { display: none !important; }", "}",
            f"@container ark-window (max-width: {below('compact-width')}) {{", "  .ark-unless-compact { display: none !important; }", "}",
            f"@container ark-window (min-width: {c}) {{", "  .ark-if-compact { display: none !important; }", "}",
            f"@container ark-window (min-width: {c}) and (max-width: {below('sidebar-min-width')}) {{", "  .ark-unless-topbar { display: none !important; }", "}",
            f"@container ark-window (max-width: {below('compact-width')}), (min-width: {s}) {{", "  .ark-if-topbar { display: none !important; }", "}",
            f"@container ark-window (min-width: {e}) {{", "  .ark-unless-expanded { display: none !important; }", "}",
            f"@container ark-window (max-width: {below('expanded-width')}) {{", "  .ark-if-expanded { display: none !important; }", "}", ""]
    if not float(lay["compact-width"]) < float(lay["expanded-width"]) < float(lay["sidebar-min-width"]):
        sys.exit("theme.toml [layout]: compact-width < expanded-width < sidebar-min-width")
    out += ["/* A page written as HTML for every width at once (arkui-web's",
            "   `page::Band`): the shell drawn once per band of the size classes, each",
            "   in its `.ark-at-<band>`, and the viewport's width showing one, so the",
            "   page is right at every width with no script. */",
            ".ark-at { display: contents; }",
            f"@media (min-width: {c}) {{", "  .ark-at-compact { display: none !important; }", "}",
            f"@media (max-width: {below('compact-width')}), (min-width: {e}) {{", "  .ark-at-medium { display: none !important; }", "}",
            f"@media (max-width: {below('expanded-width')}), (min-width: {s}) {{", "  .ark-at-large { display: none !important; }", "}",
            f"@media (max-width: {below('sidebar-min-width')}) {{", "  .ark-at-sidebar { display: none !important; }", "}"]
    return "\n".join(out) + "\n"


def colorset(accent):
    def color(hex_):
        r, g, b = rgb(hex_)
        return {"color-space": "srgb", "components": {"alpha": "1.000", "blue": f"0x{b:02X}", "green": f"0x{g:02X}", "red": f"0x{r:02X}"}}

    doc = {
        "colors": [
            {"color": color(accent["light"]["accent"]), "idiom": "universal"},
            {"appearances": [{"appearance": "luminosity", "value": "dark"}], "color": color(accent["dark"]["accent"]), "idiom": "universal"},
        ],
        "info": {"author": "xcode", "version": 1},
    }
    return json.dumps(doc, indent=2) + "\n"


def files(t):
    out = {KOTLIN: kotlin(t), SWIFT_CORE: swift_core(t), SWIFT_UI: swift_ui(t), RUST: rust(t)}
    out |= {KOTLIN_MOTION: kotlin_motion(t), SWIFT_MOTION: swift_motion(t), RUST_MOTION: rust_motion(t)}
    out |= {KOTLIN_LAYOUT: kotlin_layout(t), SWIFT_LAYOUT: swift_layout(t), RUST_LAYOUT: rust_layout(t)}
    out |= {KOTLIN_DYNAMIC_MOTION: kotlin_motion(t, True), KOTLIN_DYNAMIC_LAYOUT: kotlin_layout(t, True)}
    out[CSS] = css(t)
    out[PEBBLE] = pebble(t)
    for accent in t["accent"].values():
        for path in accent["colorsets"]:
            out[os.path.join(path, "Contents.json")] = colorset(accent)
    return out


def write(root):
    for path, text in files(load()).items():
        full = os.path.join(root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(text)
        print(f"wrote {path}")


def main():
    match sys.argv[1:]:
        case ["write"]:
            write(os.path.dirname(HERE))
        case ["write", root]:
            write(root)
        case ["contrast"]:
            check_contrast()
        case ["json"]:
            print(theme_json(load()))
        case ["files"]:
            print("\n".join(files(load())))
        case _:
            sys.exit(__doc__ or "theme.py write [ROOT] | contrast | json | files")


if __name__ == "__main__":
    main()
