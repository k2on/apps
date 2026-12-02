//! The `spacer` primitive (ui/docs/primitives.md): What is left along its stack's axis.

use super::*;

/// What is left along its stack's axis.
pub fn spacer<M>() -> Layout<M> {
    Layout::of(Prim::Spacer { min: None })
}

/// What is left along its stack's axis, at least `min`.
pub fn spacer_min<M>(min: Space) -> Layout<M> {
    Layout::of(Prim::Spacer { min: Some(min) })
}
