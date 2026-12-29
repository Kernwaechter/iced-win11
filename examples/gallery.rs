//! All widgets in one small app: `cargo run --example gallery`
//!
//! To try things out: `-- --dark`, `-- --light`, `-- --accent=#107C10`, `-- --page=icons` (home, input, messages, icons,
//! settings), `-- --no-mica`, `-- --mica-off` (prepared but switched off).
#![cfg_attr(windows, windows_subsystem = "windows")]

use iced::widget::{column, container, row, space};
use iced::{Color, Element, Fill, Size, Subscription, Task, Theme, color};
use iced_win11::keyboard::{self, Action};
use iced_win11::widgets::{self as w, Severity};
use iced_win11::{Accent, FONT, Icon, Mode, Navigation, mica, style, system, theme, typography};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Input,
    Messages,
    Icons,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appearance {
    System,
    Light,
    Dark,
}

impl std::fmt::Display for Appearance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Appearance::System => "Use system setting",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        })
    }
}

#[derive(Debug, Clone)]
enum Message {
    Go(Page),
    ToggleSidebar,
    Name(String),
    Search(String),
    Checkbox(bool),
    Switch(bool),
    Radio(u8),
    Slider(f32),
    Appearance(Appearance),
    Accent(Option<Color>),
    System(Mode),
    Expander,
    CloseInfo,
    Dialog(bool),
    Key(Action),
    Mica(bool),
}

struct Gallery {
    page: Page,
    compact: bool,
    name: String,
    search: String,
    checkbox: bool,
    switch: bool,
    radio: u8,
    slider: f32,
    appearance: Appearance,
    system: Mode,
    accent: Option<Color>,
    expanded: bool,
    info: bool,
    dialog: bool,
    mica: bool,
}

impl Gallery {
    fn new() -> (Self, Task<Message>) {
        let has = |a: &str| std::env::args().any(|x| x == a);
        let page = match std::env::args().find_map(|a| a.strip_prefix("--page=").map(String::from)).as_deref() {
            Some("input") => Page::Input,
            Some("messages") => Page::Messages,
            Some("icons") => Page::Icons,
            Some("settings") => Page::Settings,
            _ => Page::Home,
        };
        let app = Self {
            page,
            compact: has("--compact"),
            name: String::new(),
            search: String::new(),
            checkbox: true,
            switch: true,
            radio: 1,
            slider: 40.0,
            appearance: if has("--dark") {
                Appearance::Dark
            } else if has("--light") {
                Appearance::Light
            } else {
                Appearance::System
            },
            system: system::mode(),
            accent: std::env::args().find_map(|a| a.strip_prefix("--accent=")?.parse().ok()),
            expanded: true,
            info: true,
            dialog: has("--dialog"),
            mica: mica::is_available() && !has("--mica-off"),
        };
        // For screenshots: `--focus=3` presses Tab three times
        let steps = std::env::args().find_map(|a| a.strip_prefix("--focus=")?.parse().ok()).unwrap_or(0);
        let task = (0..steps).fold(mica::set(app.mica, app.theme()), |t: Task<Message>, _| {
            t.chain(keyboard::navigate(Action::Next))
        });
        (app, task)
    }

