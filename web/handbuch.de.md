# Handbuch

iced-win11 gibt Anwendungen mit [iced](https://iced.rs) 0.14 das Aussehen und Verhalten von Windows 11. Dieses Handbuch
beschreibt alle Funktionen. Die Signaturen im Einzelnen stehen in der API-Dokumentation (`cargo doc --open`).

1. [Einbinden](#einbinden)
2. [Die erste App](#die-erste-app)
3. [Farben und Theme](#farben-und-theme)
4. [Schrift](#schrift)
5. [Symbole](#symbole)
6. [Knöpfe](#knöpfe)
7. [Eingaben](#eingaben)
8. [Seiten, Karten und Einstellungen](#seiten-karten-und-einstellungen)
9. [Meldungen und Dialoge](#meldungen-und-dialoge)
10. [Seitenleiste](#seitenleiste)
11. [Stile für eigene Widgets](#stile-für-eigene-widgets)
12. [Tastatur](#tastatur)
13. [Übergänge](#übergänge)
14. [Mica](#mica)
15. [Anbindung an Windows](#anbindung-an-windows)
16. [Grenzen und Fehlersuche](#grenzen-und-fehlersuche)

## Einbinden

Das Crate ist noch nicht auf crates.io. Binde es über seinen Pfad ein und wähle bei iced den Renderer:

```toml
[dependencies]
iced = { version = "0.14", features = ["crisp"] }
iced-win11 = { path = "../iced-win11" }
```

| Feature | Wirkung |
|---|---|
| `mica` (Vorgabe) | Modul `mica`; bringt `wgpu` mit Vulkan mit |
| `wayland` (Vorgabe) | nur unter Linux von Belang |
| `x11` | nur unter Linux von Belang |

Ohne Mica: `default-features = false`, unter Linux dann `wayland` oder `x11` angeben. Das Crate schaltet bei iced `web-colors`
ein, weil die halbdurchsichtigen Fluent-Farben nur so stimmen. Das gilt dann für die ganze App. Nötig ist Rust ab 1.88.

## Die erste App

Eine vollständige Anwendung mit Seitenleiste, Theme aus Windows, Titelleiste und Tastaturbedienung:

```rust,no_run
use iced::{Element, Subscription, Task, Theme};
use iced_win11::keyboard::{self, Action};
use iced_win11::{FONT, Icon, Mode, Navigation, system, theme, widgets as w};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Home,
    Settings,
}

#[derive(Debug, Clone)]
enum Message {
    Go(Page),
    ToggleSidebar,
    System(Mode),
    Key(Action),
}

struct App {
    page: Page,
    compact: bool,
    mode: Mode,
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let app = Self { page: Page::Home, compact: false, mode: system::mode() };
        let title_bar = system::style_window(app.theme());
        (app, title_bar)
    }

    fn theme(&self) -> Theme {
        theme(self.mode, &system::accent())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::ToggleSidebar => self.compact = !self.compact,
            Message::System(mode) => {
                self.mode = mode;
                return system::style_window(self.theme());
            }
            Message::Key(action) => return keyboard::navigate(action),
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let content = match self.page {
            Page::Home => w::page("Home", w::accent_button("Go").on_press(Message::ToggleSidebar)),
            Page::Settings => w::page("Settings", w::button("Back").on_press(Message::Go(Page::Home))),
        };
        Navigation::new(&self.page, Message::Go)
            .compact(self.compact, Message::ToggleSidebar)
            .item(Icon::HOME, "Home", Page::Home)
            .footer_item(Icon::SETTINGS, "Settings", Page::Settings)
            .content(content)
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([system::mode_changes().map(Message::System), keyboard::listen().map(Message::Key)])
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(FONT)
        .run()
}
```

Damit beim Start kein Konsolenfenster erscheint, gehört in `main.rs` ganz oben
`#![cfg_attr(windows, windows_subsystem = "windows")]`.

## Farben und Theme

`theme(mode, &accent)` liefert ein normales `iced::Theme` mit den Farben von WinUI. `Mode` ist `Light` oder `Dark`.
`Accent` hält die Akzentfarbe in sieben Stufen, wie Windows sie führt:

```rust
use iced_win11::{Accent, Mode, theme};

let standard = Accent::default(); // the blue of Windows 11
let brand = Accent::from_color(iced::color!(0x107C10)); // from your brand color
let system = iced_win11::system::accent(); // as set in Windows
let dark = theme(Mode::Dark, &brand);
# let _ = (standard, system, dark);
```

Für eigene Widgets liefert `Colors::of(theme)` alle Farben, benannt nach ihrer Aufgabe (`background`, `card`, `text`,
`text_secondary`, `accent`, `critical` und weitere):

```rust
use iced::widget::container;
use iced_win11::Colors;

fn highlighted(theme: &iced::Theme) -> container::Style {
    let c = Colors::of(theme);
    container::Style { background: Some(c.card.into()), text_color: Some(c.text), ..Default::default() }
}
```

## Schrift

`FONT` ist „Segoe UI Variable“ und gehört als `.default_font(FONT)` an die Anwendung. Das Modul `typography` hat die
Schriftgrade von Windows 11:

| Funktion | Windows-Name | Größe |
|---|---|---|
| `typography::caption` | Caption | 12 |
| `typography::body` | Body | 14 |
| `typography::body_strong` | Body Strong | 14, halbfett |
| `typography::subtitle` | Subtitle | 20, halbfett |
| `typography::title` | Title | 28, halbfett |
| `typography::title_large` | Title Large | 40, halbfett |

```rust
use iced_win11::{style, typography};
# #[derive(Clone)] enum Message {}
let line: iced::widget::Text<'_> = typography::caption("Last saved: today").style(style::text_secondary);
```

`typography::SEMIBOLD` und `typography::ICON_FONT` sind die zugehörigen Schriftarten für eigene Texte.

## Symbole

`Icon` ist ein Zeichen aus „Segoe Fluent Icons“. Die gängigen sind Konstanten (`Icon::SAVE`), alle stehen in
`Icon::ALL`, jedes andere geht über seinen Code.

```rust
use iced::Element;
use iced_win11::Icon;
# #[derive(Clone)] enum Message {}
let small: Element<'_, Message> = Icon::FOLDER.into();
let large = Icon::CLOUD.size(32.0);
let rare = Icon('\u{E99A}').text();
# let _ = (small, large, rare);
```

Scharf gezeichnet sind die Größen 16, 20, 24, 32, 40, 48 und 64.

## Knöpfe

| Funktion | Ergebnis |
|---|---|
| `w::button(text)` | normaler Knopf |
| `w::accent_button(text)` | die eine Hauptaktion |
| `w::button_with_icon(icon, text)` | Symbol vor der Beschriftung |
| `w::icon_button(icon, hinweis, Option<M>)` | quadratisch, mit Hinweis unter der Maus |
| `w::Button::new(inhalt)` | Knopf um beliebigen Inhalt |
| `w::dialog_button(text, nachricht)` | mittige Beschriftung bei voller Breite |

Ein `Button` kennt `on_press`, `on_press_maybe`, `style`, `width`, `height`, `padding` und `clip`. Ohne Nachricht ist er
ausgegraut.

```rust
use iced::widget::row;
use iced_win11::{Icon, style, widgets as w};
# #[derive(Clone)] enum Message { Save, Delete }
let has_selection = false;
let bar: iced::widget::Row<'_, Message> = row![
    w::accent_button("Save").on_press(Message::Save),
    w::button("Delete").style(style::danger_button).on_press_maybe(has_selection.then_some(Message::Delete)),
    w::icon_button(Icon::REFRESH, "Refresh", Some(Message::Save)),
]
.spacing(8);
```

`w::with_tooltip(element, "Text", tooltip::Position::Top)` gibt jedem Element einen Hinweis unter der Maus.

## Eingaben

| Funktion | Meldet über | Ergebnis |
|---|---|---|
| `w::text_field(platzhalter, wert)` | `on_input` | `TextInput` von iced |
| `w::search_field(platzhalter, wert)` | `on_input` | Textfeld mit Lupe |
| `w::checkbox(text, an)` | `on_toggle` | Kästchen |
| `w::toggle_switch(an)` | `on_toggle` | Schalter, Beschriftung über `label` |
| `w::radio(text, wert, gewaehlt, f)` | `f(wert)` | eine von mehreren Möglichkeiten |
| `w::slider(bereich, wert, f)` | `f(wert)` | Schieberegler, Schrittweite über `step` |
| `w::pick_list(werte, gewaehlt, f)` | `f(wert)` | Klappliste, Breite über `width` |

Ohne `on_input` oder `on_toggle` ist das Element ausgegraut. Den Zustand hält immer die Anwendung.

```rust
use iced::widget::column;
use iced_win11::widgets as w;
# #[derive(Clone)]
# enum Message { Name(String), Notify(bool), Interval(u8), Volume(f32), Language(&'static str) }
# struct App { name: String, notify: bool, interval: u8, volume: f32, language: &'static str }
fn form(app: &App) -> iced::widget::Column<'_, Message> {
    column![
        w::text_field("Name", &app.name).on_input(Message::Name),
        w::checkbox("Notify me", app.notify).on_toggle(Message::Notify),
        w::toggle_switch(app.notify).label("On").on_toggle(Message::Notify),
        w::radio("Daily", 1, Some(app.interval), Message::Interval),
        w::radio("Weekly", 7, Some(app.interval), Message::Interval),
        w::slider(0.0..=100.0, app.volume, Message::Volume).step(5.0_f32),
        w::pick_list(["English", "Deutsch"], Some(app.language), Message::Language).width(180),
    ]
    .spacing(12)
}
```

`w::progress_bar(anteil)` zeigt einen Fortschrittsbalken, `anteil` läuft von 0 bis 1.

## Seiten, Karten und Einstellungen

| Funktion | Aufgabe |
|---|---|
| `w::page(titel, inhalt)` | große Überschrift, rollbarer Inhalt, höchstens 1000 Punkt breit |
| `w::section(titel)` | Zwischenüberschrift |
| `w::card(inhalt)` | abgesetzte Fläche |
| `w::divider()` | Linie |
| `w::scroll_area(inhalt)` | rollbarer Bereich mit schmalem Balken |
| `w::setting(icon, titel, beschreibung, element)` | Zeile mit Bedienelement rechts |
| `w::expander(icon, titel, beschreibung, offen, nachricht, inhalt)` | Bereich zum Auf- und Zuklappen |

Ob ein Bereich offen ist, merkt sich die Anwendung. `w::HEIGHT` ist die übliche Höhe von Bedienelementen (32).

```rust
use iced::widget::column;
use iced_win11::{Icon, typography, widgets as w};
# #[derive(Clone)] enum Message { Autostart(bool), Expand }
# struct App { autostart: bool, expanded: bool }
fn settings(app: &App) -> iced::Element<'_, Message> {
    w::page(
        "Settings",
        column![
            w::section("Behavior"),
            w::setting(Icon::HISTORY, "Autostart", "Start with Windows", w::toggle_switch(app.autostart).on_toggle(Message::Autostart)),
            w::expander(Icon::INFO, "More", "", app.expanded, Message::Expand, typography::body("Further details")),
        ]
        .spacing(4),
    )
}
```

## Meldungen und Dialoge

`w::info_bar(art, titel, text, schliessen)` ist ein Band über die ganze Breite. `Severity` ist `Info`, `Success`, `Warning` oder
`Error`. Mit `Some(nachricht)` bekommt es ein X.

`w::dialog(ansicht, offen, titel, inhalt, knoepfe)` legt einen Dialog über die Ansicht. Er gehört **immer** in die Ansicht,
`offen` sagt, ob er zu sehen ist, nur so kann er ausblenden. Offen sperrt er alles dahinter für Maus und Tastatur. Während er
verschwindet, zeigt er noch, was die App ihm gibt, leere Titel und Text also nicht gleichzeitig. Der wichtigste Knopf gehört
nach links.

```rust
use iced_win11::widgets::{self as w, Severity};
use iced_win11::{style, typography};
# #[derive(Clone)] enum Message { Delete, Cancel }
# struct App { confirm: bool }
fn view(app: &App) -> iced::Element<'_, Message> {
    let content = w::info_bar(Severity::Warning, "Low disk space", "4 GB left.", None);
    w::dialog(
        content,
        app.confirm,
        "Delete file?",
        typography::body("It goes to the Recycle Bin."),
        vec![
            w::dialog_button("Delete", Message::Delete).style(style::accent_button),
            w::dialog_button("Cancel", Message::Cancel),
        ],
    )
}
```

## Seitenleiste

`Navigation` ist der klassische Aufbau: Leiste links, Inhalt rechts. `S` ist ein eigener Typ, der die Seiten benennt.

| Methode | Wirkung |
|---|---|
| `new(&gewaehlt, f)` | offene Seite und Nachricht zum Wechseln |
| `item(icon, name, seite)` | Eintrag |
| `group(name)`, `divider()` | Überschrift oder Linie |
| `footer_item(icon, name, seite)` | Eintrag unten, etwa Einstellungen |
| `compact(schmal, nachricht)` | Menüknopf für die schmale Leiste |
| `back(Option<M>)` | Zurück-Knopf, mit `None` ausgegraut |
| `header(element)` | Platz über den Einträgen, etwa für ein Suchfeld |
| `content(element)` | schließt den Aufbau ab |

Ein Beispiel steht unter [Die erste App](#die-erste-app).

## Stile für eigene Widgets

Die Stile im Modul `style` passen auf die normalen Widgets von iced und heißen wie diese:

```rust
use iced::widget::{button, container};
use iced_win11::style;
# #[derive(Clone)] enum Message { Ok }
let ok = button("OK").style(style::accent_button).on_press(Message::Ok);
let boxed: container::Container<'_, Message> = container(ok).style(style::card);
```

| Widget | Stile |
|---|---|
| `button` | `button`, `accent_button`, `danger_button`, `subtle_button`, `link_button`, `item(selected)`, `clickable_card` |
| `container` | `background`, `content`, `card`, `card_secondary`, `dialog`, `tooltip`, `smoke` |
| `text_input` | `text_input` |
| `checkbox`, `radio`, `toggler` | `checkbox`, `radio`, `toggler` |
| `slider`, `progress_bar` | `slider`, `progress_bar` |
| `pick_list` | `pick_list`, Menü: `menu` |
| `rule`, `scrollable`, `text` | `divider`, `scrollable`, `text_secondary`, `text_accent` |

`style::RADIUS` (4) und `style::RADIUS_LARGE` (8) sind die Eckenradien. Widgets direkt von iced sind nicht per Tab erreichbar.

## Tastatur

Die Bausteine und die Seitenleiste sind ohne Maus bedienbar. Die Anwendung reicht nur die Tasten weiter:

```rust
use iced::{Subscription, Task};
use iced_win11::keyboard::{self, Action};
# #[derive(Clone)] enum Message { Key(Action) }
# struct App { dialog: bool }
fn subscription(_app: &App) -> Subscription<Message> {
    keyboard::listen().map(Message::Key)
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Key(Action::Cancel) => app.dialog = false,
        Message::Key(action) => return keyboard::navigate(action),
    }
    Task::none()
}
```

| Taste | Wirkung |
|---|---|
| Tab, Umschalt+Tab | nächstes oder voriges Element; lange Seiten rollen mit |
| Enter, Leertaste | Knopf auslösen |
| Leertaste | Kästchen, Schalter, Auswahlpunkt |
| Pfeile, Pos1, Ende | Regler und Klappliste (beim Regler auch Bild auf/ab) |
| Escape | meldet `Action::Cancel`, die App entscheidet |

Nach dem Öffnen eines Dialogs setzt `keyboard::navigate(Action::Next)` den Fokus auf den ersten Knopf.
`keyboard::focusable(element, Some(nachricht))` macht eigene Elemente bedienbar, `keyboard::scroll_to_focus()` ist die Operation,
die das Element mit dem Fokus ins Bild rollt.

## Übergänge

Schalter, Seitenleiste, aufklappbare Bereiche, Seitenwechsel und Dialog bewegen sich wie unter Windows 11. Die Anwendung muss
dafür nichts tun. Ist in Windows „Animationseffekte“ abgeschaltet (`system::animations()` liefert `false`), springt alles
sofort um. Eine neue Seite erkennt `w::page` an ihrem Titel.

## Mica

Der durchscheinende Fensterhintergrund von Windows 11 ab 22H2. `mica::prepare()` gehört ganz an den Anfang von `main`: Es
prüft die Voraussetzungen und gibt iced Vulkan vor (Umgebungsvariable `WGPU_BACKEND`, die auch gestartete Programme erben).

```rust,no_run
use iced::{Element, Task, Theme};
use iced_win11::{Accent, Mode, mica, theme};

#[derive(Debug, Clone)]
enum Message {
    Mica(bool),
}

struct App {
    mica: bool,
}

fn app_theme(_: &App) -> Theme {
    theme(Mode::Light, &Accent::default())
}

fn update(app: &mut App, Message::Mica(on): Message) -> Task<Message> {
    app.mica = on;
    mica::set(on, app_theme(app))
}

fn view(app: &App) -> Element<'_, Message> {
    iced_win11::widgets::toggle_switch(app.mica).label("Mica").on_toggle_maybe(mica::is_available().then_some(Message::Mica)).into()
}

fn main() -> iced::Result {
    let available = mica::prepare();
    iced::application(
        move || (App { mica: available }, mica::set(available, theme(Mode::Light, &Accent::default()))),
        update,
        view,
    )
    .theme(app_theme)
    .transparent(available)
    .style(mica::style)
    .run()
}
```

| Funktion | Aufgabe |
|---|---|
| `prepare()` | prüfen und Vulkan vorgeben; `true`, wenn Mica möglich ist |
| `is_available()` | ob `prepare` erfolgreich war |
| `set(an, theme)` | ein- oder ausschalten, richtet auch die Titelleiste ein |
| `is_on()` | ob Mica gerade an ist |
| `style` | Anwendungsstil, mit Mica durchsichtig |

Ist das Fenster nicht aktiv, zeigt Windows selbst eine einfarbige Fläche. Bleibt der Hintergrund auf einem Rechner schwarz,
schaltet die Grafikkarte unter Vulkan nicht durch. Biete deshalb immer einen Schalter an und bereite Mica nicht vor, wenn er
aus ist und bleiben soll.

## Anbindung an Windows

| Funktion in `system` | Ergebnis |
|---|---|
| `mode()` | eingestellter App-Modus |
| `accent()` | eingestellte Akzentfarbe mit allen Stufen |
| `mode_changes()` | Subscription, meldet den Wechsel zwischen hell und dunkel |
| `style_window(theme)` | färbt die Titelleiste des ältesten Fensters |
| `style_window_with_id(id, &theme)` | dasselbe für ein bestimmtes Fenster |
| `animations()` | ob Windows Bewegungen zeigen soll |

Auf anderen Systemen liefern diese Funktionen Standardwerte und tun sonst nichts.

## Grenzen und Fehlersuche

* **Keine Sprachausgabe.** iced 0.14 gibt Narrator oder NVDA nichts weiter.
* **Die Klappliste öffnet sich nicht per Tastatur.** Die Pfeiltasten wählen direkt.
* **Symbole fehlen (leere Kästchen).** „Segoe Fluent Icons“ gibt es ab Windows 11.
* **Farben wirken falsch.** `web-colors` muss aktiv sein; das Crate schaltet es selbst ein.
* **Hintergrund schwarz mit Mica.** Siehe [Mica](#mica).
* **Kein Übergang zu sehen.** In Windows ist „Animationseffekte“ abgeschaltet.
* **Alles ansehen:** `cargo run --example gallery`. Die Galerie kennt `--dark`, `--light`, `--accent=#107C10`,
  `--page=input`, `--compact`, `--no-mica`.
