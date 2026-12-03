//! The browser's theme, written from the tokens as a page is: every role
//! as a variable (the app's accent among them), light by default, dark by
//! the system's choice unless the page says (`data-theme`); the window's
//! measures, the springs as `linear()` curves sampled from the same
//! stiffness and damping every toolkit rides, and the size classes.
//! Nothing of it is committed.

use std::sync::{Mutex, OnceLock};

use ark_theme::{Rgb, Role, Squares, Theme, Tokens};
use ark_theme_standard::Standard;

/// The standard theme in an app's accent (`None`: its own), as CSS: written
/// once for each accent and kept.
pub fn css(accent: Option<Rgb>) -> &'static str {
    static MADE: OnceLock<Mutex<Vec<(Option<Rgb>, &'static str)>>> = OnceLock::new();
    let mut made = MADE.get_or_init(Default::default).lock().expect("the theme's CSS is not poisoned");
    if let Some((_, css)) = made.iter().find(|(a, _)| *a == accent) {
        return css;
    }
    let tokens = match accent {
        Some(c) => Standard.with_accent(c),
        None => Standard.tokens(),
    };
    let css: &'static str = Box::leak(theme(&tokens).into_boxed_str());
    made.push((accent, css));
    css
}

fn float(v: f32) -> String {
    format!("{v:?}")
}

fn wide(v: f32) -> f64 {
    float(v).parse().expect("a float reads back")
}

fn side(dark: bool) -> &'static str {
    if dark {
        "dark"
    } else {
        "light"
    }
}

/// A spring as CSS has it: its length in ms, and `linear()` through its
/// samples ([`ark_theme::spring_samples`]).
fn spring(stiffness: f64, damping: f64, rest: f64) -> (i64, String) {
    let (ms, points) = ark_theme::spring_samples(stiffness, damping, rest);
    let points: Vec<String> = points.iter().map(|p| format!("{p:.4}")).collect();
    (ms, format!("linear({}, 1)", points.join(", ")))
}

/// The browser's derived squares: a seed's FNV-1a modulo this picks one of
/// `.ark-square-0` … (arkui-web's `swatch`), which each accent's set maps to
/// its own square, `i` modulo its length; so every set's length divides it.
pub(crate) const SQUARES: usize = 12;

fn squares(sel: &str, sets: &[[Rgb; 2]]) -> Vec<String> {
    (0..SQUARES)
        .map(|i| {
            let [a, b] = sets[i % sets.len()];
            format!("{sel} .ark-square-{i} {{ --ark-square-a: {}; --ark-square-b: {}; }}", a.hex(), b.hex())
        })
        .collect()
}

/// `16px`, `0.5px`: as `%g` writes it.
fn px(v: f32) -> String {
    format!("{}px", g(wide(v)))
}

fn g(v: f64) -> String {
    let s = format!("{v}");
    s.strip_suffix(".0").map(String::from).unwrap_or(s)
}

fn indent(lines: Vec<String>) -> Vec<String> {
    lines.into_iter().map(|l| format!("  {l}")).collect()
}

