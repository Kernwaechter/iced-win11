//! Mica: the slightly translucent window backdrop of Windows 11, which can be switched off.
//!
//! ```no_run
//! use iced_win11::mica;
//!
//! fn view(_: &()) -> iced::Element<'_, ()> {
//!     iced::widget::text("Hello").into()
//! }
//!
//! fn main() -> iced::Result {
//!     // at the very beginning, before iced starts
//!     let available = mica::prepare();
//!     iced::application(|| (), |_: &mut (), _: ()| {}, view)
//!         .transparent(available)
//!         .style(mica::style)
//!         .run()
//! }
//! ```
//!
//! At startup and whenever the setting changes, [`set`] returns the `Task` to run.
//!
//! Mica needs Windows 11 22H2 or later and Vulkan, because with DirectX 12 a window of iced 0.14 stays black. If either is
//! missing, [`prepare`] returns `false` and everything stays as without Mica, with a solid background.

use crate::colors::Colors;
use crate::system;
use iced::{Color, Task, Theme};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static READY: AtomicBool = AtomicBool::new(false);
static ON: AtomicBool = AtomicBool::new(false);

/// Checks whether Mica works here and, if so, tells iced to use Vulkan (environment variable `WGPU_BACKEND`, which programs
/// started by the app inherit). Call it at the very beginning of `main`. Whoever sets a different `WGPU_BACKEND` keeps it and
/// gets no Mica.
pub fn prepare() -> bool {
    #[cfg(all(windows, feature = "mica"))]
    if !is_available() && supported() {
        // SAFETY: On Windows setting environment variables is always safe, even with several threads
        unsafe { std::env::set_var("WGPU_BACKEND", "vulkan") };
        READY.store(true, Relaxed);
    }
    is_available()
}

#[cfg(all(windows, feature = "mica"))]
fn supported() -> bool {
    let differs = |name, value: &str| std::env::var(name).is_ok_and(|v| !v.eq_ignore_ascii_case(value));
    // Windows knows the backdrop as a setting from build 22621 on
    if differs("WGPU_BACKEND", "vulkan") || differs("ICED_BACKEND", "wgpu") || system::build() < 22621 {
        return false;
    }
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..Default::default()
    });
    instance
        .enumerate_adapters(wgpu::Backends::VULKAN)
        .iter()
        .any(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
}

/// Whether [`prepare`] succeeded, so that Mica can be switched on
pub fn is_available() -> bool {
    READY.load(Relaxed)
}

/// Whether Mica is currently switched on
pub fn is_on() -> bool {
    ON.load(Relaxed)
}

/// Switches Mica on or off and styles the title bar along the way (use it in place of [`system::style_window`] there).
/// Without a successful [`prepare`] Mica stays off.
pub fn set<M: Send + 'static>(on: bool, theme: Theme) -> Task<M> {
    ON.store(on && is_available(), Relaxed);
    system::style_window(theme)
}

/// The application style: `.style(mica::style)`. With Mica the window background is transparent, otherwise the theme's color.
pub fn style<S>(_state: &S, theme: &Theme) -> iced::theme::Style {
    let c = Colors::of(theme);
    iced::theme::Style {
        background_color: if is_on() { Color::TRANSPARENT } else { c.background },
        text_color: c.text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_preparation_everything_stays_opaque() {
        let theme = crate::theme(crate::Mode::Light, &crate::Accent::default());
        let _: Task<()> = set(true, theme.clone());
        assert!(!is_on());
        assert_eq!(style(&(), &theme).background_color.a, 1.0);
    }
}
