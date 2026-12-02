//! The `text` primitive (ui/docs/primitives.md): Words, in a face and an ink.

use super::*;
use crate::view::Val;

/// Words, in the body's style and the words' colour until told otherwise.
pub fn text<M>(words: impl Into<Val<String>>) -> Layout<M> {
    Layout::of(Prim::Text(Words {
        text: words.into(),
        style: TextStyle::Body,
        ink: Ink::Ink,
        lines: None,
        centred: false,
        if_any: false,
    }))
}
