//! `overlay`: what goes over the window, a native container (`Part::Overlay`).

use crate::view::*;

/// How an [`Part::Overlay`] is presented: the platform's own way, the same
/// on every toolkit that has one (ui/docs/motion.md: "use the platform's
/// sheet wherever it exists"; modals stay centred on the window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayKind {
    /// A form to fill in: the phones' sheet from the foot of the screen
    /// (SwiftUI's `.sheet`, Compose's `ModalBottomSheet`), the Mac's sheet,
    /// a dialog in the middle of the window on the desktop and in the
    /// browser (a sheet from the foot of a compact one).
    Sheet,
    /// A question or a notice: a short sheet on the iPhone (its medium
    /// detent), Compose's `Dialog`, a dialog in the middle of the window on
    /// the desktop and in the browser.
    Dialog,
}

impl OverlayKind {
    /// As the phones' `OverlayKind` spells it.
    pub fn case(self) -> &'static str {
        match self {
            OverlayKind::Sheet => "sheet",
            OverlayKind::Dialog => "dialog",
        }
    }
}

/// `view` with every [`Part::Overlay`] in it taken out, and those
/// overlays, outermost first: what a desktop window and the browser draw
/// over the whole window (a modal belongs to the window, ui/docs/motion.md),
/// whichever page or pane put it up. An overlay over another (a receipt
/// typed over its transaction) comes after the one it is over, and is the
/// one shown while it is up.
pub fn lift_overlays<M>(view: View<M>) -> (View<M>, Vec<View<M>>) {
    fn walk<M>(v: View<M>, out: &mut Vec<View<M>>) -> View<M> {
        match v {
            View::List(vs) => View::List(vs.into_iter().map(|v| walk(v, out)).collect()),
            View::Part(Part::Overlay { kind, dismiss, content }) => {
                let at = out.len();
                out.push(View::Empty);
                let content = walk(*content, out);
                out[at] = View::Part(Part::Overlay {
                    kind,
                    dismiss,
                    content: Box::new(content),
                });
                View::Empty
            }
            View::Part(Part::Page {
                title,
                refresh,
                top,
                content,
            }) => View::Part(Part::Page {
                title,
                refresh,
                top: Box::new(walk(*top, out)),
                content: Box::new(walk(*content, out)),
            }),
            View::Part(Part::Detail { content }) => View::Part(Part::Detail {
                content: Box::new(walk(*content, out)),
            }),
            View::Part(Part::Form { content }) => View::Part(Part::Form {
                content: Box::new(walk(*content, out)),
            }),
            View::Part(Part::FormSection { header, footer, content }) => View::Part(Part::FormSection {
                header,
                footer,
                content: Box::new(walk(*content, out)),
            }),
            View::Layout(mut l) => {
                if let layout::Prim::Stack { content, .. } | layout::Prim::Scroll { content, .. } = &mut l.prim {
                    let inner = std::mem::replace(&mut **content, View::Empty);
                    **content = walk(inner, out);
                }
                View::Layout(l)
            }
            v => v,
        }
    }
    let mut out = vec![];
    let rest = walk(view, &mut out);
    (rest, out)
}

/// What goes over the window ([`Part::Overlay`]): `content` presented the
/// platform's way, `dismiss` sent when the person puts it away.
pub fn overlay<M>(kind: OverlayKind, dismiss: M, content: impl Into<View<M>>) -> View<M> {
    Part::Overlay {
        kind,
        dismiss,
        content: Box::new(content.into()),
    }
    .into()
}
