//! The `swatch` primitive (ui/docs/primitives.md): The theme's derived square for a name.

use super::*;
use crate::view::Val;

/// The square derived from `seed`, filling the frame it is given.
pub fn swatch<M>(seed: impl Into<Val<String>>) -> Layout<M> {
    Layout::of(Prim::Swatch { seed: seed.into() })
}
