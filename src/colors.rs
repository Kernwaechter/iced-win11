//! The colors of WinUI 3, light and dark, including the accent color.

use iced::theme::palette::{Extended, Pair};
use iced::theme::{Palette, Theme};
use iced::{Color, color};

/// Light or dark
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Light background
    #[default]
    Light,
    /// Dark background
    Dark,
}

/// The accent color with its six shades, as Windows keeps them
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Accent {
    /// Lightest shade (SystemAccentColorLight3)
    pub light3: Color,
    /// SystemAccentColorLight2, the fill of buttons in dark mode
    pub light2: Color,
    /// SystemAccentColorLight1
    pub light1: Color,
    /// The chosen color itself
    pub base: Color,
    /// SystemAccentColorDark1, the fill of buttons in light mode
    pub dark1: Color,
    /// SystemAccentColorDark2
    pub dark2: Color,
    /// Darkest shade (SystemAccentColorDark3)
    pub dark3: Color,
}

impl Default for Accent {
    /// The default blue of Windows 11
    fn default() -> Self {
        Self {
            light3: color!(0x99EBFF),
            light2: color!(0x4CC2FF),
            light1: color!(0x0091F8),
            base: color!(0x0078D4),
            dark1: color!(0x0067C0),
            dark2: color!(0x003E92),
            dark3: color!(0x001A68),
        }
    }
}

impl Accent {
    /// Derives the shades from a color of your own (a brand color, say). Windows calculates them a little differently; for the
    /// color set in Windows use [`crate::system::accent`].
    pub fn from_color(base: Color) -> Self {
        let toward = |target: Color, t: f32| mix(base, target, t);
        Self {
            light3: toward(Color::WHITE, 0.65),
            light2: toward(Color::WHITE, 0.45),
            light1: toward(Color::WHITE, 0.2),
            base,
            dark1: toward(Color::BLACK, 0.15),
            dark2: toward(Color::BLACK, 0.4),
            dark3: toward(Color::BLACK, 0.6),
        }
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let m = |x: f32, y: f32| x + (y - x) * t;
    Color::from_rgb(m(a.r, b.r), m(a.g, b.g), m(a.b, b.b))
}

/// Relative luminance as defined by WCAG
fn luminance(c: Color) -> f32 {
    let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * l(c.r) + 0.7152 * l(c.g) + 0.0722 * l(c.b)
}

fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Black or white, whichever reads better on `fill`. White is preferred as long as it stays readable.
fn text_on(fill: Color) -> Color {
    if contrast(fill, Color::WHITE) >= 4.5 || luminance(fill) < 0.18 {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

/// All colors the styles need. The names of the WinUI resources are given.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub struct Colors {
    pub dark: bool,
    /// SolidBackgroundFillColorBase: window, title bar and sidebar
    pub background: Color,
    /// LayerFillColorDefault: the content area next to the sidebar
    pub layer: Color,
    /// CardBackgroundFillColorDefault, -Secondary
    pub card: Color,
    pub card_secondary: Color,
    /// CardStrokeColorDefault
    pub card_stroke: Color,
    /// Fill of menus and dialogs
    pub flyout: Color,
    pub flyout_stroke: Color,
    /// DividerStrokeColorDefault
    pub divider: Color,
    /// TextFillColorPrimary, -Secondary, -Tertiary, -Disabled
    pub text: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    pub text_disabled: Color,
    /// ControlFillColorDefault, -Secondary (hovered), -Tertiary (pressed), -Disabled
    pub control: Color,
    pub control_hover: Color,
    pub control_pressed: Color,
    pub control_disabled: Color,
    /// ControlFillColorInputActive: a text field with the caret in it
    pub control_input_active: Color,
    /// ControlStrokeColorDefault
    pub control_stroke: Color,
    /// ControlStrongStrokeColorDefault, -Disabled
    pub strong_stroke: Color,
    pub strong_stroke_disabled: Color,
    /// ControlAltFillColorSecondary, -Tertiary: unchecked checkboxes and toggle switches
    pub alt: Color,
    pub alt_hover: Color,
    /// ControlSolidFillColorDefault: the ring around the slider handle
    pub solid: Color,
    /// SubtleFillColorSecondary, -Tertiary
    pub subtle_hover: Color,
    pub subtle_pressed: Color,
    /// AccentFillColorDefault, -Disabled
    pub accent: Color,
    pub accent_disabled: Color,
    /// AccentTextFillColorPrimary: links
    pub accent_text: Color,
    /// TextOnAccentFillColorPrimary, -Disabled
    pub on_accent: Color,
    pub on_accent_disabled: Color,
    /// SystemFillColorSuccess, -Caution, -Critical and their backgrounds
    pub success: Color,
    pub success_bg: Color,
    pub caution: Color,
    pub caution_bg: Color,
    pub critical: Color,
    pub critical_bg: Color,
    /// SystemFillColorAttentionBackground
    pub attention_bg: Color,
    /// SmokeFillColorDefault: the dimming behind dialogs
    pub smoke: Color,
}

/// A color from `0xRRGGBB` and an opacity of `0x00..=0xFF`, the way WinUI states them
fn f(rgb: u32, alpha: u8) -> Color {
    Color::from_rgba8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, f32::from(alpha) / 255.0)
}

const WHITE: u32 = 0xFFFFFF;
const BLACK: u32 = 0x000000;

impl Colors {
    /// The colors for a mode and an accent
    pub fn new(mode: Mode, accent: &Accent) -> Self {
        match mode {
            Mode::Light => Self::light(accent.dark1, accent.dark2),
            Mode::Dark => Self::dark(accent.light2, accent.light3),
        }
    }

