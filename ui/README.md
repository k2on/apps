# ArkUI

Everything an Ark app is drawn with, on every platform, in one place: the
theme, the toolkits' libraries, the runtime that runs an app's screens in
Rust and the code generator that writes them out for the phones. The
device modules an app can ask for (haptics, the clipboard, the camera, …)
are packages of their own, beside this one, under `modules/`.

```
ui/
├── README.md         this file: what is where, and the theme
├── theme.json        the theme's tokens for the Python tools (generated, below)
├── prebuild.py       every Ark app's native projects, from its app.toml (ui/docs/app.md)
├── docs/
│   ├── design.md     how every Ark app is designed: Mac-first, then Rust, then its domain
│   ├── apps/         each app's design (money.md)
│   ├── app.md        the whole app in Rust: the runtime, #[view], ark-ui-gen, modules, generated native projects
│   ├── motion.md     how everything moves and answers a touch (a standing rule)
│   └── parts.md      ArkUI's generic parts, one name in Compose, SwiftUI and iced
├── rust/
│   ├── theme/        crate `ark-theme`: what a theme is (roles, tokens, the `Theme` trait)
│   ├── arkui/        crate `arkui`: the iced components, the desktop
│   ├── web/          crate `arkui-web`: the same parts in the browser, Leptos over the DOM
│   ├── glyphs/       crate `arkui-glyphs`: the glyph table, toolkit-free
│   ├── arkui-macros/ crate `arkui-macros`: `#[view]`
│   ├── router/       crate `ark-router`: a route as one path string
│   ├── router-macros/ crate `ark-router-macros`: `#[derive(Routes)]`
│   ├── app/          crate `ark-app`: an app's runtime and the view vocabulary
│   ├── gen/          crate `ark-ui-gen`: SwiftUI and Compose from a recorded view
│   ├── shots/        crate `arkui-shots`: an iced window's screenshots, no window
│   └── module/       crate `ark-module`: the plumbing every device module shares
├── swift/            the Swift package `ArkUI` (targets `ArkUI`, `ArkUICore`)
└── kotlin/           the Compose library, package `dev.arkui`
```

The Rust crates are members of the one workspace at `rust/Cargo.toml`
(by path, `../ui/rust/…`), beside the kernel. The apps take the Swift
package by path in their `project.yml` (`../../ui/swift`) and the
Kotlin sources by path in their `build.gradle.kts` (`../../ui/kotlin/src`).

Before a change to motion, a gesture, a press or a haptic in any of them,
read `docs/motion.md` (the repository's `CLAUDE.md` says so too).

## The theme

A theme is Rust data: `ark-theme` (`ui/rust/theme`) says what one is (every
colour by its role, the layout, the motion, the `Theme` trait), and each
theme is a crate of its own under `themes/` that implements it. The
standard one, `themes/standard`, is what every app is drawn in. Every app
shares its calm neutral base and its signals; an app differs only in its
accent, one colour the theme works the accent's five roles out from
(`Theme::with_accent`): harken's gold, money's green. Another theme starts
from the standard one's tokens and changes what differs.

A theme writes nothing. The desktop (arkui) and the browser's Rust read it
as it is; for what cannot read Rust, ark-ui-gen's `ark-theme` binary
writes it out:

| Platform | Written out | An app takes its accent with |
| --- | --- | --- |
| Android (Compose) | `ui/kotlin/src/dev/arkui/Tokens.kt` | `arkuiScheme(Accent.Gold, dark)`, and `Accent.Gold.art(dark)` for the squares |
| iPhone (SwiftUI) | `ui/swift/Sources/ArkUICore/Tokens.swift`, `ui/swift/Sources/ArkUI/Colors.swift`; each app's `AccentColor.colorset` by ui/prebuild.py | `Accent.use(.gold)` at launch, then `.ink`, `.quiet`, `.accent`… |
| Desktop (iced) | nothing: arkui reads the theme | `Desktop::ACCENT` (`arkui::theme::Palette::of`) |
| Browser (arkui-web) | `ui/rust/web/theme.css` (CSS variables, the springs as `linear()`, the size classes' container queries) | `arkui_web::run(app, "gold", css)` (`data-accent`) |
| Pebble | `ui/pebble/host/rust/src/tokens.rs` | its dark side |
| The Python tools | `ui/theme.json` | ui/prebuild.py, nix/channel.py |

After editing a theme, from the repository's root:

    nix run .#update-theme

`checks.theme` fails when a written file is not what the theme makes, and
`ark-theme-standard`'s tests (`checks.rust`) fail when a pair is under its
ratio, in the theme's own accent and in ten an app might give:
`cargo test -p ark-theme-standard`.

### The roles

Named by what they are for, never by hue.

- **background**: the page. **surface**: a plane over it (a sheet, a bar).
- **container-lowest … container-highest**: the steps a container takes off
  the page, from a card's faint fill to a pressed row or a meter's track.
- **glass**: the fill of a glass chip, menu and sheet (Material's
  `surfaceBright`, which `Glass.fill()` reads).
- **ink**: text. **quiet**: secondary text, a subtitle or a count.
  **disabled**: what cannot be pressed, and a transcript's past lines.
- **outline**: a control's edge, 3:1. **hairline**: a divider.
- **scrim**, **inverse-surface**, **inverse-ink**: a dialog's dim and a snackbar.
- The signals: **error**, **caution** and **positive**, with **on-** colours
  and quiet **-container**s for error and caution.
- An accent: **accent** (a filled button, a slider, a selected tab),
  **on-accent**, **accent-text** (a link, the row playing),
  **accent-container** and **on-accent-container**.
- **art**: the derived squares' gradients, each a pair of stops for each side.
- **wash**: the full player's blurred cover and how much of it shows.

In Material, `primary` is the accent, `secondary` is a neutral grey (so a
tonal button still shows on an accent card), `tertiary` is the caution and
`onSurfaceVariant` is quiet. Nothing is tinted by elevation.

### The contrast rule

WCAG 2's ratio, as `ark_theme::contrast` holds every theme to it:

- every text role (ink, quiet, accent, accent-text and the signals) on every
  ground (background, surface, each container, glass) at **4.5:1**;
- ink, quiet and accent-text on the player's wash, a pale cream cover at the
  wash's opacity over the page, at **4.5:1**;
- each colour on the fill it is written on (on-accent on accent and the
  rest) at **4.5:1**;
- `large` pairs, for large text, icons and a control's edge, at **3:1**.

Disabled is exempt, as WCAG has it. A colour that is only ever drawn large
goes in `large`, never in `text`.

### Adding an app's accent

1. Add the app's name and its one colour to ark-ui-gen's `theme::ACCENTS`
   (until an app says its accent in its own Rust), and name it as the
   app.toml's `accent`.
2. `nix run .#update-theme`. The theme works the accent out legible on
   both sides, and its tests hold it to the contrast rule.
3. Draw the app in it: `arkuiScheme(Accent.<Name>, dark)` on Android,
   `Accent.use(.<name>)` on the iPhone, `Desktop::ACCENT` on the
   desktop.
