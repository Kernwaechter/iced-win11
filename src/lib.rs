//! The Windows 11 look (Fluent) for iced 0.14.
//!
//! The crate works with the regular [`iced::Theme`]: [`theme`] returns a matching theme, the functions in [`style`] give iced's
//! widgets the appearance of WinUI, and [`widgets`] and [`Navigation`] put them together into the typical Windows layout.
//!
//! All features are explained with examples in the [`handbook`]. Further modules: [`keyboard`] (use without a
//! mouse), [`mica`] (translucent backdrop), [`system`] (settings taken from Windows) and [`typography`].
//!
//! ```no_run
//! use iced::{Element, Task};
//! use iced_win11::{Icon, Navigation, system, theme, widgets};
//!
//! #[derive(Clone, PartialEq)]
//! enum Page { Home, Settings }
//! #[derive(Clone)]
//! enum Message { Go(Page), ToggleSidebar }
//! struct App { page: Page, compact: bool }
//!
//! fn update(app: &mut App, message: Message) {
//!     match message {
//!         Message::Go(page) => app.page = page,
//!         Message::ToggleSidebar => app.compact = !app.compact,
//!     }
//! }
//!
//! fn view(app: &App) -> Element<'_, Message> {
//!     Navigation::new(&app.page, Message::Go)
//!         .item(Icon::HOME, "Home", Page::Home)
//!         .footer_item(Icon::SETTINGS, "Settings", Page::Settings)
//!         .compact(app.compact, Message::ToggleSidebar)
//!         .content(widgets::page("Home", widgets::button("Hello")))
//! }
//!
//! fn main() -> iced::Result {
//!     iced::application(
//!         || (App { page: Page::Home, compact: false }, system::style_window(theme(system::mode(), &system::accent()))),
//!         update,
//!         view,
//!     )
//!     .theme(|_: &App| theme(system::mode(), &system::accent()))
//!     .default_font(iced_win11::FONT)
//!     .run()
//! }
//! ```

mod colors;
mod icon;
pub mod keyboard;
pub mod mica;
mod motion;
mod navigation;
pub mod style;
pub mod system;
pub mod typography;
pub mod widgets;

// Only for the documentation and for testing its examples
#[cfg(any(doc, doctest))]
#[doc = include_str!("../docs/handbook.md")]
pub mod handbook {}

pub use colors::{Accent, Colors, Mode, theme};
pub use icon::Icon;
pub use navigation::Navigation;
pub use typography::FONT;
