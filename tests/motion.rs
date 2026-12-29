//! Plays the transitions with given points in time

use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{Focusable, Operation};
use iced::time::{Duration, Instant};
use iced::window::{self, RedrawRequest};
use iced::{Element, Event, Font, Pixels, Rectangle, Renderer, Size, Theme, mouse};
use iced_runtime::user_interface::{Cache, State, UserInterface};
use iced_win11::widgets as w;
use iced_win11::{Icon, Navigation, system};

#[derive(Debug, Clone)]
struct M;

type Ui<'a> = UserInterface<'a, M, Theme, Renderer>;

fn renderer() -> Renderer {
    iced::futures::executor::block_on(<Renderer as Headless>::new(Font::DEFAULT, Pixels(14.0), None)).expect("renderer")
}

fn build<'a>(e: impl Into<Element<'a, M>>, cache: Cache, r: &mut Renderer) -> Ui<'a> {
    UserInterface::build(e.into(), Size::new(600.0, 400.0), cache, r)
}

/// One frame at time `t`. Returns whether the widget asks for the next one right away.
fn frame(ui: &mut Ui<'_>, r: &mut Renderer, t: Instant) -> bool {
    let e = Event::Window(window::Event::RedrawRequested(t));
    let (state, _) = ui.update(&[e], mouse::Cursor::Unavailable, r, &mut clipboard::Null, &mut Vec::new());
    matches!(
        state,
        State::Updated {
            redraw_request: RedrawRequest::NextFrame,
            ..
        }
    )
}

/// Position of the last focusable element
fn last_focusable(ui: &mut Ui<'_>, r: &Renderer) -> Rectangle {
    struct Read<'a>(&'a mut Rectangle);
    impl Operation<()> for Read<'_> {
        fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn Operation<()>)) {
            f(self);
        }
        fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn Focusable) {
            *self.0 = bounds;
        }
    }
    let mut found = Rectangle::default();
    ui.operate(r, &mut Read(&mut found));
    found
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn sidebar<'a>(compact: bool) -> Element<'a, M> {
    Navigation::new(&1u8, |_| M)
        .compact(compact, M)
        .item(Icon::HOME, "Home", 1)
        .content(w::button("Button").on_press(M))
}

#[test]
fn sidebar_glides() {
    let mut r = renderer();
    let start = Instant::now();
    let mut ui = build(sidebar(false), Cache::new(), &mut r);
    frame(&mut ui, &mut r, start);
    let wide = last_focusable(&mut ui, &r).x;

    for (compact, from) in [(true, 1000), (false, 2000)] {
        let cache = ui.into_cache();
        ui = build(sidebar(compact), cache, &mut r);
        let t0 = start + ms(from);
        frame(&mut ui, &mut r, t0);
        frame(&mut ui, &mut r, t0 + ms(60));
        let midway = last_focusable(&mut ui, &r).x;
        let more = frame(&mut ui, &mut r, t0 + ms(80));
        frame(&mut ui, &mut r, t0 + ms(400));
        let arrived = last_focusable(&mut ui, &r).x;
        let at_rest = !frame(&mut ui, &mut r, t0 + ms(500));

        let expected = if compact { wide - 232.0 } else { wide };
        assert!((arrived - expected).abs() < 0.5, "arrived at {arrived}, expected {expected}");
        assert!(at_rest, "nothing may be redrawn after the transition");
        if system::animations() {
            assert!(midway > wide - 232.0 + 1.0 && midway < wide - 1.0, "midway {midway}");
            assert!(more);
        } else {
            assert!((midway - expected).abs() < 0.5);
        }
    }
}

#[test]
fn toggle_switch_glides_and_comes_to_rest() {
    let mut r = renderer();
    let start = Instant::now();
    let switch = |on| -> Element<'_, M> { w::toggle_switch(on).on_toggle(|_| M).into() };
    let mut ui = build(switch(false), Cache::new(), &mut r);
    assert!(!frame(&mut ui, &mut r, start), "nothing moves when it appears");

    ui = build(switch(true), ui.into_cache(), &mut r);
    let t0 = start + ms(1000);
    assert_eq!(frame(&mut ui, &mut r, t0), system::animations());
    assert_eq!(frame(&mut ui, &mut r, t0 + ms(60)), system::animations());
    frame(&mut ui, &mut r, t0 + ms(400));
    assert!(!frame(&mut ui, &mut r, t0 + ms(500)));
}

fn expander<'a>(open: bool) -> Element<'a, M> {
    iced::widget::column![
        w::expander(Icon::INFO, "More", "", open, M, w::button("Inside").on_press(M)),
        w::button("Below").on_press(M)
    ]
    .into()
}

