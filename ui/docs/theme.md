# The Theme: Static by Default, Dynamic by Choice

Every value of the theme is written once, in the standard theme
(themes/standard, a crate implementing `ark_theme::Theme`): Rust reads it
as it is, and each build writes it into the phones' tokens (ark-ui-gen's
`theme`; never committed). How an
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
| Browser (`arkui-web`) | `theme_css`'s variables | arkui-web's `dynamic-theme`: a theme set is written on the page's variables, springs resampled as `theme_css` samples them |
| iPhone, iPad, Mac (SwiftUI) | `static let` constants | ArkUI built with `ARK_DYNAMIC_THEME`: each token a getter over `CurrentTheme`, an observable |
| Android (Compose) | `const val` constants (the static tokens) | ArkUI built with ui/kotlin/dynamic: each token a getter over `CurrentTheme`, Compose state |

## A Theme's JSON

A theme is its JSON, every value by its Rust name in two sections, `layout`
and `motion` (`ark_theme::Tokens::json` writes them; `ark-theme json`
prints the standard theme's); an app's theme starts from it. The springs' responses are worked out from their
stiffness and may be left out. A theme is checked as it is set: a spring's
stiffness above nothing, and `compact-width < expanded-width ≤
sidebar-min-width`. One that fails is refused (`ark_app::theme::Refused`) and
the current theme stays.

Colours are not part of a theme yet: they are still the accents and roles
the toolkits are generated with.

## The Phones

A token on the phones is a constant the compiler copies into ArkUI's own
code (Kotlin's `const val` into every class that reads it), so the dynamic
theme there is a second build of ArkUI, linked only into an app that takes
it, never a switch at run time:

- **Swift.** The generated `LayoutTokens` and `MotionTokens`
  (ui/swift/Sources/ArkUICore) are `static let`s, and under
  `ARK_DYNAMIC_THEME` getters over `CurrentTheme.shared`, which is
  observable (Observation's registrar written out, as the nix build runs no
  macros): a view that read a token in its body is drawn again when a theme
  is set. Under nix ArkUI is built twice (flake.nix's `arkuiSwiftOf`), and
  the app links the one its Cargo says; in Xcode, prebuild writes the
  dynamic app a package of its own over ui/swift's sources with the
  condition set (`write_swift_dynamic_package`).
- **Kotlin.** The tokens are a source set of their own beside
  ui/kotlin/src: ui/kotlin/static (`const val`s) or ui/kotlin/dynamic
  (getters over `CurrentTheme`, Compose state). nix builds
  `arkui-kotlin` and `arkui-kotlin-dynamic`; CI builds both on every run.

ArkUI's values made of tokens (`Space.m`, `Springs.STIFFNESS`, `Radius.card`)
are getters on both, so they follow a theme too; in a static build the
compiler folds each back to its constant.

From Rust to the phone: ark-ffi's `dynamic-theme` keeps the JSON the app set
and tells the shell something moved; the app library calls
`ArkThemeHook.take` (Swift) / `ArkApp.takeTheme` (Kotlin) as it reads the
host again, which the app's generated entry point fills only for an app that
takes the theme: it reads `ArkHost.takenTheme()` into `CurrentTheme`. The
app library itself is the same for every app.
