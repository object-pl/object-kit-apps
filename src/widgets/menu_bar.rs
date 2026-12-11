//! A menu bar: titles side by side, one menu open at a time, as `MenuBar` of `@object/kit-editor`.

use std::rc::Rc;

use accesskit::Role;

use crate::a11y::Access;
use crate::context::{Cx, Entity};
use crate::element::{Element, Id, Side, div, text};
use crate::input::PointerPhase;
use crate::render::Color;

use super::menu::{MenuEdges, MenuItem, MenuState, menu_with};

/// One menu of a bar: its title and its items.
#[derive(Clone)]
pub struct BarMenu {
    pub title: String,
    pub items: Vec<MenuItem>,
}

impl BarMenu {
    pub fn new(title: &str, items: Vec<MenuItem>) -> BarMenu {
        BarMenu { title: title.into(), items }
    }
}

/// Which menu of the bar is open.
#[derive(Clone, Debug, Default)]
pub struct MenuBarState {
    /// The index of the open menu.
    pub open: Option<usize>,
    /// The menu that was open when the press on a title began. A click on a title closes its
    /// menu only when that menu was open before the press: a finger that wobbles on the title of
    /// a closed menu has already opened it by the time it lifts, and must not close it again.
    pressed_open: Option<usize>,
    /// The element that had the focus when the press on a title began, before the press moved
    /// the focus to the title.
    pressed_focus: Option<Id>,
    /// The element that had the focus before the bar opened a menu: the focus returns to it when
    /// the menu closes on a choice or a press outside.
    opener: Option<Id>,
}

/// The state of a menu bar: which menu is open, and the state of that menu. Make it once with
/// [`MenuBar::new`] and keep it; it is a pair of handles and copies cheaply.
#[derive(Clone, Copy)]
pub struct MenuBar {
    pub bar: Entity<MenuBarState>,
    pub menu: Entity<MenuState>,
    /// The height of a title in logical pixels; `None` is the control height of the theme.
    title_height: Option<f32>,
}

impl MenuBar {
    pub fn new(cx: &mut Cx) -> MenuBar {
        MenuBar {
            bar: cx.new_entity(MenuBarState::default()),
            menu: cx.new_entity(MenuState::default()),
            title_height: None,
        }
    }

    /// Titles `height` logical pixels tall instead of the control height of the theme (24 px, 40 px
    /// on a touch theme), for a bar that fills a top bar of another height. The menu opens under
    /// the title, so it moves with it.
    pub fn title_height(mut self, height: f32) -> MenuBar {
        self.title_height = Some(height);
        self
    }

    /// The index of the open menu.
    pub fn open(&self, cx: &Cx) -> Option<usize> {
        cx.read(&self.bar, |s| s.open)
    }

    /// Opens menu `index` (closes the bar for `None`) and gives the menu the keyboard focus. The
    /// element focused when a menu opens with every menu closed gets the focus back when the menu
    /// closes on a choice or a press outside. Closing with `None` leaves the focus to the caller.
    pub fn set_open(&self, cx: &mut Cx, id: Id, index: Option<usize>) {
        let focused = cx.focused_id();
        self.open_from(cx, id, index, focused);
    }

    /// [`MenuBar::set_open`] with the element that had the focus before the gesture that opens it.
    fn open_from(&self, cx: &mut Cx, id: Id, index: Option<usize>, focused: Option<Id>) {
        let now = cx.now();
        cx.update(&self.bar, |s, _| {
            if index.is_none() {
                s.opener = None;
            } else if s.open.is_none() {
                s.opener = focused;
            }
            s.open = index;
        });
        if index.is_some() {
            cx.update(&self.menu, |m, _| *m = MenuState::opened(now));
            cx.request_focus(menu_id(id));
        }
    }
}

/// The id of the open menu of the bar `id`: one id for whichever menu is open, so the focus stays
/// on it when the bar switches menus.
pub fn menu_id(id: Id) -> Id {
    id.with("menu")
}

/// The id of title `index` of the bar `id`.
pub fn title_id(id: Id, index: usize) -> Id {
    id.with(index)
}

