//! Generates `src/tokens.rs` from `@object/themes`.
//!
//! Inputs: `tokens.json` (the brand tokens, light values and the dark values in
//! `$extensions."pl.object.theme".dark`) and the product sheets (`phenome.css`, `fraxin.css`,
//! `tila.css`), whose `@layer product` rules rebind roles to steps of a scale. The Object product is
//! the tokens as they are. For a product and a mode the roles are resolved the way the browser does:
//! the base values of the mode, then the product's `:root` / `[data-theme="light"]` rules (which also
//! match `<html data-theme="dark">`), then, in dark, its `[data-theme="dark"]` rules; `var(--x)`
//! is followed through the final map.
//!
//! A third input, `app-palettes.json`, holds the named app themes (Ember, Tidewater, ...). Each one
//! that sets tokens becomes a [`Palette`] of `tokens::PALETTES`: its roles are the tokens it names, by
//! the same table of CSS names as the products. It must name every role.
//!
//! The compatibility files are the published palette, including product sheets.
//! The authored colours may still be drafts. Layout and state also come from tokens.json.
//!
//! ```text
//! cargo run --example gen_tokens -- --release    # also raises the patch version and writes its release note
//! cargo run --example gen_tokens                 # writes src/tokens.rs
//! cargo run --example gen_tokens -- --check      # exits 1 when src/tokens.rs is out of date
//! cargo run --example gen_tokens -- --tokens <tokens.json> --products <dir> --palettes <app-palettes.json> --out <file>
//! ```
//!
//! The default paths are the ones of the object-system monorepo. The output is committed, so the
//! public mirror builds without them.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// (field of `Roles`, CSS custom property, what it is for).
const ROLES: &[(&str, &str, &str)] = &[
    ("page", "bg-base", "The page behind the cards."),
    ("on_page", "text-main", "A line or a label drawn straight on the page (the splitter line)."),
    ("paper", "paper", "The sheet: cards, panels, the editor."),
    ("section", "surface-section", "A framed section or an input in a card, one step off the paper."),
    ("section_hover", "surface-section-hover", "A section header on hover."),
    ("hover", "paper-fill-hover", "A control or row on hover."),
    ("selected", "paper-fill-selected", "A selected row, tool or text."),
    ("line", "paper-line", "Frames of cards and separators."),
    ("line_focus", "paper-line-focus", "Frame of an input, menu or button group; a hovered or focused line."),
    ("control", "paper-card-hover", "A button with a fill at rest."),
    ("ink", "text-dark", "Text on the sheet."),
    ("muted", "paper-text-muted", "Secondary text on the sheet."),
    ("disabled", "paper-disabled-ink", "Label and line of a disabled control."),
    ("cue", "paper-cue", "Line and icon of a selected tool; the product's step."),
    ("note", "paper-orange", "Warnings and problems; always with an icon or a word."),
    ("tabs", "paper-tabs", "The tab strip."),
    ("tab_active", "paper-tab-active", "The open tab."),
    ("accent", "color-accent", "Fill of the primary button."),
    ("accent_hover", "color-accent-light", "Primary button on hover."),
    ("accent_active", "color-accent-active", "Primary button pressed."),
    ("on_accent", "color-on-accent", "Label on an accent fill."),
];

/// (field of `Roles`, CSS custom property that a product may set for it): the action as a fill on paper. A product whose
/// action is a cream sets a dark step of its scale for light paper, because a filled button has no frame to show it.
const ON_PAPER: &[(&str, &str)] = &[
    ("accent", "paper-action"),
    ("accent_hover", "paper-action-light"),
    ("accent_active", "paper-action-active"),
    ("on_accent", "paper-on-action"),
];

