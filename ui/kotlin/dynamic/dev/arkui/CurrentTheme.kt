package dev.arkui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONObject

/**
 * The dynamic theme (ui/docs/theme.md), in the source set compiled only into
 * ArkUI built for an app that takes it (`ui/kotlin/dynamic`): every token
 * reads it. An app without it has none of this, its tokens `const val`s.
 *
 * Compose state, so what read a token as it was composed is composed again
 * when a theme is set. Set on the main thread, by the app's shell, when its
 * Rust sets one (`ark_app::theme::set`).
 */
public object CurrentTheme {
    private var current by mutableStateOf(LayoutTheme() to MotionTheme())

    public val layout: LayoutTheme get() = current.first
    public val motion: MotionTheme get() = current.second

    /**
     * The theme in [json] (`ui/theme.py json`'s shape) made the current one,
     * each value checked as arkui checks it; one that fails is refused
     * (thrown) and the current theme stays.
     */
    public fun set(json: String) {
        val o = JSONObject(json)
        val layout = LayoutTheme.of(o.getJSONObject("layout"))
        val motion = MotionTheme.of(o.getJSONObject("motion"))
        require(motion.stiffness > 0f && motion.fadeStiffness > 0f && motion.bandStiffness > 0f) { "a spring's stiffness is above nothing" }
        require(layout.compactWidth < layout.expandedWidth && layout.expandedWidth <= layout.sidebarMinWidth) { "compact-width < expanded-width ≤ sidebar-min-width" }
        current = layout to motion
    }
}
