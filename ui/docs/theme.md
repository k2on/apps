# The Theme: Static by Default, Dynamic by Choice

Every value of the theme is written once, in `ui/theme.toml`, and generated
into each toolkit's tokens by `nix run .#update-theme` (ui/theme.py). How an
app reads them is its own choice, made in Cargo:

- **Static** (every app, unless it says otherwise). Each token is a
  constant, folded in where it is read: no lookup, nothing kept in memory,
  and none of the dynamic theme's code in the app. In Rust a token is an
  accessor (`layout_tokens::space_l()`) marked `#[inline(always)]` that
  returns a field of the constant `DEFAULT`; a release build of arkui
  without the feature has no symbol of `arkui::dynamic` in it.
- **Dynamic**. The app turns on ark-app's `dynamic-theme` feature:

  ```toml
  ark-app = { path = "../ui/rust/app", features = ["dynamic-theme"] }
  ```

  and sets a theme while it runs, from its update or anywhere else:

  ```rust
  ark_app::theme::set(&json)?;
  ```

  The host it runs in takes it and redraws. A token then reads the current
  theme: one atomic load and a field, no lock and no copy.

The feature is said in Cargo alone, as a module is (ui/docs/app.md): never in
app.toml. ui/prebuild.py's `dynamic_theme` and nix/ark-app.nix's
`dynamicTheme` read it off the app's dependency on ark-app and build each
toolkit's dynamic theme for that app only.

| Toolkit | Static (default) | Dynamic |
| --- | --- | --- |
| Desktop (iced, `arkui`) | accessors over `DEFAULT`, folded | arkui's `dynamic-theme`: `arkui::dynamic`, the current theme behind one pointer |
| Browser (`arkui-web`) | theme.css's variables | arkui-web's `dynamic-theme`: a theme set is written on the page's variables, springs resampled as theme.css samples them |
| iPhone, iPad, Mac (SwiftUI) | `static let` constants | not yet: see below |
| Android (Compose) | `const val` constants | not yet: see below |

## A Theme's JSON

A theme is its JSON, every value by its Rust name in two sections, `layout`
and `motion`. `python3 ui/theme.py json` prints the theme's own; an app's
theme starts from it. The springs' responses are worked out from their
stiffness and may be left out. A theme is checked as it is set: a spring's
stiffness above nothing, and `compact-width < expanded-width ≤
sidebar-min-width`. One that fails is refused (`ark_app::theme::Refused`) and
the current theme stays.

Colours are not part of a theme yet: they are still the accents and roles
the toolkits are generated with.

## The Phones

A token on the phones is a constant the compiler inlines into ArkUI's own
code (Kotlin's `const val` is copied into every class that reads it), so a
dynamic theme there is a second build of ArkUI, not a switch at run time: a
Swift compilation condition (`ARK_DYNAMIC_THEME`) and a Kotlin source set of
its own, linked only into an app that takes the theme, with the theme handed
from Rust through the phone's shell. Until that lands, an app that takes the
dynamic theme is dynamic on the desktop and in the browser, and static on
its phones.