/// (constant, CSS custom property of themes, what it is).
const MEASURES: &[(&str, &str, &str)] = &[
    ("GAP", "obj-gap", "Between two frames, and from a frame to a box with a fill of its own."),
    ("TEXT_INSET", "obj-text-inset", "From the left and right frame to text and icons without a fill of their own."),
    ("HEADER_HEIGHT", "obj-hdr-h", "The top bar."),
    ("RAIL_WIDTH", "obj-rail-w", "The icon rail, its frame included."),
    ("RAIL_BUTTON", "obj-rail-icon", "A button of the rail."),
    ("RAIL_ICON", "obj-rail-glyph", "The icon in a button of the rail."),
    ("RAIL_GAP", "obj-rail-gap", "Between two buttons of the rail."),
    ("PANEL_HEADER_HEIGHT", "obj-panel-hdr-h", "The header of a panel."),
    ("CONTROL_HEIGHT", "obj-ctl-h", "A button or a field in a panel."),
    ("CONTROL_INSET", "obj-ctl-pad-x", "From the side of a button to its label."),
    ("BADGE_HEIGHT", "obj-badge-h", "A badge, a chip or a tag. It has a fill and no frame."),
    ("BADGE_INSET", "obj-badge-pad-x", "From the side of a badge to its label."),
    ("ROW_HEIGHT", "obj-tree-row-h", "A row of a tree or a list."),
];

/// (CSS custom property of themes, the role it must be): the states [`crate::Theme`] takes from a role as it is.
const BINDINGS: &[(&str, &str)] = &[
    ("obj-ctl-fill", "paper-card-hover"),
    ("obj-ctl-fill-hover", "paper-fill-hover"),
    ("obj-ctl-fill-selected", "paper-cue"),
    ("obj-ctl-on-selected", "paper"),
];

/// (constant, CSS custom property of themes, the role kept, the role mixed in, what it is).
const SHADES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "CONTROL_ACTIVE",
        "obj-ctl-fill-active",
        "paper-card-hover",
        "text-dark",
        "A pressed button: `control` in the ink.",
    ),
    (
        "SELECTED_HOVER",
        "obj-ctl-fill-selected-hover",
        "paper-cue",
        "paper",
        "A selected icon on hover: `cue` in the paper.",
    ),
    (
        "SELECTED_ACTIVE",
        "obj-ctl-fill-selected-active",
        "paper-cue",
        "text-dark",
        "A selected icon pressed: `cue` in the ink.",
    ),
];

const SCALES: &[&str] = &["teal", "orange", "navy", "terracotta", "petrol", "saffron", "olive", "neutral"];

/// (variant, product id, sheet file).
const PRODUCTS: &[(&str, &str, Option<&str>)] = &[
    ("Object", "object", None),
    ("Phenome", "phenome", Some("phenome.css")),
    ("Fraxin", "fraxin", Some("fraxin.css")),
    ("Tila", "tila", Some("tila.css")),
];

type Map = BTreeMap<String, String>;

pub const THEMES: &str = "../../Applications/object-themes";

fn main() {
    let root = Path::new(THEMES);
    let mut tokens = root.join("kit/tokens/tokens.json");
    let mut products = root.join("data/products");
    let mut palettes = root.join("data/app-palettes.json");
    let mut out = PathBuf::from("src/tokens.rs");
    let mut check = false;
    let mut release = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--check" => check = true,
            "--release" => release = true,
            "--tokens" => tokens = args.next().expect("--tokens needs a path").into(),
            "--products" => products = args.next().expect("--products needs a path").into(),
            "--palettes" => palettes = args.next().expect("--palettes needs a path").into(),
            "--out" => out = args.next().expect("--out needs a path").into(),
            other => panic!("unknown argument {other}"),
        }
    }
    let text = generate(&tokens, &products, &palettes);
    if check {
        let have = std::fs::read_to_string(&out).unwrap_or_default().replace("\r\n", "\n");
        if have != text {
            eprintln!(
                "{} is out of date: the web kits changed a colour or a measure. Run `cargo run --example gen_tokens -- --release` \
                 in code/Libraries/kit-editor-rs and commit what it writes",
                out.display()
            );
            std::process::exit(1);
        }
        println!("{} is up to date", out.display());
    } else {
        let changed = std::fs::read_to_string(&out).unwrap_or_default().replace("\r\n", "\n") != text;
        std::fs::write(&out, text).expect("write the output");
        println!("wrote {}", out.display());
        if release && changed {
            next_patch(Path::new("../../ui-releases"));
        }
    }
}

