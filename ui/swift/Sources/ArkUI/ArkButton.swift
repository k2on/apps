// A button (ark_app's `Part::Button`): ui/docs/primitives.md, "Overlay
// and Button".

import ArkUICore
import SwiftUI

/// How an `ArkButton` is drawn (ark_app's `ButtonLook`).
public enum ButtonLook {
    /// Words alone, in the accent: Cancel, Done.
    case plain
    /// Glass (bordered on the Mac): a second choice.
    case bordered
    /// Filled in the accent: the one thing to do.
    case prominent
    /// In the error colour: what cannot be undone.
    case destructive
}

/// A button (ark_app's `Part::Button`): its glyph and its title, drawn as
/// `look` says, as wide as its column while `wide` (a page's Continue, an
/// album's Play); while `busy`, a spinner before its title and no press.
/// The system's own button and its own press: glass on the iPhone and the
/// iPad, the Mac's push button on the Mac.
@available(iOS 26.0, *)
public struct ArkButton: View {
    let title: String
    let glyph: String?
    let look: ButtonLook
    let wide: Bool
    let enabled: Bool
    let busy: Bool
    let onTap: () -> Void

    public init(_ title: String, glyph: String? = nil, look: ButtonLook, wide: Bool = false, enabled: Bool = true,
                busy: Bool = false, onTap: @escaping () -> Void) {
        self.title = title
        self.glyph = glyph
        self.look = look
        self.wide = wide
        self.enabled = enabled
        self.busy = busy
        self.onTap = onTap
    }

    public var body: some View {
        let b = Button(role: look == .destructive ? .destructive : nil, action: onTap) {
            HStack(spacing: Space.s) {
                if busy {
                    ProgressView()
                } else if let glyph {
                    Image(systemName: ArkGlyphs.sf(glyph)).accessibilityHidden(true)
                }
                Text(title)
            }
            .frame(maxWidth: wide ? .infinity : nil)
        }
        .controlSize(wide ? .large : .regular)
        .disabled(!enabled || busy)
        // Its title is its name, whatever the spinner beside it says.
        .accessibilityLabel(title)
        // On the Mac a push button as the Mac draws one, the default one
        // filled with the accent: glass drew a pale grey bar there with
        // faint words (app-screens 43796348626, Welcome's Get Started).
        #if os(macOS)
        switch look {
        case .plain: b.buttonStyle(.borderless)
        case .bordered, .destructive: b.buttonStyle(.bordered)
        case .prominent: b.buttonStyle(.borderedProminent).tint(Color.accent)
        }
        #else
        switch look {
        case .plain: b.buttonStyle(.borderless)
        case .bordered, .destructive: b.buttonStyle(.glass)
        case .prominent: b.buttonStyle(.glassProminent).tint(Color.accent)
        }
        #endif
    }
}
