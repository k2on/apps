// One layout on a regular width, another when compact (ark_app's
// `Part::Adaptive`): ui/docs/primitives.md.

import SwiftUI

/// `content` on a regular width (an iPad, a Mac), `compact` on a compact
/// one (an iPhone upright) or at the accessibility text sizes, where
/// columns side by side would not fit.
public struct Adaptive<Regular: View, Compact: View>: View {
    let regular: Regular
    let compact: Compact
    @Environment(\.dynamicTypeSize) private var type
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var size
    private var wide: Bool { size != .compact && !type.isAccessibilitySize }
    #else
    private var wide: Bool { !type.isAccessibilitySize }
    #endif

    public init(@ViewBuilder _ content: () -> Regular, @ViewBuilder compact: () -> Compact) {
        self.regular = content()
        self.compact = compact()
    }

    public var body: some View {
        if wide { regular } else { compact }
    }
}
