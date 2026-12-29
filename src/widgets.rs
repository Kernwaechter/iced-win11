//! Ready-made widgets: buttons, fields, cards, settings rows, info bars, dialogs.
//!
//! All of them produce regular iced widgets or elements. Whatever is missing here can be put together with [`crate::style`].

use crate::colors::Colors;
use crate::icon::Icon;
use crate::keyboard::{self, Focus};
use crate::motion::{Entrance, Reveal, Stage, Switch};
use crate::style;
use crate::typography::{self, FONT, ICON_FONT};
use iced::keyboard::{Key, key::Named};
use iced::widget::{center, column, container, mouse_area, opaque, row, space, stack, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Padding, Pixels, Theme};
use num_traits::FromPrimitive;
use std::borrow::Borrow;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::RangeInclusive;
use std::rc::Rc;

/// Height of buttons and fields
pub const HEIGHT: f32 = 32.0;
const LINE: text::LineHeight = text::LineHeight::Absolute(Pixels(20.0));

// ---- Buttons ------------------------------------------------------------------------------------

type ButtonStyle<'a> = Box<dyn Fn(&Theme, iced::widget::button::Status) -> iced::widget::button::Style + 'a>;

/// A button that works with mouse and keyboard. It is made by [`button`] and its siblings, or by [`Button::new`] around any
/// content, and is placed like any other widget.
pub struct Button<'a, M> {
    content: Element<'a, M>,
    message: Option<M>,
    style: ButtonStyle<'a>,
    width: Option<Length>,
    height: Option<Length>,
    padding: Padding,
    clip: bool,
}

impl<'a, M: Clone + 'a> Button<'a, M> {
    /// A button around any content
    pub fn new(content: impl Into<Element<'a, M>>) -> Self {
        Self {
            content: content.into(),
            message: None,
            style: Box::new(style::button),
            width: None,
            height: None,
            padding: [6, 12].into(),
            clip: false,
        }
    }
    /// The message sent when the button is used. Without one the button is disabled.
    pub fn on_press(mut self, message: M) -> Self {
        self.message = Some(message);
        self
    }
    /// Like [`Button::on_press`], disabled for `None`
    pub fn on_press_maybe(mut self, message: Option<M>) -> Self {
        self.message = message;
        self
    }
    /// Appearance, for example [`style::accent_button`]
    pub fn style(mut self, style: impl Fn(&Theme, iced::widget::button::Status) -> iced::widget::button::Style + 'a) -> Self {
        self.style = Box::new(style);
        self
    }
    /// Width
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }
    /// Height
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = Some(height.into());
        self
    }
    /// Space between border and content
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }
    /// Cuts off content that does not fit
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }
}

impl<'a, M: Clone + 'a> From<Button<'a, M>> for Element<'a, M> {
    fn from(b: Button<'a, M>) -> Self {
        let style = b.style;
        let mut inner = iced::widget::button(b.content)
            .padding(b.padding)
            .clip(b.clip)
            .style(move |t, s| style(t, s))
            .on_press_maybe(b.message.clone());
        if let Some(w) = b.width {
            inner = inner.width(w);
        }
        if let Some(h) = b.height {
            inner = inner.height(h);
        }
        keyboard::focusable(inner, b.message)
    }
}

