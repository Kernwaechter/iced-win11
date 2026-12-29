# iced-win11

The Windows 11 look (Fluent, like WinUI 3) for **iced 0.14**: light and dark colors, the accent color from the Windows
settings, the Segoe fonts, Fluent icons and the classic layout with a sidebar.

```toml
[dependencies]
iced = "0.14"
iced-win11 = { path = "../iced-win11" }
```

Have a look: `cargo run --example gallery`

## Using it in an app

```rust
use iced_win11::{FONT, Icon, Navigation, style, system, theme, widgets as w};

iced::application(App::new, App::update, App::view)
    .theme(|app: &App| app.theme.clone())      // theme(system::mode(), &system::accent())
    .default_font(FONT)
    .run()
```

* Return `system::style_window(theme)` once from `new`, so that the title bar matches the app.
* `system::mode_changes()` reports when Windows switches between light and dark; rebuild the theme then and call
  `style_window` again.
* A brand color instead of the Windows accent: `theme(mode, &Accent::from_color(color!(0x107C10)))`.

The typical layout:

```rust
Navigation::new(&self.page, Message::Go)
    .compact(self.compact, Message::ToggleSidebar)
    .item(Icon::HOME, "Home", Page::Home)
    .group("Administration")
    .item(Icon::PEOPLE, "Users", Page::Users)
    .footer_item(Icon::SETTINGS, "Settings", Page::Settings)
    .content(w::page("Home", content))
```

The [handbook](docs/handbook.md) explains all features with examples; `cargo doc --open` shows it together with the API.

## Keyboard

Widgets and sidebar can be used without a mouse. The app only passes the keys on:

```rust
use iced_win11::keyboard::{self, Action};

// subscription
keyboard::listen().map(Message::Key)

// update
Message::Key(Action::Cancel) => self.dialog = false,
Message::Key(action) => return keyboard::navigate(action),
```

| Key | Effect |
|---|---|
| Tab, Shift+Tab | next or previous element; long pages scroll along |
| Enter, space | press a button |
| Space | checkbox, toggle switch, radio button |
| Arrows, Home, End | slider and drop-down list (page up/down on the slider too) |

When opening a dialog, `return keyboard::navigate(Action::Next);` puts the focus on the first button. Whatever lies behind
the dialog cannot be reached meanwhile. `keyboard::focusable(element, Some(message))` makes your own elements usable.

## Mica

The translucent window backdrop of Windows 11 (22H2 and later). It can be switched off:

```rust
use iced_win11::mica;

// at the very beginning of main, before iced starts
let available = mica::prepare();
iced::application(App::new, App::update, App::view)
    .transparent(available)
    .style(mica::style)

// at startup and when the user changes the setting (instead of system::style_window)
return mica::set(self.wants_mica, self.theme());
```

* `prepare` tells iced to use Vulkan (environment variable `WGPU_BACKEND`, also seen by programs the app starts). If Mica
  does not work, it returns `false` and everything stays as without Mica.
* If you never need Mica: `default-features = false` (on Linux plus `wayland` or `x11`), which drops the `wgpu` dependency.
* While the window is inactive, Windows itself shows a solid surface.

## Transitions

Toggle switches, the sidebar, expanders, page changes and dialogs move as they do in Windows 11. If "Animation effects" are
switched off there, everything changes at once.

`w::page` recognizes a new page by its title. The dialog always belongs into the view; `open` says whether it is visible:

```rust
w::dialog(view, self.dialog, "Delete file?", typography::body("It goes to the Recycle Bin."), vec![
    w::dialog_button("Cancel", Message::Close),
])
```

## What is inside

| Module | Contents |
|---|---|
| `widgets` | buttons, text and search field, checkbox, radio button, toggle switch, slider, drop-down list, progress bar, card, settings row, expander, info bar, dialog, page |
| `Navigation` | sidebar, wide or compact, with groups, footer, back button and room for a search field |
| `style` | the same styles on their own, for existing iced widgets: `button("OK").style(style::accent_button)` |
| `Icon` | common Fluent icons; any other one through its code: `Icon('\u{E99A}')` |
| `typography` | the type ramp of Windows 11 (`title`, `subtitle`, `body_strong`, `body`, `caption`) |
| `Colors` | all colors for your own widgets: `Colors::of(theme).card` |
| `system` | mode and accent color from Windows, color of the title bar |

## Limits

* **Mica only with Vulkan.** With DirectX 12 the window would stay black. Where Vulkan is missing, as in some virtual machines
  or remote sessions, you get the solid surface.
* **Fading in uses a trick.** iced cannot make a group translucent, so a surface in the color behind fades out instead. With
  Mica it does not match the background exactly on page changes.
* **No screen reader support.** iced 0.14 passes nothing on to Narrator or NVDA.
* **The drop-down list does not open by keyboard.** The arrow keys choose without opening it.
* **The fonts belong to Windows** and are not shipped. "Segoe Fluent Icons" exists from Windows 11 on; on Windows 10 and Linux
  the icons are missing.
* `web-colors` is enabled and then applies to the whole app, because the translucent Fluent colors are only right that way.

## Tests

`cargo test` checks colors, contrast and operation without a window. `cargo test --test interaction -- --ignored` writes
pictures to `target/tmp`.

## License

Copyright (c) 2026 JURZEL, Volker Dähn

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined
in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

This is an independent project, not affiliated with Microsoft or the iced project.
