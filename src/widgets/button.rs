use std::rc::Rc;

use accesskit::Role;

use crate::a11y::Access;
use crate::context::Cx;
use crate::element::{Element, Id, div, text};
use crate::tokens::layout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    /// The one action the screen is for. The only widget drawn in the accent colour.
    Primary,
    Secondary,
    /// No fill at rest: toolbar and panel header actions.
    Ghost,
}

/// A push button. Enter and Space press it when it has focus.
pub fn button(cx: &Cx, id: Id, label: &str, kind: ButtonKind, on_press: impl Fn(&mut Cx) + 'static) -> Element {
    let t = &cx.theme;
    let press: Rc<dyn Fn(&mut Cx)> = Rc::new(on_press);
    // As the kit draws them (owner, 2026-12-23): 24 px, a fill and no frame in any state, the label in the regular
    // weight, a shade of the fill for hover and one for pressed. The focus ring stands outside, on the panel.
    let (fg, bg, hover, active) = match kind {
        ButtonKind::Primary => (t.on_accent, Some(t.accent), t.accent_hover, t.accent_active),
        ButtonKind::Secondary => (t.text, Some(t.control), t.hover, t.control_active()),
        ButtonKind::Ghost => (t.text, None, t.hover, t.control_active()),
    };
    let on_click = press.clone();
    let mut e = div()
        .id(id)
        .focusable()
        .key_context("Button")
        .row()
        .items_center()
        .justify_center()
        .h(t.control_height())
        .px(layout::CONTROL_INSET)
        .no_shrink()
        .hover_bg(hover)
        .active_bg(active)
        .focus_ring(t.focus)
        .focus_outside()
        .child(text(label, t.ui_text(), fg))
        .on_click(move |cx, _| on_click(cx))
        .on_action("button::press", move |cx| press(cx))
        .access(Access::new(Role::Button).label(label));
    if let Some(bg) = bg {
        e = e.bg(bg);
    }
    e
}
