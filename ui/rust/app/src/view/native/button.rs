//! `button`: the platform's button, a native control (`Part::Button`), and its shorthands.

use std::rc::Rc;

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

/// What a custom button style is handed to draw a button (SwiftUI's
/// `ButtonStyleConfiguration`): what the button says and does, never how
/// it looks.
#[derive(Clone, Debug)]
pub struct ButtonConfiguration {
    pub title: Val<String>,
    pub glyph: Option<Val<String>>,
    pub role: Option<ButtonRole>,
    /// Pressed only while this holds: a style draws it dimmed or not.
    pub is_enabled: Val<bool>,
    /// While this holds it is not pressed: a style draws it as it likes.
    pub is_busy: Val<bool>,
    /// As wide as its column: the body is laid at that width.
    pub wide: bool,
}

impl ButtonConfiguration {
    /// Its label (SwiftUI's `configuration.label`): its glyph, then its
    /// title, in `ink`.
    pub fn label<M>(&self, ink: Ink) -> View<M> {
        let words = text(self.title.clone()).ink(ink.clone()).style(TextStyle::Headline);
        match &self.glyph {
            Some(g) => hstack((glyph(g.clone()).ink(ink), words)).spacing(Space::S).into(),
            None => words.into(),
        }
    }

    /// The ink its role says, where the style says none of its own: the
    /// negative tint when destructive, else `ink`.
    pub fn role_ink(&self, ink: Ink) -> Ink {
        match self.role {
            Some(ButtonRole::Destructive) => Ink::Tint(Val::Is("negative".into())),
            _ => ink,
        }
    }
}

/// A style of your own (SwiftUI's `ButtonStyle` protocol): how a button
/// looks, composed of the primitives in Rust, the same on every toolkit.
/// The press around it is the platform's own (`Press::Give`: it gives
/// as it is pressed, ui/docs/motion.md), so a style says no motion.
///
/// ```ignore
/// struct Pill;
/// impl CustomButtonStyle for Pill {
///     fn make_body<M: Clone + 'static>(&self, c: &ButtonConfiguration) -> View<M> {
///         c.label(Ink::OnAccent)
///             .padding(Edges::Horizontal, Space::L)
///             .padding(Edges::Vertical, Space::S)
///             .background(Surface::Accent)
///             .corner(Corner::Circle)
///             .into()
///     }
/// }
/// button("Save", Msg::Save).button_style(Pill)
/// ```
pub trait CustomButtonStyle {
    fn make_body<M: Clone + 'static>(&self, configuration: &ButtonConfiguration) -> View<M>;
}

/// SwiftUI's `.plain`: the label alone, in the words' colour (the
/// negative tint when destructive), no fill, no edge.
#[derive(Clone, Copy, Debug)]
pub struct PlainButtonStyle;

impl CustomButtonStyle for PlainButtonStyle {
    fn make_body<M: Clone + 'static>(&self, c: &ButtonConfiguration) -> View<M> {
        c.label(c.role_ink(Ink::Ink))
    }
}

/// What `.button_style(…)` takes: one of the platform's ([`ButtonStyle`])
/// or one of your own ([`CustomButtonStyle`]). Which it is is a type, so a
/// style of your own is called directly, never through a pointer.
pub trait IntoButtonStyle {
    /// What the button or layout given it carries.
    type Look;
    fn into_look(self) -> Self::Look;
}

impl IntoButtonStyle for ButtonStyle {
    type Look = Option<ButtonStyle>;
    fn into_look(self) -> Option<ButtonStyle> {
        Some(self)
    }
}

/// A button's or a layout's own style of yours.
#[derive(Clone, Copy, Debug)]
pub struct Custom<C>(pub C);

impl<C: CustomButtonStyle> IntoButtonStyle for C {
    type Look = Custom<C>;
    fn into_look(self) -> Custom<C> {
        Custom(self)
    }
}

/// What a layout does with a style it is given
/// ([`crate::view::Layout::button_style`]).
pub trait HeldLook<M> {
    fn hold(self, l: Layout<M>) -> Layout<M>;
}

/// The platform's: held by each toolkit as its environment.
impl<M> HeldLook<M> for Option<ButtonStyle> {
    fn hold(self, l: Layout<M>) -> Layout<M> {
        match self {
            Some(s) => l.modify(Modifier::ButtonStyle(s)),
            None => l,
        }
    }
}

/// Yours: drawn into every button inside with no style of its own, here,
/// so every toolkit is handed the same primitives.
impl<M: Clone + 'static, C: CustomButtonStyle> HeldLook<M> for Custom<C> {
    fn hold(self, l: Layout<M>) -> Layout<M> {
        let hook = move |p: Part<M>| restyle(&self.0, p);
        let id: Rc<dyn Fn(M) -> M> = Rc::new(|m| m);
        l.map_rc(&id, Some(&hook))
    }
}

