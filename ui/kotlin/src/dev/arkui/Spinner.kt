// Something is being waited on (ark_app's `Part::Spinner`).
package dev.arkui

import androidx.compose.foundation.layout.size
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ProgressIndicatorDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/** Something is being waited on (ark_app's `Part::Spinner`): Material's circular indicator, a glyph's size. */
@Composable
public fun Spinner() {
    CircularProgressIndicator(Modifier.size(ButtonDefaults.IconSize), strokeWidth = ProgressIndicatorDefaults.CircularStrokeWidth)
}
