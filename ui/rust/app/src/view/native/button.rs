//! `button`: the platform's button, a native control (`Part::Button`), and its shorthands.

use crate::view::*;

/// How a [`Part::Button`] is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonLook {
    /// Words alone, in the accent: Cancel, Done.
    Plain,
    /// An outline (glass on the iPhone): a second choice.
    Bordered,
    /// Filled in the accent: the one thing to do.
    Prominent,
    /// In the error colour: what cannot be undone (Delete).
    Destructive,
}

impl ButtonLook {
    /// As the phones' `ButtonLook` spells it.
    pub fn case(self) -> &'static str {
        match self {
            ButtonLook::Plain => "plain",
            ButtonLook::Bordered => "bordered",
            ButtonLook::Prominent => "prominent",
            ButtonLook::Destructive => "destructive",
        }
    }
}

/// A form's button: as wide as the form, outlined.
pub fn form_button<M>(title: &'static str, enabled: impl Into<Val<bool>>, tap: M) -> View<M> {
    button(title, ButtonLook::Bordered, tap).wide().enabled(enabled).into()
}

/// A button ([`Part::Button`]), at its own size until [`ButtonBuilder::wide`].
pub fn button<M>(title: impl Into<Val<String>>, look: ButtonLook, tap: M) -> ButtonBuilder<M> {
    ButtonBuilder {
        title: title.into(),
        glyph: None,
        look,
        wide: false,
        enabled: Val::Is(true),
        busy: Val::Is(false),
        tap,
    }
}

/// A button being built ([`button`]).
pub struct ButtonBuilder<M> {
    title: Val<String>,
    glyph: Option<Val<String>>,
    look: ButtonLook,
    wide: bool,
    enabled: Val<bool>,
    busy: Val<bool>,
    tap: M,
}

impl<M> ButtonBuilder<M> {
    /// A glyph (a Lucide name) before its title.
    pub fn glyph(mut self, g: impl Into<Val<String>>) -> Self {
        self.glyph = Some(g.into());
        self
    }

    /// As wide as its column (a form's, a page's).
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Pressed only while this holds.
    pub fn enabled(mut self, on: impl Into<Val<bool>>) -> Self {
        self.enabled = on.into();
        self
    }

    /// While this holds, a spinner before its title and no press.
    pub fn busy(mut self, on: impl Into<Val<bool>>) -> Self {
        self.busy = on.into();
        self
    }
}

impl<M> From<ButtonBuilder<M>> for View<M> {
    fn from(b: ButtonBuilder<M>) -> View<M> {
        Part::Button {
            title: b.title,
            glyph: b.glyph,
            look: b.look,
            wide: b.wide,
            enabled: b.enabled,
            busy: b.busy,
            tap: b.tap,
        }
        .into()
    }
}

/// A button at its own size sending `tap`: `prominent` filled in the
/// accent, outlined otherwise; [`ButtonBuilder::glyph`] puts a glyph before
/// its title.
pub fn capsule_button<M>(title: impl Into<Val<String>>, prominent: bool, tap: M) -> ButtonBuilder<M> {
    button(title, if prominent { ButtonLook::Prominent } else { ButtonLook::Bordered }, tap)
}

/// A page-wide button: `prominent` the accent filled, outlined otherwise.
pub fn wide_button<M>(title: impl Into<Val<String>>, prominent: bool, enabled: impl Into<Val<bool>>, busy: impl Into<Val<bool>>, tap: M) -> View<M> {
    capsule_button(title, prominent, tap).wide().enabled(enabled).busy(busy).into()
}
