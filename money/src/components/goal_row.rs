//! `goal_row`: a thing toward a goal, money's composition: its name, the
//! platform's bar of how far, words under it, and its figure in a badge
//! (on a regular width its two figures in columns before it).

use ark_app::view::*;

/// A goal row's face being built ([`goal_row`]): `meter_row`'s calls, so a
/// view reads the same.
pub struct GoalRow<M> {
    title: Val<String>,
    status: Val<String>,
    status_tint: Val<String>,
    mark: Option<(Val<Option<String>>, Val<i64>)>,
    faded: Val<bool>,
    meter: Option<(Val<Option<f64>>, Val<String>)>,
    note: Option<(Val<Option<String>>, Val<String>)>,
    note_end: Option<Val<Option<String>>>,
    columns: Option<(Val<String>, Val<String>)>,
    _m: std::marker::PhantomData<M>,
}

/// A thing toward a goal: `title`, and `status` in a badge of `tint`.
pub fn goal_row<M>(title: impl Into<Val<String>>, status: impl Into<Val<String>>, tint: impl Into<Val<String>>) -> GoalRow<M> {
    GoalRow {
        title: title.into(),
        status: status.into(),
        status_tint: tint.into(),
        mark: None,
        faded: Val::Is(false),
        meter: None,
        note: None,
        note_end: None,
        columns: None,
        _m: std::marker::PhantomData,
    }
}

impl<M> GoalRow<M> {
    /// Its mark before its name, while there is one ([`mark`]).
    pub fn mark(mut self, glyph: impl Into<Val<Option<String>>>, slot: impl Into<Val<i64>>) -> Self {
        self.mark = Some((glyph.into(), slot.into()));
        self
    }
    /// Its name quiet while this holds (a hidden category).
    pub fn faded(mut self, on: impl Into<Val<bool>>) -> Self {
        self.faded = on.into();
        self
    }
    /// The bar of how far, while there is a goal, in `tint`.
    pub fn meter(mut self, fraction: impl Into<Val<Option<f64>>>, tint: impl Into<Val<String>>) -> Self {
        self.meter = Some((fraction.into(), tint.into()));
        self
    }
    /// Words under the bar, in `tint`, while there are any.
    pub fn note(mut self, words: impl Into<Val<Option<String>>>, tint: impl Into<Val<String>>) -> Self {
        self.note = Some((words.into(), tint.into()));
        self
    }
    /// Quiet words at the end of the note's line.
    pub fn note_end(mut self, words: impl Into<Val<Option<String>>>) -> Self {
        self.note_end = Some(words.into());
        self
    }
    /// Two figures in columns before the badge, on a regular width.
    pub fn columns(mut self, first: impl Into<Val<String>>, second: impl Into<Val<String>>) -> Self {
        self.columns = Some((first.into(), second.into()));
        self
    }
}

impl<M> From<GoalRow<M>> for View<M> {
    fn from(r: GoalRow<M>) -> View<M> {
        let title = r.title;
        let name = hstack((
            match r.mark {
                Some((glyph, slot)) => when_some(glyph, "mark", move |g| mark(g, slot)),
                None => View::Empty,
            },
            either(r.faded, text(title.clone()).ink(Ink::Quiet).lines(2), text(title).lines(2)),
        ))
        .spacing(Space::S);
        let bar = match r.meter {
            Some((fraction, tint)) => when_some(fraction, "fraction", move |f| {
                hstack(meter(f, tint)).fill_width().max_width(Measure::Progress).into()
            }),
            None => View::Empty,
        };
        let note = hstack((
            match r.note {
                Some((words, tint)) => when_some(words, "note", move |w| text(w).style(TextStyle::Caption).ink(Ink::Tint(tint)).into()),
                None => View::Empty,
            },
            spacer_min(Space::S),
            match r.note_end {
                Some(words) => when_some(words, "end", |w| text(w).style(TextStyle::Caption).ink(Ink::Quiet).into()),
                None => View::Empty,
            },
        ));
        let badge = || status_badge(r.status.clone(), r.status_tint.clone());
        let end: View<M> = match r.columns {
            Some((first, second)) => adaptive(
                hstack((
                    text(first).lines(1).fill_width_at(Align::End).width(Measure::AmountColumn),
                    text(second)
                        .ink(Ink::Quiet)
                        .lines(1)
                        .fill_width_at(Align::End)
                        .width(Measure::AmountColumn),
                    hstack((spacer(), badge())).width(Measure::AmountColumn),
                ))
                .spacing(Space::S),
                badge(),
            ),
            None => badge(),
        };
        hstack((
            vstack((name, bar, note))
                .spacing(Space::Xs)
                .align(Align::Start)
                .fill_width_at(Align::Start)
                .grow(),
            end,
        ))
        .spacing(Space::M)
        .padding(Edges::Vertical, Space::Xs)
        .fill_width()
        .into()
    }
}