    /// The colors for a theme. For a theme made by [`theme`] they are exactly those of [`Colors::new`]; for any other theme
    /// its brightness and primary color are taken over.
    pub fn of(theme: &Theme) -> Self {
        let p = theme.extended_palette();
        if p.is_dark {
            Self::dark(p.primary.base.color, p.primary.strong.color)
        } else {
            Self::light(p.primary.base.color, p.primary.strong.color)
        }
    }

    fn light(accent: Color, accent_text: Color) -> Self {
        Self {
            dark: false,
            background: f(0xF3F3F3, 0xFF),
            layer: f(WHITE, 0x80),
            card: f(WHITE, 0xB3),
            card_secondary: f(0xF6F6F6, 0x80),
            card_stroke: f(BLACK, 0x0F),
            flyout: f(0xFCFCFC, 0xFF),
            flyout_stroke: f(BLACK, 0x0F),
            divider: f(BLACK, 0x0F),
            text: f(BLACK, 0xE4),
            text_secondary: f(BLACK, 0x9E),
            text_tertiary: f(BLACK, 0x72),
            text_disabled: f(BLACK, 0x5C),
            control: f(WHITE, 0xB3),
            control_hover: f(0xF9F9F9, 0x80),
            control_pressed: f(0xF9F9F9, 0x4D),
            control_disabled: f(0xF9F9F9, 0x4D),
            control_input_active: f(WHITE, 0xFF),
            control_stroke: f(BLACK, 0x18),
            strong_stroke: f(BLACK, 0x9C),
            strong_stroke_disabled: f(BLACK, 0x37),
            alt: f(BLACK, 0x06),
            alt_hover: f(BLACK, 0x0F),
            solid: f(WHITE, 0xFF),
            subtle_hover: f(BLACK, 0x09),
            subtle_pressed: f(BLACK, 0x06),
            accent,
            accent_disabled: f(BLACK, 0x37),
            accent_text,
            on_accent: text_on(accent),
            on_accent_disabled: f(WHITE, 0xFF),
            success: f(0x0F7B0F, 0xFF),
            success_bg: f(0xDFF6DD, 0xFF),
            caution: f(0x9D5D00, 0xFF),
            caution_bg: f(0xFFF4CE, 0xFF),
            critical: f(0xC42B1C, 0xFF),
            critical_bg: f(0xFDE7E9, 0xFF),
            attention_bg: f(0xF6F6F6, 0x80),
            smoke: f(BLACK, 0x4D),
        }
    }