/// A button drawn in a custom style: its body, pressed while it is
/// enabled and not busy (the platform's press, `Press::Give`), as wide as
/// its column while `wide`.
fn styled<M: Clone + 'static, C: CustomButtonStyle>(style: &C, c: ButtonConfiguration, tap: M) -> View<M> {
    let drawn = style.make_body(&c);
    let drawn: View<M> = match c.wide {
        true => hstack(drawn).fill_width().into(),
        false => drawn,
    };
    let pressed: View<M> = pressable(c.title.clone(), tap, drawn.clone()).into();
    either(c.is_busy, drawn.clone(), either(c.is_enabled, pressed, drawn))
}

/// A `Part::Button` with no style of its own, drawn in a custom style a
/// layout holds.
fn restyle<M: Clone + 'static, C: CustomButtonStyle>(style: &C, part: Part<M>) -> View<M> {
    match part {
        Part::Button {
            title,
            glyph,
            role,
            wide,
            enabled,
            busy,
            tap,
            ..
        } => styled(
            style,
            ButtonConfiguration {
                title,
                glyph,
                role,
                is_enabled: enabled,
                is_busy: busy,
                wide,
            },
            tap,
        ),
        p => p.into(),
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
        look: None,
        wide: false,
        enabled: Val::Is(true),
        busy: Val::Is(false),
        tap,
    }
}

/// A button being built ([`button`]), in `L`: the platform's style (or
/// none: what holds it says), or one of yours ([`Custom`]).
pub struct ButtonBuilder<M, L = Option<ButtonStyle>> {
    title: Val<String>,
    glyph: Option<Val<String>>,
    role: Option<ButtonRole>,
    look: L,
    wide: bool,
    enabled: Val<bool>,
    busy: Val<bool>,
    tap: M,
}

impl<M, L> ButtonBuilder<M, L> {
    /// What it does ([`ButtonRole`]): its style draws it so.
    pub fn role(mut self, r: ButtonRole) -> Self {
        self.role = Some(r);
        self
    }

    /// Its own style, whatever holds it says: the platform's
    /// ([`ButtonStyle`]) or your own ([`CustomButtonStyle`]).
    pub fn button_style<S: IntoButtonStyle>(self, s: S) -> ButtonBuilder<M, S::Look> {
        ButtonBuilder {
            title: self.title,
            glyph: self.glyph,
            role: self.role,
            look: s.into_look(),
            wide: self.wide,
            enabled: self.enabled,
            busy: self.busy,
            tap: self.tap,
        }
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

impl<M: Clone + 'static, C: CustomButtonStyle> From<ButtonBuilder<M, Custom<C>>> for View<M> {
    fn from(b: ButtonBuilder<M, Custom<C>>) -> View<M> {
        let c = ButtonConfiguration {
            title: b.title,
            glyph: b.glyph,
            role: b.role,
            is_enabled: b.enabled,
            is_busy: b.busy,
            wide: b.wide,
        };
        styled(&b.look.0, c, b.tap)
    }
}

impl<M> From<ButtonBuilder<M>> for View<M> {
    fn from(b: ButtonBuilder<M>) -> View<M> {
        Part::Button {
            title: b.title,
            glyph: b.glyph,
            role: b.role,
            style: b.look,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A pill: the label on the accent, round.
    struct Pill;
    impl CustomButtonStyle for Pill {
        fn make_body<M: Clone + 'static>(&self, c: &ButtonConfiguration) -> View<M> {
            hstack(c.label::<M>(Ink::OnAccent))
                .background(Surface::Accent)
                .corner(Corner::Circle)
                .into()
        }
    }

    fn pressed<M>(v: &View<M>) -> bool {
        matches!(v, View::Part(Part::Press { .. }))
    }

    fn kids<M>(v: View<M>) -> Vec<View<M>> {
        let View::Layout(l) = v else { panic!("not a layout") };
        let Prim::Stack { content, .. } = l.prim else { panic!("not a stack") };
        match *content {
            View::List(vs) => vs,
            one => vec![one],
        }
    }

    /// A button's own custom style is its body, pressed.
    #[test]
    fn own_custom_style_is_its_body_pressed() {
        let v: View<u8> = button("Save", 1).button_style(Pill).into();
        assert!(pressed(&v));
        let off: View<u8> = button("Save", 1).button_style(Pill).enabled(false).into();
        assert!(matches!(off, View::Layout(_)), "a disabled one is its body, unpressed");
    }

    /// Held, it is every button's inside with no style of its own: not
    /// one with its own, nor one under a style held nearer.
    #[test]
    fn held_custom_style_reaches_what_says_none() {
        let v: View<u8> = vstack((
            button("Plain", 1),
            button("Own", 2).button_style(ButtonStyle::Bordered),
            hstack(button("Nearer", 3)).button_style(ButtonStyle::BorderedProminent),
        ))
        .button_style(Pill)
        .into();
        let k = kids(v);
        assert!(pressed(&k[0]));
        assert!(matches!(
            &k[1],
            View::Part(Part::Button {
                style: Some(ButtonStyle::Bordered),
                ..
            })
        ));
        assert!(matches!(&kids(k[2].clone())[..], [View::Part(Part::Button { style: None, .. })]));
    }
}
