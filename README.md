# object-kit-apps

Rust UI kit for native and browser apps: elements, layout, widgets, docking, an accessibility tree, a wgpu renderer and the Object design tokens. It is the Rust counterpart of the React kit `@object/kit-editor`: the same look and the same rules, drawn by another technology. A separate kit serves websites; this one is for apps.

```rust
use object_kit_apps::{Cx, Mode, Product, Theme};

let theme = Theme::new(Product::Phenome, Mode::Dark);
let mut cx = Cx::new(theme);
object_kit_apps::fonts::register(&mut cx);
```

The app picks the product, as with the React kit: Object (teal and orange), Phenome (navy and saffron), Fraxin (olive and cream), Tila (terracotta and cream). The kit never names a product of its own. [`Theme::new`] binds the roles of that product in light or dark; [`Theme::from_roles`] takes roles an app brings, and [`audit`] checks any theme against the contrast rules below.

The crate is MIT-licensed. Dependencies are MIT, BSD or Apache. The fonts in `assets/fonts` keep their own licences (SIL OFL 1.1 for IBM Plex and Major Mono Display, MIT for Phosphor), each next to the file.

## Distribution

The kit is not published to crates.io or to a registry. It is a git dependency on this repository, pinned to a tag or a revision:

```toml
[dependencies]
object-kit-apps = { git = "https://github.com/object-pl/object-kit-apps", tag = "v0.1.0" }
```

The text area comes from Rustaco, whose 1.x additions for it live on the branch `taco-phase1` until they are published. `Cargo.toml` names that branch, so an app that also uses Rustaco directly must name the same branch to get one copy of its types.

This repository is a mirror. Its source of truth is `code/Libraries/kit-editor-rs` in the Object monorepo; each verified change there is split out and pushed here. A pull request against the mirror cannot be merged as it is: send it to the monorepo.

## Rules implemented

The rules are those of `@object/kit-editor`. What the Rust kit draws today is listed in "Components"; the rest of the React rules are phase 2.

