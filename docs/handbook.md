# Handbook

iced-win11 gives applications built with [iced](https://iced.rs) 0.14 the look and behavior of Windows 11. This handbook
describes all features. The individual signatures are in the API documentation (`cargo doc --open`).

1. [Adding the crate](#adding-the-crate)
2. [Your first app](#your-first-app)
3. [Colors and theme](#colors-and-theme)
4. [Typography](#typography)
5. [Icons](#icons)
6. [Buttons](#buttons)
7. [Input](#input)
8. [Pages, cards and settings](#pages-cards-and-settings)
9. [Messages and dialogs](#messages-and-dialogs)
10. [Sidebar](#sidebar)
11. [Styles for your own widgets](#styles-for-your-own-widgets)
12. [Keyboard](#keyboard)
13. [Transitions](#transitions)
14. [Mica](#mica)
15. [Integration with Windows](#integration-with-windows)
16. [Limits and troubleshooting](#limits-and-troubleshooting)

## Adding the crate

The crate is not on crates.io yet. Add it by path and choose the renderer on iced:

```toml
[dependencies]
iced = { version = "0.14", features = ["crisp"] }
iced-win11 = { path = "../iced-win11" }
```

| Feature | Effect |
|---|---|
| `mica` (default) | the module `mica`; brings `wgpu` with Vulkan |
| `wayland` (default) | only relevant on Linux |
| `x11` | only relevant on Linux |

Without Mica: `default-features = false`, and on Linux add `wayland` or `x11`. The crate enables `web-colors` on iced,
because the translucent Fluent colors are only right that way. This then applies to your whole app. Rust 1.88 or later is
required.

## Your first app

A complete application with a sidebar, the theme from Windows, a matching title bar and keyboard operation:

```rust,no_run
use iced::{Element, Subscription, Task, Theme};
use iced_win11::keyboard::{self, Action};
use iced_win11::{FONT, Icon, Mode, Navigation, system, theme, widgets as w};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Home,
    Settings,
}

#[derive(Debug, Clone)]
enum Message {
    Go(Page),
    ToggleSidebar,
    System(Mode),
    Key(Action),
}

struct App {
    page: Page,
    compact: bool,
    mode: Mode,
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let app = Self { page: Page::Home, compact: false, mode: system::mode() };
        let title_bar = system::style_window(app.theme());
        (app, title_bar)
    }

    fn theme(&self) -> Theme {
        theme(self.mode, &system::accent())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::ToggleSidebar => self.compact = !self.compact,
            Message::System(mode) => {
                self.mode = mode;
                return system::style_window(self.theme());
            }
            Message::Key(action) => return keyboard::navigate(action),
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let content = match self.page {
            Page::Home => w::page("Home", w::accent_button("Go").on_press(Message::ToggleSidebar)),
            Page::Settings => w::page("Settings", w::button("Back").on_press(Message::Go(Page::Home))),
        };
        Navigation::new(&self.page, Message::Go)
            .compact(self.compact, Message::ToggleSidebar)
            .item(Icon::HOME, "Home", Page::Home)
            .footer_item(Icon::SETTINGS, "Settings", Page::Settings)
            .content(content)
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([system::mode_changes().map(Message::System), keyboard::listen().map(Message::Key)])
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(FONT)
        .run()
}
```

To keep a console window from appearing at startup, put `#![cfg_attr(windows, windows_subsystem = "windows")]` at the very
top of `main.rs`.

## Colors and theme

`theme(mode, &accent)` returns a regular `iced::Theme` with the colors of WinUI. `Mode` is `Light` or `Dark`. `Accent` holds
the accent color in seven shades, as Windows keeps them:

```rust
use iced_win11::{Accent, Mode, theme};

let standard = Accent::default(); // the blue of Windows 11
let brand = Accent::from_color(iced::color!(0x107C10)); // from your brand color
let system = iced_win11::system::accent(); // as set in Windows
let dark = theme(Mode::Dark, &brand);
# let _ = (standard, system, dark);
```

For your own widgets, `Colors::of(theme)` returns all colors, named by their purpose (`background`, `card`, `text`,
`text_secondary`, `accent`, `critical` and more):

```rust
use iced::widget::container;
use iced_win11::Colors;

fn highlighted(theme: &iced::Theme) -> container::Style {
    let c = Colors::of(theme);
    container::Style { background: Some(c.card.into()), text_color: Some(c.text), ..Default::default() }
}
```

## Typography

`FONT` is "Segoe UI Variable"; pass it to your application as `.default_font(FONT)`. The module `typography` provides the
type ramp of Windows 11:

| Function | Name in Windows | Size |
|---|---|---|
| `typography::caption` | Caption | 12 |
| `typography::body` | Body | 14 |
| `typography::body_strong` | Body Strong | 14, semibold |
| `typography::subtitle` | Subtitle | 20, semibold |
| `typography::title` | Title | 28, semibold |
| `typography::title_large` | Title Large | 40, semibold |

```rust
use iced_win11::{style, typography};
# #[derive(Clone)] enum Message {}
let line: iced::widget::Text<'_> = typography::caption("Last saved: today").style(style::text_secondary);
```

`typography::SEMIBOLD` and `typography::ICON_FONT` are the matching fonts for your own texts.

## Icons

`Icon` is a glyph from "Segoe Fluent Icons". The common ones are constants (`Icon::SAVE`), all of them are listed in
`Icon::ALL`, and any other one is available through its code.

```rust
use iced::Element;
use iced_win11::Icon;
# #[derive(Clone)] enum Message {}
let small: Element<'_, Message> = Icon::FOLDER.into();
let large = Icon::CLOUD.size(32.0);
let rare = Icon('\u{E99A}').text();
# let _ = (small, large, rare);
```

The sizes 16, 20, 24, 32, 40, 48 and 64 are drawn crisply.

## Buttons

| Function | Result |
|---|---|
| `w::button(label)` | a standard button |
| `w::accent_button(label)` | the one primary action |
| `w::button_with_icon(icon, label)` | an icon before the label |
| `w::icon_button(icon, tooltip, Option<M>)` | square, with a tooltip |
| `w::Button::new(content)` | a button around any content |
| `w::dialog_button(label, message)` | centered label at full width |

A `Button` knows `on_press`, `on_press_maybe`, `style`, `width`, `height`, `padding` and `clip`. Without a message it is
disabled.

```rust
use iced::widget::row;
use iced_win11::{Icon, style, widgets as w};
# #[derive(Clone)] enum Message { Save, Delete }
let has_selection = false;
let bar: iced::widget::Row<'_, Message> = row![
    w::accent_button("Save").on_press(Message::Save),
    w::button("Delete").style(style::danger_button).on_press_maybe(has_selection.then_some(Message::Delete)),
    w::icon_button(Icon::REFRESH, "Refresh", Some(Message::Save)),
]
.spacing(8);
```

`w::with_tooltip(element, "Hint", tooltip::Position::Top)` gives any element a tooltip.

## Input

| Function | Reports through | Result |
|---|---|---|
| `w::text_field(placeholder, value)` | `on_input` | iced's `TextInput` |
| `w::search_field(placeholder, value)` | `on_input` | a text field with a magnifier |
| `w::checkbox(label, on)` | `on_toggle` | a checkbox |
| `w::toggle_switch(on)` | `on_toggle` | a toggle switch, labelled through `label` |
| `w::radio(label, value, selected, f)` | `f(value)` | one of several options |
| `w::slider(range, value, f)` | `f(value)` | a slider, step size through `step` |
| `w::pick_list(options, selected, f)` | `f(value)` | a drop-down list, width through `width` |

Without `on_input` or `on_toggle` the element is disabled. The application always holds the state.

```rust
use iced::widget::column;
use iced_win11::widgets as w;
# #[derive(Clone)]
# enum Message { Name(String), Notify(bool), Interval(u8), Volume(f32), Language(&'static str) }
# struct App { name: String, notify: bool, interval: u8, volume: f32, language: &'static str }
fn form(app: &App) -> iced::widget::Column<'_, Message> {
    column![
        w::text_field("Name", &app.name).on_input(Message::Name),
        w::checkbox("Notify me", app.notify).on_toggle(Message::Notify),
        w::toggle_switch(app.notify).label("On").on_toggle(Message::Notify),
        w::radio("Daily", 1, Some(app.interval), Message::Interval),
        w::radio("Weekly", 7, Some(app.interval), Message::Interval),
        w::slider(0.0..=100.0, app.volume, Message::Volume).step(5.0_f32),
        w::pick_list(["English", "Deutsch"], Some(app.language), Message::Language).width(180),
    ]
    .spacing(12)
}
```

`w::progress_bar(fraction)` shows a progress bar; `fraction` runs from 0 to 1.

## Pages, cards and settings

| Function | Purpose |
|---|---|
| `w::page(title, content)` | large heading, scrollable content, at most 1000 points wide |
| `w::section(title)` | subheading |
| `w::card(content)` | a raised surface |
| `w::divider()` | a line |
| `w::scroll_area(content)` | a scrollable area with a thin scrollbar |
| `w::setting(icon, title, description, control)` | a row with the control on the right |
| `w::expander(icon, title, description, open, message, content)` | an area that opens and closes |

The application remembers whether an expander is open. `w::HEIGHT` is the usual height of controls (32).

```rust
use iced::widget::column;
use iced_win11::{Icon, typography, widgets as w};
# #[derive(Clone)] enum Message { Autostart(bool), Expand }
# struct App { autostart: bool, expanded: bool }
fn settings(app: &App) -> iced::Element<'_, Message> {
    w::page(
        "Settings",
        column![
            w::section("Behavior"),
            w::setting(Icon::HISTORY, "Autostart", "Start with Windows", w::toggle_switch(app.autostart).on_toggle(Message::Autostart)),
            w::expander(Icon::INFO, "More", "", app.expanded, Message::Expand, typography::body("Further details")),
        ]
        .spacing(4),
    )
}
```

## Messages and dialogs

`w::info_bar(severity, title, message, on_close)` is a band across the full width. `Severity` is `Info`, `Success`,
`Warning` or `Error`. With `Some(message)` it gets a close button.

`w::dialog(view, open, title, content, buttons)` puts a dialog on top of the view. It **always** belongs into the view;
`open` says whether it is visible, which is what lets it fade out. While open it locks everything behind it for mouse and
keyboard. While it disappears it still shows what the app passes in, so do not clear title and text at the same moment. The
most important button belongs on the left.

```rust
use iced_win11::widgets::{self as w, Severity};
use iced_win11::{style, typography};
# #[derive(Clone)] enum Message { Delete, Cancel }
# struct App { confirm: bool }
fn view(app: &App) -> iced::Element<'_, Message> {
    let content = w::info_bar(Severity::Warning, "Low disk space", "4 GB left.", None);
    w::dialog(
        content,
        app.confirm,
        "Delete file?",
        typography::body("It goes to the Recycle Bin."),
        vec![
            w::dialog_button("Delete", Message::Delete).style(style::accent_button),
            w::dialog_button("Cancel", Message::Cancel),
        ],
    )
}
```

## Sidebar

`Navigation` is the classic layout: sidebar on the left, content on the right. `S` is a type of your own that names the pages.

| Method | Effect |
|---|---|
| `new(&selected, f)` | the open page and the message for changing it |
| `item(icon, name, page)` | an entry |
| `group(name)`, `divider()` | a heading or a line |
| `footer_item(icon, name, page)` | an entry at the bottom, such as settings |
| `compact(is_compact, message)` | the menu button for the compact sidebar |
| `back(Option<M>)` | a back button, disabled for `None` |
| `header(element)` | room above the entries, for a search field for example |
| `content(element)` | completes the layout |

See [Your first app](#your-first-app) for an example.

## Styles for your own widgets

The styles in the module `style` fit iced's regular widgets. They carry the names of the widgets:

```rust
use iced::widget::{button, container};
use iced_win11::style;
# #[derive(Clone)] enum Message { Ok }
let ok = button("OK").style(style::accent_button).on_press(Message::Ok);
let boxed: container::Container<'_, Message> = container(ok).style(style::card);
```

| Widget | Styles |
|---|---|
| `button` | `button`, `accent_button`, `danger_button`, `subtle_button`, `link_button`, `item(selected)`, `clickable_card` |
| `container` | `background`, `content`, `card`, `card_secondary`, `dialog`, `tooltip`, `smoke` |
| `text_input` | `text_input` |
| `checkbox`, `radio`, `toggler` | `checkbox`, `radio`, `toggler` |
| `slider`, `progress_bar` | `slider`, `progress_bar` |
| `pick_list` | `pick_list`, menu: `menu` |
| `rule`, `scrollable`, `text` | `divider`, `scrollable`, `text_secondary`, `text_accent` |

`style::RADIUS` (4) and `style::RADIUS_LARGE` (8) are the corner radii. Widgets taken directly from iced cannot be reached
with Tab.

## Keyboard

The widgets and the sidebar can be used without a mouse. The application only passes the keys on:

```rust
use iced::{Subscription, Task};
use iced_win11::keyboard::{self, Action};
# #[derive(Clone)] enum Message { Key(Action) }
# struct App { dialog: bool }
fn subscription(_app: &App) -> Subscription<Message> {
    keyboard::listen().map(Message::Key)
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Key(Action::Cancel) => app.dialog = false,
        Message::Key(action) => return keyboard::navigate(action),
    }
    Task::none()
}
```

| Key | Effect |
|---|---|
| Tab, Shift+Tab | next or previous element; long pages scroll along |
| Enter, space | press a button |
| Space | checkbox, toggle switch, radio button |
| Arrows, Home, End | slider and drop-down list (page up/down on the slider too) |
| Escape | reports `Action::Cancel`; the app decides |

After opening a dialog, `keyboard::navigate(Action::Next)` puts the focus on the first button.
`keyboard::focusable(element, Some(message))` makes your own elements usable by keyboard, and `keyboard::scroll_to_focus()`
is the operation that scrolls the focused element into view.

## Transitions

Toggle switches, the sidebar, expanders, page changes and dialogs move as they do in Windows 11. The application has nothing
to do for it. If "Animation effects" are switched off in Windows (`system::animations()` returns `false`), everything changes
at once. `w::page` recognizes a new page by its title.

## Mica

The translucent window backdrop of Windows 11 22H2 and later. `mica::prepare()` belongs at the very beginning of `main`: it
checks the requirements and tells iced to use Vulkan (environment variable `WGPU_BACKEND`, which started programs inherit).

```rust,no_run
use iced::{Element, Task, Theme};
use iced_win11::{Accent, Mode, mica, theme};

#[derive(Debug, Clone)]
enum Message {
    Mica(bool),
}

struct App {
    mica: bool,
}

fn app_theme(_: &App) -> Theme {
    theme(Mode::Light, &Accent::default())
}

fn update(app: &mut App, Message::Mica(on): Message) -> Task<Message> {
    app.mica = on;
    mica::set(on, app_theme(app))
}

fn view(app: &App) -> Element<'_, Message> {
    iced_win11::widgets::toggle_switch(app.mica).label("Mica").on_toggle_maybe(mica::is_available().then_some(Message::Mica)).into()
}

fn main() -> iced::Result {
    let available = mica::prepare();
    iced::application(
        move || (App { mica: available }, mica::set(available, theme(Mode::Light, &Accent::default()))),
        update,
        view,
    )
    .theme(app_theme)
    .transparent(available)
    .style(mica::style)
    .run()
}
```

| Function | Purpose |
|---|---|
| `prepare()` | check and select Vulkan; `true` if Mica is possible |
| `is_available()` | whether `prepare` succeeded |
| `set(on, theme)` | switch on or off, also styles the title bar |
| `is_on()` | whether Mica is on right now |
| `style` | the application style, transparent with Mica |

While the window is inactive, Windows itself shows a solid surface. If the background stays black on some machine, the
graphics card does not composite through under Vulkan. So always offer a switch, and do not prepare Mica when it is off and
meant to stay off.

## Integration with Windows

| Function in `system` | Result |
|---|---|
| `mode()` | the app mode set in Windows |
| `accent()` | the accent color set in Windows, with all shades |
| `mode_changes()` | a subscription reporting changes between light and dark |
| `style_window(theme)` | colors the title bar of the oldest window |
| `style_window_with_id(id, &theme)` | the same for a particular window |
| `animations()` | whether Windows wants animations |

On other systems these functions return default values and do nothing else.

## Limits and troubleshooting

* **No screen reader support.** iced 0.14 passes nothing on to Narrator or NVDA.
* **The drop-down list does not open by keyboard.** The arrow keys choose directly.
* **Icons are missing (empty boxes).** "Segoe Fluent Icons" exists from Windows 11 on.
* **Colors look wrong.** `web-colors` has to be active; the crate enables it itself.
* **Black background with Mica.** See [Mica](#mica).
* **No transition visible.** "Animation effects" are switched off in Windows.
* **See everything:** `cargo run --example gallery`. The gallery knows `--dark`, `--light`, `--accent=#107C10`,
  `--page=input`, `--compact`, `--no-mica`.