/// The next patch version in Cargo.toml and Cargo.lock and its note in `notes`: what the release check asks for when
/// a file of the crate changes. Only a change of the tokens gets here, so a second run does not raise it again.
fn next_patch(notes: &Path) {
    const NAME: &str = "name = \"object-kit-apps\"\nversion = \"";
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("read {p}: {e}")).replace("\r\n", "\n");
    let lock = read("Cargo.lock");
    let old = lock.split_once(NAME).and_then(|(_, rest)| rest.split_once('"')).expect("the crate in Cargo.lock").0;
    let (head, patch) = old.rsplit_once('.').expect("a version of three numbers");
    let new = format!("{head}.{}", patch.parse::<u32>().expect("a number") + 1);
    let manifest = read("Cargo.toml");
    let line = format!("version = \"{old}\"\n");
    assert!(manifest.contains(&line), "Cargo.toml and Cargo.lock name different versions");
    std::fs::write("Cargo.toml", manifest.replacen(&line, &format!("version = \"{new}\"\n"), 1))
        .expect("write Cargo.toml");
    std::fs::write("Cargo.lock", lock.replacen(&format!("{NAME}{old}\""), &format!("{NAME}{new}\""), 1))
        .expect("write Cargo.lock");
    let note = notes.join(format!("object-kit-apps-{new}.json"));
    let text = format!(
        "{{\n  \"name\": \"object-kit-apps\",\n  \"version\": \"{new}\",\n  \"bump\": \"patch\",\n  \"summary\": \"The colours and measures of the current @object/themes. No API change.\"\n}}\n"
    );
    std::fs::write(&note, text).expect("write the release note");
    println!("version {new}, {}", note.display());
}