- Cards: a 1px frame in `line`, paper fill, square corners, no shadow. The gap between two cards is 4px and is the splitter: drag, arrows by 8px, Shift by 32px, Home and End. A splitter draws a 1px line in the middle of the gap while it is hovered, dragged or focused.
- Docking is a tree of splits with a weight on every child. A panel is dragged by its header; the four zones of the panel under the pointer and the edges of the work area are marked, a preview shows the rectangle the panel will take, release drops it, Escape cancels. The `...` menu of a header is the keyboard path. A double-click on a header maximizes the panel.
- Measures: top bar 40px, rail 42px with 32px buttons, 20px icons and 4px between them, panel header 32px (mono 11px, 600, capitals), controls and rows 24px, text 12px on 16px lines. Text and icons without a fill stand 8px from the left and right frame; a box with a fill (a row of a tree or a list, an icon button) stands 4px from it. The title and the body of a dialog stand 16px from its frame; with a list as its body (`widgets::list_dialog`, a command palette) the title stands 8px from it. The numbers are `tokens::layout`, generated from `@object/themes`. Touch themes use 36px rows, 40px controls and headers, 10px splitter grab areas.
- Icons: Phosphor Thin only, drawn as glyphs of the bundled font, 16px, or 12px in small controls. The size and stroke come from the tokens. The icon of a tree row takes a colour role through `icons::IconTone` (`TreeNode::with_icon_tone`): text, muted, cue, note or disabled, never a raw colour.
- Focus is a 1px outline in the ink. It shows after a key and not after a press of the pointer, as `:focus-visible` on the web; a text field shows it either way. It stands 1px outside a button with a fill (`Element::focus_outside`) and inside everything else. Status and severity use an icon and a word, never colour alone. No role is a green or a red.
- Colours: every control uses the role tokens of the matching `@object/kit` control (see "Tokens"). A button has a fill or nothing, never a frame, and its label is in the regular weight: the primary button has the accent fill with a neutral label, the secondary one a step of the paper, a ghost button none until the pointer is over it. Hover and pressed are shades of the fill. A selected icon button has the cue colour as its fill and its icon in the paper colour (`Theme::toggle_icon`), in every theme. Fields and cards keep a paper fill and a line. A label is never the accent or a product colour.
- Floating windows (`widgets::dialog`): a header like a panel header (32px, the title in mono capitals) with a close button, a 1px frame in the strong line colour and the one shadow of the design system, `--shadow-float` (`tokens::FLOAT`: 0 1px 3px, black at 22%), centred in the window horizontally and vertically and again after a resize. Escape, the close button and a press outside close it and the focus returns to the element that had it. Everything else that floats over a view has the same shadow: menu popups, each open submenu, `popup` and the card that follows the pointer while a panel is dragged. It is drawn first in the layer of the popup, fades in with it and is not cut by its clip. Cards and docked panels have none. Menus, completion lists and hovers are not dialogs. The renderer draws the shadow (`Scene::shadow`, a soft rounded shape on the existing pipeline, no cost when unused).
- Every widget sets an accessibility node (AccessKit). `A11yTree` is the test helper that asserts on the result.
- Menu separators: `MenuItem::separator()` is a 1px line in `line` with 4px above and below. Arrow keys, Home and End step over it, the pointer does nothing on it, it has no accessibility node and it is not counted in the positions of the items. Separators inside a submenu are not drawn yet.
- Menus keep to the same rules as in the React kit: a `...` menu in every panel header, submenus by hover, Enter, Space or ArrowRight, Left and Right between the menus of a menu bar. On a touch screen a tap opens a submenu at once, and a finger slid onto an item opens it after the same delay as the mouse (200 ms), because a menu takes a finger that moves over it as pointer moves, not as scrolling. Android reports a pen and a mouse as touches as well; their hover without contact never reaches the kit.
- Menu bar (`widgets::menu_bar`, `MenuBar`, `BarMenu`): a click, a tap, Enter or Space on a title opens its menu below it, and the same on the title of the open menu closes it. While a menu is open, another title opens its menu at once, with no delay, for a mouse moved onto it, a finger slid onto it (along the bar or out of the open menu) and a tap on it. The tap is one gesture because a press on a title is not a press outside the menu (`Element::keep_open_on`, which only the bar sets). A press anywhere else, the gaps of the bar included, closes the menu and goes no further, as for every popup. Left and Right in a menu move to the neighbouring menu and wrap at the ends. With every menu closed, the pointer over a title opens nothing. A click on the title of a menu that the mouse has just opened by passing over it closes that menu, as menu bars on the desktop do. A title is as tall as a control of the theme; `MenuBar::title_height` gives it the height of the app's top bar, and the menu opens under it. Escape closes the menu and leaves the focus on its title. A choice or a press outside gives the focus back to the element that had it before the menu opened (before the press on the title, which moves the focus to the title first). When the choice removes that element, or nothing had the focus, the title of the menu gets it. An action of the item that asks for the focus itself keeps it.

## Components

Status: done (in the kit and tested), todo (phase 2), not applicable (with the reason).

