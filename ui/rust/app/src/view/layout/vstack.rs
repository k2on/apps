//! The `vstack` primitive (ui/docs/primitives.md): A column: its content one under another.

use super::*;
use crate::view::View;

/// Its content one under another (SwiftUI's `VStack`, Compose's `Column`).
pub fn vstack<M>(content: impl Into<View<M>>) -> Layout<M> {
    stack(Axis::Vertical, content)
}
