//! A dialog: a floating card in the middle of the window, the counterpart of the card of `ConfirmDialog` in
//! `@object/kit-editor` with the header of a panel.

use std::rc::Rc;

use accesskit::Role;

use crate::a11y::Access;
use crate::context::Cx;
use crate::element::{Element, Id, Side, div};
use crate::icons::{Icon, icon};
use crate::render::Rect;
use crate::tokens::{self, layout};
use crate::widgets::{PanelHeader, icon_button};

/// From the frame of a dialog to its title and its body: `.ke-dialog__card` of `@object/kit-editor`.
pub const DIALOG_INSET: f32 = 16.0;

/// A modal card centred in the window, horizontally and vertically, and centred again when the window is resized.
///
/// - The header is that of a panel: 32 px, the title in mono 11 px semibold capitals, a 1 px line under it, and a
///   close button (an icon button named "Close") at the right end.
/// - The card has a 1 px frame in the strong line colour and the one shadow of the design system,
///   [`tokens::FLOAT`], drawn under it.
/// - The close button, Escape and a press outside the card call `on_close`. The app stops building the dialog in
///   answer; the focus then returns to the element that had it when the dialog was first built (see
///   [`Cx::set_dialog_opener`] for a dialog opened from something that does not keep the focus).
/// - It is exposed as a modal [`Role::Dialog`] named after the title.
///
/// `content` is the body; give it the width it needs and [`DIALOG_INSET`] of padding, so that its text stands under
/// the title. Build the dialog as the last child of the root, like a popup.
pub fn dialog(cx: &mut Cx, id: Id, title: &str, on_close: Rc<dyn Fn(&mut Cx)>, content: Element) -> Element {
    card(cx, id, title, on_close, content, DIALOG_INSET)
}

/// A [`dialog`] whose body is a list, such as a command palette. Its title stands 8 px from the frame, as in a panel.
pub fn list_dialog(cx: &mut Cx, id: Id, title: &str, on_close: Rc<dyn Fn(&mut Cx)>, content: Element) -> Element {
    card(cx, id, title, on_close, content, layout::TEXT_INSET)
}

