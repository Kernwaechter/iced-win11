//! Use without a mouse: Tab and Shift+Tab move, space and Enter activate, a frame shows where you are.
//!
//! The widgets from [`crate::widgets`] and the sidebar do this by themselves. The application only has to pass the keys on:
//!
//! ```
//! use iced::{Subscription, Task};
//! use iced_win11::keyboard::{self, Action};
//!
//! #[derive(Clone)]
//! enum Message { Key(Action) }
//!
//! fn subscription() -> Subscription<Message> {
//!     keyboard::listen().map(Message::Key)
//! }
//!
//! fn update(dialog_open: &mut bool, message: Message) -> Task<Message> {
//!     match message {
//!         Message::Key(Action::Cancel) => *dialog_open = false,
//!         Message::Key(action) => return keyboard::navigate(action),
//!     }
//!     Task::none()
//! }
//! ```

use crate::colors::Colors;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::{Focusable, Operation, Outcome, Scrollable, TextInput, scrollable};
use iced::advanced::widget::{Id, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, overlay, renderer};
use iced::keyboard::{Key, key::Named};
use iced::{Border, Color, Element, Event, Length, Rectangle, Renderer, Size, Subscription, Task, Theme, Vector, mouse, touch};
use std::any::Any;

/// A key press that belongs to operating the user interface
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Tab: to the next element
    Next,
    /// Shift+Tab: to the previous element
    Previous,
    /// Escape: close a dialog or menu. What that means is up to the application.
    Cancel,
}

/// Reports Tab, Shift+Tab and Escape
pub fn listen() -> Subscription<Action> {
    iced::keyboard::listen().filter_map(|e| match e {
        iced::keyboard::Event::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        } if !modifiers.control() && !modifiers.alt() => Some(if modifiers.shift() { Action::Previous } else { Action::Next }),
        iced::keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        } => Some(Action::Cancel),
        _ => None,
    })
}

/// Moves the focus forward or back and scrolls the element into view. [`Action::Cancel`] does nothing here.
pub fn navigate<M: Send + 'static>(action: Action) -> Task<M> {
    let step: Task<M> = match action {
        Action::Next => iced::widget::operation::focus_next(),
        Action::Previous => iced::widget::operation::focus_previous(),
        Action::Cancel => return Task::none(),
    };
    step.chain(iced::advanced::widget::operate(scroll_to_focus()).discard())
}

/// Scrolls the focused element into view
pub fn scroll_to_focus() -> impl Operation<()> {
    Find {
        areas: Vec::new(),
        next: None,
        counted: 0,
        target: None,
    }
}

/// A scrollable area that is currently being searched
#[derive(Clone, Copy)]
struct Area {
    index: usize,
    viewport: Rectangle,
    content: Rectangle,
    offset: Vector,
}

struct Find {
    areas: Vec<Area>,
    next: Option<Area>,
    counted: usize,
    target: Option<(Area, f32)>,
}

impl Operation<()> for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
        // iced reports the scrollable area first and then descends into its content
        let entered = self.next.take();
        if let Some(a) = entered {
            self.areas.push(a);
        }
        operate(self);
        if entered.is_some() {
            self.areas.pop();
        }
    }

    fn scrollable(&mut self, _id: Option<&Id>, viewport: Rectangle, content: Rectangle, offset: Vector, _state: &mut dyn Scrollable) {
        self.next = Some(Area {
            index: self.counted,
            viewport,
            content,
            offset,
        });
        self.counted += 1;
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if let (true, Some(a)) = (state.is_focused(), self.areas.last()) {
            const ROOM: f32 = 8.0;
            let top = a.viewport.y + a.offset.y;
            let bottom = top + a.viewport.height;
            let distance = if bounds.y - ROOM < top {
                bounds.y - ROOM - top
            } else if bounds.y + bounds.height + ROOM > bottom {
                bounds.y + bounds.height + ROOM - bottom
            } else {
                0.0
            };
            if distance != 0.0 {
                self.target = Some((*a, distance));
            }
        }
    }

    fn finish(&self) -> Outcome<()> {
        match self.target {
            Some((area, distance)) => Outcome::Chain(Box::new(Scroll { counted: 0, area, distance })),
            None => Outcome::None,
        }
    }
}

struct Scroll {
    counted: usize,
    area: Area,
    distance: f32,
}

