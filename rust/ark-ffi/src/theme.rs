//! The dynamic theme on the phones, for an app that takes it (ark-app's
//! `dynamic-theme`, ui/docs/theme.md): the theme an app sets
//! (`ark_app::theme::set`) is kept here and the shell is told something
//! moved; the shell reads it (`ArkHost::taken_theme`) and its ArkUI, built
//! with its dynamic theme, draws with it. Without the feature none of this
//! is built, nor is the shell's half.

use std::sync::{Arc, Mutex, Weak};

use crate::host::ArkHost;

/// The theme set and not yet read, and the host to tell.
static TAKEN: Mutex<Option<String>> = Mutex::new(None);
static HOST: Mutex<Option<Weak<ArkHost>>> = Mutex::new(None);

/// `host` takes the app's themes from now on.
pub(crate) fn serve(host: &Arc<ArkHost>) {
    *HOST.lock().unwrap() = Some(Arc::downgrade(host));
    ark_app::theme::host(take);
}

/// A theme's JSON kept for the shell, which is told. Read as far as its two
/// sections here; each value is the shell's to read.
fn take(json: &str) -> Result<(), String> {
    let theme: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("not a theme: {e}"))?;
    for section in ["layout", "motion"] {
        if !theme.get(section).is_some_and(serde_json::Value::is_object) {
            return Err(format!("a theme says its {section}"));
        }
    }
    *TAKEN.lock().unwrap() = Some(json.to_string());
    let host = HOST.lock().unwrap().as_ref().and_then(Weak::upgrade);
    if let Some(h) = host {
        h.tell_changed();
    }
    Ok(())
}

/// The theme set since the shell last read, once.
pub(crate) fn taken() -> Option<String> {
    TAKEN.lock().unwrap().take()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_theme_is_kept_once_and_a_strange_one_refused() {
        assert!(super::take("{}").is_err());
        super::take(r#"{"layout": {}, "motion": {}}"#).unwrap();
        assert!(super::taken().is_some());
        assert!(super::taken().is_none());
    }
}
