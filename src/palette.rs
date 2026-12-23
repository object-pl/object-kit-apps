//! A theme from a JSON file in the format of `@object/themes` palettes.
//!
//! The eight themes of the apps (Light, Dark and the six of [`tokens::PALETTES`]) and a theme a person
//! writes share one shape, described by `app-palettes.schema.json` of `@object/themes`: an object with an
//! `id`, a `base` (`"light"` or `"dark"`), an optional `name` and `highContrast`, and `tokens`, a map from
//! a role (a CSS custom property of the Object design system without `--`, such as `paper` or
//! `color-accent`) to a colour `#rrggbb`.
//!
//! ```json
//! { "id": "night-owl", "name": "Night Owl", "base": "dark",
//!   "tokens": { "paper": "#101820", "text-dark": "#e6edf3", "color-accent": "#7fb4f0" } }
//! ```
//!
//! [`Theme::from_palette_json`] reads it. A role the file leaves out keeps the value of the base theme the
//! caller passes in (the kit does not choose a product for it). A file that cannot be read at all is an
//! error; a file that reads but has a bad colour, an unknown role or a pair of colours below the contrast
//! of the kit gives a theme and a list of warnings, so a person can still look at what they wrote.

use serde_json::Value;

use crate::theme::{Theme, audit, intern};
use crate::tokens::{self, Roles};

/// A theme read from a file, with what is wrong with it.
#[derive(Clone, Debug)]
pub struct PaletteTheme {
    pub theme: Theme,
    /// One line each: a colour or a role that was ignored, and every failed check of [`audit`]. Empty
    /// when the file is sound.
    pub warnings: Vec<String>,
}

/// Why a file gives no theme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteError {
    /// Not JSON; carries the parser's message with the line and the column.
    NotJson(String),
    /// JSON, but not an object.
    NotAnObject,
    /// `id` or `base` is missing or is not text.
    Missing(&'static str),
    /// `id` is not lowercase letters, digits and hyphens (at most 40).
    BadId(String),
    /// `base` is neither `light` nor `dark`.
    BadBase(String),
}

impl std::fmt::Display for PaletteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaletteError::NotJson(e) => write!(f, "not valid JSON: {e}"),
            PaletteError::NotAnObject => write!(f, "a theme file is one JSON object"),
            PaletteError::Missing(key) => write!(f, "\"{key}\" is missing"),
            PaletteError::BadId(id) => {
                write!(f, "id {id:?} must be lowercase letters, digits and hyphens, at most 40 characters")
            }
            PaletteError::BadBase(base) => write!(f, "base {base:?} must be \"light\" or \"dark\""),
        }
    }
}

impl std::error::Error for PaletteError {}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && !id.starts_with('-')
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `#rrggbb`, in either case.
fn parse_colour(text: &str) -> Option<u32> {
    let h = text.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(h, 16).ok()
}