/// The tokens as CSS (the module's head says what).
pub fn theme(t: &Tokens) -> String {
    let (m, lay) = (t.motion, t.layout);
    let mut out: Vec<String> = vec![
        "/* The theme as CSS variables (arkui-web's theme_css, from themes/standard). */".into(),
        String::new(),
    ];
    let block = |sel: &str, dark: bool| -> Vec<String> {
        let s = t.colors.side(dark);
        let mut lines = vec![format!("{sel} {{")];
        for r in Role::ALL {
            lines.push(format!("  --ark-{}: {};", r.name(), s.get(*r).hex()));
        }
        for (i, c) in t.chart(dark).iter().enumerate() {
            lines.push(format!("  --ark-chart-{i}: {};", c.hex()));
        }
        lines.push(format!("  --ark-wash: {};", t.wash.over(s, dark).hex()));
        lines.push(format!("  color-scheme: {};", side(dark)));
        lines.push("}".into());
        lines
    };
    out.push(":root {".into());
    for f in lay.fields() {
        let v = f.value.f32();
        let k = f.kebab();
        let shown = if matches!(f.name, "line_height" | "scrim_opacity" | "wash_opacity") {
            g(wide(v))
        } else {
            px(v)
        };
        out.push(format!("  --ark-{k}: {shown};"));
    }
    let rest = wide(m.rest);
    let (move_ms, move_curve) = spring(wide(m.stiffness), wide(m.r#move), rest);
    let (size_ms, size_curve) = spring(wide(m.stiffness), wide(m.size), rest);
    let (fade_ms, fade_curve) = spring(wide(m.fade_stiffness), wide(m.r#move), rest);
    out.extend([
        format!("  --ark-move-ms: {move_ms}ms;"),
        format!("  --ark-move: {move_curve};"),
        format!("  --ark-size-ms: {size_ms}ms;"),
        format!("  --ark-size: {size_curve};"),
        format!("  --ark-fade-ms: {fade_ms}ms;"),
        format!("  --ark-fade: {fade_curve};"),
        format!("  --ark-enter-scale: {};", float(m.enter_scale)),
        format!("  --ark-press: {};", float(m.press)),
        format!("  --ark-rise: {};", px(m.rise)),
        format!("  --ark-shift: {};", float(m.shift)),
        "}".into(),
        String::new(),
    ]);
    out.extend(block(":root", false));
    out.push("@media (prefers-color-scheme: dark) {".into());
    out.extend(indent(block(":root:not([data-theme=\"light\"])", true)));
    out.push("}".into());
    out.extend(block(":root[data-theme=\"dark\"]", true));
    out.push(String::new());
    out.extend(
        [
            "/* The derived squares (a cover's, while none has come): a seed's square",
            "   class, in light and dark, as every toolkit's `Art.pick`. */",
        ]
        .map(String::from),
    );
    let of = |s: &Squares, dark: bool| if dark { s.dark } else { s.light };
    out.extend(squares(":root", &of(&t.squares, false)));
    out.push("@media (prefers-color-scheme: dark) {".into());
    out.extend(indent(squares(":root:not([data-theme=\"light\"])", &of(&t.squares, true))));
    out.push("}".into());
    out.extend(squares(":root[data-theme=\"dark\"]", &of(&t.squares, true)));
    out.push(String::new());
    out.extend(
        [
            "/* Reduced motion: what travels fades in place (ui/docs/motion.md). The",
            "   page says so (`data-motion`), as `motion::reduced()` does, never the",
            "   system directly: arkui-web asks it only when the override is off. */",
            ":root[data-motion=\"reduced\"] {",
            "  --ark-move-ms: var(--ark-fade-ms);",
            "  --ark-move: var(--ark-fade);",
            "  --ark-size-ms: var(--ark-fade-ms);",
            "  --ark-size: var(--ark-fade);",
            "  --ark-enter-scale: 1;",
            "  --ark-press: 1;",
            "  --ark-rise: 0px;",
            "  --ark-shift: 0;",
            "}",
            "",
        ]
        .map(String::from),
    );
    let below = |v: f32| format!("{}px", g(((wide(v) - 0.02) * 1e9).round() / 1e9));
    let (c, s, e) = (px(lay.compact_width), px(lay.sidebar_min_width), px(lay.expanded_width));
    let (bc, bs, be) = (below(lay.compact_width), below(lay.sidebar_min_width), below(lay.expanded_width));
    assert!(
        lay.compact_width < lay.expanded_width && lay.expanded_width < lay.sidebar_min_width,
        "compact-width < expanded-width < sidebar-min-width"
    );
    let hide = |q: String, class: &str| [q, format!("  .{class} {{ display: none !important; }}"), "}".into()];
    out.extend(
        [
            "/* The size classes (ui/docs/design.md), decided by the window's width as",
            "   every toolkit decides them: a sidebar from sidebar-min-width, a tab bar at",
            "   the top short of it, at the foot when compact. A part shows what is its",
            "   at a width by these classes alone. */",
            ".ark-window { container: ark-window / inline-size; }",
        ]
        .map(String::from),
    );
    for (q, class) in [
        (format!("@container ark-window (min-width: {s}) {{"), "ark-unless-sidebar"),
        (format!("@container ark-window (max-width: {bs}) {{"), "ark-if-sidebar"),
        (format!("@container ark-window (max-width: {bc}) {{"), "ark-unless-compact"),
        (format!("@container ark-window (min-width: {c}) {{"), "ark-if-compact"),
        (
            format!("@container ark-window (min-width: {c}) and (max-width: {bs}) {{"),
            "ark-unless-topbar",
        ),
        (format!("@container ark-window (max-width: {bc}), (min-width: {s}) {{"), "ark-if-topbar"),
        (format!("@container ark-window (min-width: {e}) {{"), "ark-unless-expanded"),
        (format!("@container ark-window (max-width: {be}) {{"), "ark-if-expanded"),
    ] {
        out.extend(hide(q, class));
    }
    out.push(String::new());
    out.extend(
        [
            "/* A page written as HTML for every width at once (arkui-web's",
            "   `page::Band`): the shell drawn once per band of the size classes, each",
            "   in its `.ark-at-<band>`, and the viewport's width showing one, so the",
            "   page is right at every width with no script. */",
            ".ark-at { display: contents; }",
        ]
        .map(String::from),
    );
    for (q, class) in [
        (format!("@media (min-width: {c}) {{"), "ark-at-compact"),
        (format!("@media (max-width: {bc}), (min-width: {e}) {{"), "ark-at-medium"),
        (format!("@media (max-width: {be}), (min-width: {s}) {{"), "ark-at-large"),
        (format!("@media (max-width: {bs}) {{"), "ark-at-sidebar"),
    ] {
        out.extend(hide(q, class));
    }
    out.join("\n") + "\n"
}
