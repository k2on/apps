//! The `zstack` primitive (ui/docs/primitives.md): A stack in depth: its content one over another.

use super::*;
use crate::view::View;

/// Its content one over another, the first at the back (`ZStack`, `Box`).
pub fn zstack<M>(content: impl Into<View<M>>) -> Layout<M> {
    stack(Axis::Depth, content)
}