    fn theme(&self) -> Theme {
        let mode = match self.appearance {
            Appearance::System => self.system,
            Appearance::Light => Mode::Light,
            Appearance::Dark => Mode::Dark,
        };
        theme(mode, &self.accent.map_or_else(system::accent, Accent::from_color))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::ToggleSidebar => self.compact = !self.compact,
            Message::Name(s) => self.name = s,
            Message::Search(s) => self.search = s,
            Message::Checkbox(on) => self.checkbox = on,
            Message::Switch(on) => self.switch = on,
            Message::Radio(v) => self.radio = v,
            Message::Slider(v) => self.slider = v,
            Message::Expander => self.expanded = !self.expanded,
            Message::CloseInfo => self.info = false,
            Message::Dialog(open) => {
                self.dialog = open;
                if open {
                    return keyboard::navigate(Action::Next);
                }
            }
            Message::Key(Action::Cancel) => self.dialog = false,
            Message::Key(action) => return keyboard::navigate(action),
            Message::Accent(a) => self.accent = a,
            Message::Mica(on) => {
                self.mica = on;
                return mica::set(on, self.theme());
            }
            Message::Appearance(a) => {
                self.appearance = a;
                return system::style_window(self.theme());
            }
            Message::System(mode) => {
                self.system = mode;
                return system::style_window(self.theme());
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let content = match self.page {
            Page::Home => self.home(),
            Page::Input => self.input(),
            Page::Messages => self.messages(),
            Page::Icons => self.icons(),
            Page::Settings => self.settings(),
        };
        let app = Navigation::new(&self.page, Message::Go)
            .compact(self.compact, Message::ToggleSidebar)
            .item(Icon::HOME, "Home", Page::Home)
            .group("Widgets")
            .item(Icon::EDIT, "Input", Page::Input)
            .item(Icon::INFO, "Messages and dialogs", Page::Messages)
            .item(Icon::STAR, "Icons", Page::Icons)
            .footer_item(Icon::SETTINGS, "Settings", Page::Settings)
            .content(content);
        w::dialog(
            app,
            self.dialog,
            "Delete file?",
            typography::body("The file will be moved to the Recycle Bin. You can restore it from there."),
            vec![
                w::dialog_button("Delete", Message::Dialog(false)).style(style::accent_button),
                w::dialog_button("Cancel", Message::Dialog(false)),
            ],
        )
    }

    fn home(&self) -> Element<'_, Message> {
        let tile = |i: Icon, title, text| {
            w::card(
                column![
                    i.size(24.0).style(style::text_accent),
                    typography::body_strong(title),
                    typography::caption(text).style(style::text_secondary)
                ]
                .spacing(8),
            )
        };
        w::page(
            "Home",
            column![
                typography::body("An overview of the widgets in iced-win11.").style(style::text_secondary),
                row![
                    tile(Icon::COLOR, "Colors", "Light, dark and the accent color from Windows"),
                    tile(Icon::STAR, "Icons", "Segoe Fluent Icons, straight from the system"),
                    tile(Icon::MENU, "Layout", "Sidebar, cards and settings rows"),
                ]
                .spacing(12),
                w::section("Type ramp"),
                w::card(
                    column![
                        typography::title_large("Title Large"),
                        typography::title("Title"),
                        typography::subtitle("Subtitle"),
                        typography::body_strong("Body Strong"),
                        typography::body("Body: The quick brown fox jumps over the lazy dog."),
                        typography::caption("Caption"),
                    ]
                    .spacing(4)
                ),
            ]
            .spacing(12),
        )
    }

