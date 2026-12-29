//! Styles for iced's regular widgets: `button("OK").style(style::accent_button)`.

use crate::colors::Colors;
use iced::border::{self, Border};
use iced::gradient::Linear;
use iced::overlay::menu as iced_menu;
// `{self}` imports only the module, so the style functions below can carry the same names as iced's widgets
use iced::widget::button::{self};
use iced::widget::checkbox::{self};
use iced::widget::container::{self};
use iced::widget::pick_list::{self};
use iced::widget::progress_bar::{self};
use iced::widget::radio::{self};
use iced::widget::rule::{self};
use iced::widget::scrollable::{self};
use iced::widget::slider::{self};
use iced::widget::text::{self};
use iced::widget::text_input::{self};
use iced::widget::toggler::{self};
use iced::{Background, Color, Degrees, Shadow, Theme, Vector};

/// Corner radius of buttons and fields
pub const RADIUS: f32 = 4.0;
/// Corner radius of surfaces that lie above others (dialogs, menus) and of the content area
pub const RADIUS_LARGE: f32 = 8.0;

fn edge(color: Color, width: f32, radius: impl Into<border::Radius>) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

// ---- Buttons ------------------------------------------------------------------------------------

fn button_from(fill: Option<Color>, text: Color, border: Border) -> button::Style {
    button::Style {
        background: fill.map(Background::Color),
        text_color: text,
        border,
        ..button::Style::default()
    }
}

/// The standard button
pub fn button(theme: &Theme, status: button::Status) -> button::Style {
    let c = Colors::of(theme);
    let (fill, text) = match status {
        button::Status::Active => (c.control, c.text),
        button::Status::Hovered => (c.control_hover, c.text),
        button::Status::Pressed => (c.control_pressed, c.text_secondary),
        button::Status::Disabled => (c.control_disabled, c.text_disabled),
    };
    button_from(Some(fill), text, edge(c.control_stroke, 1.0, RADIUS))
}

fn filled(c: &Colors, status: button::Status, fill: Color, text: Color) -> button::Style {
    let (fill, text) = match status {
        button::Status::Active => (fill, text),
        button::Status::Hovered => (fill.scale_alpha(0.9), text),
        button::Status::Pressed => (fill.scale_alpha(0.8), text.scale_alpha(0.7)),
        button::Status::Disabled => (c.accent_disabled, c.on_accent_disabled),
    };
    button_from(Some(fill), text, edge(Color::TRANSPARENT, 0.0, RADIUS))
}

/// The prominent button in the accent color, at most one per view
pub fn accent_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = Colors::of(theme);
    filled(&c, status, c.accent, c.on_accent)
}

/// A button for something final, such as deleting
pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = Colors::of(theme);
    filled(&c, status, c.critical, if c.dark { Color::BLACK } else { Color::WHITE })
}

/// A button without a fill until the mouse is over it (toolbars)
pub fn subtle_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = Colors::of(theme);
    let (fill, text) = match status {
        button::Status::Active => (None, c.text),
        button::Status::Hovered => (Some(c.subtle_hover), c.text),
        button::Status::Pressed => (Some(c.subtle_pressed), c.text_secondary),
        button::Status::Disabled => (None, c.text_disabled),
    };
    button_from(fill, text, edge(Color::TRANSPARENT, 0.0, RADIUS))
}

/// A button that looks like a link
pub fn link_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = Colors::of(theme);
    let text = if status == button::Status::Disabled { c.text_disabled } else { c.accent_text };
    button::Style {
        text_color: text,
        ..subtle_button(theme, status)
    }
}

/// An entry of the sidebar or of a list, `selected` highlights it
pub fn item(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let c = Colors::of(theme);
        let mut s = subtle_button(theme, status);
        if selected {
            s.background = Some(
                if status == button::Status::Hovered {
                    c.subtle_pressed
                } else {
                    c.subtle_hover
                }
                .into(),
            );
        }
        s
    }
}

/// A button that fills a whole card (the header of an expander)
pub fn clickable_card(theme: &Theme, status: button::Status) -> button::Style {
    let c = Colors::of(theme);
    let fill = match status {
        button::Status::Hovered => c.control_hover,
        button::Status::Pressed => c.control_pressed,
        _ => c.card,
    };
    button_from(Some(fill), c.text, edge(c.card_stroke, 1.0, RADIUS))
}

// ---- Input --------------------------------------------------------------------------------------

