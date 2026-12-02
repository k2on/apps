//! `spinner`: the platform's activity indicator, a native control (`Part::Spinner`).

use crate::view::*;

/// Something is being waited on ([`Part::Spinner`]).
pub fn spinner<M>() -> View<M> {
    Part::Spinner.into()
}
