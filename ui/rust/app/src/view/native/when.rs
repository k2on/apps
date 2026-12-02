//! `when`, `either`, `when_some`: a component's own `if`, `if … else` and
//! `if let` over what it was handed.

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

/// `yes` while `cond` holds, else `no`: a component's own `if … else`,
/// recorded as the view's are (`View::When`) when `cond` is read from the
/// record.
pub fn either<M>(cond: impl Into<Val<bool>>, yes: impl Into<View<M>>, no: impl Into<View<M>>) -> View<M> {
    match cond.into() {
        Val::Is(true) => yes.into(),
        Val::Is(false) => no.into(),
        Val::At(path) => View::When {
            cond: path,
            yes: Box::new(yes.into()),
            no: Box::new(no.into()),
        },
    }
}

/// `yes` of what `opt` holds, while it holds something: a component's own
/// `if let`, recorded as the view's are (`View::WhenSome`, the value bound
/// as `item`) when `opt` is read from the record.
pub fn when_some<M, T>(opt: impl Into<Val<Option<T>>>, item: &'static str, yes: impl FnOnce(Val<T>) -> View<M>) -> View<M> {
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
