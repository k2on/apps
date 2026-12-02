// The dynamic theme (ui/docs/theme.md), compiled only into ArkUI built for
// an app that takes it (`ARK_DYNAMIC_THEME`): every token reads it, and an
// app without it has none of this, its tokens `static let`s.
#if ARK_DYNAMIC_THEME
import Foundation
import Observation

/// The current theme: what every token (`LayoutTokens`, `MotionTokens`)
/// reads. Observable, so a view that read a token in its body is drawn again
/// when a theme is set. Set on the main thread, by the app's shell, when
/// its Rust sets one (`ark_app::theme::set`).
///
/// Observable by Observation's registrar written out, not `@Observable`: the
/// Observation macros need the compiler's plugin server, which a sandboxed
/// nix build cannot run (ArkUI's Holding.swift).
public final class CurrentTheme: Observable, @unchecked Sendable {
    public static let shared = CurrentTheme()

    private let registrar = ObservationRegistrar()
    private var current = (layout: LayoutTheme.own, motion: MotionTheme.own)

    public var layout: LayoutTheme {
        registrar.access(self, keyPath: \.layout)
        return current.layout
    }

    public var motion: MotionTheme {
        registrar.access(self, keyPath: \.motion)
        return current.motion
    }

    /// Why a theme was not set.
    public enum Refused: Error {
        case value(String)
    }

    private struct Theme: Decodable {
        let layout: LayoutTheme
        let motion: MotionTheme
    }

    /// The theme in `json` (`ui/theme.py json`'s shape) made the current
    /// one, each value checked as arkui checks it; one that fails is refused
    /// and the current theme stays.
    public func set(json: String) throws {
        let t = try JSONDecoder().decode(Theme.self, from: Data(json.utf8))
        guard t.motion.stiffness > 0, t.motion.fadeStiffness > 0, t.motion.bandStiffness > 0 else {
            throw Refused.value("a spring's stiffness is above nothing")
        }
        guard t.layout.compactWidth < t.layout.expandedWidth, t.layout.expandedWidth <= t.layout.sidebarMinWidth else {
            throw Refused.value("compact-width < expanded-width ≤ sidebar-min-width")
        }
        registrar.withMutation(of: self, keyPath: \.layout) {
            registrar.withMutation(of: self, keyPath: \.motion) {
                current = (t.layout, t.motion)
            }
        }
    }
}
#endif
