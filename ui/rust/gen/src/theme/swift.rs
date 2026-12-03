//! SwiftUI's theme (ui/swift): its numbers in ArkUICore (Foundation alone,
//! so Linux builds them), its colours in ArkUI, and the layout and motion
//! tokens, static or, under `ARK_DYNAMIC_THEME`, read from the current theme.

use ark_theme::{Field, Rgb, Role, Value};

use ark_theme::Tokens;

use super::{camel, float, pascal, HEADER};

fn hex(c: Rgb) -> String {
    format!("0x{:06X}", c.0)
}

/// A role's Swift name: the page is `.page` and the glass `.glassFill`,
/// since SwiftUI has a `.background` style and a `.glass` button.
fn role(r: Role) -> String {
    match r {
        Role::Background => "page".into(),
        Role::Glass => "glassFill".into(),
        _ => r.camel(),
    }
}

pub fn core(t: &Tokens) -> String {
    let mut out: Vec<String> = vec![format!("// {HEADER}"), "//".into()];
    out.extend(
        [
            "// The theme's numbers, Foundation alone, so Linux builds them: the colours",
            "// every app shares, the theme's own accent and its derived squares, as",
            "// `0xRRGGBB` for each side. ArkUI's `Color` tokens are made of these.",
            "",
            "/// A colour for each side, as `0xRRGGBB`.",
            "public struct Sides: Equatable, Sendable {",
            "    public let light: UInt32",
            "    public let dark: UInt32",
            "",
            "    public init(light: UInt32, dark: UInt32) {",
            "        self.light = light",
            "        self.dark = dark",
            "    }",
            "",
            "    /// The colour for one side.",
            "    public func of(dark: Bool) -> UInt32 { dark ? self.dark : light }",
            "}",
            "",
            "/// The colours every app shares: the neutrals and the signals.",
            "public enum Tokens {",
        ]
        .map(String::from),
    );
    let c = &t.colors;
    for r in Role::ALL.iter().filter(|r| !r.is_accent()) {
        out.push(format!("    /// {}", r.doc()));
        out.push(format!(
            "    public static let {} = Sides(light: {}, dark: {})",
            r.camel(),
            hex(c.light.get(*r)),
            hex(c.dark.get(*r))
        ));
    }
    let w = t.wash;
    out.push("    /// How much of the cover shows through behind the full player.".into());
    out.push(format!(
        "    public static func washOpacity(dark: Bool) -> Double {{ dark ? {} : {} }}",
        float(w.dark),
        float(w.light)
    ));
    out.extend(
        [
            "}",
            "",
            "/// A chart's colours, in the order its parts take them: the largest first.",
            "public enum ChartTokens {",
            "    public static let series: [Sides] = [",
        ]
        .map(String::from),
    );
    for (l, d) in t.chart(false).iter().zip(t.chart(true)) {
        out.push(format!("        Sides(light: {}, dark: {}),", hex(*l), hex(*d)));
    }
    out.extend(
        [
            "    ]",
            "}",
            "",
            "/// An app's accent: the one colour that is the app's own, and the squares it draws.",
            "public struct AccentSet: Equatable, Sendable {",
        ]
        .map(String::from),
    );
    let accent: Vec<Role> = Role::ALL.iter().copied().filter(|r| r.is_accent()).collect();
    for r in &accent {
        out.push(format!("    /// {}", r.doc()));
        out.push(format!("    public let {}: Sides", r.camel()));
    }
    out.extend(
        [
            "    /// The derived squares it draws.",
            "    public let squares: Squares",
            "",
            "    public init(",
        ]
        .map(String::from),
    );
    for r in &accent {
        out.push(format!("        {}: Sides,", r.camel()));
    }
    out.push("        squares: Squares".into());
    out.push("    ) {".into());
    for r in &accent {
        out.push(format!("        self.{0} = {0}", r.camel()));
    }
    out.extend(
        [
            "        self.squares = squares",
            "    }",
            "",
            "    /// The theme's own accent: what is drawn until an app names its own.",
        ]
        .map(String::from),
    );
    out.extend(accent_set("standard", t, "    "));
    out.extend(["}".into(), String::new(), "extension Squares {".into()]);
    out.push("    /// The theme's own squares: what is drawn until an app gives its own.".into());
    out.push("    public static let neutral = AccentSet.standard.squares".into());
    out.push("}".into());
    out.join("\n") + "\n"
}