| React (`@object/kit-editor`) | Rust (`object_kit_apps`) | Status |
| --- | --- | --- |
| `EditorShell` | `widgets::dock`, `DockState`, `dock::Layout` | done: tree of splits, drag docking, `...` menu, maximize. The shell around it (top bar, rail, stored layout) is composed by the app |
| `Panel` | `widgets::panel`, `panel_with`, `PanelHeader` | done |
| `PanelSection` | | todo |
| `DockZones` | `dock::zone_at`, `drop_target_at`, `drop_dots`, `preview_box` | done |
| `Splitter` | `widgets::split`, `SplitState`, `dock::resize_pair`, `splitter_key` | done |
| `TopBar` | | todo (apps compose it from `div`, `icon_button` and `menu_bar` today) |
| `ProductMark` | `fonts::MAJOR_MONO_DISPLAY`, `fonts::MARK_FAMILY` | todo (the font is bundled, the element is not) |
| `MenuBar`, `Menu` | `widgets::menu_bar`, `MenuBar`, `BarMenu`; `widgets::menu`, `popup`, `MenuItem`, `MenuState` | done |
| `ThemeSwitch`, `LanguageMenu` | | todo |
| `IconRail` | `widgets::icon_button` in a column | todo (no rail element) |
| `Button` | `widgets::button`, `ButtonKind` | done |
| `IconButton` | `widgets::icon_button`, `segment` | done |
| `TextField` | `widgets::input`, `InputState`, `InputLook` | done |
| `Toggle` | `widgets::toggle` | done |
| `SegmentedControl` | `widgets::segment` | done as a single segment; the group is composed by the app |
| `Select` | | todo |
| `Field` | | todo |
| `Checkbox` | | todo |
| `Badge`, `Separator` | | todo |
| `ZoomControl`, `StatusSlot` | `widgets::status_region`, `status_bar` | done for the status line; `ZoomControl` is todo |
| `FloatingTools` | | todo |
| `CanvasView` | `canvas` (an element that draws into the scene) | todo as a pan and zoom view |
| `Tree` | `widgets::tree`, `TreeState`, `TreeNode`, `TreeCallbacks` | done |
| `ItemList` | `widgets::list`, `ListState` | done |
| `PropertyGrid`, `StatusValue`, `LinkValue` | | todo |
| `ProblemsList`, `Console` | | todo (built from `list` by the app) |
| `CodePane` | `widgets::editor_slot`, `RustacoEditor`, `DiagnosticSeverity` | done: the Rustaco text area as an element, with diagnostics |
| `Table`, `EmptyState` | | todo |
| `ConfirmDialog`, `useConfirm` | `widgets::dialog` | done for the card: a modal card centred in the window with a panel header and a close button, the float shadow, Escape and focus return. The confirm text and buttons are composed by the app; the backdrop of the React card is todo |
| `useTheme` | `Cx::theme`, `Theme::new` | done: a theme is a value on the context; there is no cookie or `data-theme` |
| Tabs (`@object/kit-editor` has none; the shell panels carry them) | `widgets::tabs`, `TabsState`, `TabsLook` | done |
| Diff view (none in React) | `widgets::diff_view`, `DiffModel`, `DiffState` | done |
| Scroll | `widgets::Scroll`, `HasScroll` | done |
| CSS cascade layers, `structure.css` | | not applicable: there is no CSS; the measures are in `Theme` and in the widgets |
| Vite plugin `kitEditorRuntime`, run-time loading of the kit | | not applicable: a Rust app links the kit |
| Browser tests (Playwright) | `cargo test` on `Ui` with the headless renderer; see "Develop" | done for the tests that exist; the visual tests of each widget are todo |

Not part of the kit: the pure logic of the React package that already has a Rust form (`dock::normalize`, `dock::drop_target_at`, `dock::preview_box`, `dock::resize_pair`) is exported as it is; `tokenize`, `highlight` and the language scanners belong to Rustaco.

The icon set is a closed enum (`icons::Icon`) that still carries the names Taco gave its glyphs (`Tasks`, `Tests`, `Agents`, `Changes`, `Group`, ...). Phase 2 replaces it with the Phosphor names.

## Tokens

All colours, the two font families, the one shadow and the three icon sizes come from `@object/themes`. They are not written by hand anywhere in the kit.

`examples/gen_tokens.rs` reads the published themes copies in `Applications/object-themes` after `npm run tokens` in themes. These are `kit/tokens/tokens.json`, `data/products/*.css` and `data/app-palettes.json`. The presets `tokens::{COMPACT, REGULAR, TOUCH}` and `tokens::{SQUARE, ROUND}` expose density and shape without changing current widget defaults. The Object product is the tokens themselves; a product sheet rebinds roles to steps of a scale. For a product and a mode the generator resolves roles the way a browser does: the base value of the mode, then the sheet's `:root` rules (which also match a dark page), then in dark its `[data-theme="dark"]` rules, and follows every `var(--x)`. The output is committed, so the mirror builds without the monorepo, and CI fails when the file differs from what the generator writes.

```
cargo run --example gen_tokens               # writes src/tokens.rs (monorepo paths)
cargo run --example gen_tokens -- --check    # exit 1 when it is out of date
```

| `Theme` field | Token |
| --- | --- |
| `canvas` | `--bg-base` |
| `on_canvas` | `--text-main` |
| `paper`, `tab_active` | `--paper`, `--paper-tab-active` |
| `raised`, `raised_hover` | `--surface-section`, `--surface-section-hover` |
| `hover`, `selection` | `--paper-fill-hover`, `--paper-fill-selected` |
| `line`, `line_strong` | `--paper-line`, `--paper-line-focus` |
| `text`, `text_muted`, `disabled` | `--text-dark`, `--paper-text-muted`, `--paper-disabled-ink` |
| `cue`, `note` | `--paper-cue`, `--paper-orange` |
| `tabs` | `--paper-tabs` |
| `accent`, `accent_hover`, `accent_active`, `on_accent` | `--color-accent`, `--color-accent-light`, `--color-accent-active`, `--color-on-accent` |
| `focus` | `--text-dark` |