/// A standard button. Without `.on_press(…)` it is disabled.
pub fn button<'a, M: Clone + 'a>(label: impl text::IntoFragment<'a>) -> Button<'a, M> {
    Button::new(typography::body(label))
}

/// A button in the accent color
pub fn accent_button<'a, M: Clone + 'a>(label: impl text::IntoFragment<'a>) -> Button<'a, M> {
    button(label).style(style::accent_button)
}

/// A button with an icon and a label; `.style(…)` sets its appearance
pub fn button_with_icon<'a, M: Clone + 'a>(icon: Icon, label: impl text::IntoFragment<'a>) -> Button<'a, M> {
    Button::new(row![icon.text(), typography::body(label)].spacing(8).align_y(Alignment::Center))
}

/// A square button showing only an icon, with a tooltip
pub fn icon_button<'a, M: Clone + 'a>(icon: Icon, tooltip: &'a str, message: Option<M>) -> Element<'a, M> {
    let b = Button::new(center(icon.text()))
        .width(HEIGHT)
        .height(HEIGHT)
        .padding(0)
        .style(style::subtle_button)
        .on_press_maybe(message);
    with_tooltip(b, tooltip, iced::widget::tooltip::Position::Bottom)
}

/// Shows a short hint while the mouse is over `content`
pub fn with_tooltip<'a, M: 'a>(content: impl Into<Element<'a, M>>, hint: &'a str, position: iced::widget::tooltip::Position) -> Element<'a, M> {
    iced::widget::tooltip(content, container(typography::caption(hint)).padding([6, 8]).style(style::tooltip), position)
        .gap(4)
        .into()
}

// ---- Input --------------------------------------------------------------------------------------

/// A single-line text field. Without `.on_input(…)` it is disabled.
pub fn text_field<'a, M: Clone + 'a>(placeholder: &str, value: &str) -> iced::widget::TextInput<'a, M> {
    iced::widget::text_input(placeholder, value)
        .size(14)
        .line_height(LINE)
        .padding([6, 11])
        .style(style::text_input)
}

/// A search field with a magnifier
pub fn search_field<'a, M: Clone + 'a>(placeholder: &str, value: &str) -> iced::widget::TextInput<'a, M> {
    use iced::widget::text_input::{Icon as Glyph, Side};
    text_field(placeholder, value).icon(Glyph {
        font: ICON_FONT,
        code_point: Icon::SEARCH.0,
        size: Some(Pixels(14.0)),
        spacing: 10.0,
        side: Side::Right,
    })
}

/// A checkbox or toggle switch: it knows its state and reports the opposite, by mouse or space bar
macro_rules! toggling {
    ($name:ident, $widget:ident, $wrap:expr, $doc:literal) => {
        #[doc = $doc]
        pub struct $name<'a, M> {
            inner: iced::widget::$widget<'a, M>,
            on: bool,
            message: Option<Rc<dyn Fn(bool) -> M + 'a>>,
        }

        impl<'a, M: 'a> $name<'a, M> {
            /// The message sent when switched. Without it the element is disabled.
            pub fn on_toggle(mut self, f: impl Fn(bool) -> M + 'a) -> Self {
                self.message = Some(Rc::new(f));
                self
            }
            /// Like `on_toggle`, disabled for `None`
            pub fn on_toggle_maybe(mut self, f: Option<impl Fn(bool) -> M + 'a>) -> Self {
                self.message = f.map(|f| Rc::new(f) as Rc<dyn Fn(bool) -> M + 'a>);
                self
            }
            /// A label next to it
            pub fn label(mut self, label: impl text::IntoFragment<'a>) -> Self {
                self.inner = self.inner.label(label);
                self
            }
        }

        impl<'a, M: 'a> From<$name<'a, M>> for Element<'a, M> {
            fn from(t: $name<'a, M>) -> Self {
                let (on, next) = (t.on, !t.on);
                let wrap: fn(Element<'a, M>, bool, bool) -> Element<'a, M> = $wrap;
                match t.message {
                    Some(f) => {
                        let g = f.clone();
                        let key = move |k: &Key, repeated: bool| (!repeated && keyboard::is_space(k)).then(|| g(next));
                        Focus::wrap(wrap(t.inner.on_toggle(move |v| f(v)).into(), on, true), Some(Box::new(key)))
                    }
                    None => wrap(t.inner.into(), on, false),
                }
            }
        }
    };
}

toggling!(Checkbox, Checkbox, |inner, _, _| inner, "A checkbox, see [`checkbox`]");
toggling!(
    ToggleSwitch,
    Toggler,
    |content, on, enabled| Element::new(Switch { content, on, enabled }),
    "A toggle switch (on/off), see [`toggle_switch`]"
);

/// A checkbox with a label. Without `.on_toggle(…)` it is disabled.
pub fn checkbox<'a, M: 'a>(label: impl text::IntoFragment<'a>, on: bool) -> Checkbox<'a, M> {
    let inner = iced::widget::checkbox(on)
        .label(label)
        .size(20)
        .spacing(8)
        .text_size(14)
        .text_line_height(LINE)
        .icon(iced::widget::checkbox::Icon {
            font: ICON_FONT,
            code_point: Icon::CHECK.0,
            size: Some(Pixels(12.0)),
            line_height: text::LineHeight::Relative(1.0),
            shaping: text::Shaping::Basic,
        })
        .style(style::checkbox);
    Checkbox { inner, on, message: None }
}

/// A toggle switch as found on the right of a settings row. Without `.on_toggle(…)` it is disabled.
pub fn toggle_switch<'a, M: 'a>(on: bool) -> ToggleSwitch<'a, M> {
    ToggleSwitch {
        inner: iced::widget::toggler(on)
            .size(20)
            .text_size(14)
            .text_line_height(LINE)
            .spacing(12)
            .style(label_only),
        on,
        message: None,
    }
}

/// [`Switch`] draws track and knob itself so they can glide; only the label of the `toggler` stays visible
fn label_only(theme: &Theme, status: iced::widget::toggler::Status) -> iced::widget::toggler::Style {
    let mut s = style::toggler(theme, status);
    s.background = Color::TRANSPARENT.into();
    s.background_border_color = Color::TRANSPARENT;
    s.foreground = Color::TRANSPARENT.into();
    s
}

/// A radio button with a label
pub fn radio<'a, V: Eq + Copy + 'a, M: Clone + 'a>(label: impl Into<String>, value: V, selected: Option<V>, on_select: impl FnOnce(V) -> M) -> Element<'a, M> {
    let message = on_select(value);
    let m = message.clone();
    let dot = iced::widget::radio(label, value, selected, move |_| m)
        .size(20)
        .spacing(8)
        .text_size(14)
        .text_line_height(LINE)
        .style(style::radio);
    Focus::wrap(
        dot,
        Some(Box::new(move |k: &Key, repeated| (!repeated && keyboard::is_space(k)).then(|| message.clone()))),
    )
}

/// A slider, see [`slider`]
pub struct Slider<'a, T, M> {
    range: RangeInclusive<T>,
    value: T,
    on_change: Rc<dyn Fn(T) -> M + 'a>,
    step: T,
}

