//! SwiftUI's theme (ui/swift): its numbers in ArkUICore (Foundation alone,
//! so Linux builds them), its colours in ArkUI, and the layout and motion
//! tokens, static or, under `ARK_DYNAMIC_THEME`, read from the current theme.

use ark_theme::{Field, Rgb, Role, Value};

use super::{camel, float, pascal, Set, HEADER};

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

pub fn core(set: &Set) -> String {
    let mut out: Vec<String> = vec![format!("// {HEADER}"), "//".into()];
    out.extend(
        [
            "// The theme's numbers, Foundation alone, so Linux builds them: the colours",
            "// every app shares, each app's accent and the derived squares, as",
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
    let c = &set.base.colors;
    for r in Role::ALL.iter().filter(|r| !r.is_accent()) {
        out.push(format!("    /// {}", r.doc()));
        out.push(format!(
            "    public static let {} = Sides(light: {}, dark: {})",
            r.camel(),
            hex(c.light.get(*r)),
            hex(c.dark.get(*r))
        ));
    }
    let w = set.base.wash;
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
    for (l, d) in set.base.chart(false).iter().zip(set.base.chart(true)) {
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
    out.extend(["    /// The derived squares it draws.", "    public let squares: Squares", ""].map(String::from));
    for (a, t) in &set.accents {
        out.push(format!("    public static let {} = AccentSet(", camel(a)));
        for r in &accent {
            out.push(format!(
                "        {}: Sides(light: {}, dark: {}),",
                r.camel(),
                hex(t.colors.light.get(*r)),
                hex(t.colors.dark.get(*r))
            ));
        }
        out.push(format!("        squares: .{}", camel(set.art_name(t, a))));
        out.push("    )".into());
    }
    out.extend(["}", "", "extension Squares {"].map(String::from));
    for (name, sq) in set.arts() {
        let firsts = |s: [[Rgb; 2]; 3]| s.iter().map(|[a, _]| hex(*a)).collect::<Vec<_>>().join(", ");
        out.push(format!(
            "    public static let {} = Squares(light: [{}], dark: [{}])",
            camel(name),
            firsts(sq.light),
            firsts(sq.dark)
        ));
    }
    out.push("}".into());
    out.join("\n") + "\n"
}

pub fn ui(_set: &Set) -> String {
    let mut out: Vec<String> = vec![format!("// {HEADER}"), "//".into()];
    out.extend(
        [
            "// The theme as SwiftUI colours: each shared role (`.ink`, `.quiet`, `.page`…)",
            "// and the app's accent (`.accent`, `.accentText`…), each following light",
            "// and dark by itself. They are `ShapeStyle`s where the style is a `Color`,",
            "// so `.foregroundStyle(.quiet)` and `Color.quiet` both read. An app names",
            "// its accent once, before its first view: `Accent.use(.gold)`.",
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
            "    public private(set) static var current: AccentSet = .blue",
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

pub fn motion(set: &Set) -> String {
    section(
        "motion",
        "How everything moves (themes/standard, ui/docs/motion.md).",
        &set.base.motion.fields(),
    )
}

pub fn layout(set: &Set) -> String {
    section(
        "layout",
        "How a window is laid out (themes/standard, ui/docs/design.md).",
        &set.base.layout.fields(),
    )
}