    fn input(&self) -> Element<'_, Message> {
        let go = Message::Go(Page::Input);
        w::page(
            "Input",
            column![
                w::section("Buttons"),
                w::card(
                    row![
                        w::accent_button("Accent").on_press(go.clone()),
                        w::button("Standard").on_press(go.clone()),
                        w::button_with_icon(Icon::SAVE, "Save").on_press(go.clone()),
                        w::button("Delete").style(style::danger_button).on_press(go.clone()),
                        w::button("Link").style(style::link_button).on_press(go.clone()),
                        w::button("Disabled"),
                        w::accent_button("Disabled"),
                        w::icon_button(Icon::REFRESH, "Refresh", Some(go)),
                    ]
                    .spacing(8)
                ),
                w::section("Text"),
                w::card(
                    column![
                        w::text_field("Enter a name", &self.name).on_input(Message::Name),
                        w::search_field("Search", &self.search).on_input(Message::Search),
                        w::text_field("Disabled", ""),
                    ]
                    .spacing(12)
                ),
                w::section("Selection"),
                w::card(row![
                    column![
                        w::checkbox("Notify me", self.checkbox).on_toggle(Message::Checkbox),
                        w::checkbox("Unchecked", false).on_toggle(Message::Checkbox),
                        w::checkbox("Disabled", true),
                    ]
                    .spacing(12)
                    .width(Fill),
                    column![
                        w::radio("Daily", 1, Some(self.radio), Message::Radio),
                        w::radio("Weekly", 2, Some(self.radio), Message::Radio),
                        w::radio("Never", 3, Some(self.radio), Message::Radio),
                    ]
                    .spacing(12)
                    .width(Fill),
                    column![
                        w::toggle_switch(self.switch)
                            .label(if self.switch { "On" } else { "Off" })
                            .on_toggle(Message::Switch),
                        w::toggle_switch(false).label("Off").on_toggle(Message::Switch),
                        w::toggle_switch(true).label("Disabled"),
                    ]
                    .spacing(12)
                    .width(Fill),
                ]),
                w::section("Slider and progress"),
                w::card(column![w::slider(0.0..=100.0, self.slider, Message::Slider), w::progress_bar(self.slider / 100.0)].spacing(16)),
            ]
            .spacing(4),
        )
    }

    fn messages(&self) -> Element<'_, Message> {
        let mut c = column![].spacing(8);
        if self.info {
            c = c.push(w::info_bar(Severity::Info, "New", "This message can be closed.", Some(Message::CloseInfo)));
        }
        w::page(
            "Messages and dialogs",
            c.push(w::info_bar(Severity::Success, "Saved", "All changes have been saved.", None))
                .push(w::info_bar(Severity::Warning, "Low disk space", "Drive C: has 4 GB left.", None))
                .push(w::info_bar(Severity::Error, "No connection", "The server is not responding.", None))
                .push(w::section("Dialog"))
                .push(w::card(w::button("Open dialog").on_press(Message::Dialog(true)))),
        )
    }

    fn icons(&self) -> Element<'_, Message> {
        let tile = |(name, i): &(&'static str, Icon)| {
            container(
                column![i.size(24.0), typography::caption(*name).style(style::text_secondary)]
                    .spacing(10)
                    .align_x(iced::Center),
            )
            .padding([14, 4])
            .center_x(150)
            .style(style::card)
        };
        w::page(
            "Icons",
            iced::widget::Row::with_children(Icon::ALL.iter().map(|i| tile(i).into())).spacing(8).wrap(),
        )
    }

    fn settings(&self) -> Element<'_, Message> {
        let swatch = |c: Color| {
            let button = iced::widget::button(space())
                .width(32)
                .height(32)
                .on_press(Message::Accent(Some(c)))
                .style(move |_: &Theme, _| iced::widget::button::Style {
                    background: Some(c.into()),
                    border: iced::border::rounded(4),
                    ..Default::default()
                });
            keyboard::focusable(button, Some(Message::Accent(Some(c))))
        };
        w::page(
            "Settings",
            column![
                w::section("Appearance"),
                w::setting(
                    Icon::COLOR,
                    "App theme",
                    "Which theme to display",
                    w::pick_list(
                        [Appearance::System, Appearance::Light, Appearance::Dark],
                        Some(self.appearance),
                        Message::Appearance
                    )
                    .width(180),
                ),
                w::setting(
                    Icon::COLOR,
                    "Mica",
                    if mica::is_available() {
                        "The window background takes on the color of your wallpaper"
                    } else {
                        "Not available on this PC or in this session"
                    },
                    w::toggle_switch(self.mica).on_toggle_maybe(mica::is_available().then_some(Message::Mica)),
                ),
                w::expander(
                    Icon::EDIT,
                    "Accent color",
                    "Take it from Windows or pick your own",
                    self.expanded,
                    Message::Expander,
                    row![
                        w::button("From Windows").on_press(Message::Accent(None)),
                        swatch(color!(0xE81123)),
                        swatch(color!(0xCA5010)),
                        swatch(color!(0x107C10)),
                        swatch(color!(0x038387)),
                        swatch(color!(0x8764B8)),
                    ]
                    .spacing(8),
                ),
                w::section("Behavior"),
                w::setting(
                    Icon::HISTORY,
                    "Keep running in the background",
                    "The app stays in the notification area when closed",
                    w::toggle_switch(self.switch).on_toggle(Message::Switch)
                ),
                w::setting(
                    Icon::INFO,
                    "Version",
                    "",
                    typography::body(env!("CARGO_PKG_VERSION")).style(style::text_secondary)
                ),
            ]
            .spacing(4),
        )
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([system::mode_changes().map(Message::System), keyboard::listen().map(Message::Key)])
    }
}

fn main() -> iced::Result {
    // At the very beginning: checks whether Mica works and tells iced to use Vulkan for it
    let mica = !std::env::args().any(|a| a == "--no-mica") && mica::prepare();
    iced::application(Gallery::new, Gallery::update, Gallery::view)
        .title("iced-win11 Gallery")
        .theme(Gallery::theme)
        .subscription(Gallery::subscription)
        .default_font(FONT)
        .window_size(Size::new(1180.0, 800.0))
        .centered()
        .transparent(mica)
        .style(mica::style)
        .run()
}