pub fn generate(tokens: &Path, products: &Path, palettes: &Path) -> String {
    let json: Value =
        serde_json::from_str(&std::fs::read_to_string(tokens).expect("read tokens.json")).expect("tokens.json is JSON");
    let (light, dark) = flatten(&json);

    let mut s = String::new();
    s.push_str("//! The Object design tokens as Rust constants.\n//!\n");
    s.push_str("//! Generated by `examples/gen_tokens.rs` from `@object/themes` (`tokens.json` and the product\n");
    s.push_str("//! sheets). Do not edit; change the tokens and run `cargo run --example gen_tokens`. CI checks\n");
    s.push_str("//! that this file is up to date. Colours are `0xRRGGBB`.\n\n");

    s.push_str("/// A drop shadow: offset, blur radius and colour with its opacity, in logical pixels.\n");
    s.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Shadow {\n    pub x: f32,\n    pub y: f32,\n");
    s.push_str(
        "    pub blur: f32,\n    /// `0xRRGGBB`.\n    pub color: u32,\n    /// 0 to 1.\n    pub alpha: f32,\n}\n\n",
    );
    let (x, y, blur, color, alpha) = parse_shadow(&light["shadow-float"]);
    let _ = writeln!(
        s,
        "/// `--shadow-float`: the one shadow of everything that floats over a view (a dialog, a menu). Cards have none.\npub const FLOAT: Shadow = Shadow {{ x: {x:?}, y: {y:?}, blur: {blur:?}, color: 0x{color:06x}, alpha: {alpha:?} }};"
    );
    let _ = writeln!(
        s,
        "/// `--shadow-float` as written in the tokens.\npub const SHADOW_FLOAT: &str = {:?};",
        light["shadow-float"]
    );
    for (name, key) in [("FONT_SANS", "font-sans"), ("FONT_MONO", "font-mono")] {
        let families = json_list(&json, key);
        let _ = writeln!(s, "/// Font families of `--{key}`, in order.\npub const {name}: &[&str] = &{families:?};");
    }
    for (name, key) in
        [("ICON_SIZE_SM", "icon-size-sm"), ("ICON_SIZE_MD", "icon-size-md"), ("ICON_SIZE_LG", "icon-size-lg")]
    {
        let px: f32 = light[key].trim_end_matches("px").parse().expect("icon size in px");
        let _ = writeln!(s, "/// `--{key}` in logical pixels.\npub const {name}: f32 = {px:?};");
    }
    let stroke: f32 = light["icon-stroke"].parse().expect("icon stroke");
    let _ = writeln!(s, "/// `--icon-stroke`.\npub const ICON_STROKE: f32 = {stroke:?};\n");

    s.push_str("/// The colour scales: one hue each, steps from 50 (light) to 975 (dark).\npub mod scale {\n");
    for scale in SCALES {
        let mut steps: Vec<(u32, &String)> = light
            .iter()
            .filter_map(|(k, v)| {
                let n = k.strip_prefix(scale)?.strip_prefix('-')?;
                Some((n.parse().ok()?, v))
            })
            .collect();
        steps.sort();
        for (n, v) in steps {
            let _ =
                writeln!(s, "    pub const {}_{n}: u32 = {};", scale.to_uppercase(), hex(v, &format!("{scale}-{n}")));
        }
    }
    s.push_str("}\n\n");

    s.push_str("/// A product of the family. The app picks one; the kit names none.\n");
    s.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Product {\n");
    for (variant, id, _) in PRODUCTS {
        let _ = writeln!(s, "    /// `{id}`.\n    {variant},");
    }
    s.push_str("}\n\nimpl Product {\n    /// Every product, in the order of the family.\n");
    let _ = writeln!(
        s,
        "    pub const ALL: [Product; {}] = [{}];\n",
        PRODUCTS.len(),
        PRODUCTS.iter().map(|p| format!("Product::{}", p.0)).collect::<Vec<_>>().join(", ")
    );
    s.push_str("    /// The id of the product sheet: `object`, `phenome`, ...\n    pub const fn id(self) -> &'static str {\n        match self {\n");
    for (variant, id, _) in PRODUCTS {
        let _ = writeln!(s, "            Product::{variant} => {id:?},");
    }
    s.push_str("        }\n    }\n\n    /// The name shown to people.\n    pub const fn name(self) -> &'static str {\n        match self {\n");
    for (variant, _, _) in PRODUCTS {
        let _ = writeln!(s, "            Product::{variant} => {variant:?},");
    }
    s.push_str("        }\n    }\n}\n\n");
    s.push_str("/// Light or dark: the two themes of `@object/themes`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Mode {\n    Light,\n    Dark,\n}\n\n");

    s.push_str("/// The roles of the kit for one product in one mode, as `@object/themes` binds them.\n");
    s.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Roles {\n");
    for (field, css, doc) in ROLES {
        let _ = writeln!(s, "    /// {doc} (`--{css}`)\n    pub {field}: u32,");
    }
    s.push_str("}\n\n");

    let mut table = Vec::new();
    for (variant, id, sheet) in PRODUCTS {
        let sheet_rules = sheet.map(|f| {
            parse_product(&std::fs::read_to_string(products.join(f)).unwrap_or_else(|e| panic!("read {f}: {e}")))
        });
        for (mode, mode_name) in [(Mode::Light, "LIGHT"), (Mode::Dark, "DARK")] {
            let mut map = if mode == Mode::Light { light.clone() } else { dark.clone() };
            if let Some((root, dark_rules)) = &sheet_rules {
                map.extend(root.clone());
                if mode == Mode::Dark {
                    map.extend(dark_rules.clone());
                }
            }
            let name = format!("{}_{mode_name}", id.to_uppercase());
            let _ = writeln!(s, "/// {variant}, {}.\npub const {name}: Roles = Roles {{", mode_name.to_lowercase());
            for (field, css, _) in ROLES {
                let on_paper = ON_PAPER.iter().find(|(f, name)| f == field && map.contains_key(*name));
                let value = resolve(&map, on_paper.map_or(*css, |(_, name)| *name), 0);
                let _ = writeln!(s, "    {field}: {},", hex(&value, css));
            }
            s.push_str("};\n\n");
            table.push((variant, mode_name, name));
        }
    }
    s.push_str("/// The roles of a product in a mode.\npub const fn roles(product: Product, mode: Mode) -> &'static Roles {\n    match (product, mode) {\n");
    for (variant, mode_name, name) in &table {
        let mode = if *mode_name == "LIGHT" { "Light" } else { "Dark" };
        let _ = writeln!(s, "        (Product::{variant}, Mode::{mode}) => &{name},");
    }
    s.push_str("    }\n}\n");
    palettes_section(&mut s, palettes);
    layout_section(&mut s, &light);
    axis_section(&mut s, &json, "density", "Density");
    axis_section(&mut s, &json, "shape", "Shape");
    s
}

/// The named app themes: `Palette`, `PALETTES`, `PALETTE_IDS`, `palette()`, and the table that maps a CSS custom
/// property to a role (`Roles::set_token`, `ROLE_TOKENS`, `PALETTE_TOKENS`) for the loader of a user's theme file.
fn palettes_section(s: &mut String, path: &Path) {
    let json: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("read app-palettes.json")).expect("a JSON file");
    let list = json["palettes"].as_array().expect("app-palettes.json has a palettes list");
    let mut ids = Vec::new();
    let mut named = Vec::new();
    let mut known: Vec<String> = Vec::new();
    for p in list {
        let id = p["id"].as_str().expect("a palette id");
        ids.push(id.to_owned());
        let tokens = p["tokens"].as_object().expect("palette tokens");
        for k in tokens.keys() {
            if !known.contains(k) {
                known.push(k.clone());
            }
        }
        if !tokens.is_empty() {
            named.push(p);
        }
    }
    s.push_str("\n/// A named theme of the apps from `app-palettes.json` of `@object/themes`: Ember, Tidewater, Contrast Night, Dune,\n");
    s.push_str("/// Parchment, Contrast Day. Light and Dark are not here: they are [`roles`] of a product.\n");
    s.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Palette {\n    /// The id kept in settings: `ember`, `contrast-night`.\n    pub id: &'static str,\n    /// The name in a menu.\n    pub name: &'static str,\n    /// A dark base.\n    pub dark: bool,\n    /// Text keeps 7:1 on every surface.\n    pub high_contrast: bool,\n    pub roles: Roles,\n}\n\n");
    let _ = writeln!(
        s,
        "/// The ids of the themes of the apps in the order of a menu, Light and Dark first.\n#[rustfmt::skip]\npub const PALETTE_IDS: [&str; {}] = {ids:?};\n",
        ids.len()
    );
    let _ = writeln!(
        s,
        "/// The named themes that set colours, in the order of [`PALETTE_IDS`].\npub const PALETTES: [Palette; {}] = [",
        named.len()
    );
    for p in &named {
        let tokens = p["tokens"].as_object().expect("tokens");
        let _ = writeln!(
            s,
            "    Palette {{\n        id: {:?},\n        name: {:?},\n        dark: {},\n        high_contrast: {},\n        roles: Roles {{",
            p["id"].as_str().unwrap(),
            p["name"].as_str().expect("a palette name"),
            p["base"].as_str().expect("a palette base") == "dark",
            p["highContrast"].as_bool().unwrap_or(false),
        );
        for (field, css, _) in ROLES {
            let value = tokens
                .get(*css)
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("palette {} does not set --{css}", p["id"]));
            let _ = writeln!(s, "            {field}: {},", hex(value, css));
        }
        s.push_str("        },\n    },\n");
    }
    s.push_str("];\n\n");
    s.push_str("/// The palette with this id, when it sets colours (not `light` or `dark`).\npub fn palette(id: &str) -> Option<&'static Palette> {\n    PALETTES.iter().find(|p| p.id == id)\n}\n\n");
    let roles: Vec<String> = ROLES.iter().map(|r| format!("{:?}", r.1)).collect();
    let _ = writeln!(
        s,
        "/// The CSS custom properties (without `--`) that are roles of [`Roles`], in the order of its fields.\n#[rustfmt::skip]\npub const ROLE_TOKENS: [&str; {}] = [{}];\n",
        ROLES.len(),
        roles.join(", ")
    );
    let _ = writeln!(
        s,
        "/// Every token a palette of `@object/themes` may set: the roles, and the ones the kit has no role for.\n#[rustfmt::skip]\npub const PALETTE_TOKENS: &[&str] = &{known:?};\n"
    );
    s.push_str("impl Roles {\n    /// Sets the role that a CSS custom property (without `--`) names. False when the token is not a role.\n    pub fn set_token(&mut self, token: &str, value: u32) -> bool {\n        match token {\n");
    for (field, css, _) in ROLES {
        let _ = writeln!(s, "            {css:?} => self.{field} = value,");
    }
    s.push_str("            _ => return false,\n        }\n        true\n    }\n}\n");
}

/// Derive both the fields and the presets from the same extensions as the CSS.
/// A missing value must fail generation instead of inheriting a legacy measure.
fn axis_section(s: &mut String, json: &Value, axis: &str, ty: &str) {
    let key = format!("pl.object.{axis}");
    let modes = json["$extensions"]["pl.object.axes"][axis]["values"].as_object().expect("axis values");
    let mut fields = BTreeMap::new();
    walk(json, &mut |name, token| {
        if let Some(values) = token["$extensions"].get(&key) {
            let field = name.strip_prefix("obj-").unwrap().replace('-', "_");
            fields.insert(field, (token["$type"] == "dimension", values.clone()));
        }
    });
    assert!(!fields.is_empty());
    let _ = writeln!(s, "\n/// Measures in logical pixels and CSS keywords for `data-{axis}`.");
    let _ = writeln!(s, "#[derive(Clone, Copy, Debug, PartialEq)]\npub struct {ty} {{");
    for (field, (dimension, _)) in &fields {
        let kind = if *dimension { "f32" } else { "&'static str" };
        let _ = writeln!(s, "    pub {field}: {kind},");
    }
    s.push_str("}\n");
    for (mode, description) in modes {
        let _ = writeln!(
            s,
            "\n/// {}\n#[rustfmt::skip]\npub const {}: {ty} = {ty} {{",
            description.as_str().unwrap(),
            mode.to_uppercase()
        );
        for (field, (dimension, values)) in &fields {
            let value = values[mode].as_str().unwrap_or_else(|| panic!("missing {mode} {field}"));
            let literal = if *dimension {
                let px: f32 = value.strip_suffix("px").expect("logical pixels").parse().unwrap();
                format!("{px:?}")
            } else {
                format!("{value:?}")
            };
            let _ = writeln!(s, "    {field}: {literal},");
        }
        s.push_str("};\n");
    }
}

fn layout_section(s: &mut String, map: &Map) {
    s.push_str("\n/// The measures that every shell of the Object kits shares, in logical pixels.\npub mod layout {\n");
    for (name, css, doc) in MEASURES {
        let value = resolve(map, css, 0);
        let px: f32 = value
            .strip_suffix("px")
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("--{css} is {value:?}, not px"));
        let _ = writeln!(s, "    /// {doc} (`--{css}`)\n    pub const {name}: f32 = {px:?};");
    }
    s.push_str("}\n\n/// How much of its own colour a control keeps in a state; the rest is the colour it is mixed with.\npub mod state {\n");
    for (css, role) in BINDINGS {
        let value = map.get(*css).unwrap_or_else(|| panic!("--{css} is not defined"));
        assert_eq!(value, &format!("var(--{role})"), "--{css} moved to another role: change Theme and this table");
    }
    for (name, css, kept, other, doc) in SHADES {
        let value = map.get(*css).unwrap_or_else(|| panic!("--{css} is not defined"));
        let share = value
            .strip_prefix(&format!("color-mix(in srgb, var(--{kept}) "))
            .and_then(|v| v.strip_suffix(&format!("%, var(--{other}))")))
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or_else(|| panic!("--{css} is {value:?}: it moved to other roles, change Theme and this table"));
        let _ = writeln!(s, "    /// {doc} (`--{css}`)\n    pub const {name}: f32 = {:?};", share / 100.0);
    }
    s.push_str("}\n");
}

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Light,
    Dark,
}