/// A menu bar. A click, a tap, Enter or Space on a title opens its menu below it, and again closes
/// it. While a menu is open, the pointer onto another title opens that menu at once, whether it is
/// a mouse, a finger slid along the bar or out of the open menu, or a tap: a press on a title is
/// not a press outside the menu, so one tap switches menus. A press anywhere else closes the menu
/// and does nothing more, as for every popup. Left and Right in a menu go to the neighbouring menu,
/// wrapping at the ends. With every menu closed the pointer over a title opens nothing.
pub fn menu_bar(cx: &mut Cx, id: Id, label: &str, state: MenuBar, menus: Vec<BarMenu>) -> Element {
    let t = cx.theme.clone();
    let count = menus.len();
    let open = cx.read(&state.bar, |s| s.open).filter(|&i| i < count);
    let mut row = div().id(id).row().items_center().gap(2.0);
    for (i, m) in menus.iter().enumerate() {
        let tid = title_id(id, i);
        let mut title = div()
            .id(tid)
            .focusable()
            .key_context("Button")
            .row()
            .items_center()
            .justify_center()
            .h(state.title_height.unwrap_or(t.control_height()))
            .px(8.0)
            .no_shrink()
            .bg(if open == Some(i) { t.selection } else { Color::TRANSPARENT })
            .hover_bg(t.hover)
            .focus_ring(t.focus)
            .child(text(&m.title, t.ui_text(), t.text))
            .on_pointer(move |cx, p| {
                if p.phase == PointerPhase::Down {
                    // The press has already moved the focus to this title, but the context still
                    // holds the element that had it before; that one gets it back when the menu closes.
                    let focused = cx.focused_id();
                    cx.update(&state.bar, |s, _| (s.pressed_open, s.pressed_focus) = (s.open, focused));
                }
            })
            .on_click(move |cx, _| {
                let (open, before, focused) =
                    cx.update(&state.bar, |s, _| (s.open, s.pressed_open.take(), s.pressed_focus.take()));
                if before == Some(i) {
                    state.set_open(cx, id, None);
                } else if open != Some(i) {
                    state.open_from(cx, id, Some(i), focused);
                }
            })
            .on_action("button::press", move |cx| {
                let next = if state.open(cx) == Some(i) { None } else { Some(i) };
                state.set_open(cx, id, next);
            })
            .on_hover_enter(move |cx| {
                if state.open(cx).is_some_and(|o| o != i) {
                    state.set_open(cx, id, Some(i));
                }
            });
        title = title.access(
            Access::new(Role::MenuItem).label(&m.title).position(i + 1, count).has_popup().expanded(open == Some(i)),
        );
        row = row.child(title);
    }
    if let Some(i) = open {
        let anchor = cx.rect_of(title_id(id, i));
        match anchor {
            Some(anchor) => {
                let step = |delta: usize| -> Option<Rc<dyn Fn(&mut Cx)>> {
                    (count > 1).then(|| {
                        let f: Rc<dyn Fn(&mut Cx)> =
                            Rc::new(move |cx| state.set_open(cx, id, Some((i + delta) % count)));
                        f
                    })
                };
                let edges = MenuEdges { previous: step(count - 1), next: step(1) };
                // A choice or a press outside: the focus goes back to where it was before the menu
                // opened, or to the title when that element is gone, also when the choice removes it.
                let title = title_id(id, i);
                let dismiss: Rc<dyn Fn(&mut Cx)> = Rc::new(move |cx| {
                    let opener = cx.update(&state.bar, |s, _| {
                        (s.open, s.pressed_open) = (None, None);
                        s.opener.take()
                    });
                    match opener {
                        Some(opener) => cx.return_focus(opener, title),
                        None => cx.request_focus(title),
                    }
                });
                let titles = (0..count).map(|j| title_id(id, j)).collect();
                let items = menus[i].items.clone();
                let popup = menu_with(
                    cx,
                    menu_id(id),
                    &menus[i].title,
                    &state.menu,
                    anchor,
                    Side::Below,
                    items,
                    dismiss,
                    edges,
                )
                .keep_open_on(titles);
                row = row.child(escape_to_title(popup, state, title));
            }
            // The title has not been laid out yet (the bar has just appeared): next frame.
            None => {
                let next = cx.now() + 1.0 / 60.0;
                cx.request_frame_at(next);
            }
        }
    }
    // A finger slid along the bar moves the pointer instead of scrolling, so it switches menus.
    row.touch_drag().access(Access::new(Role::MenuBar).label(label))
}

