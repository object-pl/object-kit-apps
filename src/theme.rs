//! Colours and measures. A [`Theme`] is the set of roles the Object design system gives a card
//! based UI: a page behind the cards, the paper of the cards, a section step, hover and selected
//! fills, a line and a stronger line, ink and muted ink, the cue of the selected tool, the note
//! colour for warnings and problems, and the action colour with its label.
//!
//! The values are not written here. [`Theme::new`] takes them from [`crate::tokens`], which is
//! generated from `@object/themes`: a product ([`Product`]) and a mode ([`Mode`]) select the
//! roles. An app that has a look of its own builds a theme with [`Theme::from_roles`] and checks it
//! with [`audit`].
//!
//! Zero border radius and no shadows on cards are rules of the design system, so there is
//! nothing in this struct to configure them.
//!
//! A state is never told by colour alone: the focus is an outline in the ink, the open tab has
//! the ink where the others have the muted ink, a keyword is bold, a comment is italic.

use crate::render::{Color, TextStyle};
use crate::tokens::{self, Mode, Product, Roles, layout, state};

#[derive(Clone, Debug)]
pub struct Theme {
    /// The id used in settings: `object-dark`, `phenome-light`, ...
    pub id: &'static str,
    /// The name shown to people: "Object Dark".
    pub name: &'static str,
    /// A dark base.
    pub dark: bool,
    /// Every text pair is at least 7:1.
    pub high_contrast: bool,
    /// The page behind the cards.
    pub canvas: Color,
    /// A line or a label drawn straight on the page (the splitter line).
    pub on_canvas: Color,
    /// Cards: the rail, the top bar, the panels, the editor. The sheet.
    pub paper: Color,
    /// A framed section or an input inside a card: a step off the paper.
    pub raised: Color,
    /// A section header on hover.
    pub raised_hover: Color,
    /// Hover fill of a row or a control, and the fill of the current line in the editor.
    pub hover: Color,
    /// Selected row, selected tool, selected text.
    pub selection: Color,
    /// Frames of cards and separators between rows.
    pub line: Color,
    /// Frame of an input, a menu and a button group; the major lines.
    pub line_strong: Color,
    /// A button with a fill, at rest. It has no frame in any state.
    pub control: Color,
    /// Text.
    pub text: Color,
    pub text_muted: Color,
    pub disabled: Color,
    /// The line and the icon of the selected tool; numbers and keywords in code.
    pub cue: Color,
    /// Warnings and problems. Always with an icon or a word.
    pub note: Color,
    /// The tab strip, a step off the sheet.
    pub tabs: Color,
    /// The open tab: the sheet colour, so the tab joins the editor under it.
    pub tab_active: Color,
    /// Fill of the primary button.
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_active: Color,
    pub on_accent: Color,
    /// The outline of the focused element: the ink.
    pub focus: Color,
    pub scroll_thumb: Color,
    /// Larger rows and controls for fingers.
    pub touch: bool,
}

impl Theme {
    /// The theme of a product in a mode, from the tokens of `@object/themes`: `object-dark`,
    /// `phenome-light`, ...
    pub fn new(product: Product, mode: Mode) -> Theme {
        let name = match mode {
            Mode::Light => "Light",
            Mode::Dark => "Dark",
        };
        let id = format!("{}-{}", product.id(), name.to_lowercase());
        let name = format!("{} {name}", product.name());
        // Ids and names are `&'static str`. Each of the eight combinations is leaked once.
        Theme::from_roles(intern(id), intern(name), mode == Mode::Dark, false, tokens::roles(product, mode))
    }