/// A slider. Arrow keys change it by one step, page up/down by ten, home and end jump to the ends.
pub fn slider<'a, T, M>(range: RangeInclusive<T>, value: T, on_change: impl Fn(T) -> M + 'a) -> Slider<'a, T, M>
where
    T: Copy + From<u8> + PartialOrd,
{
    Slider {
        range,
        value,
        on_change: Rc::new(on_change),
        step: T::from(1),
    }
}

impl<T, M> Slider<'_, T, M> {
    /// Step size, 1 if not set
    pub fn step(mut self, step: impl Into<T>) -> Self {
        self.step = step.into();
        self
    }
}

impl<'a, T, M> From<Slider<'a, T, M>> for Element<'a, M>
where
    T: Copy + From<u8> + PartialOrd + Into<f64> + FromPrimitive + 'a,
    M: Clone + 'a,
{
    fn from(s: Slider<'a, T, M>) -> Self {
        let (low, high, value, step): (f64, f64, f64, f64) = ((*s.range.start()).into(), (*s.range.end()).into(), s.value.into(), s.step.into());
        let (f, g) = (s.on_change.clone(), s.on_change);
        let inner = iced::widget::slider(s.range, s.value, move |v| f(v))
            .step(s.step)
            .height(20)
            .style(style::slider);
        let key = move |k: &Key, _repeated: bool| {
            let Key::Named(k) = k else { return None };
            let next = match k {
                Named::ArrowLeft | Named::ArrowDown => value - step,
                Named::ArrowRight | Named::ArrowUp => value + step,
                Named::PageDown => value - 10.0 * step,
                Named::PageUp => value + 10.0 * step,
                Named::Home => low,
                Named::End => high,
                _ => return None,
            };
            T::from_f64(next.clamp(low, high)).map(|v| g(v))
        };
        Focus::wrap(inner, Some(Box::new(key)))
    }
}

/// A drop-down list, see [`pick_list`]
pub struct PickList<'a, T, M> {
    options: Vec<T>,
    selected: Option<T>,
    on_select: Rc<dyn Fn(T) -> M + 'a>,
    width: Option<Length>,
}

/// A drop-down list (ComboBox). With the focus on it, arrow keys, home and end choose an entry without opening the list.
pub fn pick_list<'a, T: Clone, M>(options: impl Borrow<[T]>, selected: Option<T>, on_select: impl Fn(T) -> M + 'a) -> PickList<'a, T, M> {
    PickList {
        options: options.borrow().to_vec(),
        selected,
        on_select: Rc::new(on_select),
        width: None,
    }
}

impl<T, M> PickList<'_, T, M> {
    /// Width
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }
}