fn json_list(json: &Value, key: &str) -> Vec<String> {
    let mut found = None;
    walk(json, &mut |k, v| {
        if k == key {
            found = v.get("$value").and_then(Value::as_array).cloned();
        }
    });
    found
        .unwrap_or_else(|| panic!("{key} is a list in tokens.json"))
        .iter()
        .map(|v| v.as_str().expect("a family name").to_owned())
        .collect()
}

fn walk(v: &Value, f: &mut dyn FnMut(&str, &Value)) {
    if let Value::Object(map) = v {
        for (k, child) in map {
            if k.starts_with('$') {
                continue;
            }
            if child.get("$value").is_some() {
                f(k, child);
            } else {
                walk(child, f);
            }
        }
    }
}

/// Light and dark value of every token, as text.
fn flatten(json: &Value) -> (Map, Map) {
    let (mut light, mut dark) = (Map::new(), Map::new());
    walk(json, &mut |k, v| {
        let value = &v["$value"];
        let text = match value {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => return, // lists, typography objects
        };
        light.insert(k.to_owned(), text.clone());
        let dark_value = v.pointer("/$extensions/pl.object.theme/dark").map(|d| match d {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        });
        dark.insert(k.to_owned(), dark_value.unwrap_or(text));
    });
    (light, dark)
}