    /// A theme from the roles of a product, or from roles an app brings.
    pub fn from_roles(id: &'static str, name: &'static str, dark: bool, high_contrast: bool, r: &Roles) -> Theme {
        let c = Color::hex;
        Theme {
            id,
            name,
            dark,
            high_contrast,
            canvas: c(r.page),
            on_canvas: c(r.on_page),
            paper: c(r.paper),
            raised: c(r.section),
            raised_hover: c(r.section_hover),
            hover: c(r.hover),
            selection: c(r.selected),
            line: c(r.line),
            line_strong: c(r.line_focus),
            control: c(r.control),
            text: c(r.ink),
            text_muted: c(r.muted),
            disabled: c(r.disabled),
            cue: c(r.cue),
            note: c(r.note),
            tabs: c(r.tabs),
            tab_active: c(r.tab_active),
            accent: c(r.accent),
            accent_hover: c(r.accent_hover),
            accent_active: c(r.accent_active),
            on_accent: c(r.on_accent),
            focus: c(r.ink),
            scroll_thumb: if high_contrast { c(r.muted) } else { c(r.muted).faded(0.45) },
            touch: false,
        }
    }

    /// The page behind the cards in another colour: an app that takes the page of one product and
    /// the roles of another.
    pub fn with_canvas(mut self, canvas: Color) -> Theme {
        self.canvas = canvas;
        self
    }

    /// The default of the kit: the Object product, dark.
    pub fn object_dark() -> Theme {
        Theme::new(Product::Object, Mode::Dark)
    }

    /// The Object product, light.
    pub fn object_light() -> Theme {
        Theme::new(Product::Object, Mode::Light)
    }

    pub fn with_touch(mut self, touch: bool) -> Theme {
        self.touch = touch;
        self
    }

    /// Height of a tree or list row: 24 px as in the kit, taller for fingers.
    pub fn row_height(&self) -> f32 {
        if self.touch { 36.0 } else { 24.0 }
    }

    /// How far a highlighted row stops from the frame of its panel: 4 px, as every box with a fill.
    pub fn row_inset(&self) -> f32 {
        layout::GAP
    }

    /// A button with a fill while it is pressed: a step further from the paper than at rest.
    pub fn control_active(&self) -> Color {
        self.text.mix(self.control, state::CONTROL_ACTIVE)
    }

    /// The fill of a selected icon under the pointer: a step towards the paper.
    pub fn cue_hover(&self) -> Color {
        self.paper.mix(self.cue, state::SELECTED_HOVER)
    }

    /// The fill of a selected icon while it is pressed: a step towards the ink.
    pub fn cue_active(&self) -> Color {
        self.text.mix(self.cue, state::SELECTED_ACTIVE)
    }

    /// The colour of an icon in a button that is on or off: the paper on the cue, or the ink.
    pub fn toggle_icon(&self, on: bool) -> Color {
        if on { self.paper } else { self.text }
    }

    /// Height of buttons and fields: 24 px as in the kit.
    pub fn control_height(&self) -> f32 {
        if self.touch { 40.0 } else { 24.0 }
    }

    /// Height of panel headers: 32 px.
    pub fn bar_height(&self) -> f32 {
        if self.touch { 40.0 } else { 32.0 }
    }

    /// Body text of the interface.
    pub fn ui_text(&self) -> TextStyle {
        TextStyle::sans(12.0).line_height(16.0)
    }

    /// Panel titles and small labels: mono 11 px semibold, uppercase by the caller.
    pub fn label_text(&self) -> TextStyle {
        TextStyle::mono(11.0).weight(600).line_height(16.0)
    }

    /// Counters, status text and key hints: mono 11 px.
    pub fn small_mono(&self) -> TextStyle {
        TextStyle::mono(11.0).line_height(16.0)
    }

    /// Code and values.
    pub fn code_text(&self) -> TextStyle {
        TextStyle::mono(12.0).line_height(20.0)
    }
}