    fn dark(accent: Color, accent_text: Color) -> Self {
        Self {
            dark: true,
            background: f(0x202020, 0xFF),
            layer: f(0x3A3A3A, 0x4C),
            card: f(WHITE, 0x0D),
            card_secondary: f(WHITE, 0x08),
            card_stroke: f(BLACK, 0x19),
            flyout: f(0x2C2C2C, 0xFF),
            flyout_stroke: f(BLACK, 0x33),
            divider: f(WHITE, 0x15),
            text: f(WHITE, 0xFF),
            text_secondary: f(WHITE, 0xC5),
            text_tertiary: f(WHITE, 0x87),
            text_disabled: f(WHITE, 0x5D),
            control: f(WHITE, 0x0F),
            control_hover: f(WHITE, 0x15),
            control_pressed: f(WHITE, 0x08),
            control_disabled: f(WHITE, 0x0B),
            control_input_active: f(0x1E1E1E, 0xB3),
            control_stroke: f(WHITE, 0x12),
            strong_stroke: f(WHITE, 0x9A),
            strong_stroke_disabled: f(WHITE, 0x28),
            alt: f(BLACK, 0x19),
            alt_hover: f(WHITE, 0x0B),
            solid: f(0x454545, 0xFF),
            subtle_hover: f(WHITE, 0x0F),
            subtle_pressed: f(WHITE, 0x0A),
            accent,
            accent_disabled: f(WHITE, 0x28),
            accent_text,
            on_accent: text_on(accent),
            on_accent_disabled: f(WHITE, 0x87),
            success: f(0x6CCB5F, 0xFF),
            success_bg: f(0x393D1B, 0xFF),
            caution: f(0xFCE100, 0xFF),
            caution_bg: f(0x433519, 0xFF),
            critical: f(0xFF99A4, 0xFF),
            critical_bg: f(0x442726, 0xFF),
            attention_bg: f(WHITE, 0x08),
            smoke: f(BLACK, 0x4D),
        }
    }
}

/// An iced theme in the colors of Windows 11. Widgets without a style of their own match it in color too.
pub fn theme(mode: Mode, accent: &Accent) -> Theme {
    let c = Colors::new(mode, accent);
    let palette = Palette {
        background: c.background,
        text: c.text,
        primary: c.accent,
        success: c.success,
        warning: c.caution,
        danger: c.critical,
    };
    let name = if c.dark { "Windows 11 Dark" } else { "Windows 11 Light" };
    Theme::custom_with_fn(name, palette, move |p| {
        let mut e = Extended::generate(p);
        e.is_dark = c.dark;
        e.background.base = Pair {
            color: c.background,
            text: c.text,
        };
        // `Colors::of` reads these two back
        e.primary.base = Pair {
            color: c.accent,
            text: c.on_accent,
        };
        e.primary.strong = Pair {
            color: c.accent_text,
            text: c.on_accent,
        };
        e
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_and_colors_belong_together() {
        for mode in [Mode::Light, Mode::Dark] {
            for accent in [Accent::default(), Accent::from_color(color!(0xE81123)), Accent::from_color(color!(0xFFB900))] {
                assert_eq!(Colors::of(&theme(mode, &accent)), Colors::new(mode, &accent));
            }
        }
    }

    #[test]
    fn text_on_accent_is_readable() {
        for base in [0x0078D4, 0xE81123, 0xFFB900, 0x107C10, 0x000000, 0xFFFFFF, 0x767676, 0x8E8CD8] {
            for mode in [Mode::Light, Mode::Dark] {
                let c = Colors::new(mode, &Accent::from_color(f(base, 0xFF)));
                assert!(
                    contrast(c.accent, c.on_accent) >= 4.5,
                    "{base:06X} {mode:?}: {}",
                    contrast(c.accent, c.on_accent)
                );
            }
        }
    }
}