impl Theme {
    /// A theme from the JSON of a palette (see the documentation of this module). `light` and
    /// `dark` are the roles every role the file leaves out is taken from, by the file's `base`; the app
    /// passes the roles of its own default themes. The theme is run through [`audit`] and its failed
    /// checks are returned as warnings next to it, so a theme under the kit's contrast is shown, not
    /// refused.
    pub fn from_palette_json(json: &str, light: &Roles, dark: &Roles) -> Result<PaletteTheme, PaletteError> {
        let value: Value = serde_json::from_str(json).map_err(|e| PaletteError::NotJson(e.to_string()))?;
        let object = value.as_object().ok_or(PaletteError::NotAnObject)?;
        let id = object.get("id").and_then(Value::as_str).ok_or(PaletteError::Missing("id"))?;
        if !valid_id(id) {
            return Err(PaletteError::BadId(id.to_owned()));
        }
        let base = object.get("base").and_then(Value::as_str).ok_or(PaletteError::Missing("base"))?;
        let is_dark = match base {
            "dark" => true,
            "light" => false,
            other => return Err(PaletteError::BadBase(other.to_owned())),
        };
        let mut warnings = Vec::new();
        let name = match object.get("name") {
            Some(Value::String(n)) if !n.trim().is_empty() => n.trim().to_owned(),
            Some(_) => {
                warnings.push(format!("{id}: \"name\" must be text; the id is used"));
                id.to_owned()
            }
            None => id.to_owned(),
        };
        let high_contrast = match object.get("highContrast") {
            Some(Value::Bool(b)) => *b,
            Some(_) => {
                warnings.push(format!("{id}: \"highContrast\" must be true or false; false is used"));
                false
            }
            None => false,
        };
        let mut roles = if is_dark { *dark } else { *light };
        match object.get("tokens") {
            None => {}
            Some(Value::Object(map)) => {
                for (token, value) in map {
                    let Some(rgb) = value.as_str().and_then(parse_colour) else {
                        warnings.push(format!("{id}: {token} is {value}, not a colour #rrggbb; ignored"));
                        continue;
                    };
                    if !roles.set_token(token, rgb) && !tokens::PALETTE_TOKENS.contains(&token.as_str()) {
                        warnings.push(format!("{id}: {token} is not a role of the design system; ignored"));
                    }
                }
            }
            Some(_) => warnings.push(format!("{id}: \"tokens\" must be an object; ignored")),
        }
        let theme = Theme::from_roles(intern(id.to_owned()), intern(name), is_dark, high_contrast, &roles);
        warnings.extend(audit(&theme));
        Ok(PaletteTheme { theme, warnings })
    }
}

