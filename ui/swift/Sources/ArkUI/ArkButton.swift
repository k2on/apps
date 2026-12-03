// A button (ark_app's `Part::Button`): ui/docs/primitives.md, "Overlay
// and Button".

import ArkUICore
import SwiftUI

/// What a button does, apart from how it looks (ark_app's `ButtonRole`):
/// SwiftUI's `ButtonRole`.
public enum ArkButtonRole: Sendable {
    /// What cannot be taken back (Delete).
    case destructive
    /// Leaves without doing anything (Cancel): Escape on the Mac.
    case cancel

    var role: ButtonRole {
        switch self {
        case .destructive: .destructive
        case .cancel: .cancel
        }
    }
}

/// How a button looks, apart from what it does (ark_app's `ButtonStyle`),
/// SwiftUI's button styles' way: set on a button (`ArkButton`'s `style`)
/// or on anything that holds buttons (`.arkButtonStyle(_:)`), in the
/// environment, where every `ArkButton` inside without its own reads it.
public enum ArkButtonStyle: Sendable {
    /// No style said: borderless, as on every toolkit.
    case automatic
    /// Words alone, in the accent (red when destructive).
    case borderless
    /// Glass on the iPhone and the iPad, the Mac's push button: a second choice.
    case bordered
    /// Glass filled in the accent (the Mac's default button): the one thing to do.
    case borderedProminent
}

private struct ArkButtonStyleKey: EnvironmentKey {
    static let defaultValue = ArkButtonStyle.automatic
}

extension EnvironmentValues {
    /// The style an `ArkButton` with none of its own is drawn in.
    public var arkButtonStyle: ArkButtonStyle {
        get { self[ArkButtonStyleKey.self] }
        set { self[ArkButtonStyleKey.self] = newValue }
    }
}

extension View {
    /// Every `ArkButton` inside without a style of its own drawn in `style`
    /// (ark_app's `Modify::button_style`); a nearer one wins.
    public func arkButtonStyle(_ style: ArkButtonStyle) -> some View {
        environment(\.arkButtonStyle, style)
    }
}

/// A button (ark_app's `Part::Button`): its glyph and its title, doing what
/// `role` says, drawn in `style` or else the environment's
/// (`.arkButtonStyle`), as wide as its column while `wide` (a page's
/// Continue, an album's Play); while `busy`, a spinner before its title and
/// no press. The system's own button and its own press: glass on the
/// iPhone and the iPad, the Mac's push button on the Mac.
@available(iOS 26.0, *)
public struct ArkButton: View {
    let title: String
    let glyph: String?
    let role: ArkButtonRole?
    let style: ArkButtonStyle?
    let wide: Bool
    let enabled: Bool
    let busy: Bool
    let onTap: () -> Void
    @Environment(\.arkButtonStyle) private var held

    public init(_ title: String, glyph: String? = nil, role: ArkButtonRole? = nil, style: ArkButtonStyle? = nil,
                wide: Bool = false, enabled: Bool = true, busy: Bool = false, onTap: @escaping () -> Void) {
        self.title = title
        self.glyph = glyph
        self.role = role
        self.style = style
        self.wide = wide
        self.enabled = enabled
        self.busy = busy
        self.onTap = onTap
    }

    public var body: some View {
        let b = Button(role: role?.role, action: onTap) {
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
        switch style ?? held {
        case .automatic, .borderless: b.buttonStyle(.borderless)
        case .bordered: b.buttonStyle(.bordered)
        case .borderedProminent: b.buttonStyle(.borderedProminent).tint(Color.accent)
        }
        #else
        switch style ?? held {
        case .automatic, .borderless: b.buttonStyle(.borderless)
        case .bordered: b.buttonStyle(.glass)
        case .borderedProminent: b.buttonStyle(.glassProminent).tint(Color.accent)
        }
        #endif
    }
}
