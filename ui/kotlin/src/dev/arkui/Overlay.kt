// What goes over the window (ark_app's `Part::Overlay`) and a form's fields in it (`Part::Form`):
// ui/docs/primitives.md, "Overlay and Button".
package dev.arkui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogWindowProvider

/** How an [Overlay] is presented (ark_app's `OverlayKind`). */
public enum class OverlayKind {
    /** A form to fill in: Material's bottom sheet. */
    Sheet,

    /** A question or a notice: a dialog in the middle of the screen. */
    Dialog,
}

/**
 * What goes over the window (ark_app's `Part::Overlay`), up for as long as it is composed; put
 * away by the person (a swipe down, back, a tap outside), [onDismiss]. Only the presentation is
 * native: Material's bottom sheet ([OverlayKind.Sheet]) or a dialog's window in the middle of the
 * screen, the screen under it dimmed at `LayoutTokens.SCRIM_OPACITY` ([OverlayKind.Dialog]). What
 * it holds is the composed face every toolkit draws alike (`dialog_face`: its title, its body, its
 * buttons at its foot); never taller than the screen, it scrolls.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun Overlay(kind: OverlayKind, onDismiss: () -> Unit, content: @Composable () -> Unit) {
    when (kind) {
        OverlayKind.Sheet ->
            ModalBottomSheet(onDismissRequest = onDismiss, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)) {
                Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).navigationBarsPadding().imePadding()) {
                    content()
                }
            }
        OverlayKind.Dialog ->
            Dialog(onDismissRequest = onDismiss) {
                // The window's own dimming, at the theme's scrim (as the desktop's and the browser's).
                (LocalView.current.parent as? DialogWindowProvider)?.window?.setDimAmount(LayoutTokens.SCRIM_OPACITY.toFloat())
                Surface(
                    shape = RoundedCornerShape(LayoutTokens.CARD_CORNER.dp),
                    color = MaterialTheme.colorScheme.surfaceContainerHigh,
                    modifier = Modifier.widthIn(max = LayoutTokens.DIALOG_WIDTH.dp),
                ) {
                    Column(Modifier.verticalScroll(rememberScrollState())) { content() }
                }
            }
    }
}

/** A form's fields (ark_app's `Part::Form`): a column, a section's gap apart. */
@Composable
public fun FormBody(content: @Composable () -> Unit) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.section)) { content() }
}
