//! `adaptive`: one layout on a regular width, another when compact, a
//! native container (`Part::Adaptive`): the platform says which it is.

use crate::view::*;

/// `regular` on a regular width (an iPad, a Mac, the desktop's and the
/// browser's wide windows), `compact` on a compact one (a phone upright, a
/// folded Fold, a narrow window), or at the largest text sizes: SwiftUI's
/// horizontal size class, Compose's window width against `compact-width`,
/// the desktop's and the browser's window.
pub fn adaptive<M>(regular: impl Into<View<M>>, compact: impl Into<View<M>>) -> View<M> {
    Part::Adaptive {
        regular: Box::new(regular.into()),
        compact: Box::new(compact.into()),
    }
    .into()
}
