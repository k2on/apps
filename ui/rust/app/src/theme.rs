//! The dynamic theme, for an app that takes it (ark-app's `dynamic-theme`
//! feature, ui/docs/theme.md): a theme swapped while the app runs. An app
//! without the feature has a static theme: each toolkit's tokens are
//! constants folded in where they are read, and none of this, nor any
//! toolkit's dynamic theme, is built into it.
//!
//! The app says which theme; the host it runs in (arkui's window, the
//! browser's page, the phones' shells) takes it and redraws. A theme is its
//! JSON: `python3 ui/theme.py json` prints the theme's own.

use std::sync::OnceLock;

/// What a host does with a theme's JSON: reads it, makes it the current
/// theme, or says why it cannot.
pub type Taker = fn(&str) -> Result<(), String>;

static HOST: OnceLock<Taker> = OnceLock::new();

/// The running host's: called once, as it starts.
#[doc(hidden)]
pub fn host(taker: Taker) {
    let _ = HOST.set(taker);
}

/// Why a theme was not taken.
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    /// No host is running to take it (a test, a headless run).
    NoHost,
    /// The host could not read it: why.
    Theme(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::NoHost => f.write_str("no host is running to take a theme"),
            Refused::Theme(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Refused {}

/// Make the theme in `json` the current one: what is drawn next reads it.
pub fn set(json: &str) -> Result<(), Refused> {
    let take = HOST.get().ok_or(Refused::NoHost)?;
    take(json).map_err(Refused::Theme)
}
