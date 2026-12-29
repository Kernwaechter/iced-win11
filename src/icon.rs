//! Icons from "Segoe Fluent Icons".

use crate::typography::ICON_FONT;
use iced::widget::{Text, text};
use iced::{Element, Pixels, Theme};

/// A glyph from the font "Segoe Fluent Icons". The common ones exist as constants, every other one is available through its code:
/// `Icon('\u{E99A}')`. All codes are listed in Microsoft's documentation under "Segoe Fluent Icons font".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Icon(pub char);

macro_rules! icons {
    ($($name:ident = $code:literal),* $(,)?) => {
        #[allow(missing_docs)]
        impl Icon {
            $(pub const $name: Icon = Icon($code);)*
            /// All named icons, for an overview for example
            pub const ALL: &'static [(&'static str, Icon)] = &[$((stringify!($name), Icon::$name)),*];
        }
    };
}

icons! {
    MENU = '\u{E700}', HOME = '\u{E80F}', SETTINGS = '\u{E713}', SEARCH = '\u{E721}',
    ADD = '\u{E710}', DELETE = '\u{E74D}', EDIT = '\u{E70F}', SAVE = '\u{E74E}',
    REFRESH = '\u{E72C}', CLOSE = '\u{E711}', CHECK = '\u{E73E}', MORE = '\u{E712}',
    CHEVRON_DOWN = '\u{E70D}', CHEVRON_UP = '\u{E70E}', CHEVRON_LEFT = '\u{E76B}', CHEVRON_RIGHT = '\u{E76C}',
    BACK = '\u{E72B}', FORWARD = '\u{E72A}', FOLDER = '\u{E8B7}', FOLDER_OPEN = '\u{E838}',
    DOCUMENT = '\u{E8A5}', PERSON = '\u{E77B}', PEOPLE = '\u{E716}', MAIL = '\u{E715}',
    GLOBE = '\u{E774}', DOWNLOAD = '\u{E896}', UPLOAD = '\u{E898}', INFO = '\u{E946}',
    WARNING = '\u{E7BA}', ERROR = '\u{E783}', HELP = '\u{E897}', COMPLETED = '\u{E930}',
    CLOUD = '\u{E753}', LOCK = '\u{E72E}', UNLOCK = '\u{E785}', KEY = '\u{E8D7}',
    NETWORK = '\u{E968}', MONITOR = '\u{E7F4}', CALENDAR = '\u{E787}', HISTORY = '\u{E823}',
    COPY = '\u{E8C8}', PASTE = '\u{E77F}', CUT = '\u{E8C6}', SHARE = '\u{E72D}',
    STAR = '\u{E734}', STAR_FILLED = '\u{E735}', SUN = '\u{E706}', MOON = '\u{E708}',
    COLOR = '\u{E790}', SHIELD = '\u{EA18}', DIAGNOSTIC = '\u{E9D9}', REPORT = '\u{E9F9}',
    CHART = '\u{E9D2}', HARD_DRIVE = '\u{EDA2}', USB = '\u{E88E}', TERMINAL = '\u{E756}',
    CODE = '\u{E943}', PLAY = '\u{E768}', PAUSE = '\u{E769}', STOP = '\u{E71A}',
    PIN = '\u{E718}', FILTER = '\u{E71C}', SORT = '\u{E8CB}', PRINT = '\u{E749}',
    TAG = '\u{E8EC}', CAMERA = '\u{E722}', MUSIC = '\u{E8D6}', LINK = '\u{E71B}',
    OPEN_IN_NEW_WINDOW = '\u{E8A7}',
}

impl Icon {
    /// As a text widget in the default size of 16; color and size can be adjusted further
    pub fn text<'a>(self) -> Text<'a, Theme> {
        self.size(16.0)
    }

    /// As a text widget in a given size (16, 20, 24, 32, 40, 48 and 64 are drawn crisply)
    pub fn size<'a>(self, size: impl Into<Pixels>) -> Text<'a, Theme> {
        // Line height equals font size, so the icon sits exactly in its square
        text(self.0).font(ICON_FONT).size(size).line_height(1.0).shaping(text::Shaping::Basic)
    }
}

impl<'a, M: 'a> From<Icon> for Element<'a, M> {
    fn from(icon: Icon) -> Self {
        icon.text().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_appears_only_once() {
        for (i, (name, icon)) in Icon::ALL.iter().enumerate() {
            assert!(Icon::ALL[i + 1..].iter().all(|(_, other)| other != icon), "{name} appears twice");
        }
    }
}