impl<'a, T, M> From<PickList<'a, T, M>> for Element<'a, M>
where
    T: ToString + PartialEq + Clone + 'a,
    M: Clone + 'a,
{
    fn from(p: PickList<'a, T, M>) -> Self {
        use iced::widget::pick_list::{Handle, Icon as Glyph};
        let (f, g) = (p.on_select.clone(), p.on_select);
        let (options, position) = (p.options.clone(), p.selected.as_ref().and_then(|s| p.options.iter().position(|o| o == s)));
        let mut list = iced::widget::pick_list(p.options, p.selected, move |v| f(v))
            .text_size(14)
            .text_line_height(LINE)
            .padding([6, 11])
            .handle(Handle::Static(Glyph {
                font: ICON_FONT,
                code_point: Icon::CHEVRON_DOWN.0,
                size: Some(Pixels(12.0)),
                line_height: text::LineHeight::Relative(1.0),
                shaping: text::Shaping::Basic,
            }))
            .style(style::pick_list)
            .menu_style(style::menu);
        if let Some(w) = p.width {
            list = list.width(w);
        }
        let key = move |k: &Key, _repeated: bool| {
            let Key::Named(k) = k else { return None };
            let last = options.len().checked_sub(1)?;
            let next = match k {
                Named::ArrowDown => position.map_or(0, |i| (i + 1).min(last)),
                Named::ArrowUp => position.map_or(0, |i| i.saturating_sub(1)),
                Named::Home => 0,
                Named::End => last,
                _ => return None,
            };
            (Some(next) != position).then(|| g(options[next].clone()))
        };
        Focus::wrap(list, Some(Box::new(key)))
    }
}

/// A progress bar, `fraction` from 0 to 1
pub fn progress_bar<'a>(fraction: f32) -> iced::widget::ProgressBar<'a> {
    iced::widget::progress_bar(0.0..=1.0, fraction).girth(3).style(style::progress_bar)
}

// ---- Surfaces -----------------------------------------------------------------------------------

/// A card around any content
pub fn card<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content).padding(16).width(Fill).style(style::card).into()
}

/// A divider line
pub fn divider<'a, M: 'a>() -> Element<'a, M> {
    iced::widget::rule::horizontal(1).style(style::divider).into()
}

/// A scrollable area with a thin scrollbar
pub fn scroll_area<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> iced::widget::Scrollable<'a, M> {
    use iced::widget::scrollable::{Direction, Scrollbar};
    iced::widget::scrollable(content)
        .direction(Direction::Vertical(Scrollbar::new().width(6).scroller_width(6).margin(3)))
        .style(style::scrollable)
}

/// A whole page: a large heading with the scrollable content below, at most 1000 points wide
pub fn page<'a, M: 'a>(title: impl text::IntoFragment<'a>, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let margin = Padding {
        top: 0.0,
        right: 36.0,
        bottom: 36.0,
        left: 36.0,
    };
    let title = title.into_fragment();
    // The entrance animation recognizes a new page by its title
    let mut h = DefaultHasher::new();
    title.hash(&mut h);
    let key = h.finish();
    let content = column![
        container(container(typography::title(title)).max_width(1000).width(Fill))
            .padding(Padding {
                top: 28.0,
                right: 36.0,
                bottom: 16.0,
                left: 36.0
            })
            .center_x(Fill),
        scroll_area(container(container(content).max_width(1000).width(Fill)).padding(margin).center_x(Fill))
            .width(Fill)
            .height(Fill),
    ];
    Element::new(Entrance { content: content.into(), key })
}

