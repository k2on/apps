// What goes over the window (ark_app's `Part::Overlay`) and a form's
// fields in it (`Part::Form`): ui/docs/primitives.md, "Overlay and Button".

import ArkUICore
import SwiftUI

/// How an `Overlay` is presented (ark_app's `OverlayKind`).
public enum OverlayKind {
    /// A form to fill in: the system's sheet, as tall as the screen allows.
    case sheet
    /// A question or a notice: the system's sheet at its medium detent.
    case dialog
}

/// What goes over the window (ark_app's `Part::Overlay`), up for as long as
/// it is drawn (inside the `if let` of what it edits); put away by the
/// person (a swipe down, Esc on the Mac), `onDismiss`. Only the
/// presentation is native: the system's sheet, which dims what is under it
/// and moves as the system's does (ui/docs/motion.md: "use the platform's
/// sheet wherever it exists"). What it holds is the composed face every
/// toolkit draws alike (`dialog_face`: its title, its body, its buttons at
/// its foot), at the top of the sheet. On the Mac a sheet is a window over
/// the window, at least `LayoutTokens.sheetWidth` wide.
public struct Overlay<Content: View>: View {
    let kind: OverlayKind
    let onDismiss: () -> Void
    let content: Content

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
                #if os(macOS)
                content
                    .frame(maxHeight: .infinity, alignment: .top)
                    .frame(minWidth: CGFloat(LayoutTokens.sheetWidth), idealWidth: CGFloat(LayoutTokens.sheetWidth),
                           minHeight: kind == .sheet ? CGFloat(LayoutTokens.sheetHeight) : nil)
                    .onExitCommand(perform: onDismiss)
                #else
                content
                    .frame(maxHeight: .infinity, alignment: .top)
                    .presentationDetents(kind == .sheet ? [.large] : [.medium])
                    .presentationDragIndicator(.visible)
                #endif
            }
    }
}

/// A form's fields as the system holds them (ark_app's `Part::Form`): a
/// grouped `Form`, its rows the fields' own, on the sheet's ground. It
/// takes the room the sheet leaves between the face's title and its
/// buttons, and scrolls in it.
public struct FormBody<Content: View>: View {
    let content: Content

    public init(@ViewBuilder content: () -> Content) { self.content = content() }

    public var body: some View {
        Form { content }
            .formStyle(.grouped)
            .scrollContentBackground(.hidden)
            .frame(maxHeight: .infinity)
    }
}
