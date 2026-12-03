//! Compose's theme (ui/kotlin): the neutrals and signals every app shares,
//! each app's accent, the Material scheme made of the two, and the layout
//! and motion tokens, static (`const val`s) or dynamic (read from the
//! current theme).

use ark_theme::{Field, Rgb, Role, Value};

use super::{camel, float, pascal, screaming, side, Set, HEADER};

fn color(c: Rgb) -> String {
    format!("Color(0xFF{:06X})", c.0)
}

/// Material's scheme, slot by slot: the role each is drawn in, `a.` the
/// accent's and `n.` the shared.
fn scheme_args(dark: bool) -> Vec<(&'static str, &'static str)> {
    vec![
        ("primary", "a.accent"),
        ("onPrimary", "a.onAccent"),
        ("primaryContainer", "a.accentContainer"),
        ("onPrimaryContainer", "a.onAccentContainer"),
        ("inversePrimary", "inverse"),
        ("secondary", "n.quiet"),
        ("onSecondary", "n.background"),
        ("secondaryContainer", "n.containerHighest"),
        ("onSecondaryContainer", "n.ink"),
        ("tertiary", "n.caution"),
        ("onTertiary", "n.onCaution"),
        ("tertiaryContainer", "n.cautionContainer"),
        ("onTertiaryContainer", "n.onCautionContainer"),
        ("background", "n.background"),
        ("onBackground", "n.ink"),
        ("surface", "n.surface"),
        ("onSurface", "n.ink"),
        ("surfaceVariant", "n.containerHigh"),
        ("onSurfaceVariant", "n.quiet"),
        ("surfaceTint", "n.surface"),
        ("inverseSurface", "n.inverseSurface"),
        ("inverseOnSurface", "n.inverseInk"),
        ("error", "n.error"),
        ("onError", "n.onError"),
        ("errorContainer", "n.errorContainer"),
        ("onErrorContainer", "n.onErrorContainer"),
        ("outline", "n.outline"),
        ("outlineVariant", "n.hairline"),
        ("scrim", "n.scrim"),
        ("surfaceBright", "n.glass"),
        ("surfaceDim", if dark { "n.background" } else { "n.containerHighest" }),
        ("surfaceContainer", "n.container"),
        ("surfaceContainerHigh", "n.containerHigh"),
        ("surfaceContainerHighest", "n.containerHighest"),
        ("surfaceContainerLow", "n.containerLow"),
        ("surfaceContainerLowest", "n.containerLowest"),
    ]
}

