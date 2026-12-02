//! The `hstack` primitive (ui/docs/primitives.md): A row: its content one beside another.

use super::*;
use crate::view::View;

/// Its content side by side (`HStack`, `Row`).
pub fn hstack<M>(content: impl Into<View<M>>) -> Layout<M> {
    stack(Axis::Horizontal, content)
}
