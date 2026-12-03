//! ArkUI's native containers and controls that a composition is built on
//! besides the primitives (ui/docs/primitives.md, "Overlay and Button"):
//! each written once per toolkit, because each carries the platform's
//! behaviour; each in a file of its own.

mod adaptive;
mod button;
mod form;
mod mark;
mod overlay;
mod qr_picture;
mod sparkline;
mod spinner;
mod when;

pub use adaptive::adaptive;
pub use button::{
    button, capsule_button, form_button, wide_button, ButtonBuilder, ButtonConfiguration, ButtonRole, ButtonStyle, Custom, CustomButtonStyle,
    HeldLook, IntoButtonStyle, PlainButtonStyle,
};
pub use form::form;
pub use mark::mark;
pub use overlay::{lift_overlays, overlay, OverlayKind};
pub use qr_picture::qr_picture;
pub use sparkline::sparkline;
pub use spinner::spinner;
pub use when::{either, when, when_some};
