//! money's own components (ui/docs/primitives.md, "Inventory"): a
//! category's or a transaction's header card and a goal's progress, Rust
//! compositions of ArkUI's primitives and its card, which the generator
//! writes out as each toolkit's own layout. Only money lays these out, so
//! they are money's, not ArkUI's.

mod goal_progress;
mod goal_row;
mod header_card;
mod headline;
mod receipt;
mod spent_bar;
mod summary_card;

pub use goal_progress::goal_progress;
pub use goal_row::{goal_row, GoalRow};
pub use header_card::{header_card, HeaderCard};
pub use headline::{headline, Headline};
pub use receipt::{receipt_line, receipt_paper};
pub use spent_bar::spent_bar;
pub use summary_card::summary_card;