/// What a theme must satisfy, as the list of failed checks (empty when it passes). Text pairs 4.5:1;
/// frames, cues, the disabled colour and the focus outline 3:1; fills told apart; the open tab the
/// colour of the sheet. A `high_contrast`
/// theme also keeps 7:1 for text on every card fill. An app that adds themes runs this on them.
pub fn audit(t: &Theme) -> Vec<String> {
    const TEXT: f32 = 4.5;
    const GRAPHIC: f32 = 3.0;
    let mut failed = Vec::new();
    let mut need = |ok: bool, what: String| {
        if !ok {
            failed.push(format!("{}: {what}", t.id));
        }
    };
    let fills = [
        ("paper", t.paper),
        ("section", t.raised),
        ("section header", t.raised_hover),
        ("selected", t.selection),
        ("hover", t.hover),
    ];
    for (what, bg) in [("a button", t.control), ("a pressed button", t.control_active())] {
        let r = t.text.contrast(bg);
        need(r >= TEXT, format!("ink on {what} is {r:.2}"));
    }
    for (what, bg) in fills {
        for (role, fg) in [("ink", t.text), ("muted", t.text_muted)] {
            let r = fg.contrast(bg);
            need(r >= TEXT, format!("{role} on {what} is {r:.2}"));
        }
    }
    for (what, bg) in [("paper", t.paper), ("section", t.raised)] {
        let r = t.note.contrast(bg);
        need(r >= TEXT, format!("note on {what} is {r:.2}"));
    }
    for (what, bg) in [("fill", t.accent), ("hover fill", t.accent_hover), ("pressed fill", t.accent_active)] {
        let r = t.on_accent.contrast(bg);
        need(r >= TEXT, format!("button label on its {what} is {r:.2}"));
    }
    let r = t.on_canvas.contrast(t.canvas);
    need(r >= TEXT, format!("text on the page is {r:.2}"));
    let r = t.text.contrast(t.tab_active).min(t.text_muted.contrast(t.tabs));
    need(r >= TEXT, format!("tab labels are {r:.2}"));
    for (what, fg, bg) in [
        ("frame on paper", t.line_strong, t.paper),
        ("frame on a section", t.line_strong, t.raised),
        ("cue on paper", t.cue, t.paper),
        ("disabled text", t.disabled, t.paper),
        ("focus outline", t.focus, t.paper),
        ("selected icon", t.paper, t.cue),
        ("selected icon on hover", t.paper, t.cue_hover()),
        ("selected icon pressed", t.paper, t.cue_active()),
    ] {
        let r = fg.contrast(bg);
        need(r >= GRAPHIC, format!("{what} is {r:.2}"));
    }
    need(t.raised.contrast(t.paper) >= 1.08, "section is not told apart from the paper".into());
    need(t.raised_hover.contrast(t.raised) >= 1.08, "section header is not told apart from the section".into());
    need(t.selection.contrast(t.raised) >= 1.08, "selected is not told apart from the section".into());
    need(t.tabs.contrast(t.tab_active) >= 1.04, "the tab strip is not told apart from the open tab".into());
    need(t.tab_active == t.paper, "the open tab is not the sheet".into());
    need(t.tabs != t.paper, "the tab strip is the sheet".into());
    if t.high_contrast {
        for bg in [t.paper, t.raised, t.hover, t.tabs] {
            for (role, fg) in [("ink", t.text), ("muted", t.text_muted)] {
                let r = fg.contrast(bg);
                need(r >= 7.0, format!("{role} is {r:.2} on a card fill, high contrast asks 7"));
            }
        }
        need(t.on_accent.contrast(t.accent) >= 7.0, "button label, high contrast".into());
    }
    failed
}

pub(crate) fn intern(s: String) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static NAMES: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut names = NAMES.get_or_init(Default::default).lock().expect("the name table");
    names.entry(s.clone()).or_insert_with(|| Box::leak(s.into_boxed_str()))
}

/// What the screen readers of a platform need from the tree of a text area. The default is the
/// plain tree: every line break is a char of its line, and the window is the visible lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReaderProfile {
    /// An invisible char before the line break of each line that has text. Without it the char
    /// after the caret at the end of a line is the break, and NVDA names it ("line feed").
    pub line_end_filler: Option<char>,
    /// How many lines on each side of the caret the text area exposes, instead of the visible
    /// lines and a margin. TalkBack reads the whole text of a text area when the focus lands on
    /// it, so the window is what is read.
    pub caret_window: Option<usize>,
}

impl ReaderProfile {
    /// Windows: NVDA reads the char at the caret, so the filler stands at the end of a line.
    pub const WINDOWS: ReaderProfile = ReaderProfile { line_end_filler: Some('\u{200B}'), caret_window: None };
    /// Android: a short window, three lines on each side of the caret.
    pub const ANDROID: ReaderProfile = ReaderProfile { line_end_filler: None, caret_window: Some(3) };