/// Escape in the menu closes it and puts the focus on its title, as menu bars on the desktop do,
/// after the menu has had the key (Escape closes an open submenu first). Without this the popup
/// would be dismissed like any other, and the focus would go back to where it was before.
fn escape_to_title(mut popup: Element, state: MenuBar, title: Id) -> Element {
    let inner = popup.behavior.on_key.take();
    popup.on_key(move |cx, key| {
        if inner.as_ref().is_some_and(|f| f(cx, key)) {
            return true;
        }
        if key.key != "escape" {
            return false;
        }
        cx.update(&state.bar, |s, _| (s.open, s.pressed_open, s.opener) = (None, None, None));
        cx.request_focus(title);
        true
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::input::{Button, Keystroke, Modifiers, Touch, TouchPhase};
    use crate::widgets::default_keymap;
    use crate::{Theme, Ui};

    const BAR: &str = "bar";

    struct Fixture {
        ui: Ui,
        bar: MenuBar,
        /// Clicks on the view under the bar.
        behind: Rc<Cell<u32>>,
        /// Whether the focusable editor is in the view; File > Close removes it.
        editor: Rc<Cell<bool>>,
    }

    fn editor() -> Id {
        Id::new("editor")
    }

    fn other() -> Id {
        Id::new("other")
    }

    fn focusable(id: Id, label: &str) -> Element {
        div().id(id).focusable().w_full().h(100.0).access(Access::new(Role::Group).label(label))
    }

    fn id() -> Id {
        Id::new(BAR)
    }

    impl Fixture {
        fn new() -> Fixture {
            let mut ui = Ui::new(Cx::new(Theme::object_dark()), default_keymap(), "Test");
            ui.set_viewport(800.0, 600.0, 1.0);
            let bar = MenuBar::new(&mut ui.cx);
            let mut f = Fixture { ui, bar, behind: Rc::new(Cell::new(0)), editor: Rc::new(Cell::new(true)) };
            f.frame(1.0);
            f.frame(1.0);
            f
        }

        fn frame(&mut self, now: f64) {
            let (bar, behind, shown) = (self.bar, self.behind.clone(), self.editor.clone());
            self.ui.frame(now, &mut |cx| {
                let item = |l: &str| MenuItem::new(l, None, |_| {});
                let close = shown.clone();
                let menus = vec![
                    BarMenu::new(
                        "File",
                        vec![
                            item("New"),
                            item("Open"),
                            MenuItem::new("Close", None, move |_| close.set(false)),
                            MenuItem::new("Find", None, |cx| cx.request_focus(other())),
                        ],
                    ),
                    BarMenu::new("Edit", vec![item("Undo"), item("Redo")]),
                    BarMenu::new(
                        "View",
                        vec![item("Explorer"), MenuItem::submenu("Panels", vec![item("Problems"), item("Output")])],
                    ),
                ];
                let behind = behind.clone();
                let mut view = div()
                    .id(Id::new("view"))
                    .col()
                    .w_full()
                    .h(500.0)
                    .on_click(move |_, _| behind.set(behind.get() + 1));
                if shown.get() {
                    view = view.child(focusable(editor(), "Editor"));
                }
                view = view.child(focusable(other(), "Search"));
                div().id(Id::new("app")).col().child(menu_bar(cx, id(), "Main", bar, menus)).child(view)
            });
        }

        fn frames(&mut self, now: f64) {
            for _ in 0..3 {
                self.frame(now);
            }
        }

        fn open(&self) -> Option<usize> {
            self.bar.open(&self.ui.cx)
        }

        fn centre_of(&self, target: Id) -> (f32, f32) {
            let r = self.ui.rect_of(target).expect("laid out");
            (r.x + r.w / 2.0, r.y + r.h / 2.0)
        }

        fn title(&self, i: usize) -> (f32, f32) {
            self.centre_of(title_id(id(), i))
        }

        fn click(&mut self, (x, y): (f32, f32)) {
            self.ui.pointer_move(x, y, Modifiers::NONE, false);
            self.ui.pointer_down(x, y, Button::Primary, Modifiers::NONE, false);
            self.ui.pointer_up(x, y, Button::Primary, Modifiers::NONE, false);
            self.frames(1.0);
        }

        fn touch(&mut self, phase: TouchPhase, (x, y): (f32, f32)) {
            self.ui.touch(Touch { id: 3, phase, x, y });
        }

        fn key(&mut self, k: &str) {
            self.ui.key_down(&Keystroke::parse(k).unwrap(), None);
            self.frames(1.0);
        }

        /// Nothing in the accessibility tree a screen reader would trip over.
        fn audit(&mut self) {
            assert_eq!(self.ui.accessibility().audit(), Vec::<String>::new());
        }

        /// The bar with File open by a click, as the user left it.
        fn with_file_open() -> Fixture {
            let mut f = Fixture::new();
            let at = f.title(0);
            f.click(at);
            assert_eq!(f.open(), Some(0));
            f
        }
    }

    #[test]
    fn a_click_on_a_title_opens_its_menu_with_the_focus_and_another_click_closes_it() {
        let mut f = Fixture::with_file_open();
        assert_eq!(f.ui.focused(), Some(menu_id(id())));
        let tree = f.ui.accessibility();
        tree.expect(Role::Menu, "File");
        let at = f.title(0);
        f.click(at);
        assert_eq!(f.open(), None);
    }

    #[test]
    fn the_accessibility_tree_passes_the_audit_closed_open_and_with_a_submenu() {
        let mut f = Fixture::new();
        f.audit();
        let tree = f.ui.accessibility();
        let file = tree.expect(Role::MenuItem, "File");
        assert_eq!(file.position_in_set(), Some(1));
        assert_eq!(tree.expect(Role::MenuItem, "View").position_in_set(), Some(3));
        let at = f.title(2);
        f.click(at);
        assert_eq!(f.open(), Some(2));
        f.audit();
        f.key("down");
        f.key("right");
        let tree = f.ui.accessibility();
        assert_eq!(tree.expect(Role::MenuItem, "Panels").is_expanded(), Some(true));
        tree.expect(Role::MenuItem, "Output");
        f.audit();
    }

    #[test]
    fn the_pointer_over_a_title_opens_nothing_while_every_menu_is_closed() {
        let mut f = Fixture::new();
        let (x, y) = f.title(1);
        f.ui.pointer_move(x, y, Modifiers::NONE, false);
        f.frames(1.0);
        assert_eq!(f.open(), None);
    }

    #[test]
    fn a_mouse_onto_another_title_opens_its_menu_at_once() {
        let mut f = Fixture::with_file_open();
        let (x, y) = f.title(1);
        f.ui.pointer_move(x, y, Modifiers::NONE, false);
        f.frames(1.0);
        assert_eq!(f.open(), Some(1));
        f.ui.accessibility().expect(Role::MenuItem, "Undo");
        assert_eq!(f.ui.focused(), Some(menu_id(id())), "the keys follow to the new menu");
    }

    #[test]
    fn a_finger_slid_from_the_open_menu_onto_another_title_opens_its_menu() {
        let mut f = Fixture::with_file_open();
        let start = f.centre_of(menu_id(id()).with(0));
        f.touch(TouchPhase::Start, start);
        let (x, y) = f.title(2);
        f.touch(TouchPhase::Move, (x, y + 4.0));
        f.touch(TouchPhase::Move, (x, y));
        f.frames(1.0);
        assert_eq!(f.open(), Some(2), "while the finger is down");
        f.touch(TouchPhase::End, (x, y));
        f.frames(1.0);
        assert_eq!(f.open(), Some(2), "lifting it on the title keeps that menu");
    }

    #[test]
    fn a_finger_slid_along_the_bar_switches_menus() {
        let mut f = Fixture::with_file_open();
        let start = f.title(0);
        f.touch(TouchPhase::Start, start);
        let to = f.title(1);
        f.touch(TouchPhase::Move, to);
        f.frames(1.0);
        assert_eq!(f.open(), Some(1));
        f.touch(TouchPhase::End, to);
        f.frames(1.0);
        assert_eq!(f.open(), Some(1));
    }

    #[test]
    fn one_tap_on_another_title_opens_its_menu_even_when_the_finger_wobbles() {
        let mut f = Fixture::with_file_open();
        let (x, y) = f.title(1);
        f.touch(TouchPhase::Start, (x, y));
        f.touch(TouchPhase::End, (x, y));
        f.frames(1.0);
        assert_eq!(f.open(), Some(1), "a plain tap");
        let (x, y) = f.title(2);
        f.touch(TouchPhase::Start, (x, y));
        f.touch(TouchPhase::Move, (x + 2.0, y + 1.0));
        f.frames(1.0);
        f.touch(TouchPhase::End, (x + 2.0, y + 1.0));
        f.frames(1.0);
        assert_eq!(f.open(), Some(2), "a tap that moved a little opens the menu and does not close it again");
        assert_eq!(f.behind.get(), 0);
    }

    #[test]
    fn a_tap_on_the_title_of_the_open_menu_closes_it() {
        let mut f = Fixture::with_file_open();
        let at = f.title(0);
        f.touch(TouchPhase::Start, at);
        f.touch(TouchPhase::End, at);
        f.frames(1.0);
        assert_eq!(f.open(), None);
    }

    #[test]
    fn a_tap_outside_the_bar_and_the_menu_only_closes_the_menu() {
        let mut f = Fixture::with_file_open();
        f.touch(TouchPhase::Start, (700.0, 400.0));
        f.touch(TouchPhase::End, (700.0, 400.0));
        f.frames(1.0);
        assert_eq!(f.open(), None);
        assert_eq!(f.behind.get(), 0, "the press closed the menu and went no further");
        // With the menu closed the same tap reaches the view.
        f.touch(TouchPhase::Start, (700.0, 400.0));
        f.touch(TouchPhase::End, (700.0, 400.0));
        assert_eq!(f.behind.get(), 1);
    }

    #[test]
    fn titles_take_the_height_the_app_gives_and_the_menu_opens_under_them() {
        let mut f = Fixture::new();
        assert_eq!(f.ui.rect_of(title_id(id(), 0)).unwrap().h, 24.0, "the control height by default");
        f.bar = f.bar.title_height(38.0);
        f.frames(1.0);
        let title = f.ui.rect_of(title_id(id(), 0)).unwrap();
        assert_eq!(title.h, 38.0);
        let at = f.title(0);
        f.click(at);
        let menu = f.ui.rect_of(menu_id(id())).unwrap();
        assert_eq!(menu.y, title.bottom(), "the menu hangs from the bottom of the taller title");
    }

    #[test]
    fn a_tap_in_the_bar_between_titles_closes_the_menu() {
        let mut f = Fixture::with_file_open();
        let bar = f.ui.rect_of(id()).unwrap();
        let last = f.ui.rect_of(title_id(id(), 2)).unwrap();
        assert!(bar.right() > last.right() + 10.0, "the bar is wider than its titles");
        let at = (last.right() + 10.0, last.y + last.h / 2.0);
        f.touch(TouchPhase::Start, at);
        f.touch(TouchPhase::End, at);
        f.frames(1.0);
        assert_eq!(f.open(), None);
    }

    #[test]
    fn left_and_right_in_a_menu_go_to_the_neighbouring_menu_and_wrap() {
        let mut f = Fixture::with_file_open();
        f.key("right");
        assert_eq!(f.open(), Some(1));
        f.key("right");
        assert_eq!(f.open(), Some(2));
        f.key("right");
        assert_eq!(f.open(), Some(0), "past the last menu comes the first");
        f.key("left");
        assert_eq!(f.open(), Some(2), "before the first menu comes the last");
        assert_eq!(f.ui.focused(), Some(menu_id(id())));
        f.key("escape");
        assert_eq!(f.open(), None);
    }

    #[test]
    fn enter_on_a_focused_title_opens_its_menu() {
        let mut f = Fixture::new();
        f.ui.set_focus(Some(title_id(id(), 1)));
        f.key("enter");
        assert_eq!(f.open(), Some(1));
        assert_eq!(f.ui.focused(), Some(menu_id(id())));
        let tree = f.ui.accessibility();
        let edit = tree.expect(Role::MenuItem, "Edit");
        assert_eq!(edit.is_expanded(), Some(true));
        tree.expect(Role::MenuBar, "Main");
    }

    /// File opened by a click while the editor has the focus. The press puts the focus on the
    /// title before the menu opens; the bar still remembers the editor.
    fn file_open_from_the_editor() -> Fixture {
        let mut f = Fixture::new();
        f.ui.set_focus(Some(editor()));
        f.frames(1.0);
        let at = f.title(0);
        f.click(at);
        assert_eq!(f.open(), Some(0));
        assert_eq!(f.ui.focused(), Some(menu_id(id())));
        f
    }

    fn choose(f: &mut Fixture, item: usize) {
        let at = f.centre_of(menu_id(id()).with(item));
        f.click(at);
        assert_eq!(f.open(), None);
    }

    #[test]
    fn escape_closes_the_menu_and_puts_the_focus_on_its_title() {
        let mut f = file_open_from_the_editor();
        f.key("right");
        assert_eq!(f.open(), Some(1));
        f.key("escape");
        assert_eq!(f.open(), None);
        assert_eq!(f.ui.focused(), Some(title_id(id(), 1)), "the title of the menu that was open");
        f.key("enter");
        assert_eq!(f.open(), Some(1), "Enter on the title opens the menu again");
    }

    #[test]
    fn escape_in_a_submenu_closes_only_the_submenu() {
        let mut f = Fixture::new();
        let at = f.title(2);
        f.click(at);
        f.key("down");
        f.key("right");
        f.key("escape");
        assert_eq!(f.open(), Some(2));
        assert_eq!(f.ui.focused(), Some(menu_id(id())));
        f.key("escape");
        assert_eq!(f.open(), None);
        assert_eq!(f.ui.focused(), Some(title_id(id(), 2)));
    }

    #[test]
    fn a_choice_gives_the_focus_back_to_the_element_that_had_it_before_the_menu_opened() {
        let mut f = file_open_from_the_editor();
        choose(&mut f, 0);
        assert_eq!(f.ui.focused(), Some(editor()), "by a click");
        let at = f.title(0);
        f.click(at);
        f.key("down");
        f.key("enter");
        assert_eq!(f.open(), None);
        assert_eq!(f.ui.focused(), Some(editor()), "by Enter, the menu having been opened from the editor again");
    }

    #[test]
    fn the_focus_goes_back_to_the_editor_after_the_bar_switched_menus() {
        let mut f = file_open_from_the_editor();
        let (x, y) = f.title(1);
        f.ui.pointer_move(x, y, Modifiers::NONE, false);
        f.frames(1.0);
        f.key("right");
        assert_eq!(f.open(), Some(2));
        f.key("enter");
        assert_eq!(f.open(), None);
        assert_eq!(f.ui.focused(), Some(editor()));
    }

    #[test]
    fn a_tap_outside_gives_the_focus_back_to_the_element_that_had_it_not_to_the_one_tapped() {
        let mut f = file_open_from_the_editor();
        let at = f.centre_of(other());
        f.touch(TouchPhase::Start, at);
        f.touch(TouchPhase::End, at);
        f.frames(1.0);
        assert_eq!(f.open(), None);
        assert_eq!(f.ui.focused(), Some(editor()));
    }

    #[test]
    fn a_tap_on_a_title_remembers_the_focus_from_before_the_tap() {
        let mut f = Fixture::new();
        f.ui.set_focus(Some(editor()));
        f.frames(1.0);
        let at = f.title(0);
        f.touch(TouchPhase::Start, at);
        f.touch(TouchPhase::End, at);
        f.frames(1.0);
        assert_eq!(f.open(), Some(0));
        choose(&mut f, 1);
        assert_eq!(f.ui.focused(), Some(editor()));
    }

    #[test]
    fn a_choice_that_removes_the_element_puts_the_focus_on_the_title() {
        let mut f = file_open_from_the_editor();
        choose(&mut f, 2);
        assert!(!f.editor.get(), "Close removed the editor");
        assert_eq!(f.ui.rect_of(editor()), None);
        assert_eq!(f.ui.focused(), Some(title_id(id(), 0)));
    }

    #[test]
    fn a_choice_that_moves_the_focus_itself_keeps_it_there() {
        let mut f = file_open_from_the_editor();
        choose(&mut f, 3);
        assert_eq!(f.ui.focused(), Some(other()));
    }

    #[test]
    fn with_nothing_focused_before_a_choice_puts_the_focus_on_the_title() {
        let mut f = Fixture::with_file_open();
        choose(&mut f, 0);
        assert_eq!(f.ui.focused(), Some(title_id(id(), 0)));
    }
}
