//! The same small app once with plain iced and once with iced-win11:
//! `cargo run --example compare -- --iced` and `cargo run --example compare`
#![cfg_attr(windows, windows_subsystem = "windows")]

use iced::widget::{button, checkbox, column, container, pick_list, row, slider, text, text_input, toggler};
use iced::{Element, Fill, Font, Size, Task, Theme};
use iced_win11::{FONT, Mode, style, system, theme, typography, widgets as w};

const TARGETS: [&str; 2] = ["Documents", "Network drive"];

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Target(&'static str),
    Daily(bool),
    Notify(bool),
    Count(f32),
    Nothing,
}

struct App {
    plain: bool,
    name: String,
    target: &'static str,
    daily: bool,
    notify: bool,
    count: f32,
}

fn plain() -> bool {
    std::env::args().any(|a| a == "--iced")
}

fn new() -> (App, Task<Message>) {
    let app = App {
        plain: plain(),
        name: "Photos 2026".into(),
        target: TARGETS[0],
        daily: true,
        notify: true,
        count: 40.0,
    };
    let task = if app.plain { Task::none() } else { system::style_window(app_theme(&app)) };
    (app, task)
}

fn app_theme(app: &App) -> Theme {
    if app.plain { Theme::Light } else { theme(Mode::Light, &system::accent()) }
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Name(s) => app.name = s,
        Message::Target(t) => app.target = t,
        Message::Daily(on) => app.daily = on,
        Message::Notify(on) => app.notify = on,
        Message::Count(c) => app.count = c,
        Message::Nothing => {}
    }
}

fn view(a: &App) -> Element<'_, Message> {
    let content: Element<'_, Message> = if a.plain {
        column![
            text("New backup").size(28),
            text_input("Name", &a.name).on_input(Message::Name),
            pick_list(TARGETS, Some(a.target), Message::Target).width(Fill),
            checkbox(a.daily).label("Run daily").on_toggle(Message::Daily),
            toggler(a.notify).label("Notify me").on_toggle(Message::Notify),
            slider(0.0..=100.0, a.count, Message::Count),
            row![
                button("Create").on_press(Message::Nothing),
                button("Cancel").style(button::secondary).on_press(Message::Nothing)
            ]
            .spacing(8),
        ]
        .spacing(18)
        .into()
    } else {
        column![
            typography::title("New backup"),
            w::text_field("Name", &a.name).on_input(Message::Name),
            w::pick_list(TARGETS, Some(a.target), Message::Target).width(Fill),
            w::checkbox("Run daily", a.daily).on_toggle(Message::Daily),
            w::toggle_switch(a.notify).label("Notify me").on_toggle(Message::Notify),
            w::slider(0.0..=100.0, a.count, Message::Count),
            row![
                w::accent_button("Create").on_press(Message::Nothing),
                w::button("Cancel").on_press(Message::Nothing)
            ]
            .spacing(8),
        ]
        .spacing(18)
        .into()
    };
    let surface = container(content).padding(24).width(Fill).height(Fill);
    if a.plain { surface.into() } else { surface.style(style::background).into() }
}

fn main() -> iced::Result {
    iced::application(new, update, view)
        .title("Backup")
        .theme(app_theme)
        .default_font(if plain() { Font::DEFAULT } else { FONT })
        .window_size(Size::new(420.0, 400.0))
        .run()
}