/// The `@layer product` rules of a sheet: those that match light (and the root), and those that
/// match dark only.
fn parse_product(css: &str) -> (Map, Map) {
    let css = strip_comments(css);
    let start = css.find("@layer product {").expect("an @layer product block") + "@layer product {".len();
    let body = &css[start..];
    let (mut root, mut dark) = (Map::new(), Map::new());
    let mut rest = body;
    while let Some(open) = rest.find('{') {
        let selector = rest[..open].trim();
        let Some(close) = rest[open..].find('}') else { break };
        let block = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        let target = if selector == "[data-theme=\"dark\"]" {
            &mut dark
        } else if selector.contains(":root") || selector.contains("[data-theme=\"light\"]") {
            &mut root
        } else {
            continue;
        };
        for decl in block.split(';') {
            if let Some((name, value)) = decl.split_once(':') {
                let name = name.trim();
                if let Some(name) = name.strip_prefix("--") {
                    target.insert(name.to_owned(), value.trim().to_owned());
                }
            }
        }
    }
    (root, dark)
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        rest = &rest[i + 2..];
        rest = rest.find("*/").map(|j| &rest[j + 2..]).expect("a closed comment");
    }
    out.push_str(rest);
    out
}

/// The value of a custom property with every `var(--x)` replaced.
fn resolve(map: &Map, name: &str, depth: u32) -> String {
    assert!(depth < 16, "a loop through --{name}");
    let value = map.get(name).unwrap_or_else(|| panic!("--{name} is not defined"));
    let mut out = String::new();
    let mut rest = value.as_str();
    while let Some(i) = rest.find("var(--") {
        out.push_str(&rest[..i]);
        let inner = &rest[i + 6..];
        let end = inner.find(')').expect("a closed var()");
        out.push_str(&resolve(map, &inner[..end], depth + 1));
        rest = &inner[end + 1..];
    }
    out.push_str(rest);
    out
}