/// A single-line text field with the line at the bottom that takes the accent color while typing
pub fn text_input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let c = Colors::of(theme);
    let (fill, line, stop) = match status {
        text_input::Status::Active => (c.control, c.strong_stroke, 0.955),
        text_input::Status::Hovered => (c.control_hover, c.strong_stroke, 0.955),
        text_input::Status::Focused { .. } => (c.control_input_active, c.accent, 0.93),
        text_input::Status::Disabled => (c.control_disabled, Color::TRANSPARENT, 1.0),
    };
    // iced only knows a uniform border, so the line is a gradient with a hard edge, measured for a height of 32 points
    let background: Background = if stop < 1.0 {
        Linear::new(Degrees(180.0))
            .add_stop(0.0, fill)
            .add_stop(stop, fill)
            .add_stop(stop + 0.001, line)
            .add_stop(1.0, line)
            .into()
    } else {
        fill.into()
    };
    let disabled = status == text_input::Status::Disabled;
    text_input::Style {
        background,
        border: edge(c.control_stroke, 1.0, RADIUS),
        icon: c.text_secondary,
        placeholder: if disabled { c.text_disabled } else { c.text_secondary },
        value: if disabled { c.text_disabled } else { c.text },
        selection: c.accent.scale_alpha(0.4),
    }
}

/// A checkbox
pub fn checkbox(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let c = Colors::of(theme);
    let (on, hovered, disabled) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, false, false),
        checkbox::Status::Hovered { is_checked } => (is_checked, true, false),
        checkbox::Status::Disabled { is_checked } => (is_checked, false, true),
    };
    let (fill, stroke) = outline(&c, on, hovered, disabled);
    checkbox::Style {
        background: fill.into(),
        icon_color: if disabled { c.on_accent_disabled } else { c.on_accent },
        // A transparent border would shrink the filled area
        border: edge(stroke, if on { 0.0 } else { 1.0 }, RADIUS),
        text_color: Some(if disabled { c.text_disabled } else { c.text }),
    }
}

/// Fill and stroke as shared by checkbox, radio button and toggle switch
fn outline(c: &Colors, on: bool, hovered: bool, disabled: bool) -> (Color, Color) {
    match (on, disabled) {
        (true, true) => (c.accent_disabled, Color::TRANSPARENT),
        (true, false) => (if hovered { c.accent.scale_alpha(0.9) } else { c.accent }, Color::TRANSPARENT),
        (false, true) => (Color::TRANSPARENT, c.strong_stroke_disabled),
        (false, false) => (if hovered { c.alt_hover } else { c.alt }, c.strong_stroke),
    }
}

/// A radio button
pub fn radio(theme: &Theme, status: radio::Status) -> radio::Style {
    let c = Colors::of(theme);
    let (on, hovered) = match status {
        radio::Status::Active { is_selected } => (is_selected, false),
        radio::Status::Hovered { is_selected } => (is_selected, true),
    };
    let (fill, stroke) = outline(&c, on, hovered, false);
    radio::Style {
        background: fill.into(),
        dot_color: c.on_accent,
        border_width: if on { 0.0 } else { 1.0 },
        border_color: stroke,
        text_color: Some(c.text),
    }
}

/// A toggle switch
pub fn toggler(theme: &Theme, status: toggler::Status) -> toggler::Style {
    let c = Colors::of(theme);
    let (on, hovered, disabled) = match status {
        toggler::Status::Active { is_toggled } => (is_toggled, false, false),
        toggler::Status::Hovered { is_toggled } => (is_toggled, true, false),
        toggler::Status::Disabled { is_toggled } => (is_toggled, false, true),
    };
    let (fill, stroke) = outline(&c, on, hovered, disabled);
    let knob = match (on, disabled) {
        (true, false) => c.on_accent,
        (true, true) => c.on_accent_disabled,
        (false, false) => c.text_secondary,
        (false, true) => c.text_disabled,
    };
    toggler::Style {
        background: fill.into(),
        background_border_width: if on { 0.0 } else { 1.0 },
        background_border_color: stroke,
        foreground: knob.into(),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        text_color: Some(if disabled { c.text_disabled } else { c.text }),
        border_radius: None,
        // A knob of 12 points, 14 under the mouse
        padding_ratio: if hovered { 0.15 } else { 0.2 },
    }
}

/// A slider: a ring with a dot in the accent color that grows under the mouse
pub fn slider(theme: &Theme, status: slider::Status) -> slider::Style {
    let c = Colors::of(theme);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (c.accent.into(), c.strong_stroke.into()),
            width: 4.0,
            border: edge(Color::TRANSPARENT, 0.0, 2.0),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 10.0 },
            background: c.accent.into(),
            border_width: match status {
                slider::Status::Active => 4.0,
                slider::Status::Hovered => 3.0,
                slider::Status::Dragged => 5.0,
            },
            border_color: c.solid,
        },
    }
}

/// A drop-down list (ComboBox)
pub fn pick_list(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let c = Colors::of(theme);
    let fill = match status {
        pick_list::Status::Active => c.control,
        pick_list::Status::Hovered => c.control_hover,
        pick_list::Status::Opened { .. } => c.control_pressed,
    };
    pick_list::Style {
        text_color: c.text,
        placeholder_color: c.text_secondary,
        handle_color: c.text_secondary,
        background: fill.into(),
        border: edge(c.control_stroke, 1.0, RADIUS),
    }
}

