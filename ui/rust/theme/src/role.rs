//! Every colour's role, written once: what it is for, never a hue. A
//! primitive is drawn in a role (`.ink(Role::Quiet)`), and each platform
//! reads the role's colour from its theme: Swift's and Kotlin's
//! `ArkColor.<role>`, the web's `var(--ark-<role>)`, the desktop's palette.

use serde::{Deserialize, Serialize};

use crate::Rgb;

macro_rules! roles {
    ($($role:ident $field:ident $name:literal $doc:literal,)*) => {
        /// What a colour is for.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum Role {
            $(#[doc = $doc] $role,)*
        }

        impl Role {
            /// Every role, in the order they are written.
            pub const ALL: &'static [Role] = &[$(Role::$role,)*];

            /// Its name, kebab-case: `on-accent`.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Role::$role => $name,)*
                }
            }

            /// Its sentence: what it is for.
            pub const fn doc(self) -> &'static str {
                match self {
                    $(Role::$role => $doc,)*
                }
            }
        }

        /// Every role's colour on one side.
        #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub struct Side {
            $(#[doc = $doc] pub $field: Rgb,)*
        }

        impl Side {
            /// A role's colour.
            pub const fn get(&self, role: Role) -> Rgb {
                match role {
                    $(Role::$role => self.$field,)*
                }
            }

            /// Set a role's colour.
            pub fn set(&mut self, role: Role, color: Rgb) {
                match role {
                    $(Role::$role => self.$field = color,)*
                }
            }
        }
    };
}

roles! {
    Background background "background" "The page.",
    Surface surface "surface" "A plane over the page: a sheet, a card, a bar.",
    ContainerLowest container_lowest "container-lowest" "The faintest step a container takes off the page.",
    ContainerLow container_low "container-low" "A container one step off the page.",
    Container container "container" "A container: a field, a grouped list's rows.",
    ContainerHigh container_high "container-high" "A container a step further: a chip, a track.",
    ContainerHighest container_highest "container-highest" "The furthest step: a pressed row, a meter's track.",
    Glass glass "glass" "The fill of a glass chip, menu and sheet.",
    Outline outline "outline" "The edge of a control: a field, an unchecked box.",
    Hairline hairline "hairline" "A divider, and a cover's edge.",
    Ink ink "ink" "Text.",
    Quiet quiet "quiet" "Secondary text: a subtitle, a count, a caption.",
    Disabled disabled "disabled" "What cannot be pressed.",
    Scrim scrim "scrim" "What dims the page under a dialog.",
    Paper paper "paper" "A slip of paper (a receipt as it was printed): white on either side.",
    OnPaper on_paper "on-paper" "What is printed on paper.",
    InverseSurface inverse_surface "inverse-surface" "A snackbar: the other side's surface.",
    InverseInk inverse_ink "inverse-ink" "Text on the inverse surface.",
    Error error "error" "Wrong: an error, an overspent amount.",
    OnError on_error "on-error" "What is written on the error colour.",
    ErrorContainer error_container "error-container" "A quiet container for an error.",
    OnErrorContainer on_error_container "on-error-container" "What is written on that.",
    Caution caution "caution" "Worth a look: an amount short of its target.",
    OnCaution on_caution "on-caution" "What is written on the caution colour.",
    CautionContainer caution_container "caution-container" "A quiet container for a caution.",
    OnCautionContainer on_caution_container "on-caution-container" "What is written on that.",
    Positive positive "positive" "Good: money with a job, a goal met.",
    Accent accent "accent" "The accent: a filled button, a slider, a selected tab.",
    OnAccent on_accent "on-accent" "What is written on the accent.",
    AccentText accent_text "accent-text" "The accent as text: a link, the row playing.",
    AccentContainer accent_container "accent-container" "A quiet container in the accent.",
    OnAccentContainer on_accent_container "on-accent-container" "What is written on that.",
}

impl Role {
    /// Whether the role is the accent's: an app's own, the rest every app's.
    pub const fn is_accent(self) -> bool {
        matches!(
            self,
            Role::Accent | Role::OnAccent | Role::AccentText | Role::AccentContainer | Role::OnAccentContainer
        )
    }

    /// Its name, camelCase: `onAccent`, as Swift and Kotlin name it.
    pub fn camel(self) -> String {
        let mut out = String::new();
        for (i, w) in self.name().split('-').enumerate() {
            let mut cs = w.chars();
            if i > 0 {
                out.extend(cs.next().map(|c| c.to_ascii_uppercase()));
            }
            out.extend(cs);
        }
        out
    }
}