impl Operation<()> for Scroll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
        operate(self);
    }

    fn scrollable(&mut self, _id: Option<&Id>, _viewport: Rectangle, _content: Rectangle, _offset: Vector, state: &mut dyn Scrollable) {
        if self.counted == self.area.index {
            state.scroll_by(scrollable::AbsoluteOffset { x: 0.0, y: self.distance }, self.area.viewport, self.area.content);
        }
        self.counted += 1;
    }
}

// ---- The focusable element ----------------------------------------------------------------------

type Activation<'a, M> = Box<dyn Fn(&Key, bool) -> Option<M> + 'a>;

/// Makes any element usable by keyboard. `activate` says for a key (and whether it is merely repeating) what to report; without
/// `activate` the element is disabled and gets skipped.
pub(crate) struct Focus<'a, M> {
    content: Element<'a, M>,
    activate: Option<Activation<'a, M>>,
}

impl<'a, M: 'a> Focus<'a, M> {
    pub(crate) fn wrap(content: impl Into<Element<'a, M>>, activate: Option<Activation<'a, M>>) -> Element<'a, M> {
        Element::new(Self {
            content: content.into(),
            activate,
        })
    }
}

/// Makes a button of your own (or anything similar) usable by keyboard. With `None` it is skipped.
///
/// The widgets of this crate do not need this, they can do it already.
pub fn focusable<'a, M: Clone + 'a>(content: impl Into<Element<'a, M>>, message: Option<M>) -> Element<'a, M> {
    Focus::wrap(content, message.map(press))
}

/// Enter or space, once per key press
pub(crate) fn press<'a, M: Clone + 'a>(message: M) -> Activation<'a, M> {
    Box::new(move |key, repeated| (!repeated && (is_space(key) || *key == Key::Named(Named::Enter))).then(|| message.clone()))
}

pub(crate) fn is_space(key: &Key) -> bool {
    match key {
        Key::Named(Named::Space) => true,
        Key::Character(c) => c == " ",
        _ => false,
    }
}

#[derive(Default)]
struct State {
    focused: bool,
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }
    fn focus(&mut self) {
        self.focused = true;
    }
    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl<M> Widget<M, Theme, Renderer> for Focus<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let state = tree.state.downcast_mut::<State>();
        if self.activate.is_some() {
            operation.focusable(None, layout.bounds(), state);
        } else {
            state.focused = false;
        }
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        self.content
            .as_widget_mut()
            .update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
        let state = tree.state.downcast_mut::<State>();
        match event {
            // Whoever reaches for the mouse needs no frame any more
            Event::Mouse(mouse::Event::ButtonPressed(_)) | Event::Touch(touch::Event::FingerPressed { .. }) if state.focused => {
                state.focused = false;
                shell.request_redraw();
            }
            Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, repeat, .. }) if state.focused && !shell.is_event_captured() => {
                if modifiers.control() || modifiers.alt() || modifiers.logo() {
                    return;
                }
                if let Some(m) = self.activate.as_ref().and_then(|a| a(key, *repeat)) {
                    shell.publish(m);
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
        if tree.state.downcast_ref::<State>().focused {
            // As in Windows: a strong frame just outside, in the text color
            let color = if Colors::of(theme).dark {
                Color::WHITE
            } else {
                Color::BLACK.scale_alpha(0.9)
            };
            let bounds = layout.bounds().expand(4.0);
            renderer.with_layer(*viewport, |r| {
                r.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: Border {
                            color,
                            width: 2.0,
                            radius: 6.0.into(),
                        },
                        ..renderer::Quad::default()
                    },
                    Color::TRANSPARENT,
                );
            });
        }
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

// ---- The locked background ----------------------------------------------------------------------

/// Passes everything through except the focus
pub(crate) struct WithoutFocus<'a>(pub(crate) &'a mut dyn Operation);

impl Operation for WithoutFocus<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        self.0.traverse(&mut |o| operate(&mut WithoutFocus(o)));
    }
    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }
    fn scrollable(&mut self, id: Option<&Id>, bounds: Rectangle, content: Rectangle, offset: Vector, state: &mut dyn Scrollable) {
        self.0.scrollable(id, bounds, content, offset, state);
    }
    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        state.unfocus();
    }
    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.0.text_input(id, bounds, state);
    }
    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }
    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        self.0.custom(id, bounds, state);
    }
}
