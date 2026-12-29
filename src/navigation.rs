//! The sidebar (NavigationView): the classic layout of a Windows 11 app.

use crate::colors::Colors;
use crate::icon::Icon;
use crate::motion::Width;
use crate::style;
use crate::typography;
use crate::widgets::{Button, divider, scroll_area, with_tooltip};
use iced::widget::{Column, center_y, column, container, row, space, tooltip};
use iced::{Alignment, Border, Element, Fill, Padding, Theme};

/// Width of the expanded sidebar
const WIDE: f32 = 280.0;
/// Width of the compact sidebar
const NARROW: f32 = 48.0;

enum Part<'a, S> {
    Item(Icon, &'a str, S),
    Group(&'a str),
    Divider,
}

/// A sidebar with entries, plus the content area with its rounded corner
///
/// `S` is the type that names the pages of the application, usually an `enum` of its own.
pub struct Navigation<'a, S, M> {
    selected: &'a S,
    on_select: Box<dyn Fn(S) -> M + 'a>,
    top: Vec<Part<'a, S>>,
    bottom: Vec<Part<'a, S>>,
    compact: bool,
    on_toggle: Option<M>,
    back: Option<Option<M>>,
    header: Option<Element<'a, M>>,
}

impl<'a, S: PartialEq + Clone + 'a, M: Clone + 'a> Navigation<'a, S, M> {
    /// `selected` is the open page, `on_select` turns a clicked page into a message
    pub fn new(selected: &'a S, on_select: impl Fn(S) -> M + 'a) -> Self {
        Self {
            selected,
            on_select: Box::new(on_select),
            top: vec![],
            bottom: vec![],
            compact: false,
            on_toggle: None,
            back: None,
            header: None,
        }
    }

    /// Adds an entry
    pub fn item(mut self, icon: Icon, name: &'a str, page: S) -> Self {
        self.top.push(Part::Item(icon, name, page));
        self
    }

    /// Adds the heading of a group (a line in the compact sidebar)
    pub fn group(mut self, name: &'a str) -> Self {
        self.top.push(Part::Group(name));
        self
    }

    /// Adds a divider line
    pub fn divider(mut self) -> Self {
        self.top.push(Part::Divider);
        self
    }

    /// Adds an entry at the bottom, where the settings usually are
    pub fn footer_item(mut self, icon: Icon, name: &'a str, page: S) -> Self {
        self.bottom.push(Part::Item(icon, name, page));
        self
    }

    /// Shows the menu button. `compact` is the current state, `on_toggle` switches it.
    pub fn compact(mut self, compact: bool, on_toggle: M) -> Self {
        self.compact = compact;
        self.on_toggle = Some(on_toggle);
        self
    }

    /// Shows the back button, disabled for `None`
    pub fn back(mut self, message: Option<M>) -> Self {
        self.back = Some(message);
        self
    }

    /// Puts something above the entries, a search field for example. It is omitted in the compact sidebar.
    pub fn header(mut self, element: impl Into<Element<'a, M>>) -> Self {
        self.header = Some(element.into());
        self
    }

    /// Completes the layout: sidebar on the left, `content` on the right
    pub fn content(self, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        let compact = self.compact;
        let mut sidebar = Column::new().spacing(4);

        let tool = |i: Icon, m: Option<M>| {
            container(
                Button::new(center_y(i.text()))
                    .width(40)
                    .height(36)
                    .padding([0, 12])
                    .style(style::subtle_button)
                    .on_press_maybe(m),
            )
            .padding([0, 4])
        };
        if let Some(m) = self.back {
            sidebar = sidebar.push(tool(Icon::BACK, m));
        }
        if let Some(m) = self.on_toggle {
            sidebar = sidebar.push(tool(Icon::MENU, Some(m)));
        }
        if let (Some(h), false) = (self.header, compact) {
            sidebar = sidebar.push(container(h).padding([4, 12]));
        }

        let (selected, on_select) = (self.selected, &self.on_select);
        let list = |parts: Vec<Part<'a, S>>| {
            parts
                .into_iter()
                .fold(Column::new().spacing(4), |c, p| c.push(part(p, selected, on_select, compact)))
        };
        sidebar = sidebar.push(scroll_area(list(self.top)).height(Fill));
        if !self.bottom.is_empty() {
            sidebar = sidebar.push(list(self.bottom));
        }

        let sidebar = container(sidebar).width(Fill).height(Fill).padding(Padding {
            top: 4.0,
            bottom: 4.0,
            ..Padding::ZERO
        });
        let sidebar = Element::new(Width {
            content: sidebar.into(),
            is_narrow: compact,
            wide: WIDE,
            narrow: NARROW,
        });
        container(row![sidebar, container(content).width(Fill).height(Fill).style(style::content)])
            .width(Fill)
            .height(Fill)
            .style(style::background)
            .into()
    }
}

fn part<'a, S: PartialEq + 'a, M: Clone + 'a>(p: Part<'a, S>, selected: &S, on_select: &dyn Fn(S) -> M, compact: bool) -> Element<'a, M> {
    match p {
        Part::Divider => container(divider()).padding([4, 0]).into(),
        Part::Group(_) if compact => container(divider()).padding([4, 0]).into(),
        Part::Group(name) => container(typography::body_strong(name))
            .padding(Padding {
                top: 12.0,
                right: 16.0,
                bottom: 4.0,
                left: 16.0,
            })
            .into(),
        Part::Item(icon, name, page) => {
            let on = *selected == page;
            // The short bar on the left marks the open page
            let bar = container(space().width(3).height(16)).style(move |t: &Theme| iced::widget::container::Style {
                background: on.then(|| Colors::of(t).accent.into()),
                border: Border {
                    radius: 1.5.into(),
                    ..Border::default()
                },
                ..Default::default()
            });
            let mut line = row![bar, space().width(9), icon.text()].align_y(Alignment::Center);
            if !compact {
                line = line
                    .push(space().width(12))
                    .push(typography::body(name).wrapping(iced::widget::text::Wrapping::None));
            }
            let entry = Button::new(center_y(line))
                .width(Fill)
                .height(36)
                .padding(0)
                .clip(true)
                .style(style::item(on))
                .on_press(on_select(page));
            let entry = container(entry).padding([0, 4]);
            if compact {
                with_tooltip(entry, name, tooltip::Position::Right)
            } else {
                column![entry].into()
            }
        }
    }
}