fn card(cx: &mut Cx, id: Id, title: &str, on_close: Rc<dyn Fn(&mut Cx)>, content: Element, inset: f32) -> Element {
    cx.dialog_built(id);
    let t = cx.theme.clone();
    let close = on_close.clone();
    let x =
        icon_button(cx, id.with("close"), "Close", t.control_height(), None, icon(Icon::Close, t.text), move |cx| {
            close(cx)
        });
    let header = PanelHeader::new(title).inset(inset).action(x).build(cx, id.with("header"));
    div()
        .id(id)
        .col()
        .bg(t.paper)
        .border(t.line_strong)
        .shadow(tokens::FLOAT)
        .child(header)
        .child(content)
        .overlay(Rect::new(0.0, 0.0, 0.0, 0.0), Side::Center, Some(on_close))
        .access(Access::new(Role::Dialog).label(title).modal())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::element::text;
    use crate::input::{Button, Keystroke, Modifiers};
    use crate::render::Primitive;
    use crate::widgets::{ButtonKind, button, default_keymap};
    use crate::{Theme, Ui};

    const DIALOG: &str = "dlg";

    struct Harness {
        ui: Ui,
        open: Rc<Cell<bool>>,
    }

    impl Harness {
        fn new(width: f32, height: f32) -> Harness {
            let mut ui = Ui::new(crate::Cx::new(Theme::object_dark()), default_keymap(), "Test");
            ui.set_viewport(width, height, 1.0);
            let mut h = Harness { ui, open: Rc::new(Cell::new(false)) };
            h.frame();
            h
        }

        fn frame(&mut self) {
            let open = self.open.clone();
            self.ui.frame(0.0, &mut |cx| {
                let opener = {
                    let open = open.clone();
                    button(cx, Id::new("opener"), "Open", ButtonKind::Secondary, move |_| open.set(true))
                };
                let mut root = div().id(Id::new("app")).col().size(10_000.0, 10_000.0).child(opener);
                if open.get() {
                    let close = open.clone();
                    let on_close: Rc<dyn Fn(&mut crate::Cx)> = Rc::new(move |_| close.set(false));
                    let body = div().w(301.0).h(121.0).p(8.0).child(text("Body", cx.theme.ui_text(), cx.theme.text));
                    root = root.child(dialog(cx, Id::new(DIALOG), "Pair a device", on_close, body));
                }
                root
            });
        }

        fn rect(&self) -> Rect {
            self.ui.rect_of(Id::new(DIALOG)).expect("the dialog is shown")
        }
    }

    #[test]
    fn it_is_centred_in_the_window_and_again_after_a_resize() {
        let mut h = Harness::new(1280.0, 800.0);
        h.open.set(true);
        h.frame();
        for (w, hh) in [(1280.0, 800.0), (900.0, 640.0), (1111.0, 555.0)] {
            h.ui.set_viewport(w, hh, 1.0);
            h.frame();
            let r = h.rect();
            assert!(((r.x + r.w / 2.0) - w / 2.0).abs() <= 1.0, "{w} x {hh}: horizontally, {r:?}");
            assert!(((r.y + r.h / 2.0) - hh / 2.0).abs() <= 1.0, "{w} x {hh}: vertically, {r:?}");
        }
    }

    #[test]
    fn it_has_a_panel_header_with_a_close_button_in_the_accessibility_tree() {
        let mut h = Harness::new(1280.0, 800.0);
        h.open.set(true);
        h.frame();
        let tree = h.ui.accessibility();
        let dialog = tree.expect(Role::Dialog, "Pair a device");
        assert!(dialog.is_modal());
        let close = tree.expect(Role::Button, "Close");
        let (d, c) = (h.rect(), h.ui.rect_of(Id::new(DIALOG).with("close")).unwrap());
        assert!(c.x >= d.x && c.right() <= d.right() && c.y >= d.y && c.bottom() <= d.y + 32.0, "inside the header");
        assert!(close.bounds().is_some());
        let header = h.ui.rect_of(Id::new(DIALOG).with("header")).unwrap();
        assert_eq!(header.h, 32.0, "the height of a panel header");
        assert!(c.right() > d.right() - 12.0, "the close button is at the right end");
    }

    #[test]
    fn escape_and_the_close_button_close_it() {
        let mut h = Harness::new(1280.0, 800.0);
        h.open.set(true);
        h.frame();
        assert!(h.ui.key_down(&Keystroke::new("escape", Modifiers::NONE), None));
        h.frame();
        assert!(h.ui.rect_of(Id::new(DIALOG)).is_none(), "Escape");
        h.open.set(true);
        h.frame();
        let c = h.ui.rect_of(Id::new(DIALOG).with("close")).unwrap();
        let (x, y) = (c.x + c.w / 2.0, c.y + c.h / 2.0);
        h.ui.pointer_down(x, y, Button::Primary, Modifiers::NONE, false);
        h.ui.pointer_up(x, y, Button::Primary, Modifiers::NONE, false);
        h.frame();
        assert!(h.ui.rect_of(Id::new(DIALOG)).is_none(), "the close button");
    }

    #[test]
    fn the_focus_returns_to_the_opener() {
        let mut h = Harness::new(1280.0, 800.0);
        h.ui.set_focus(Some(Id::new("opener")));
        h.frame();
        h.open.set(true);
        h.frame();
        h.ui.set_focus(None);
        h.ui.key_down(&Keystroke::new("escape", Modifiers::NONE), None);
        h.frame();
        assert_eq!(h.ui.focused(), Some(Id::new("opener")));
    }

    #[test]
    fn the_card_has_the_float_shadow_of_the_tokens_under_it() {
        let mut h = Harness::new(1280.0, 800.0);
        assert!(!h.ui.scene().primitives().any(|p| matches!(p, Primitive::Shadow { .. })), "no dialog, no shadow");
        h.open.set(true);
        h.frame();
        let r = h.rect();
        let shadows: Vec<_> =
            h.ui.scene()
                .primitives()
                .filter_map(|p| match p {
                    Primitive::Shadow { rect, color, offset, blur } => Some((*rect, *color, *offset, *blur)),
                    _ => None,
                })
                .collect();
        assert_eq!(shadows.len(), 1);
        let (rect, color, offset, blur) = shadows[0];
        assert_eq!(rect, r);
        assert_eq!((offset, blur), ((tokens::FLOAT.x, tokens::FLOAT.y), tokens::FLOAT.blur));
        assert_eq!((offset, blur), ((0.0, 1.0), 3.0), "0 1px 3px");
        assert_eq!((color.r, color.g, color.b, color.a), (0, 0, 0, 56), "black at 22%");
        // Under the card: the shadow comes before the card's own fill in the same layer.
        let layer: Vec<&Primitive> = h.ui.scene().primitives().collect();
        let shadow_at = layer.iter().position(|p| matches!(p, Primitive::Shadow { .. })).unwrap();
        let fill_at = layer
            .iter()
            .position(|p| matches!(p, Primitive::Quad { rect, .. } if *rect == r))
            .expect("the card is filled");
        assert!(shadow_at < fill_at);
    }
}
