//! The `image` primitive (ui/docs/primitives.md): A picture by its URL.

use super::*;
use crate::view::Val;

/// A picture by its URL (`file:`, `data:` or `https:`), `label` said for
/// it (none when empty: a decoration), fitted until [`Layout::fill`].
pub fn image<M>(url: impl Into<Val<String>>, label: impl Into<Val<String>>) -> Layout<M> {
    Layout::of(Prim::Image {
        url: url.into(),
        label: label.into(),
        fill: false,
        decode: None,
    })
}