These are the `--ke-*` roles of the React kit (`structure.css`), so a Rust app and a React app of one product show the same colours. The scales (`tokens::scale::TEAL_500`, ...) are exported for apps that need a step.

Two things the tokens do not promise: the primary button of the cream products (Fraxin, Tila) would be close to the paper in light mode, so their sheets set `--paper-action`, a dark step with a light label, and the generator takes it for `accent` and the three roles with it. The accent of Phenome Light, Dune, Parchment and Contrast Day is below 3:1 on the paper, and the label carries the button there; the kit tests do not require the action fill to differ from the paper in lightness. `theme::audit` is the contrast check every theme of the kit passes in its tests: text pairs 4.5:1, frames, cues, disabled text and the focus outline 3:1, fills told apart, the open tab the colour of the sheet, 7:1 for a high-contrast theme. An app that adds its own themes runs it on them.

## Named themes and theme files

`tokens::PALETTES` holds the six named themes of the apps that set colours: Ember, Tidewater, Contrast Night, Dune, Parchment and Contrast Day, as `Palette` (id, name, dark, high_contrast, `Roles`). `tokens::PALETTE_IDS` lists the eight ids in the order of a menu, Light and Dark first; those two are the `Roles` of a product (`tokens::roles`). `Theme::from(&palette)` builds a theme, and `tokens::palette("ember")` finds one by id. The values are those of `app-palettes.json` of `@object/themes`, which Phenome Volumetric also uses.

`Theme::from_palette_json(json, &light_roles, &dark_roles)` reads a theme written by a person, in the format of `@object/themes` (`app-palettes.schema.json`): one JSON object with `id`, `base` (`light` or `dark`), an optional `name` and `highContrast`, and `tokens`, a map from a role to `#rrggbb`.

```json
{ "id": "night-owl", "name": "Night Owl", "base": "dark",
  "tokens": { "paper": "#101820", "text-dark": "#e6edf3", "color-accent": "#7fb4f0" } }
```

A role the file leaves out keeps the value of the roles the app passes for that base. The result is a `PaletteTheme`: the `Theme` and a list of warnings, which holds an ignored colour or role and every failed check of `audit`, so a theme under the contrast of the kit is shown and the person is told. A file that is not JSON, not an object, or has no valid `id` or `base` is a `PaletteError`, whose text is one line.

## Graphics backends

`Renderer::for_window` and `Renderer::headless` try sets of wgpu backends in turn and take the first adapter one of them gives. On Windows the first set is DirectX 12 and Vulkan, and OpenGL is tried only when neither has an adapter. The order exists because wgpu, when asked for every backend at once, also enumerates OpenGL, and in a remote desktop (RDP) session the AMD OpenGL driver (`atio6axx.dll`) crashes the process with 0xc0000005 before the window is drawn. DirectX 12 runs in such a session, on the WARP software adapter if nothing else. Android, Linux and the browser keep wgpu's default.

The environment variable `WGPU_BACKEND` replaces the order on every platform. It takes wgpu's comma-separated names (`dx12`, `vulkan`, `gl`, `metal`); `WGPU_BACKEND=dx12` is the workaround when a Vulkan driver misbehaves as well. A value that names no backend is ignored with a warning in the log. The backend in use is in `Renderer::backend`.

## Develop

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --example gen_tokens -- --check
cargo run --example text_png -- out.png     # draws text offscreen with the wgpu renderer
```

The tests run without a window: the scene is plain data and `Ui` routes events given to it. Drawing a frame through wgpu (`Renderer`) needs an adapter; the tests that do skip themselves when there is none. Text shaping uses system fonts for fallback (CJK, emoji); on Linux install `fonts-noto-cjk` and `fonts-noto-color-emoji`.

A change inside this directory needs a new `version` in `Cargo.toml` and a release note `code/ui-releases/object-kit-apps-<version>.json` in the monorepo (`name`, `version`, `bump`, `summary`); the version tag `v<version>` is set on the mirror by CI.