/// A subheading above a group of cards
pub fn section<'a, M: 'a>(title: impl text::IntoFragment<'a>) -> Element<'a, M> {
    container(typography::body_strong(title))
        .padding(Padding {
            top: 16.0,
            bottom: 4.0,
            ..Padding::ZERO
        })
        .into()
}

fn header_row<'a, M: 'a>(icon: Icon, title: &'a str, description: &'a str, trailing: Element<'a, M>) -> Element<'a, M> {
    let mut texts = column![typography::body(title)].width(Fill);
    if !description.is_empty() {
        texts = texts.push(typography::caption(description).style(style::text_secondary));
    }
    row![icon.size(20.0), texts, trailing].spacing(20).align_y(Alignment::Center).into()
}

/// A settings row: icon, title and description on the left, the control on the right
pub fn setting<'a, M: 'a>(icon: Icon, title: &'a str, description: &'a str, control: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(container(header_row(icon, title, description, control.into())).center_y(Length::Shrink))
        .padding(Padding {
            top: 14.0,
            right: 16.0,
            bottom: 14.0,
            left: 20.0,
        })
        .width(Fill)
        .style(style::card)
        .into()
}

/// An expander. Whether it is open is up to the application.
pub fn expander<'a, M: Clone + 'a>(
    icon: Icon,
    title: &'a str,
    description: &'a str,
    open: bool,
    on_toggle: M,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let chevron = if open { Icon::CHEVRON_UP } else { Icon::CHEVRON_DOWN };
    let header = Button::new(header_row(icon, title, description, chevron.size(12.0).into()))
        .padding(Padding {
            top: 14.0,
            right: 20.0,
            bottom: 14.0,
            left: 20.0,
        })
        .width(Fill)
        .style(move |t: &Theme, s| {
            let mut st = style::clickable_card(t, s);
            if open {
                st.border.radius = iced::border::top(style::RADIUS);
            }
            st
        })
        .on_press(on_toggle);
    let content = container(content)
        .padding(Padding {
            top: 16.0,
            right: 20.0,
            bottom: 16.0,
            left: 60.0,
        })
        .width(Fill)
        .style(style::card_secondary);
    column![header, Element::new(Reveal { content: content.into(), open })].into()
}

/// The kind of an [`info_bar`]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Neutral information
    Info,
    /// Something worked
    Success,
    /// Something needs attention
    Warning,
    /// Something went wrong
    Error,
}

/// A message across the full width (InfoBar). With `on_close` it gets a close button.
pub fn info_bar<'a, M: Clone + 'a>(
    severity: Severity,
    title: impl text::IntoFragment<'a>,
    message: impl text::IntoFragment<'a>,
    on_close: Option<M>,
) -> Element<'a, M> {
    // All four have a filled circle underneath the sign
    let sign = match severity {
        Severity::Info => "\u{F13F}",
        Severity::Success => "\u{F13E}",
        Severity::Warning => "\u{F13C}",
        Severity::Error => "\u{F13D}",
    };
    let colors = move |t: &Theme| {
        let c = Colors::of(t);
        match severity {
            Severity::Info => (c, c.accent, c.attention_bg),
            Severity::Success => (c, c.success, c.success_bg),
            Severity::Warning => (c, c.caution, c.caution_bg),
            Severity::Error => (c, c.critical, c.critical_bg),
        }
    };
    let glyph = |s: &'static str| text(s).font(ICON_FONT).size(16).line_height(1.0).shaping(text::Shaping::Basic);
    let icon = stack![
        glyph("\u{F136}").style(move |t: &Theme| iced::widget::text::Style { color: Some(colors(t).1) }),
        glyph(sign).style(move |t: &Theme| {
            let (c, _, _) = colors(t);
            iced::widget::text::Style {
                color: Some(if c.dark { Color::BLACK } else { Color::WHITE }),
            }
        }),
    ];
    let mut line = row![
        container(icon).padding([2, 0]),
        typography::body_strong(title),
        typography::body(message).width(Fill)
    ]
    .spacing(12);
    if let Some(m) = on_close {
        line = line.push(
            Button::new(center(Icon::CLOSE.size(12.0)))
                .width(20)
                .height(20)
                .padding(0)
                .style(style::subtle_button)
                .on_press(m),
        );
    }
    container(line)
        .padding([13, 16])
        .width(Fill)
        .style(move |t: &Theme| {
            let (c, _, fill) = colors(t);
            iced::widget::container::Style {
                background: Some(Background::Color(fill)),
                border: Border {
                    color: c.card_stroke,
                    width: 1.0,
                    radius: style::RADIUS.into(),
                },
                text_color: Some(c.text),
                ..Default::default()
            }
        })
        .into()
}

/// Puts a dialog (ContentDialog) on top of the view. A click next to it does nothing, as in Windows.
///
/// It always belongs into the view; `open` says whether it is visible. Only then can it fade out as well. While it disappears it
/// still shows what the application passes in.
///
/// `buttons` sit side by side at the bottom and share the width; the most important one belongs on the left.
pub fn dialog<'a, M: Clone + 'a>(
    view: impl Into<Element<'a, M>>,
    open: bool,
    title: &'a str,
    content: impl Into<Element<'a, M>>,
    buttons: Vec<Button<'a, M>>,
) -> Element<'a, M> {
    let single = buttons.len() == 1;
    let mut bar = row![].spacing(8);
    if single {
        bar = bar.push(space().width(Fill));
    }
    for b in buttons {
        bar = bar.push(b.width(Fill));
    }
    let footer = container(bar).padding(24).width(Fill).style(|t: &Theme| iced::widget::container::Style {
        background: Some(Colors::of(t).background.into()),
        border: Border {
            radius: iced::border::bottom(style::RADIUS_LARGE - 1.0),
            ..Border::default()
        },
        ..Default::default()
    });
    let window = container(column![column![typography::subtitle(title), content.into()].spacing(12).padding(24), footer])
        .width(448)
        .padding(1)
        .style(style::dialog);
    let dialog = mouse_area(center(opaque(window))).into();
    Element::new(Stage {
        view: view.into(),
        dialog,
        open,
    })
}

/// A button for [`dialog`] and other button bars, whose label stays centered even at full width
pub fn dialog_button<'a, M: Clone + 'a>(label: impl text::IntoFragment<'a>, message: M) -> Button<'a, M> {
    Button::new(typography::body(label).font(FONT).width(Fill).center()).on_press(message)
}