pub fn colors(set: &Set) -> String {
    let shared: Vec<Role> = Role::ALL.iter().copied().filter(|r| !r.is_accent()).collect();
    let accent: Vec<Role> = Role::ALL.iter().copied().filter(|r| r.is_accent()).collect();
    let mut out: Vec<String> = vec![format!("// {HEADER}"), "//".into()];
    out.extend(
        [
            "// The theme every app on Android is drawn in: the neutrals and signals all",
            "// share (`Tokens`), each app's accent (`Accent`), and the Material scheme",
            "// made of the two (`arkuiScheme`), which is the only scheme an app's",
            "// screens are drawn in. The roles are ui/README.md's.",
            "package dev.arkui",
            "",
            "import androidx.compose.material3.ColorScheme",
            "import androidx.compose.material3.darkColorScheme",
            "import androidx.compose.material3.lightColorScheme",
            "import androidx.compose.runtime.Immutable",
            "import androidx.compose.ui.graphics.Color",
            "",
            "/** One side of what every app shares: the neutrals and the signals. */",
            "@Immutable",
            "public class Neutrals internal constructor(",
        ]
        .map(String::from),
    );
    for r in &shared {
        out.push(format!("    /** {} */", r.doc()));
        out.push(format!("    public val {}: Color,", r.camel()));
    }
    out.extend([")", "", "/** The shared colours, both sides. */", "public object Tokens {"].map(String::from));
    for dark in [false, true] {
        let s = set.base.colors.side(dark);
        out.push(format!("    public val {}: Neutrals =", pascal(side(dark))));
        out.push("        Neutrals(".into());
        for r in &shared {
            out.push(format!("            {} = {},", r.camel(), color(s.get(*r))));
        }
        out.push("        )".into());
        out.push(String::new());
    }
    let wash = set.base.wash;
    out.extend([
        "    /** The side asked for. */".into(),
        "    public fun of(dark: Boolean): Neutrals = if (dark) Dark else Light".into(),
        String::new(),
        "    /** How much of the cover shows through behind the full player. */".into(),
        format!(
            "    public fun washOpacity(dark: Boolean): Float = if (dark) {}f else {}f",
            float(wash.dark),
            float(wash.light)
        ),
        "}".into(),
        String::new(),
        "/** A chart's colours, in the order its parts take them: the largest first. */".into(),
        "public object ChartColors {".into(),
    ]);
    for dark in [false, true] {
        out.push(format!("    public val {}: List<Color> =", pascal(side(dark))));
        out.push("        listOf(".into());
        for c in set.base.chart(dark) {
            out.push(format!("            {},", color(*c)));
        }
        out.push("        )".into());
        out.push(String::new());
    }
    out.extend(
        [
            "    /** The side asked for. */",
            "    public fun of(dark: Boolean): List<Color> = if (dark) Dark else Light",
            "}",
            "",
            "/** One side of an app's accent. */",
            "@Immutable",
            "public class AccentColors internal constructor(",
        ]
        .map(String::from),
    );
    for r in &accent {
        out.push(format!("    /** {} */", r.doc()));
        out.push(format!("    public val {}: Color,", r.camel()));
    }
    out.extend(
        [
            ")",
            "",
            "/** The derived squares' gradients, as each one's two stops. */",
            "internal object ArtSets {",
        ]
        .map(String::from),
    );
    for (name, sq) in set.arts() {
        for dark in [false, true] {
            out.push(format!("    val {}{}: List<Pair<Color, Color>> =", pascal(name), pascal(side(dark))));
            out.push("        listOf(".into());
            for [a, b] in if dark { sq.dark } else { sq.light } {
                out.push(format!("            {} to {},", color(a), color(b)));
            }
            out.push("        )".into());
        }
    }
    out.extend(
        [
            "}",
            "",
            "/** An app's accent: the one colour that is the app's own, and the squares it draws. */",
            "public enum class Accent {",
        ]
        .map(String::from),
    );
    for (i, (a, _)) in set.accents.iter().enumerate() {
        out.push(format!("    {}{}", pascal(a), if i < set.accents.len() - 1 { "," } else { ";" }));
    }
    out.extend(
        [
            "",
            "    /** The accent for the side asked. */",
            "    public fun colors(dark: Boolean): AccentColors =",
            "        when (this) {",
        ]
        .map(String::from),
    );
    for (a, _) in &set.accents {
        let p = pascal(a);
        out.push(format!("            {p} -> if (dark) {p}Dark else {p}Light"));
    }
    out.extend(
        [
            "        }",
            "",
            "    /** The derived squares' gradients for the side asked. */",
            "    public fun art(dark: Boolean): List<Pair<Color, Color>> =",
            "        when (this) {",
        ]
        .map(String::from),
    );
    for (a, t) in &set.accents {
        let art = pascal(set.art_name(t, a));
        out.push(format!(
            "            {} -> if (dark) ArtSets.{art}Dark else ArtSets.{art}Light",
            pascal(a)
        ));
    }
    out.extend(["        }", "}", ""].map(String::from));
    for (a, t) in &set.accents {
        for dark in [false, true] {
            out.push(format!("private val {}{} =", pascal(a), pascal(side(dark))));
            out.push("    AccentColors(".into());
            for r in &accent {
                out.push(format!("        {} = {},", r.camel(), color(t.colors.side(dark).get(*r))));
            }
            out.push("    )".into());
            out.push(String::new());
        }
    }
    out.extend(
        [
            "/**",
            " * The Material scheme an app is drawn in: the shared neutrals and signals, with `accent` in",
            " * the primary slots, a neutral grey in the secondary (so a tonal button on an accent card",
            " * still shows) and the caution in the tertiary. Nothing is tinted by elevation (`surfaceTint`",
            " * is the surface), and `surfaceBright` is the glass.",
            " */",
            "public fun arkuiScheme(accent: Accent, dark: Boolean): ColorScheme {",
            "    val n = Tokens.of(dark)",
            "    val a = accent.colors(dark)",
            "    val inverse = accent.colors(!dark).accent",
            "    return if (dark) {",
            "        darkColorScheme(",
        ]
        .map(String::from),
    );
    out.extend(scheme_args(true).into_iter().map(|(k, v)| format!("            {k} = {v},")));
    out.extend(["        )", "    } else {", "        lightColorScheme("].map(String::from));
    out.extend(scheme_args(false).into_iter().map(|(k, v)| format!("            {k} = {v},")));
    out.extend(["        )", "    }", "}"].map(String::from));
    out.join("\n") + "\n"
}

