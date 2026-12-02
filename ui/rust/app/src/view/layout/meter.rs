//! `meter`: the platform's progress bar, a native control (`Part::Meter`).

use crate::view::{Part, Val, View};

/// A bar of how far (`fraction`, 0 to 1) in a tint, `neutral` the
/// positive's (ArkUI's `MeterBar`: money's records have a `Meter` of their own).
pub fn meter<M>(fraction: impl Into<Val<f64>>, tint: impl Into<Val<String>>) -> View<M> {
    Part::Meter {
        fraction: fraction.into(),
        tint: tint.into(),
    }
    .into()
}
