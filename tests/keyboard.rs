//! Operates the widgets by keyboard only: Tab moves, keys activate.

use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{Operation, Outcome, Scrollable, focusable};
use iced::keyboard::{self, Key, Location, Modifiers, key};
use iced::widget::column;
use iced::{Element, Event, Font, Pixels, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_runtime::user_interface::{Cache, UserInterface};
use iced_win11::widgets as w;
use iced_win11::{Icon, Navigation, typography};

#[derive(Debug, Clone, PartialEq)]
enum M {
    A,
    B,
    C,
    Check(bool),
    Switch(bool),
    Radio(u8),
    Slider(f32),
    Pick(&'static str),
    Go(u8),
}

struct Ui<'a> {
    ui: UserInterface<'a, M, Theme, Renderer>,
    renderer: Renderer,
}

impl<'a> Ui<'a> {
    fn new(e: impl Into<Element<'a, M>>) -> Self {
        let mut renderer = iced::futures::executor::block_on(<Renderer as Headless>::new(Font::DEFAULT, Pixels(14.0), None)).expect("renderer");
        let ui = UserInterface::build(e.into(), Size::new(600.0, 400.0), Cache::new(), &mut renderer);
        Self { ui, renderer }
    }

    fn operate(&mut self, op: impl Operation<()> + 'static) {
        let mut op: Box<dyn Operation<()>> = Box::new(op);
        loop {
            self.ui.operate(&self.renderer, op.as_mut());
            match op.finish() {
                Outcome::Chain(next) => op = next,
                _ => break,
            }
        }
    }

    fn tab(&mut self) {
        self.operate(focusable::focus_next());
        self.operate(iced_win11::keyboard::scroll_to_focus());
    }

    fn back_tab(&mut self) {
        self.operate(focusable::focus_previous());
    }

    fn event(&mut self, e: Event) -> Vec<M> {
        let mut messages = Vec::new();
        let _ = self
            .ui
            .update(&[e], mouse::Cursor::Unavailable, &mut self.renderer, &mut clipboard::Null, &mut messages);
        messages
    }

    fn key_with(&mut self, k: Key, repeat: bool) -> Vec<M> {
        self.event(Event::Keyboard(keyboard::Event::KeyPressed {
            key: k.clone(),
            modified_key: k,
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::default(),
            text: None,
            repeat,
        }))
    }

    fn key(&mut self, n: key::Named) -> Vec<M> {
        self.key_with(Key::Named(n), false)
    }

    /// How far the first scrollable area has been scrolled
    fn scrolled(&mut self) -> f32 {
        struct Read<'b>(&'b mut f32);
        impl Operation<()> for Read<'_> {
            fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn Operation<()>)) {
                f(self);
            }
            fn scrollable(&mut self, _: Option<&Id>, _: Rectangle, _: Rectangle, v: Vector, _: &mut dyn Scrollable) {
                *self.0 = v.y;
            }
        }
        let mut y = 0.0;
        self.ui.operate(&self.renderer, &mut Read(&mut y));
        y
    }
}

use key::Named::{ArrowDown, ArrowRight, End, Enter, Home, Space};

fn buttons<'a>() -> Element<'a, M> {
    column![w::button("A").on_press(M::A), w::button("Disabled"), w::button("B").on_press(M::B)].into()
}

#[test]
fn tab_moves_and_skips_disabled_elements() {
    let mut ui = Ui::new(buttons());
    assert!(ui.key(Enter).is_empty(), "nothing may happen without focus");
    ui.tab();
    assert_eq!(ui.key(Enter), [M::A]);
    ui.tab();
    assert_eq!(ui.key(Space), [M::B]);
    ui.back_tab();
    assert_eq!(ui.key(Enter), [M::A]);
}

#[test]
fn held_key_and_mouse_click() {
    let mut ui = Ui::new(buttons());
    ui.tab();
    assert!(ui.key_with(Key::Named(Enter), true).is_empty(), "a repeat does not activate again");
    ui.event(Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)));
    assert!(ui.key(Enter).is_empty(), "after a mouse click the focus is gone");
}

#[test]
fn checkbox_switch_and_radio() {
    let mut ui = Ui::new(column![
        w::checkbox("Check", true).on_toggle(M::Check),
        w::toggle_switch(false).on_toggle(M::Switch),
        w::radio("Two", 2u8, Some(1u8), M::Radio),
    ]);
    ui.tab();
    assert!(ui.key(Enter).is_empty(), "a checkbox only listens to the space bar");
    assert_eq!(ui.key(Space), [M::Check(false)]);
    ui.tab();
    assert_eq!(ui.key(Space), [M::Switch(true)]);
    ui.tab();
    assert_eq!(ui.key(Space), [M::Radio(2)]);
}

#[test]
fn slider_and_pick_list_with_arrow_keys() {
    let mut ui = Ui::new(column![
        w::slider(0.0f32..=100.0, 40.0, M::Slider).step(5.0f32),
        w::pick_list(["One", "Two", "Three"], Some("Two"), M::Pick)
    ]);
    ui.tab();
    assert_eq!(ui.key(ArrowRight), [M::Slider(45.0)]);
    assert_eq!(ui.key(End), [M::Slider(100.0)]);
    ui.tab();
    assert_eq!(ui.key(ArrowDown), [M::Pick("Three")]);
    assert_eq!(ui.key(Home), [M::Pick("One")]);
}

#[test]
fn sidebar_can_be_reached() {
    let nav = Navigation::new(&1u8, M::Go)
        .item(Icon::HOME, "Home", 1)
        .item(Icon::FOLDER, "Second", 2)
        .content(typography::body("Content"));
    let mut ui = Ui::new(nav);
    ui.tab();
    ui.tab();
    assert_eq!(ui.key(Enter), [M::Go(2)]);
}

#[test]
fn dialog_keeps_the_focus() {
    let with = w::dialog(buttons(), true, "Really?", typography::body("Text"), vec![w::dialog_button("Yes", M::C)]);
    let mut ui = Ui::new(with);
    for _ in 0..4 {
        ui.tab();
        let reported = ui.key(Enter);
        assert!(
            reported.is_empty() || reported == [M::C],
            "a button behind the dialog was activated: {reported:?}"
        );
    }
    ui.tab();
    let mut all = ui.key(Enter);
    if all.is_empty() {
        ui.tab();
        all = ui.key(Enter);
    }
    assert_eq!(all, [M::C]);
}

#[test]
fn tab_scrolls_the_element_into_view() {
    let list = iced::widget::Column::with_children((0..40).map(|i| w::button(format!("No. {i}")).on_press(M::A).into()));
    let mut ui = Ui::new(w::scroll_area(list));
    ui.tab();
    assert_eq!(ui.scrolled(), 0.0);
    for _ in 0..30 {
        ui.tab();
    }
    assert!(ui.scrolled() > 500.0, "only scrolled {}", ui.scrolled());
}

#[test]
fn custom_elements_can_be_made_focusable() {
    let mut ui = Ui::new(iced_win11::keyboard::focusable(typography::body("Tile"), Some(M::A)));
    ui.tab();
    assert_eq!(ui.key(Enter), [M::A]);
}

#[test]
fn tab_leaves_a_text_field_too() {
    let mut ui = Ui::new(column![w::text_field("Name", "").on_input(|_| M::B), w::button("A").on_press(M::A)]);
    ui.tab();
    assert_eq!(
        ui.key_with(Key::Character("x".into()), false),
        [],
        "without text in the event the field writes nothing"
    );
    ui.tab();
    assert_eq!(ui.key(Enter), [M::A]);
}