#[test]
fn expander_slides_open_and_closed() {
    let mut r = renderer();
    let start = Instant::now();
    let mut ui = build(expander(false), Cache::new(), &mut r);
    frame(&mut ui, &mut r, start);
    let closed = last_focusable(&mut ui, &r).y;
    let mut opened = closed;
    for (open, from) in [(true, 1000), (false, 2000)] {
        ui = build(expander(open), ui.into_cache(), &mut r);
        let t0 = start + ms(from);
        frame(&mut ui, &mut r, t0);
        frame(&mut ui, &mut r, t0 + ms(60));
        let midway = last_focusable(&mut ui, &r).y;
        frame(&mut ui, &mut r, t0 + ms(400));
        let arrived = last_focusable(&mut ui, &r).y;
        assert!(!frame(&mut ui, &mut r, t0 + ms(500)), "at rest after the transition");
        if open {
            opened = arrived;
            assert!(opened > closed + 40.0);
        } else {
            assert!((arrived - closed).abs() < 0.5);
        }
        if system::animations() {
            assert!(
                midway > closed + 1.0 && midway < opened.max(closed + 40.0) - 1.0,
                "midway {midway}, closed {closed}"
            );
        }
    }
}

fn page<'a>(title: &'a str) -> Element<'a, M> {
    w::page(title, w::button("Button").on_press(M))
}

#[test]
fn a_new_page_makes_an_entrance() {
    let mut r = renderer();
    let start = Instant::now();
    let mut ui = build(page("One"), Cache::new(), &mut r);
    assert!(!frame(&mut ui, &mut r, start), "the first page is there at once");
    ui = build(page("One"), ui.into_cache(), &mut r);
    assert!(!frame(&mut ui, &mut r, start + ms(100)), "the same page does not move");
    ui = build(page("Two"), ui.into_cache(), &mut r);
    let t0 = start + ms(1000);
    assert_eq!(frame(&mut ui, &mut r, t0), system::animations());
    frame(&mut ui, &mut r, t0 + ms(400));
    assert!(!frame(&mut ui, &mut r, t0 + ms(500)));
}

fn with_dialog<'a>(open: bool) -> Element<'a, M> {
    let view = w::page("Files", w::card(w::button("Delete …").on_press(M)));
    let buttons = vec![
        w::dialog_button("Delete", M).style(iced_win11::style::accent_button),
        w::dialog_button("Cancel", M),
    ];
    w::dialog(view, open, "Delete file?", iced_win11::typography::body("It goes to the Recycle Bin."), buttons)
}

#[test]
fn dialog_fades_in_and_out() {
    let mut r = renderer();
    let start = Instant::now();
    let mut ui = build(with_dialog(false), Cache::new(), &mut r);
    assert!(!frame(&mut ui, &mut r, start));
    for (open, from) in [(true, 1000), (false, 2000), (true, 3000)] {
        ui = build(with_dialog(open), ui.into_cache(), &mut r);
        let t0 = start + ms(from);
        assert_eq!(frame(&mut ui, &mut r, t0), system::animations());
        frame(&mut ui, &mut r, t0 + ms(400));
        assert!(!frame(&mut ui, &mut r, t0 + ms(500)));
    }
}

/// Intermediate frames for a look: `cargo test --test motion -- --ignored`; they land raw (RGBA, 600 × 400) in `target/tmp`
#[test]
#[ignore = "writes pictures; run on request only"]
fn intermediate_frames() {
    let mut r = renderer();
    let start = Instant::now();
    let theme = iced_win11::theme(iced_win11::Mode::Light, &iced_win11::Accent::default());
    let colors = iced_win11::Colors::of(&theme);
    let shot = |ui: &mut Ui<'_>, r: &mut Renderer, name: &str| {
        ui.draw(
            r,
            &theme,
            &iced::advanced::renderer::Style { text_color: colors.text },
            mouse::Cursor::Unavailable,
        );
        let bytes = r.screenshot(Size::new(600, 400), 1.0, colors.background);
        std::fs::write(format!("{}/{name}.rgba", env!("CARGO_TARGET_TMPDIR")), bytes).expect("write");
    };
    let mut ui = build(with_dialog(false), Cache::new(), &mut r);
    frame(&mut ui, &mut r, start);
    ui = build(with_dialog(true), ui.into_cache(), &mut r);
    let t0 = start + ms(1000);
    frame(&mut ui, &mut r, t0);
    for n in [15, 45, 100, 400] {
        frame(&mut ui, &mut r, t0 + ms(n));
        shot(&mut ui, &mut r, &format!("dialog-{n}"));
    }
    let mut ui = build(page("One"), Cache::new(), &mut r);
    frame(&mut ui, &mut r, start);
    ui = build(page("Second page"), ui.into_cache(), &mut r);
    frame(&mut ui, &mut r, t0);
    frame(&mut ui, &mut r, t0 + ms(60));
    shot(&mut ui, &mut r, "page-60");
    let mut ui = build(expander(false), Cache::new(), &mut r);
    frame(&mut ui, &mut r, start);
    ui = build(expander(true), ui.into_cache(), &mut r);
    frame(&mut ui, &mut r, t0);
    frame(&mut ui, &mut r, t0 + ms(50));
    shot(&mut ui, &mut r, "expander-50");
}