/// `public static let NAME = AccentSet(…)` of these tokens' accent and squares.
fn accent_set(name: &str, t: &Tokens, indent: &str) -> Vec<String> {
    let firsts = |s: [[Rgb; 2]; 3]| s.iter().map(|[a, _]| hex(*a)).collect::<Vec<_>>().join(", ");
    let mut out = vec![format!("{indent}public static let {name} = AccentSet(")];
    for r in Role::ALL.iter().filter(|r| r.is_accent()) {
        out.push(format!(
            "{indent}    {}: Sides(light: {}, dark: {}),",
            r.camel(),
            hex(t.colors.light.get(*r)),
            hex(t.colors.dark.get(*r))
        ));
    }
    out.push(format!(
        "{indent}    squares: Squares(light: [{}], dark: [{}])",
        firsts(t.squares.light),
        firsts(t.squares.dark)
    ));
    out.push(format!("{indent})"));
    out
}

/// An app's accent, `AccentSet.app`, beside its views.
pub fn app(t: &Tokens) -> String {
    let mut out = vec![
        format!("// {HEADER}"),
        "import ArkUICore".into(),
        String::new(),
        "extension AccentSet {".into(),
        "    /// The app's accent, worked out by its theme from the one colour its app.toml gives.".into(),
    ];
    out.extend(accent_set("app", t, "    "));
    out.extend(
        [
            "}",
            "",
            "extension Squares {",
            "    /// The app's squares, worked out from its accent.",
            "    public static let app = AccentSet.app.squares",
            "}",
        ]
        .map(String::from),
    );
    out.join("\n") + "\n"
}

pub fn ui() -> String {
    let mut out: Vec<String> = vec![format!("// {HEADER}"), "//".into()];
    out.extend(
        [
            "// The theme as SwiftUI colours: each shared role (`.ink`, `.quiet`, `.page`…)",
            "// and the app's accent (`.accent`, `.accentText`…), each following light",
            "// and dark by itself. They are `ShapeStyle`s where the style is a `Color`,",
            "// so `.foregroundStyle(.quiet)` and `Color.quiet` both read. An app names",
            "// its accent once, before its first view: `Accent.use(.app)`.",
            "import SwiftUI",
            "",
            "extension Color {",
            "    /// A token's two sides as one colour, following the trait collection.",
            "    public init(_ sides: Sides) {",
            "        self.init(light: sides.light, dark: sides.dark)",
            "    }",
            "}",
            "",
            "/// The accent the app is drawn in. Read as each colour is drawn, so naming it",
            "/// before the first view is enough.",
            "public enum Accent {",
            "    public private(set) static var current: AccentSet = .standard",
            "",
            "    /// Names the app's accent: once, at launch.",
            "    public static func use(_ set: AccentSet) { current = set }",
            "",
            "    static func color(_ pick: @escaping (AccentSet) -> Sides) -> Color {",
            "        Color.dynamic { pick(current).of(dark: $0) }",
            "    }",
            "}",
            "",
            "/// The shared colours, made once.",
            "private enum Made {",
        ]
        .map(String::from),
    );
    let shared: Vec<Role> = Role::ALL.iter().copied().filter(|r| !r.is_accent()).collect();
    for r in &shared {
        out.push(format!("    static let {0} = Color(Tokens.{0})", r.camel()));
    }
    out.extend(["}", "", "extension ShapeStyle where Self == Color {"].map(String::from));
    for r in &shared {
        out.push(format!("    /// {}", r.doc()));
        out.push(format!("    public static var {}: Color {{ Made.{} }}", role(*r), r.camel()));
    }
    for r in Role::ALL.iter().filter(|r| r.is_accent()) {
        out.push(format!("    /// {}", r.doc()));
        out.push(format!("    public static var {0}: Color {{ Accent.color {{ $0.{0} }} }}", r.camel()));
    }
    out.extend(
        [
            "}",
            "",
            "extension Color {",
            "    /// A chart's colours, in the order its parts take them: the largest first.",
            "    public static let chart: [Color] = ChartTokens.series.map { Color($0) }",
            "}",
        ]
        .map(String::from),
    );
    out.join("\n") + "\n"
}

