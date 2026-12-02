// A button (ark_app's `Part::Button`): ui/docs/primitives.md, "Overlay and Button".
package dev.arkui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.ProgressIndicatorDefaults
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics

/** How an [ArkButton] is drawn (ark_app's `ButtonLook`). */
public enum class ButtonLook {
    /** Words alone, in the primary: Cancel, Done. */
    Plain,

    /** Filled quietly (outlined at its own size): a second choice. */
    Bordered,

    /** Filled in the primary: the one thing to do. */
    Prominent,

    /** In the error colour: what cannot be undone. */
    Destructive,
}

/**
 * A button (ark_app's `Part::Button`): its glyph and its title, drawn as [look] says, as wide as
 * its column while [wide] (as tall as `wide-button-height`, its title the body's size: the
 * iPhone's wide button); while [busy], a spinner before its title and no press. Material's own
 * buttons and their own press.
 */
@Composable
public fun ArkButton(
    title: String,
    glyph: String? = null,
    look: ButtonLook,
    wide: Boolean = false,
    enabled: Boolean = true,
    busy: Boolean = false,
    onTap: () -> Unit,
) {
    val label: @Composable () -> Unit = {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Space.s, Alignment.CenterHorizontally),
            modifier = Modifier.clearAndSetSemantics {},
        ) {
            if (busy) {
                CircularProgressIndicator(Modifier.size(ButtonDefaults.IconSize), strokeWidth = ProgressIndicatorDefaults.CircularStrokeWidth, color = LocalContentColor.current)
            } else {
                glyph?.let { g -> ArkGlyphs.named(g)?.let { Icon(it, contentDescription = null, modifier = Modifier.size(ButtonDefaults.IconSize)) } }
            }
            if (wide) ProvideTextStyle(MaterialTheme.typography.bodyLarge) { Text(title) } else Text(title)
        }
    }
    // Its title is its accessible name, said outright on the button itself, so whatever its
    // label's layout does at a width (dry run 43105302139: a tablet's and an open Fold's Continue
    // had no text in the tree) a screen reader and a driver read it; the label's own text is left
    // out so it is not said twice.
    val modifier =
        (if (wide) Modifier.fillMaxWidth().height(Space.button) else Modifier).semantics {
            contentDescription = title
            role = Role.Button
        }
    val on = enabled && !busy
    when (look) {
        ButtonLook.Plain -> TextButton(onClick = onTap, enabled = on, modifier = modifier) { label() }
        ButtonLook.Bordered ->
            if (wide) FilledTonalButton(onClick = onTap, enabled = on, modifier = modifier) { label() }
            else OutlinedButton(onClick = onTap, enabled = on, modifier = modifier) { label() }
        ButtonLook.Prominent -> Button(onClick = onTap, enabled = on, modifier = modifier) { label() }
        ButtonLook.Destructive ->
            TextButton(onClick = onTap, enabled = on, modifier = modifier, colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.error)) { label() }
    }
}
