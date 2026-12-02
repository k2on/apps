// Something is being waited on (ark_app's `Part::Spinner`).

import SwiftUI

/// Something is being waited on (ark_app's `Part::Spinner`): the system's
/// activity indicator.
public struct Spinner: View {
    public init() {}

    public var body: some View {
        ProgressView()
    }
}
