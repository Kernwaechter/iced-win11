//! Fonts and the type ramp of Windows 11.
//!
//! The fonts are part of Windows and are not shipped with the crate. Where they are missing (Linux), iced uses its fallback font.

use iced::font::{Family, Font, Weight};
use iced::widget::{Text, text};
use iced::{Pixels, Theme};

const fn segoe(weight: Weight) -> Font {
    Font {
        family: Family::Name("Segoe UI Variable"),
        weight,
        ..Font::DEFAULT
    }
}

/// The regular font, for `.default_font(…)`
pub const FONT: Font = segoe(Weight::Normal);
/// Semibold, for headings and emphasis
pub const SEMIBOLD: Font = segoe(Weight::Semibold);
/// The icon font of Windows 11
pub const ICON_FONT: Font = Font::with_name("Segoe Fluent Icons");

fn ramp<'a>(content: impl text::IntoFragment<'a>, size: f32, line: f32, font: Font) -> Text<'a, Theme> {
    text(content).size(size).line_height(text::LineHeight::Absolute(Pixels(line))).font(font)
}

/// Caption: 12 points, for descriptions
pub fn caption<'a>(content: impl text::IntoFragment<'a>) -> Text<'a, Theme> {
    ramp(content, 12.0, 16.0, FONT)
}
/// Body: 14 points, the regular text
pub fn body<'a>(content: impl text::IntoFragment<'a>) -> Text<'a, Theme> {
    ramp(content, 14.0, 20.0, FONT)
}
/// Body Strong: 14 points semibold
pub fn body_strong<'a>(content: impl text::IntoFragment<'a>) -> Text<'a, Theme> {
    ramp(content, 14.0, 20.0, SEMIBOLD)
}
/// Subtitle: 20 points semibold
pub fn subtitle<'a>(content: impl text::IntoFragment<'a>) -> Text<'a, Theme> {
    ramp(content, 20.0, 28.0, SEMIBOLD)
}
/// Title: 28 points semibold, the heading of a page
pub fn title<'a>(content: impl text::IntoFragment<'a>) -> Text<'a, Theme> {
    ramp(content, 28.0, 36.0, SEMIBOLD)
}
/// Title Large: 40 points semibold
pub fn title_large<'a>(content: impl text::IntoFragment<'a>) -> Text<'a, Theme> {
    ramp(content, 40.0, 52.0, SEMIBOLD)
}