impl From<&tokens::Palette> for Theme {
    /// A built-in palette as a theme.
    fn from(p: &tokens::Palette) -> Theme {
        Theme::from_roles(p.id, p.name, p.dark, p.high_contrast, &p.roles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Color;
    use crate::tokens::{Mode, Product};

    /// The colour of a role as `#rrggbb`, for writing a palette file.
    fn hex(c: Color) -> String {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    }

    fn base(mode: Mode) -> Roles {
        *tokens::roles(Product::Phenome, mode)
    }

    fn load(json: &str) -> Result<PaletteTheme, PaletteError> {
        Theme::from_palette_json(json, &base(Mode::Light), &base(Mode::Dark))
    }

    #[test]
    fn a_minimal_file_gives_the_base_theme_under_its_own_name() {
        let t = load(r##"{ "id": "mine", "base": "dark" }"##).unwrap();
        assert_eq!((t.theme.id, t.theme.name, t.theme.dark, t.theme.high_contrast), ("mine", "mine", true, false));
        assert!(t.warnings.is_empty(), "{:?}", t.warnings);
        let dark = Theme::from_roles("x", "x", true, false, &base(Mode::Dark));
        assert_eq!((t.theme.paper, t.theme.accent, t.theme.canvas), (dark.paper, dark.accent, dark.canvas));
    }

    #[test]
    fn the_roles_a_file_names_replace_the_base_and_the_rest_fall_back_to_it() {
        let json = r##"{ "id": "night-owl", "name": "Night Owl", "base": "dark",
            "tokens": { "paper": "#101820", "color-accent": "#7FB4F0", "paper-teal": "#8ec2f5", "bg-base": "#000000" } }"##;
        let t = load(json).unwrap();
        let dark = Theme::from_roles("x", "x", true, false, &base(Mode::Dark));
        assert_eq!(t.theme.name, "Night Owl");
        assert_eq!(t.theme.paper, Color::hex(0x101820));
        assert_eq!(t.theme.accent, Color::hex(0x7fb4f0), "upper case hex is read");
        assert_eq!(t.theme.canvas, Color::hex(0x000000));
        assert_eq!(t.theme.text, dark.text, "a role left out is the base's");
        assert_eq!(t.theme.line, dark.line);
        assert!(
            !t.warnings.iter().any(|w| w.contains("paper-teal")),
            "a token the kit has no role for is known: {:?}",
            t.warnings
        );
    }

    #[test]
    fn the_base_chooses_the_fallback() {
        let light = load(r##"{ "id": "l", "base": "light" }"##).unwrap().theme;
        assert!(!light.dark);
        assert_eq!(light.paper, Color::hex(0xf0f0f0));
    }

    #[test]
    fn colours_under_the_contrast_of_the_kit_are_warnings_not_errors() {
        let t = load(
            r##"{ "id": "dim", "base": "dark", "tokens": { "text-dark": "#202020", "paper-text-muted": "#222222" } }"##,
        )
        .unwrap();
        assert_eq!(t.theme.text, Color::hex(0x202020), "the theme is still built");
        assert!(t.warnings.iter().any(|w| w.starts_with("dim: ink on paper is")), "{:?}", t.warnings);
    }

    #[test]
    fn a_high_contrast_file_is_held_to_seven_to_one() {
        let t = load(r##"{ "id": "hc", "base": "dark", "highContrast": true }"##).unwrap();
        assert!(t.theme.high_contrast);
        let t = load(
            r##"{ "id": "hc", "base": "dark", "highContrast": true, "tokens": { "paper-text-muted": "#8a8a8a" } }"##,
        )
        .unwrap();
        assert!(t.warnings.iter().any(|w| w.contains("high contrast asks 7")), "{:?}", t.warnings);
    }

    #[test]
    fn a_bad_colour_an_unknown_role_and_a_wrong_type_are_warned_about_and_ignored() {
        let json = r##"{ "id": "odd", "base": "light", "name": 5, "highContrast": "yes",
            "tokens": { "paper": "white", "paper-line": "#12345", "colour-of-the-sea": "#112233", "text-dark": 7, "color-accent": "#d9a441" } }"##;
        let t = load(json).unwrap();
        let light = Theme::from_roles("x", "x", false, false, &base(Mode::Light));
        assert_eq!(t.theme.paper, light.paper);
        assert_eq!(t.theme.line, light.line);
        assert_eq!(t.theme.text, light.text);
        assert_eq!(t.theme.accent, Color::hex(0xd9a441), "the good colour in the same file is kept");
        assert_eq!(t.theme.name, "odd");
        for needle in ["paper is", "paper-line is", "colour-of-the-sea", "text-dark is", "\"name\"", "\"highContrast\""]
        {
            assert!(t.warnings.iter().any(|w| w.contains(needle)), "{needle}: {:?}", t.warnings);
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error_with_a_reason() {
        assert!(matches!(load("{ not json"), Err(PaletteError::NotJson(_))));
        assert!(load("{ not json").unwrap_err().to_string().contains("line 1"));
        assert_eq!(load("[1, 2]").unwrap_err(), PaletteError::NotAnObject);
        assert_eq!(load("{}").unwrap_err(), PaletteError::Missing("id"));
        assert_eq!(load(r#"{ "id": "a" }"#).unwrap_err(), PaletteError::Missing("base"));
        assert_eq!(load(r#"{ "id": 3, "base": "dark" }"#).unwrap_err(), PaletteError::Missing("id"));
        assert_eq!(
            load(r#"{ "id": "Has Space", "base": "dark" }"#).unwrap_err(),
            PaletteError::BadId("Has Space".into())
        );
        assert_eq!(load(r#"{ "id": "", "base": "dark" }"#).unwrap_err(), PaletteError::BadId(String::new()));
        assert_eq!(load(r#"{ "id": "a", "base": "grey" }"#).unwrap_err(), PaletteError::BadBase("grey".into()));
        assert!(load("").unwrap_err().to_string().starts_with("not valid JSON"));
    }

    #[test]
    fn the_builtin_palettes_are_the_six_named_themes_in_the_order_of_the_ids() {
        let ids: Vec<_> = tokens::PALETTES.iter().map(|p| p.id).collect();
        assert_eq!(ids, ["ember", "tidewater", "contrast-night", "dune", "parchment", "contrast-day"]);
        assert_eq!(
            tokens::PALETTE_IDS,
            ["light", "dark", "ember", "tidewater", "contrast-night", "dune", "parchment", "contrast-day"]
        );
        let named: Vec<_> = tokens::PALETTE_IDS.iter().copied().filter(|id| tokens::palette(id).is_some()).collect();
        assert_eq!(named, ids);
        assert!(tokens::palette("light").is_none());
        assert_eq!(tokens::palette("dune").unwrap().name, "Dune");
        let hc: Vec<_> = tokens::PALETTES.iter().filter(|p| p.high_contrast).map(|p| p.id).collect();
        assert_eq!(hc, ["contrast-night", "contrast-day"]);
        for p in &tokens::PALETTES {
            assert_eq!(p.dark, matches!(p.id, "ember" | "tidewater" | "contrast-night"), "{}", p.id);
            let failed = audit(&Theme::from(p));
            assert!(failed.is_empty(), "{failed:#?}");
        }
    }

    #[test]
    fn a_builtin_palette_written_out_as_a_file_reads_back_the_same() {
        for p in &tokens::PALETTES {
            let t = Theme::from(p);
            let tokens = [
                ("bg-base", t.canvas),
                ("text-main", t.on_canvas),
                ("paper", t.paper),
                ("surface-section", t.raised),
                ("surface-section-hover", t.raised_hover),
                ("paper-card-hover", t.control),
                ("paper-fill-hover", t.hover),
                ("paper-fill-selected", t.selection),
                ("paper-line", t.line),
                ("paper-line-focus", t.line_strong),
                ("text-dark", t.text),
                ("paper-text-muted", t.text_muted),
                ("paper-disabled-ink", t.disabled),
                ("paper-cue", t.cue),
                ("paper-orange", t.note),
                ("paper-tabs", t.tabs),
                ("paper-tab-active", t.tab_active),
                ("color-accent", t.accent),
                ("color-accent-light", t.accent_hover),
                ("color-accent-active", t.accent_active),
                ("color-on-accent", t.on_accent),
            ];
            let body: Vec<_> = tokens.iter().map(|(k, c)| format!("\"{k}\": \"{}\"", hex(*c))).collect();
            let json = format!(
                "{{ \"id\": \"{}\", \"name\": \"{}\", \"base\": \"{}\", \"highContrast\": {}, \"tokens\": {{ {} }} }}",
                p.id,
                p.name,
                if p.dark { "dark" } else { "light" },
                p.high_contrast,
                body.join(", ")
            );
            // Fall back to the wrong mode on purpose: every role is in the file, so none is taken from it.
            let back = Theme::from_palette_json(&json, &base(Mode::Dark), &base(Mode::Light)).unwrap();
            assert!(back.warnings.is_empty(), "{}: {:?}", p.id, back.warnings);
            let (a, b) = (back.theme, t);
            assert_eq!((a.id, a.name, a.dark, a.high_contrast), (b.id, b.name, b.dark, b.high_contrast));
            assert_eq!(
                (
                    a.canvas,
                    a.paper,
                    a.raised,
                    a.hover,
                    a.selection,
                    a.line,
                    a.text,
                    a.cue,
                    a.note,
                    a.accent,
                    a.on_accent
                ),
                (
                    b.canvas,
                    b.paper,
                    b.raised,
                    b.hover,
                    b.selection,
                    b.line,
                    b.text,
                    b.cue,
                    b.note,
                    b.accent,
                    b.on_accent
                ),
                "{}",
                p.id
            );
        }
    }

    #[test]
    fn every_role_of_the_kit_has_a_token() {
        let mut roles = base(Mode::Dark);
        for token in tokens::ROLE_TOKENS {
            assert!(roles.set_token(token, 0x123456), "{token}");
        }
        assert!(!roles.set_token("paper-teal", 1));
        assert!(tokens::PALETTE_TOKENS.contains(&"paper-teal"));
        assert!(tokens::ROLE_TOKENS.iter().all(|t| tokens::PALETTE_TOKENS.contains(t)));
    }
}
