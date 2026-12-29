//! Operates the widgets without a window: clicks and keys have to arrive as messages.

use iced::widget::column;
use iced::{Element, Settings};
use iced_test::{Simulator, simulator};
use iced_win11::widgets as w;
use iced_win11::{Accent, FONT, Icon, Mode, Navigation, theme, typography};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Home,
    Second,
    Footer,
}

#[derive(Debug, Clone, PartialEq)]
enum M {
    Go(Page),
    Toggle,
    Text(String),
    Pick(&'static str),
    Click,
    Yes,
}

fn sidebar<'a>(compact: bool, content: Element<'a, M>) -> Element<'a, M> {
    Navigation::new(&Page::Home, M::Go)
        .compact(compact, M::Toggle)
        .item(Icon::HOME, "Home", Page::Home)
        .group("Group")
        .item(Icon::FOLDER, "Second", Page::Second)
        .footer_item(Icon::SETTINGS, "Settings", Page::Footer)
        .content(content)
}

fn messages(e: Element<'_, M>, clicks: &[&str]) -> Vec<M> {
    let mut ui = simulator(e);
    for c in clicks {
        ui.click(*c).unwrap_or_else(|e| panic!("\"{c}\" not found: {e}"));
    }
    ui.into_messages().collect()
}

#[test]
fn sidebar_reports_the_chosen_page() {
    assert_eq!(
        messages(sidebar(false, typography::body("Content").into()), &["Second", "Settings"]),
        [M::Go(Page::Second), M::Go(Page::Footer)]
    );
}

#[test]
fn compact_sidebar_shows_only_icons() {
    let mut ui = simulator(sidebar(true, typography::body("Content").into()));
    assert!(ui.find("Second").is_err());
    let menu = Icon::MENU.0.to_string();
    ui.click(menu.as_str()).unwrap();
    let folder = Icon::FOLDER.0.to_string();
    ui.click(folder.as_str()).unwrap();
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), [M::Toggle, M::Go(Page::Second)]);
}

#[test]
fn dialog_locks_the_view_behind_it() {
    let view = || -> Element<'static, M> { column![w::button("Behind").on_press(M::Click)].into() };
    assert_eq!(messages(view(), &["Behind"]), [M::Click]);
    let with = w::dialog(view(), true, "Really?", typography::body("Text"), vec![w::dialog_button("Yes", M::Yes)]);
    assert_eq!(messages(with, &["Behind", "Yes"]), [M::Yes]);
}

#[test]
fn disabled_buttons_report_nothing() {
    assert!(messages(w::button("Off").into(), &["Off"]).is_empty());
}

#[test]
fn expander_shows_its_content_only_when_open() {
    let part = |open| w::expander(Icon::INFO, "Title", "", open, M::Click, typography::body("Inside"));
    assert!(simulator(part(false)).find("Inside").is_err());
    assert!(simulator(part(true)).find("Inside").is_ok());
    assert_eq!(messages(part(false), &["Title"]), [M::Click]);
}

fn fields<'a>() -> Element<'a, M> {
    let c = column![
        w::text_field("Name", "").id("field").on_input(M::Text),
        w::text_field("Another field", "").on_input(M::Text),
        w::pick_list(["One", "Two", "Three"], Some("Two"), M::Pick).width(200),
    ];
    iced::widget::container(c.spacing(12)).padding(24).into()
}

fn sized(e: Element<'_, M>) -> Simulator<'_, M> {
    Simulator::with_size(
        Settings {
            default_font: FONT,
            ..Settings::default()
        },
        (420.0, 280.0),
        e,
    )
}

/// Center of the pick list: 24 margin + two fields of 32 + two gaps of 12, plus half its height
const LIST: (f32, f32) = (100.0, 24.0 + 2.0 * 44.0 + 16.0);

#[test]
fn text_field_and_pick_list_work() {
    let mut ui = sized(fields());
    ui.click(iced_test::selector::id("field")).unwrap();
    ui.typewrite("a");
    ui.point_at(LIST);
    ui.simulate(iced_test::simulator::click());
    // The third entry of the open list. The list only remembers an entry once the mouse moves.
    let third = iced::Point::new(LIST.0, LIST.1 + 16.0 + 75.0);
    ui.point_at(third);
    ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: third })]);
    ui.simulate(iced_test::simulator::click());
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), [M::Text("a".into()), M::Pick("Three")]);
}

/// Writes pictures of the typing focus and the open list to `target/tmp` for a look:
/// `cargo test --test interaction -- --ignored`
#[test]
#[ignore = "writes pictures; run on request only"]
fn pictures() {
    for (name, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let mut ui = sized(fields());
        ui.click(iced_test::selector::id("field")).unwrap();
        let theme = theme(mode, &Accent::default());
        let folder = env!("CARGO_TARGET_TMPDIR");
        ui.snapshot(&theme).unwrap().matches_image(format!("{folder}/focus-{name}")).unwrap();
        ui.point_at(LIST);
        ui.simulate(iced_test::simulator::click());
        ui.point_at((LIST.0, LIST.1 + 16.0 + 48.0));
        ui.snapshot(&theme).unwrap().matches_image(format!("{folder}/list-{name}")).unwrap();
    }
}