fn ty(v: Value) -> &'static str {
    match v {
        Value::F32(_) => "Float",
        Value::U64(_) => "Int",
    }
}

fn lit(v: Value) -> String {
    match v {
        Value::F32(v) => format!("{}f", float(v)),
        Value::U64(v) => v.to_string(),
    }
}

/// One section as Kotlin. Static: `const val`s, as every app has them.
/// Dynamic (`ui/kotlin/dynamic`, ui/docs/theme.md): each a getter over the
/// current theme (`CurrentTheme`), Compose state, so what reads one is drawn
/// again when a theme is set; and the section as a class a theme's JSON is
/// read into.
fn section(kind: &str, title: &str, fields: &[Field], dynamic: bool) -> String {
    let obj = format!("{}Tokens", pascal(kind));
    let cls = format!("{}Theme", pascal(kind));
    let mut out = vec![format!("// {HEADER}"), "package dev.arkui".into(), String::new()];
    if dynamic {
        out.extend(["import org.json.JSONObject".into(), String::new()]);
    }
    out.extend([format!("/** {title} */"), format!("public object {obj} {{")]);
    for f in fields {
        out.push(format!("    /** {} */", f.sentence()));
        if dynamic {
            out.push(format!(
                "    public val {}: {} get() = CurrentTheme.{kind}.{}",
                screaming(f.name),
                ty(f.value),
                camel(f.name)
            ));
        } else {
            out.push(format!("    public const val {}: {} = {}", screaming(f.name), ty(f.value), lit(f.value)));
        }
    }
    out.push("}".into());
    if dynamic {
        out.extend([
            String::new(),
            format!("/** Every value of `[{kind}]`, as a theme gives them: the theme's own by default. */"),
            format!("public data class {cls}("),
        ]);
        out.extend(
            fields
                .iter()
                .map(|f| format!("    val {}: {} = {},", camel(f.name), ty(f.value), lit(f.value))),
        );
        out.extend([
            ") {".into(),
            "    public companion object {".into(),
            "        /** The section of a theme's JSON (`Tokens::json`): each value by its Rust name. */".into(),
            format!("        public fun of(o: JSONObject): {cls} = {cls}("),
        ]);
        for f in fields {
            let read = match f.value {
                Value::U64(_) => format!("o.getInt(\"{}\")", f.name),
                Value::F32(_) => format!("o.getDouble(\"{}\").toFloat()", f.name),
            };
            out.push(format!("            {} = {read},", camel(f.name)));
        }
        out.extend(["        )", "    }", "}"].map(String::from));
    }
    out.join("\n") + "\n"
}

pub fn motion(set: &Set, dynamic: bool) -> String {
    let fields: Vec<Field> = set.base.motion.fields().into_iter().filter(|f| !f.derived).collect();
    section("motion", "How everything moves (themes/standard, ui/docs/motion.md).", &fields, dynamic)
}

pub fn layout(set: &Set, dynamic: bool) -> String {
    section(
        "layout",
        "How a window is laid out (themes/standard, ui/docs/design.md).",
        &set.base.layout.fields(),
        dynamic,
    )
}
