//! `confirmation_dialog`: a question before something that cannot be undone, a composition of the primitives and
//! ArkUI's native parts (ui/docs/primitives.md, "Overlay and Button").

use crate::view::*;

/// A question before something that cannot be undone: its [`Confirming::action`]s,
/// then Cancel, which sends `cancel`.
pub fn confirmation_dialog<M>(title: impl Into<Val<String>>, message: impl Into<Val<String>>, cancel: M) -> Confirming<M> {
    Confirming {
        title: title.into(),
        message: message.into(),
        actions: vec![],
        cancel,
    }
}

pub struct Confirming<M> {
    title: Val<String>,
    message: Val<String>,
    actions: Vec<DialogAction<M>>,
    cancel: M,
}

impl<M> Confirming<M> {
    /// An action, in the error's red when `destructive`.
    pub fn action(mut self, title: impl Into<Val<String>>, destructive: bool, tap: M) -> Self {
        self.actions.push(DialogAction {
            title: title.into(),
            destructive,
            tap,
        });
        self
    }
}

impl<M: Clone> From<Confirming<M>> for View<M> {
    /// A dialog's face (`dialog_face`): the question, what it means, and
    /// Cancel then each action, a destructive one in the error colour.
    fn from(c: Confirming<M>) -> View<M> {
        let mut actions: Vec<View<M>> = vec![button("Cancel", c.cancel.clone())
            .role(ButtonRole::Cancel)
            .button_style(ButtonStyle::Borderless)
            .into()];
        actions.extend(c.actions.into_iter().map(|a| {
            // A destructive action outlined in the error colour, any other
            // filled in the accent.
            match a.destructive {
                true => button(a.title, a.tap)
                    .role(ButtonRole::Destructive)
                    .button_style(ButtonStyle::Bordered)
                    .into(),
                false => button(a.title, a.tap).button_style(ButtonStyle::BorderedProminent).into(),
            }
        }));
        overlay(
            OverlayKind::Dialog,
            c.cancel,
            dialog_face(c.title, text(c.message).ink(Ink::Quiet).if_any().fill_width_at(Align::Start), actions),
        )
    }
}