/// The open list of a drop-down
pub fn menu(theme: &Theme) -> iced_menu::Style {
    let c = Colors::of(theme);
    // The selected entry has to stand out on the menu surface; `subtle_hover` alone would be too faint over the whole menu
    let selected = if c.dark {
        Color::WHITE.scale_alpha(0.08)
    } else {
        Color::BLACK.scale_alpha(0.06)
    };
    iced_menu::Style {
        background: c.flyout.into(),
        border: edge(c.flyout_stroke, 1.0, RADIUS_LARGE),
        text_color: c.text,
        selected_text_color: c.text,
        selected_background: selected.into(),
        shadow: shadow(&c, 8.0),
    }
}

// ---- Surfaces -----------------------------------------------------------------------------------

fn shadow(c: &Colors, depth: f32) -> Shadow {
    Shadow {
        color: Color::BLACK.scale_alpha(if c.dark { 0.26 } else { 0.14 }),
        offset: Vector::new(0.0, depth / 2.0),
        blur_radius: depth * 2.0,
    }
}

fn surface(background: Color, border: Border, c: &Colors) -> container::Style {
    container::Style {
        background: Some(background.into()),
        border,
        text_color: Some(c.text),
        ..container::Style::default()
    }
}

/// The window background and the sidebar
pub fn background(theme: &Theme) -> container::Style {
    let c = Colors::of(theme);
    // With Mica the window shows the background itself
    surface(if crate::mica::is_on() { Color::TRANSPARENT } else { c.background }, Border::default(), &c)
}

/// The content area next to the sidebar, rounded at the top left
pub fn content(theme: &Theme) -> container::Style {
    let c = Colors::of(theme);
    // Over Mica the layer is half transparent (WinUI: LayerFillColorDefault)
    let layer = match (crate::mica::is_on(), c.dark) {
        (false, _) => c.layer,
        (true, false) => Color::from_rgba8(255, 255, 255, 0.5),
        (true, true) => Color::from_rgba8(58, 58, 58, 0.3),
    };
    surface(layer, edge(c.card_stroke, 1.0, border::top_left(RADIUS_LARGE)), &c)
}

/// A card
pub fn card(theme: &Theme) -> container::Style {
    let c = Colors::of(theme);
    surface(c.card, edge(c.card_stroke, 1.0, RADIUS), &c)
}

/// A slightly recessed card, such as the content of an open expander
pub fn card_secondary(theme: &Theme) -> container::Style {
    let c = Colors::of(theme);
    surface(c.card_secondary, edge(c.card_stroke, 1.0, border::bottom(RADIUS)), &c)
}

/// A dialog
pub fn dialog(theme: &Theme) -> container::Style {
    let c = Colors::of(theme);
    container::Style {
        shadow: shadow(&c, 32.0),
        ..surface(c.flyout, edge(c.flyout_stroke, 1.0, RADIUS_LARGE), &c)
    }
}

/// A short hint under the mouse
pub fn tooltip(theme: &Theme) -> container::Style {
    let c = Colors::of(theme);
    container::Style {
        shadow: shadow(&c, 4.0),
        ..surface(c.flyout, edge(c.flyout_stroke, 1.0, RADIUS), &c)
    }
}

/// The dimming behind a dialog
pub fn smoke(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Colors::of(theme).smoke.into()),
        ..container::Style::default()
    }
}

/// A progress bar
pub fn progress_bar(theme: &Theme) -> progress_bar::Style {
    let c = Colors::of(theme);
    progress_bar::Style {
        background: c.strong_stroke_disabled.into(),
        bar: c.accent.into(),
        border: edge(Color::TRANSPARENT, 0.0, 1.5),
    }
}

/// A divider line
pub fn divider(theme: &Theme) -> rule::Style {
    rule::Style {
        color: Colors::of(theme).divider,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

/// Scrollbars: thin and without a visible track
pub fn scrollable(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let c = Colors::of(theme);
    let (vertical, horizontal) = match status {
        scrollable::Status::Active { .. } => (false, false),
        scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered: h,
            is_vertical_scrollbar_hovered: v,
            ..
        } => (v, h),
        scrollable::Status::Dragged {
            is_horizontal_scrollbar_dragged: h,
            is_vertical_scrollbar_dragged: v,
            ..
        } => (v, h),
    };
    let rail = |strong: bool| scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: (if strong { c.strong_stroke } else { c.strong_stroke.scale_alpha(0.65) }).into(),
            border: edge(Color::TRANSPARENT, 0.0, 3.0),
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail(vertical),
        horizontal_rail: rail(horizontal),
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: c.flyout.into(),
            border: edge(c.flyout_stroke, 1.0, RADIUS_LARGE),
            shadow: shadow(&c, 8.0),
            icon: c.text,
        },
    }
}

// ---- Text ---------------------------------------------------------------------------------------

/// Text for descriptions
pub fn text_secondary(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(Colors::of(theme).text_secondary),
    }
}

/// Text in the accent color
pub fn text_accent(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(Colors::of(theme).accent_text),
    }
}
