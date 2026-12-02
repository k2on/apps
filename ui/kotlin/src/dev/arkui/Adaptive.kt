// One layout on a regular width, another when compact (ark_app's `Part::Adaptive`):
// ui/docs/primitives.md.
package dev.arkui

import androidx.compose.runtime.Composable

/** [content] on a regular width (a tablet, an open Fold), [compact] on a compact one (a phone upright). */
@Composable
public fun Adaptive(compact: @Composable () -> Unit, content: @Composable () -> Unit) {
    if (currentSizeClass() == SizeClass.Compact) compact() else content()
}
