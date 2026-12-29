//! Integration with Windows: the chosen mode, the accent color and the title bar.
//!
//! On other systems the functions return default values and do nothing else.

use crate::colors::{Accent, Mode};
use iced::{Subscription, Task, Theme, window};

/// The app mode set in Windows (Settings → Personalization → Colors)
pub fn mode() -> Mode {
    #[cfg(windows)]
    if win::number("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme") == Some(0) {
        return Mode::Dark;
    }
    Mode::Light
}

#[cfg(all(windows, feature = "mica"))]
pub(crate) fn build() -> u32 {
    win::build()
}

/// Whether Windows wants animations (Settings → Accessibility → Visual effects → Animation effects)
pub fn animations() -> bool {
    #[cfg(windows)]
    {
        win::animations()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// The accent color set in Windows, with the shades Windows calculated itself
pub fn accent() -> Accent {
    #[cfg(windows)]
    if let Some(a) = win::bytes("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent", "AccentPalette").and_then(|b| palette(&b)) {
        return a;
    }
    Accent::default()
}

/// `AccentPalette`: eight colors of four bytes each (R, G, B, unused), light to dark; the eighth is not part of the ramp
#[cfg_attr(not(windows), allow(dead_code))]
fn palette(b: &[u8]) -> Option<Accent> {
    if b.len() < 28 {
        return None;
    }
    let f = |i: usize| iced::Color::from_rgb8(b[i * 4], b[i * 4 + 1], b[i * 4 + 2]);
    Some(Accent {
        light3: f(0),
        light2: f(1),
        light1: f(2),
        base: f(3),
        dark1: f(4),
        dark2: f(5),
        dark3: f(6),
    })
}

/// Reports when Windows switches between light and dark
pub fn mode_changes() -> Subscription<Mode> {
    iced::system::theme_changes().map(|m| match m {
        iced::theme::Mode::Dark => Mode::Dark,
        iced::theme::Mode::Light => Mode::Light,
        iced::theme::Mode::None => mode(),
    })
}

/// Colors the title bar of the oldest (usually the only) window to match the theme. Call it at startup and after every change
/// of the theme. The title bar remains the real one of Windows, with snap layouts and rounded corners.
pub fn style_window<M: Send + 'static>(theme: Theme) -> Task<M> {
    window::oldest().and_then(move |id| style_window_with_id(id, &theme))
}

/// Like [`style_window`], for a particular window
pub fn style_window_with_id<M: Send + 'static>(id: window::Id, theme: &Theme) -> Task<M> {
    #[cfg(windows)]
    {
        let c = crate::Colors::of(theme);
        window::run(id, move |w| {
            let mica = crate::mica::is_available().then(crate::mica::is_on);
            win::title_bar(w, c.dark, c.background, mica)
        })
        .discard()
    }
    #[cfg(not(windows))]
    {
        let _ = (id, theme);
        Task::none()
    }
}

#[cfg(windows)]
mod win {
    use iced::window::raw_window_handle::RawWindowHandle;
    use std::ffi::c_void;
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RegGetValueW};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Reads a registry value into `buffer` and returns the number of bytes read
    fn read(root: HKEY, path: &str, name: &str, kind: u32, buffer: &mut [u8]) -> Option<usize> {
        let (p, n) = (wide(path), wide(name));
        let mut len = buffer.len() as u32;
        // SAFETY: The strings are null-terminated, `len` states the real size of the buffer
        let rc = unsafe {
            RegGetValueW(
                root,
                p.as_ptr(),
                n.as_ptr(),
                kind,
                std::ptr::null_mut(),
                buffer.as_mut_ptr() as *mut c_void,
                &mut len,
            )
        };
        (rc == 0).then_some(len as usize)
    }

    pub(super) fn number(path: &str, name: &str) -> Option<u32> {
        let mut b = [0u8; 4];
        (read(HKEY_CURRENT_USER, path, name, RRF_RT_REG_DWORD, &mut b)? == 4).then(|| u32::from_le_bytes(b))
    }

    pub(super) fn bytes(path: &str, name: &str) -> Option<Vec<u8>> {
        let mut b = [0u8; 64];
        let n = read(HKEY_CURRENT_USER, path, name, RRF_RT_REG_BINARY, &mut b)?;
        Some(b[..n].to_vec())
    }

    /// The build number of Windows, 0 if it cannot be read
    #[cfg(feature = "mica")]
    pub(super) fn build() -> u32 {
        let mut b = [0u8; 32];
        let n = read(
            windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
            "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
            "CurrentBuildNumber",
            windows_sys::Win32::System::Registry::RRF_RT_REG_SZ,
            &mut b,
        )
        .unwrap_or(0);
        let units: Vec<u16> = b[..n]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .take_while(|&c| c != 0)
            .collect();
        String::from_utf16_lossy(&units).parse().unwrap_or(0)
    }

    pub(super) fn animations() -> bool {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
        let mut on: i32 = 1;
        // SAFETY: This query writes exactly one BOOL to the given address
        let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut c_void, 0) };
        ok == 0 || on != 0
    }

    /// `mica`: `None` if Mica is not prepared, otherwise whether it should be on
    pub(super) fn title_bar(w: &dyn iced::window::Window, dark: bool, color: iced::Color, mica: Option<bool>) {
        let Ok(RawWindowHandle::Win32(h)) = w.window_handle().map(|h| h.as_raw()) else {
            return;
        };
        let hwnd = h.hwnd.get() as *mut c_void;
        let [r, g, b, _] = color.into_rgba8();
        // With Mica the title bar gets no color of its own (DWMWA_COLOR_DEFAULT)
        let bgr = if mica == Some(true) { 0xFFFF_FFFF } else { u32::from_le_bytes([r, g, b, 0]) };
        let dark = i32::from(dark);
        // SAFETY: The window lives during the call; pointers and sizes belong to the local values.
        // Older Windows versions reject unknown attributes, which has no consequences.
        unsafe {
            DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, &dark as *const i32 as *const c_void, 4);
            DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR as u32, &bgr as *const u32 as *const c_void, 4);
            if let Some(mica) = mica {
                // 1 = no backdrop, 2 = Mica
                let kind: i32 = if mica { 2 } else { 1 };
                DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE as u32, &kind as *const i32 as *const c_void, 4);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_palette_is_read() {
        // The default palette as it is stored in the registry
        let b = [
            0x99, 0xEB, 0xFF, 0, 0x4C, 0xC2, 0xFF, 0, 0x00, 0x91, 0xF8, 0, 0x00, 0x78, 0xD4, 0, 0x00, 0x67, 0xC0, 0, 0x00, 0x3E, 0x92, 0, 0x00, 0x1A, 0x68, 0,
            0xF7, 0x63, 0x0C, 0,
        ];
        assert_eq!(palette(&b), Some(Accent::default()));
        assert_eq!(palette(&b[..20]), None);
    }
}
