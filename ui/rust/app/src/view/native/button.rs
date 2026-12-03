//! `button`: the platform's button, a native control (`Part::Button`), and its shorthands.

use crate::view::*;

/// What a button does, apart from how it looks (SwiftUI's `ButtonRole`):
/// a style draws a role its own way (a destructive one in the error colour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonRole {
    /// Undoes nothing: what cannot be taken back (Delete).
    Destructive,
    /// Leaves without doing anything (Cancel).
    Cancel,
}

impl ButtonRole {
    /// As the phones spell it.
    pub fn case(self) -> &'static str {
        match self {
            ButtonRole::Destructive => "destructive",
            ButtonRole::Cancel => "cancel",
        }
    }
}

/// How a button looks (SwiftUI's `ButtonStyle`), apart from what it does.
/// Set on a button ([`ButtonBuilder::button_style`]) or on anything that
/// holds buttons ([`crate::view::Modify::button_style`]), where every
/// button inside without one of its own takes it: SwiftUI's environment,
/// a Compose `CompositionLocal`, what iced and the browser are drawing in.
/// A button with no style anywhere above it is [`ButtonStyle::Automatic`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    /// No style said: drawn as [`ButtonStyle::Borderless`] on every
    /// toolkit, so a button looks the same everywhere.
    Automatic,
    /// Words alone, in the accent (the error colour when destructive):
    /// Cancel, Done.
    Borderless,
    /// An outline (glass on the iPhone and the iPad, the Mac's push
    /// button): a second choice.
    Bordered,
    /// Filled in the accent (the error colour when destructive): the one
    /// thing to do.
    BorderedProminent,
}

impl ButtonStyle {
    /// As the phones spell it (`ArkButtonStyle`).
    pub fn case(self) -> &'static str {
        match self {
            ButtonStyle::Automatic => "automatic",
            ButtonStyle::Borderless => "borderless",
            ButtonStyle::Bordered => "bordered",
            ButtonStyle::BorderedProminent => "borderedProminent",
        }
    }

    /// What it draws as: [`ButtonStyle::Automatic`] is borderless.
    pub fn resolved(self) -> ButtonStyle {
        match self {
            ButtonStyle::Automatic => ButtonStyle::Borderless,
            s => s,
        }
    }
}

/// A form's button: as wide as the form, outlined.
pub fn form_button<M>(title: &'static str, enabled: impl Into<Val<bool>>, tap: M) -> View<M> {
    button(title, tap).button_style(ButtonStyle::Bordered).wide().enabled(enabled).into()
}

/// A button ([`Part::Button`]) sending `tap`, at its own size until
/// [`ButtonBuilder::wide`]: its title (and a glyph), no look of its own. How
/// it looks is its style ([`ButtonStyle`]): its own, or what holds it says.
pub fn button<M>(title: impl Into<Val<String>>, tap: M) -> ButtonBuilder<M> {
    ButtonBuilder {
        title: title.into(),
        glyph: None,
        role: None,
        style: None,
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
    role: Option<ButtonRole>,
    style: Option<ButtonStyle>,
    wide: bool,
    enabled: Val<bool>,
    busy: Val<bool>,
    tap: M,
}

impl<M> ButtonBuilder<M> {
    /// What it does ([`ButtonRole`]): its style draws it so.
    pub fn role(mut self, r: ButtonRole) -> Self {
        self.role = Some(r);
        self
    }

    /// Its own style, whatever holds it says ([`ButtonStyle`]).
    pub fn button_style(mut self, s: ButtonStyle) -> Self {
        self.style = Some(s);
        self
    }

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
            role: b.role,
            style: b.style,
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
    button(title, tap).button_style(if prominent {
        ButtonStyle::BorderedProminent
    } else {
        ButtonStyle::Bordered
    })
}

/// A page-wide button: `prominent` the accent filled, outlined otherwise.
pub fn wide_button<M>(title: impl Into<Val<String>>, prominent: bool, enabled: impl Into<Val<bool>>, busy: impl Into<Val<bool>>, tap: M) -> View<M> {
    capsule_button(title, prominent, tap).wide().enabled(enabled).busy(busy).into()
}
