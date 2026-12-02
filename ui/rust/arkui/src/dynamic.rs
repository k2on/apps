//! The dynamic theme: the theme read at run time and swapped while the app
//! runs, for an app that took it (arkui's `dynamic-theme` feature). Without
//! it every token (`layout_tokens`, `motion_tokens`) is a constant the
//! compiler folds in where it is read, and none of this is built.
//!
//! The current theme is one pointer, swapped whole: a token's read is an
//! atomic load and a field, no lock and no copy. A theme set is kept for the
//! rest of the process (a reader may hold it): themes are swapped by a
//! person, a handful of times, so what is kept is a few hundred bytes each.

use std::sync::atomic::{AtomicPtr, Ordering};

use serde::{Deserialize, Serialize};

use crate::{layout_tokens, motion_tokens};

/// Everything a theme says that is read at run time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub layout: layout_tokens::Layout,
    pub motion: motion_tokens::Motion,
}

/// The theme's own (ui/theme.toml).
pub static DEFAULT: Theme = Theme {
    layout: layout_tokens::DEFAULT,
    motion: motion_tokens::DEFAULT,
};

static CURRENT: AtomicPtr<Theme> = AtomicPtr::new(&DEFAULT as *const Theme as *mut Theme);

/// The current theme.
#[inline(always)]
pub fn current() -> &'static Theme {
    // Only ever a `&'static` (`DEFAULT`, or one `set` leaked): never freed.
    unsafe { &*CURRENT.load(Ordering::Acquire) }
}

/// Make `theme` the current one: what is drawn next reads it. The window
/// redraws on its next frame; an app asks for one after it swaps.
pub fn set(theme: Theme) {
    let kept: &'static mut Theme = Box::leak(Box::new(theme));
    CURRENT.store(kept, Ordering::Release);
}

/// Why a theme could not be read.
#[derive(Debug)]
pub enum Refused {
    /// Not a theme's JSON.
    Json(serde_json::Error),
    /// A value no theme may have: which, and why.
    Value(&'static str),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Json(e) => write!(f, "not a theme: {e}"),
            Refused::Value(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Refused {}

/// A theme from its JSON (`python3 ui/theme.py json`, or `Theme`'s own
/// serialisation): every value is checked, and the springs' responses are
/// worked out from their stiffness, as the theme's own are.
pub fn from_json(json: &str) -> Result<Theme, Refused> {
    let mut t: Theme = serde_json::from_str(json).map_err(Refused::Json)?;
    let response = |k: f32| 2.0 * std::f32::consts::PI / k.sqrt();
    if !(t.motion.stiffness > 0.0 && t.motion.fade_stiffness > 0.0 && t.motion.band_stiffness > 0.0) {
        return Err(Refused::Value("a spring's stiffness is above nothing"));
    }
    t.motion.response = response(t.motion.stiffness);
    t.motion.fade_response = response(t.motion.fade_stiffness);
    t.motion.band_response = response(t.motion.band_stiffness);
    if !(t.layout.compact_width < t.layout.expanded_width && t.layout.expanded_width <= t.layout.sidebar_min_width) {
        return Err(Refused::Value("compact-width < expanded-width ≤ sidebar-min-width"));
    }
    Ok(t)
}

/// The window's taker of an app's theme (`ark_app::theme::set`).
#[cfg(feature = "host")]
pub(crate) fn take(json: &str) -> Result<(), String> {
    from_json(json).map(set).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The theme's own reads back as itself, and a theme set is what every
    /// token reads next.
    #[test]
    fn a_theme_set_is_what_is_read() {
        let own = from_json(&serde_json::to_string(&DEFAULT).unwrap()).unwrap();
        assert_eq!(own.layout, DEFAULT.layout);
        assert!((own.motion.response - DEFAULT.motion.response).abs() < 1e-5);
        let mut roomy = DEFAULT;
        roomy.layout.space_l = 20.0;
        roomy.motion.stiffness = 400.0;
        set(from_json(&serde_json::to_string(&roomy).unwrap()).unwrap());
        assert_eq!(layout_tokens::space_l(), 20.0);
        assert!((motion_tokens::response() - 2.0 * std::f32::consts::PI / 20.0).abs() < 1e-5);
        set(DEFAULT);
        assert_eq!(layout_tokens::space_l(), DEFAULT.layout.space_l);
    }

    #[test]
    fn a_theme_that_cannot_be_is_refused() {
        let mut odd = DEFAULT;
        odd.layout.compact_width = 2000.0;
        assert!(matches!(from_json(&serde_json::to_string(&odd).unwrap()), Err(Refused::Value(_))));
        assert!(matches!(from_json("{}"), Err(Refused::Json(_))));
    }

    /// `theme.py json`'s, which says no response (each is worked out), is
    /// the theme's own.
    #[test]
    fn theme_py_json_is_the_theme_own() {
        let out = std::process::Command::new("python3")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../../theme.py"))
            .arg("json")
            .output();
        // A build with no python (nix's sandbox) has no theme.py to ask.
        let Ok(out) = out else { return };
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let own = from_json(std::str::from_utf8(&out.stdout).unwrap()).unwrap();
        assert_eq!(own.layout, DEFAULT.layout);
        assert!((own.motion.response - DEFAULT.motion.response).abs() < 1e-5);
    }
}
