use std::rc::Rc;

use crate::render::Color;
use accesskit::Role;

use crate::a11y::Access;
use crate::context::Cx;
use crate::element::{Element, Id, div, text};

/// A square button with an icon in it (`content`): 24 px in panel headers, 32 px in the rail.
/// `active` is `Some` for a button that is on or off (a panel toggle in the rail): the on state has the cue
/// colour as its fill and no frame, in every theme. The caller draws the icon in [`crate::Theme::toggle_icon`], the
/// paper on the cue. Hover and pressed are shades of the fill. The focus is a 1 px outline in the ink, around a
/// button that is on and inside one that is not.
pub fn icon_button(
    cx: &Cx,
    id: Id,
    label: &str,
    size: f32,
    active: Option<bool>,
    content: Element,
    on_press: impl Fn(&mut Cx) + 'static,
) -> Element {
    let t = &cx.theme;
    let press: Rc<dyn Fn(&mut Cx)> = Rc::new(on_press);
    let click = press.clone();
    let on = active == Some(true);
    let mut access = Access::new(Role::Button).label(label);
    if let Some(on) = active {
        access = access.toggled(on);
    }
    let mut e = div()
        .id(id)
        .focusable()
        .key_context("Button")
        .row()
        .items_center()
        .justify_center()
        .size(size, size)
        .no_shrink()
        .bg(if on { t.cue } else { Color::TRANSPARENT })
        .hover_bg(if on { t.cue_hover() } else { t.hover })
        .active_bg(if on { t.cue_active() } else { t.control_active() })
        .child(content)
        .on_click(move |cx, _| click(cx))
        .on_action("button::press", move |cx| press(cx))
        .access(access);
    if on {
        // The ink does not read on the cue of a dark theme.
        e = e.focus_outside();
    }
    e
}

/// One option of a segmented control, as the kit draws it: unframed, 24 px high, the label in
/// the ink; the chosen option has the selected fill and a semibold label, so it does not depend on colour.
pub fn segment(cx: &Cx, id: Id, label: &str, chosen: bool, on_press: impl Fn(&mut Cx) + 'static) -> Element {
    let t = &cx.theme;
    let press: Rc<dyn Fn(&mut Cx)> = Rc::new(on_press);
    let click = press.clone();
    let style = if chosen { t.ui_text().weight(600) } else { t.ui_text() };
    div()
        .id(id)
        .focusable()
        .key_context("Button")
        .row()
        .items_center()
        .justify_center()
        .h(t.control_height())
        .px(8.0)
        .no_shrink()
        .bg(if chosen { t.selection } else { Color::TRANSPARENT })
        .hover_bg(if chosen { t.selection } else { t.hover })
        .active_bg(t.control_active())
        .child(text(label, style, t.text))
        .on_click(move |cx, _| click(cx))
        .on_action("button::press", move |cx| press(cx))
        .access(Access::new(Role::Button).label(label).toggled(chosen))
}