    /// The profile of the platform this is built for.
    pub fn native() -> ReaderProfile {
        if cfg!(windows) {
            ReaderProfile::WINDOWS
        } else if cfg!(target_os = "android") {
            ReaderProfile::ANDROID
        } else {
            ReaderProfile::default()
        }
    }
}

/// User settings that change behaviour rather than looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// No blinking caret, no fades and slides: state changes appear at once.
    pub reduced_motion: bool,
    /// What the screen readers of this platform need from the text area.
    pub reader: ReaderProfile,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_product_and_mode_has_a_theme_that_passes_the_audit() {
        let mut ids = Vec::new();
        for product in Product::ALL {
            for mode in [Mode::Light, Mode::Dark] {
                let t = Theme::new(product, mode);
                assert_eq!(t.dark, mode == Mode::Dark);
                let failed = audit(&t);
                assert!(failed.is_empty(), "{failed:#?}");
                ids.push(t.id);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 8);
    }

    #[test]
    fn the_neutral_paper_is_the_same_in_every_product() {
        for product in Product::ALL {
            let (light, dark) = (Theme::new(product, Mode::Light), Theme::new(product, Mode::Dark));
            assert_eq!((light.paper, light.text), (Color::hex(0xf0f0f0), Color::hex(0x1e1e1e)), "{}", light.id);
            assert_eq!((dark.paper, dark.text), (Color::hex(0x1e1e1e), Color::hex(0xf0f0f0)), "{}", dark.id);
        }
    }

    #[test]
    fn the_product_binds_the_cue_and_the_action() {
        // Object: teal cue, orange action. Phenome: navy cue, saffron action (the kit-editor README).
        assert_eq!(Theme::new(Product::Object, Mode::Light).cue, Color::hex(tokens::scale::TEAL_800));
        assert_eq!(Theme::new(Product::Object, Mode::Light).accent, Color::hex(tokens::scale::ORANGE_500));
        assert_eq!(Theme::new(Product::Phenome, Mode::Light).cue, Color::hex(tokens::scale::NAVY_800));
        assert_eq!(Theme::new(Product::Phenome, Mode::Dark).cue, Color::hex(tokens::scale::NAVY_300));
        assert_eq!(Theme::new(Product::Phenome, Mode::Dark).accent, Color::hex(tokens::scale::SAFFRON_300));
    }

    #[test]
    fn the_action_shows_on_light_paper_without_a_frame_in_the_cream_products() {
        // The cream of Fraxin and Tila is 1.04:1 on light paper; their sheets give a dark step with a light label.
        for (product, fill) in
            [(Product::Fraxin, tokens::scale::OLIVE_700), (Product::Tila, tokens::scale::TERRACOTTA_700)]
        {
            let (light, dark) = (Theme::new(product, Mode::Light), Theme::new(product, Mode::Dark));
            assert_eq!(light.accent, Color::hex(fill), "{}", light.id);
            assert!(light.accent.contrast(light.paper) >= 3.0, "{}", light.id);
            assert_eq!(dark.accent, Color::hex(tokens::scale::SAFFRON_100), "{}", dark.id);
        }
    }

    #[test]
    fn a_state_is_a_shade_of_its_own() {
        for t in Product::ALL.iter().flat_map(|p| [Theme::new(*p, Mode::Light), Theme::new(*p, Mode::Dark)]) {
            for (rest, hover, pressed) in
                [(t.control, t.hover, t.control_active()), (t.cue, t.cue_hover(), t.cue_active())]
            {
                assert!(rest != hover && hover != pressed && pressed != rest, "{}", t.id);
            }
        }
    }

    #[test]
    fn a_theme_is_named_after_its_product_and_mode() {
        let (a, b) = (Theme::object_dark(), Theme::object_dark());
        assert!(std::ptr::eq(a.id, b.id));
        assert_eq!((a.id, a.name), ("object-dark", "Object Dark"));
    }
}
