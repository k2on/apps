// What goes over the window (ark_app's `Part::Overlay`) and a form's
// fields in it (`Part::Form`): ui/docs/primitives.md, "Overlay and Button".

import ArkUICore
import SwiftUI

/// How an `Overlay` is presented (ark_app's `OverlayKind`).
public enum OverlayKind {
    /// A form to fill in: the system's sheet, as tall as what it holds.
    case sheet
    /// A question or a notice: the same sheet, as tall as what it holds.
    case dialog
}

/// What goes over the window (ark_app's `Part::Overlay`), up for as long as
/// it is drawn (inside the `if let` of what it edits); put away by the
/// person (a swipe down, Esc on the Mac), `onDismiss`. Only the
/// presentation is native: the system's sheet, which dims what is under it
/// and moves as the system's does (ui/docs/motion.md: "use the platform's
/// sheet wherever it exists"). What it holds is the composed face every
/// toolkit draws alike (`dialog_face`: its title, its body, its buttons at
/// its foot), and the sheet is as tall as that face, as the desktop's and
/// the browser's panels are: a detent of its height on the iPhone, the
/// form sheet fitted to it on the iPad and the Mac (`sheet-width` wide).
public struct Overlay<Content: View>: View {
    let kind: OverlayKind
    let onDismiss: () -> Void
    let content: Content
    /// The face's height, as it was last laid out: the iPhone's detent.
    @State private var height: CGFloat = 0

    public init(kind: OverlayKind, onDismiss: @escaping () -> Void, @ViewBuilder content: () -> Content) {
        self.kind = kind
        self.onDismiss = onDismiss
        self.content = content()
    }

    public var body: some View {
        Color.clear
            .frame(width: 0, height: 0)
            .listRowBackground(Color.clear)
            .accessibilityHidden(true)
            .sheet(isPresented: Binding(get: { true }, set: { if !$0 { onDismiss() } })) {
                face
                    #if os(macOS)
                    .frame(width: CGFloat(LayoutTokens.sheetWidth))
                    .onExitCommand(perform: onDismiss)
                    #else
                    .presentationDetents(height > 0 ? [.height(height)] : [.medium])
                    .presentationDragIndicator(.visible)
                    #endif
                    .presentationSizing(.form.fitted(horizontal: false, vertical: true))
            }
    }

    /// The face at its own height, measured.
    private var face: some View {
        content
            .fixedSize(horizontal: false, vertical: true)
            .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { height = $0 }
    }
}

/// A form's fields (ark_app's `Part::Form`): one under another a section's
/// gap apart, each text field the system's rounded one, as the desktop's
/// and the browser's forms draw theirs.
public struct FormBody<Content: View>: View {
    let content: Content

    public init(@ViewBuilder content: () -> Content) { self.content = content() }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.l) { content }
            .textFieldStyle(.roundedBorder)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}