fn ty(v: Value) -> &'static str {
    match v {
        Value::F32(_) => "Double",
        Value::U64(_) => "Int",
    }
}

fn lit(v: Value) -> String {
    match v {
        Value::F32(v) => float(v),
        Value::U64(v) => v.to_string(),
    }
}

/// One section as Swift: `static let`s, as every app has them, and under
/// `ARK_DYNAMIC_THEME` (ui/docs/theme.md) each a getter over the current
/// theme (`CurrentTheme`), an observable; with the section as a type a
/// theme's JSON is read into. A derived value (a spring's response) is
/// worked out from the stiffness it names.
fn section(kind: &str, title: &str, fields: &[Field]) -> String {
    let (given, derived): (Vec<&Field>, Vec<&Field>) = fields.iter().partition(|f| !f.derived);
    let e = format!("{}Tokens", pascal(kind));
    let t = format!("{}Theme", pascal(kind));
    let mut out = vec![
        format!("// {HEADER}"),
        "import Foundation".into(),
        String::new(),
        format!("/// {title}"),
        format!("public enum {e} {{"),
        "#if ARK_DYNAMIC_THEME".into(),
    ];
    for f in &given {
        out.push(format!("    /// {}", f.sentence()));
        out.push(format!(
            "    public static var {}: {} {{ CurrentTheme.shared.{kind}.{} }}",
            camel(f.name),
            ty(f.value),
            camel(f.name)
        ));
    }
    for f in &derived {
        out.push(format!("    /// {}", f.sentence()));
        out.push(format!(
            "    public static var {}: Double {{ 2 * .pi / {}.squareRoot() }}",
            camel(f.name),
            camel(&f.name.replace("response", "stiffness"))
        ));
    }
    out.push("#else".into());
    for f in fields {
        out.push(format!("    /// {}", f.sentence()));
        out.push(format!("    public static let {}: {} = {}", camel(f.name), ty(f.value), lit(f.value)));
    }
    out.extend([
        "#endif".into(),
        "}".into(),
        String::new(),
        "#if ARK_DYNAMIC_THEME".into(),
        format!("/// Every value of `[{kind}]`, as a theme gives them."),
        format!("public struct {t}: Codable, Equatable, Sendable {{"),
    ]);
    out.extend(given.iter().map(|f| format!("    public var {}: {}", camel(f.name), ty(f.value))));
    out.extend([String::new(), "    enum CodingKeys: String, CodingKey {".into()]);
    out.extend(given.iter().map(|f| format!("        case {} = \"{}\"", camel(f.name), f.name)));
    out.extend([
        "    }".into(),
        String::new(),
        "    /// The standard theme's.".into(),
        format!("    public static let own = {t}("),
    ]);
    for (i, f) in given.iter().enumerate() {
        out.push(format!(
            "        {}: {}{}",
            camel(f.name),
            lit(f.value),
            if i < given.len() - 1 { "," } else { "" }
        ));
    }
    out.extend(["    )", "}", "#endif"].map(String::from));
    out.join("\n") + "\n"
}

pub fn motion(t: &Tokens) -> String {
    section("motion", "How everything moves (themes/standard, ui/docs/motion.md).", &t.motion.fields())
}

pub fn layout(t: &Tokens) -> String {
    section(
        "layout",
        "How a window is laid out (themes/standard, ui/docs/design.md).",
        &t.layout.fields(),
    )
}
