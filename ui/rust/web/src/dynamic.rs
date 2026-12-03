//! The dynamic theme in the browser, for an app that takes it (ark-app's
//! `dynamic-theme` feature, ui/docs/theme.md). The page's theme is already
//! CSS variables (`theme_css`): a theme set writes them on the
//! page's root, and the browser restyles. Without the feature none of this
//! is built, and the page's variables are `theme_css`'s alone.

use serde_json::{Map, Value};

/// The measures the theme's CSS writes without a unit.
const UNITLESS: &[&str] = &["line-height", "scrim-opacity", "wash-opacity"];

/// The page's taker of an app's theme (`ark_app::theme::set`).
pub(crate) fn take(json: &str) -> Result<(), String> {
    let theme: Value = serde_json::from_str(json).map_err(|e| format!("not a theme: {e}"))?;
    let section = |name: &str| {
        theme
            .get(name)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("a theme says its {name}"))
    };
    let vars = variables(section("layout")?, section("motion")?)?;
    let root = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .ok_or("no page to theme")?;
    let style = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(root)
        .map_err(|_| "no page to theme")?
        .style();
    for (name, value) in vars {
        style.set_property(&name, &value).map_err(|_| format!("{name} could not be set"))?;
    }
    Ok(())
}

/// The page's variables of a theme, as the theme's CSS names and writes them.
fn variables(layout: &Map<String, Value>, motion: &Map<String, Value>) -> Result<Vec<(String, String)>, String> {
    let num = |m: &Map<String, Value>, k: &str| m.get(k).and_then(Value::as_f64).ok_or_else(|| format!("a theme says its {k}"));
    let mut out = Vec::new();
    for (k, v) in layout {
        let Some(v) = v.as_f64() else { continue };
        let name = k.replace('_', "-");
        let value = if UNITLESS.contains(&name.as_str()) {
            format!("{v}")
        } else {
            format!("{v}px")
        };
        out.push((format!("--ark-{name}"), value));
    }
    let (stiffness, fade, rest) = (num(motion, "stiffness")?, num(motion, "fade_stiffness")?, num(motion, "rest")?);
    for (name, k, damping) in [
        ("move", stiffness, num(motion, "move")?),
        ("size", stiffness, num(motion, "size")?),
        ("fade", fade, num(motion, "move")?),
    ] {
        let (ms, curve) = spring_curve(k, damping, rest);
        out.push((format!("--ark-{name}-ms"), format!("{ms}ms")));
        out.push((format!("--ark-{name}"), curve));
    }
    for k in ["enter_scale", "press", "shift"] {
        out.push((format!("--ark-{}", k.replace('_', "-")), format!("{}", num(motion, k)?)));
    }
    out.push(("--ark-rise".into(), format!("{}px", num(motion, "rise")?)));
    Ok(out)
}

/// A spring as CSS has it, as the theme's CSS's are written: its length in ms,
/// and `linear()` through its samples ([`ark_theme::spring_samples`]).
fn spring_curve(stiffness: f64, damping: f64, rest: f64) -> (i64, String) {
    let (ms, points) = ark_theme::spring_samples(stiffness, damping, rest);
    let points: Vec<String> = points.iter().map(|p| format!("{p:.4}")).collect();
    (ms, format!("linear({}, 1)", points.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A theme's spring is the page's own curve when it is the theme's own:
    /// the theme's CSS's, from the standard theme's springs.
    #[test]
    fn the_theme_own_springs_are_theme_css_curves() {
        let m = ark_theme_standard::Standard::TOKENS.motion;
        let num = |k: &str| {
            let v = match k {
                "stiffness" => m.stiffness,
                "move" => m.r#move,
                "size" => m.size,
                "fade-stiffness" => m.fade_stiffness,
                _ => m.rest,
            };
            format!("{v:?}").parse::<f64>().unwrap()
        };
        let css = crate::theme_css::css(None);
        let own = |name: &str| {
            css.lines()
                .find_map(|l| l.trim().strip_prefix(&format!("--ark-{name}: ")))
                .unwrap()
                .trim_end_matches(';')
                .to_string()
        };
        for (name, k, damping) in [
            ("move", num("stiffness"), num("move")),
            ("size", num("stiffness"), num("size")),
            ("fade", num("fade-stiffness"), num("move")),
        ] {
            let (ms, curve) = spring_curve(k, damping, num("rest"));
            assert_eq!(format!("{ms}ms"), own(&format!("{name}-ms")), "{name}'s length");
            assert_eq!(curve, own(name), "{name}'s curve");
        }
    }

    /// A layout's measures are written as the theme's CSS writes them.
    #[test]
    fn measures_are_written_as_theme_css() {
        let layout: Map<String, Value> = serde_json::from_str(r#"{"space_l": 20.0, "line_height": 1.5}"#).unwrap();
        let motion: Map<String, Value> = serde_json::from_str(r#"{"stiffness": 700.0, "fade_stiffness": 2500.0, "rest": 0.0005, "move": 1.0, "size": 1.0, "enter_scale": 0.96, "press": 0.97, "shift": 0.5, "rise": 8.0}"#).unwrap();
        let vars = variables(&layout, &motion).unwrap();
        assert!(vars.contains(&("--ark-space-l".into(), "20px".into())));
        assert!(vars.contains(&("--ark-line-height".into(), "1.5".into())));
        assert!(vars.contains(&("--ark-rise".into(), "8px".into())));
    }
}
