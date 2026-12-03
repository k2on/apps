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
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics

/** What a button does, apart from how it looks (ark_app's `ButtonRole`). */
public enum class ArkButtonRole {
    /** What cannot be taken back (Delete): its style draws it in the error colour. */
    Destructive,

    /** Leaves without doing anything (Cancel). */
    Cancel,
}

/**
 * How a button looks, apart from what it does (ark_app's `ButtonStyle`), SwiftUI's button styles'
 * way: set on a button ([ArkButton]'s `style`) or on anything that holds buttons
 * ([ProvideArkButtonStyle]), where every [ArkButton] inside without its own reads it.
 */
public enum class ArkButtonStyle {
    /** No style said: borderless, as on every toolkit. */
    Automatic,

    /** Words alone, in the primary (the error colour when destructive): Cancel, Done. */
    Borderless,

    /**
     * Filled quietly (outlined at its own size): a second choice. Destructive, Material's way in a
     * dialog: words in the error colour.
     */
    Bordered,

    /** Filled in the primary: the one thing to do. */
    BorderedProminent,
}

/** The style an [ArkButton] with none of its own is drawn in. */
public val LocalArkButtonStyle: ProvidableCompositionLocal<ArkButtonStyle> = staticCompositionLocalOf { ArkButtonStyle.Automatic }

/**
 * Every [ArkButton] in [content] without a style of its own drawn in [style] (ark_app's
 * `Modify::button_style`); a nearer one wins.
 */
@Composable
public fun ProvideArkButtonStyle(style: ArkButtonStyle, content: @Composable () -> Unit) {
    CompositionLocalProvider(LocalArkButtonStyle provides style, content = content)
}

/**
 * A button (ark_app's `Part::Button`): its glyph and its title, doing what [role] says, drawn in
 * [style] or else the one it is held in ([LocalArkButtonStyle]), as wide as its column while [wide]
 * (as tall as `wide-button-height`, its title the body's size: the iPhone's wide button); while
 * [busy], a spinner before its title and no press. Material's own buttons and their own press.
 */
@Composable
public fun ArkButton(
    title: String,
    glyph: String? = null,
    role: ArkButtonRole? = null,
    style: ArkButtonStyle? = null,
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
            // The semantics' role, not the button's parameter of that name.
            this.role = Role.Button
        }
    val on = enabled && !busy
    val destructive = role == ArkButtonRole.Destructive
    val error = MaterialTheme.colorScheme.error
    when (style ?: LocalArkButtonStyle.current) {
        ArkButtonStyle.Automatic, ArkButtonStyle.Borderless ->
            TextButton(onClick = onTap, enabled = on, modifier = modifier, colors = if (destructive) ButtonDefaults.textButtonColors(contentColor = error) else ButtonDefaults.textButtonColors()) { label() }
        ArkButtonStyle.Bordered ->
            if (destructive) TextButton(onClick = onTap, enabled = on, modifier = modifier, colors = ButtonDefaults.textButtonColors(contentColor = error)) { label() }
            else if (wide) FilledTonalButton(onClick = onTap, enabled = on, modifier = modifier) { label() }
            else OutlinedButton(onClick = onTap, enabled = on, modifier = modifier) { label() }
        ArkButtonStyle.BorderedProminent ->
            Button(onClick = onTap, enabled = on, modifier = modifier, colors = if (destructive) ButtonDefaults.buttonColors(containerColor = error, contentColor = MaterialTheme.colorScheme.onError) else ButtonDefaults.buttonColors()) { label() }
    }
}