fn hex(value: &str, what: &str) -> String {
    let h = value.strip_prefix('#').unwrap_or_else(|| panic!("{what} is {value:?}, not an opaque #rrggbb"));
    assert_eq!(h.len(), 6, "{what} is {value:?}, not an opaque #rrggbb");
    format!("0x{}", h.to_lowercase())
}

/// `0 1px 3px rgb(0 0 0 / 22%)`: x, y and blur in px, then a colour as `rgb(r g b / a%)`.
fn parse_shadow(value: &str) -> (f32, f32, f32, u32, f32) {
    let (lengths, color) =
        value.split_once("rgb(").unwrap_or_else(|| panic!("shadow {value:?}: expected rgb(r g b / a%)"));
    let px: Vec<f32> = lengths
        .split_whitespace()
        .map(|p| p.trim_end_matches("px").parse().unwrap_or_else(|_| panic!("shadow {value:?}: bad length {p}")))
        .collect();
    assert_eq!(px.len(), 3, "shadow {value:?}: expected x, y and blur");
    let (rgb, alpha) =
        color.trim_end_matches(')').split_once('/').unwrap_or_else(|| panic!("shadow {value:?}: no alpha"));
    let c: Vec<u32> = rgb.split_whitespace().map(|n| n.parse().expect("a channel")).collect();
    assert_eq!(c.len(), 3, "shadow {value:?}: three channels");
    let alpha = alpha.trim().trim_end_matches('%').parse::<f32>().expect("an alpha") / 100.0;
    (px[0], px[1], px[2], c[0] << 16 | c[1] << 8 | c[2], alpha)
}
