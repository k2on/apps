//! `when`, `when_some`: a component's own `if` and `if let` over what it was handed.

use crate::view::*;

/// `yes` while `cond` holds: a component's own `if`, recorded as the
/// view's are (`View::When`) when `cond` is read from the record.
pub fn when<M>(cond: impl Into<Val<bool>>, yes: impl Into<View<M>>) -> View<M> {
    match cond.into() {
        Val::Is(true) => yes.into(),
        Val::Is(false) => View::Empty,
        Val::At(path) => View::When {
            cond: path,
            yes: Box::new(yes.into()),
            no: Box::new(View::Empty),
        },
    }
}

/// `yes` of what `opt` holds, while it holds something: a component's own
/// `if let`, recorded as the view's are (`View::WhenSome`, the words bound
/// as `item`) when `opt` is read from the record.
pub fn when_some<M>(opt: impl Into<Val<Option<String>>>, item: &'static str, yes: impl FnOnce(Val<String>) -> View<M>) -> View<M> {
    match opt.into() {
        Val::Is(Some(t)) => yes(Val::Is(t)),
        Val::Is(None) => View::Empty,
        Val::At(path) => View::WhenSome {
            opt: path,
            item: item.into(),
            yes: Box::new(yes(Val::At(item.into()))),
            no: Box::new(View::Empty),
        },
    }
}
