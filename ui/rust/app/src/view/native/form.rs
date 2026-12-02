//! `form`: a form's fields as the platform holds them, a native container (`Part::Form`).

use crate::view::*;

/// A form's fields, held as the platform holds them ([`Part::Form`]).
pub fn form<M>(content: impl Into<View<M>>) -> View<M> {
    Part::Form {
        content: Box::new(content.into()),
    }
    .into()
}
