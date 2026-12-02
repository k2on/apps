//! The components several apps share, built of the primitives
//! (ui/docs/primitives.md): laid out once, here, and drawn by every toolkit
//! through the generator, as no part of their own. Each is generic — no
//! money word, no media word — and used by more than one app; one app's own
//! components are that app's (harken's covers and rows are
//! harken-app's `parts`).

mod alert;
mod confirmation_dialog;
mod dialog_face;
mod empty_state;
mod form_sheet;
mod prompt;
mod status_badge;
mod status_line;
mod tile;
mod title_stack;

pub use alert::alert;
pub use confirmation_dialog::{confirmation_dialog, Confirming};
pub use dialog_face::dialog_face;
pub use empty_state::empty_state;
pub use form_sheet::{form_sheet, Confirm, SheetBuilder};
pub use prompt::prompt;
pub use status_badge::status_badge;
pub use status_line::status_line;
pub use tile::tile;
pub use title_stack::{title_stack, TitleStack};
