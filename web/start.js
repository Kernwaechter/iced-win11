// Inhalte und Bedienung der Startseite, für beide Sprachen. Die Sprache steht in <html lang>.
{
const en = document.documentElement.lang === 'en';
const t = (de, english) => en ? english : de;

// Hier die Adressen eintragen, sobald es sie gibt. Leere Einträge bleiben auf der Seite unsichtbar.
// Mit einer Adresse bei `crates` zeigt „Crate einbinden“ automatisch die Version von crates.io.
const LINKS = { repo: 'https://github.com/Kernwaechter/iced-win11', crates: 'https://crates.io/crates/iced-win11', impressum: '', datenschutz: '' };

// Ein neues Werkzeug bekommt hier einen Eintrag. `da: true` hebt es als verfügbar hervor.
const WERKZEUGE = [
  { icon: 'fenster', name: 'iced-win11', stand: 'Version 0.1.0', da: true, text: t('Der Look: Farben, Symbole, Stile, fertige Bausteine und die Seitenleiste für iced 0.14.', 'The look: colors, icons, styles, ready-made widgets and the sidebar for iced 0.14.'), link: ['#loslegen', t('Einbinden', 'Add it')] },
  { icon: 'paket', name: t('Setup und MSIX', 'Setup and MSIX'), stand: t('Geplant', 'Planned'), text: t('Aus deinem fertigen Programm eine Setup-Datei oder ein MSIX-Paket bauen.', 'Turn your finished program into a setup file or an MSIX package.') },
  { icon: 'store', name: t('Store-Begleiter', 'Store helper'), stand: t('Geplant', 'Planned'), text: t('Hilft beim Hochladen deiner App in den Microsoft Store.', 'Helps you upload your app to the Microsoft Store.') },
];

const BAUSTEINE = [
  { icon: 'menue', name: t('Seitenleiste', 'Sidebar'), info: t('Breit oder schmal, mit Gruppen, Fußbereich und Platz für ein Suchfeld', 'Wide or compact, with groups, a footer and room for a search field'), bild: 'symbole', alt: t('App mit schmaler Seitenleiste und einer Übersicht der Symbole', 'App with a compact sidebar and an overview of the icons'),
    code: `Navigation::new(&self.page, Message::Go)
    .compact(self.compact, Message::ToggleSidebar)
    .item(Icon::HOME, "Home", Page::Home)
    .group("Widgets")
    .item(Icon::STAR, "Icons", Page::Icons)
    .footer_item(Icon::SETTINGS, "Settings", Page::Settings)
    .content(content)` },
  { icon: 'zahnrad', name: t('Einstellungsseiten', 'Settings pages'), info: t('Karten mit Symbol, Titel und Bedienelement, dazu aufklappbare Bereiche', 'Cards with icon, title and control, plus expanders'), bild: 'einstellungen', alt: t('Einstellungsseite mit Karten, Auswahlfeld und Schalter', 'Settings page with cards, a drop-down and toggle switches'),
    code: `w::setting(
    Icon::HISTORY,
    "Keep running in the background",
    "The app stays in the notification area when closed",
    w::toggle_switch(self.switch)
        .on_toggle(Message::Switch),
)` },
  { icon: 'info', name: t('Meldungen und Dialoge', 'Messages and dialogs'), info: t('Hinweis, Erfolg, Warnung und Fehler sowie Dialoge, die den Rest sperren', 'Info, success, warning and error, and dialogs that lock everything else'), bild: 'dialog', alt: t('Dialog mit zwei Knöpfen über einer Seite mit farbigen Meldungen', 'Dialog with two buttons over a page with colored messages'),
    code: `w::dialog(
    view,
    self.dialog, // open?
    "Delete file?",
    typography::body("It goes to the Recycle Bin."),
    vec![
        w::dialog_button("Delete", Message::Yes)
            .style(style::accent_button),
        w::dialog_button("Cancel", Message::No),
    ],
)` },
  { icon: 'stift', name: t('Eingaben', 'Input'), info: t('Knöpfe, Text- und Suchfeld, Kästchen, Auswahlpunkt, Schalter, Regler, Klappliste und Fortschritt', 'Buttons, text and search field, checkbox, radio button, toggle switch, slider, drop-down and progress'),
    code: `w::accent_button("Save").on_press(Message::Save)
w::search_field("Search", &self.search).on_input(Message::Search)
w::checkbox("Notify me", self.on).on_toggle(Message::Notify)

// ${t('oder nur der Stil für ein vorhandenes iced-Widget', 'or only the style for an existing iced widget')}
button("OK").style(style::accent_button)` },
  { icon: 'tasten', name: t('Tastatur', 'Keyboard'), info: t('Tab, Enter, Leertaste und Pfeiltasten mit sichtbarem Fokusrahmen, der Dialog hält den Fokus', 'Tab, Enter, space and arrow keys with a visible focus frame; dialogs keep the focus'),
    code: `// subscription
keyboard::listen().map(Message::Key)

// update
Message::Key(Action::Cancel) => self.dialog = false,
Message::Key(action) => return keyboard::navigate(action),` },
  { icon: 'mica', name: 'Mica', info: t('Durchscheinender Fensterhintergrund ab Windows 11 22H2, zur Laufzeit abschaltbar, mit einfarbigem Rückfall', 'Translucent window backdrop from Windows 11 22H2 on, can be switched off at runtime, with a solid fallback'),
    code: `// ${t('ganz am Anfang von main', 'at the very beginning of main')}
let mica = mica::prepare();
iced::application(App::new, App::update, App::view)
    .transparent(mica)
    .style(mica::style)

// ${t('beim Start und bei Änderung der Einstellung', 'at startup and when the setting changes')}
return mica::set(self.wants_mica, self.theme());` },
  { icon: 'gleiten', name: t('Übergänge', 'Transitions'), info: t('Schalter, Seitenleiste, Aufklappen, Seitenwechsel und Dialog bewegen sich wie unter Windows 11 und beachten die Einstellung für Animationen', 'Toggle switches, sidebar, expanders, page changes and dialogs move as in Windows 11 and respect the animation setting'),
    code: `// ${t('nichts zu tun. Nur der Dialog bleibt immer in der Ansicht:', 'nothing to do. Only the dialog always stays in the view:')}
w::dialog(view, self.dialog, title, content, buttons)` },
  { icon: 'farbe', name: t('Farben und Akzent', 'Colors and accent'), info: t('Hell und dunkel, die Akzentfarbe aus Windows oder deine eigene Hausfarbe', 'Light and dark, the accent color from Windows or your own brand color'),
    code: `// ${t('So, wie es in Windows eingestellt ist', 'As set in Windows')}
theme(system::mode(), &system::accent())

// ${t('Mit eigener Farbe; die Schrift darauf wird passend schwarz oder weiß', 'With a color of your own; the text on it turns black or white to match')}
theme(Mode::Dark, &Accent::from_color(color!(0x107C10)))` },
  { icon: 'stern', name: t('Symbole und Schrift', 'Icons and typography'), info: t('Die gängigen Fluent-Symbole mit Namen, alle anderen über ihren Code, dazu die Schriftgrade von Windows', 'The common Fluent icons by name, all others by their code, plus the type ramp of Windows'),
    code: `Icon::SAVE.text()
Icon('\\u{E99A}').size(24)

typography::title("Overview")
typography::caption("Last modified").style(style::text_secondary)` },
];

const ICONS = {
  gleiten: '<path d="M3 6h9M3 10h12M3 14h9M13 3l4 3-4 3"/>',
  mica: '<rect x="3" y="4" width="14" height="12" rx="2"/><path d="M3 8h14M8 16l7-8"/>',
  tasten: '<rect x="2" y="5" width="16" height="10" rx="2"/><path d="M5 8.5h.1M8 8.5h.1M11 8.5h.1M14 8.5h.1M6.5 12h7"/>',
  menue: '<path d="M2.5 5h15M2.5 10h15M2.5 15h15"/>',
  zahnrad: '<path d="M3 6h7M14 6h3M3 14h3M10 14h7"/><circle cx="12" cy="6" r="2"/><circle cx="8" cy="14" r="2"/>',
  info: '<circle cx="10" cy="10" r="7.5"/><path d="M10 9v5M10 6.4v.1"/>',
  stift: '<path d="M3 17l1-4L14 3l3 3L7 16zM12 5l3 3"/>',
  farbe: '<circle cx="10" cy="10" r="7.5"/><path d="M10 2.5v15M10 6l5.500-1M10 10h7.500M10 14l5.500 1"/>',
  stern: '<path d="M10 2.500l2.300 4.800 5.200.700-3.800 3.700.900 5.300-4.600-2.500-4.600 2.500.900-5.300L2.500 8l5.200-.700z"/>',
  fenster: '<rect x="2.500" y="3.500" width="15" height="13" rx="2"/><path d="M2.500 7h15M7 7v9.500"/>',
  paket: '<path d="M10 2.500l7 3.500v8l-7 3.500L3 14V6zM3 6l7 3.500L17 6M10 9.500v8"/>',
  store: '<path d="M3 7h14l-1 10H4zM7 7V5a3 3 0 016 0v2M10 14.500V10M8 12l2-2 2 2"/>',
  winkel: '<path d="M4 7.500l6 6 6-6"/>', haken: '<path d="M4 10.500l4 4 8-9"/>',
};
const icon = n => `<svg class="i" viewBox="0 0 20 20" aria-hidden="true">${ICONS[n]}</svg>`;
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const $ = i => document.getElementById(i);

$('liste').innerHTML = BAUSTEINE.map((b, i) => `<details${i ? '' : ' open'}><summary>${icon(b.icon)}<span><b>${b.name}</b><small>${b.info}</small></span>${icon('winkel')}</summary>
<div class="innen${b.bild ? '' : ' solo'}"><div class="code"><span class="datei">Rust</span><pre>${esc(b.code)}</pre></div>${b.bild ? `<div class="fenster"><img data-bild="${b.bild}" src="bilder/${b.bild}-hell.png" width="1774" height="1105" loading="lazy" alt="${b.alt}"></div>` : ''}</div></details>`).join('');

$('regal').innerHTML = WERKZEUGE.map(w => `<article${w.da ? ' class="da"' : ''}>${icon(w.icon)}<h3>${w.name}</h3><p>${w.text}</p><small>${w.stand}</small>${w.link ? `<p><a href="${w.link[0]}">${w.link[1]}</a></p>` : ''}</article>`).join('');

for (const a of document.querySelectorAll('[data-link]')) { const u = LINKS[a.dataset.link]; if (u) { a.href = u; a.hidden = false; } }
if (LINKS.crates) { $('toml').textContent = '[dependencies]\niced = "0.14"\niced-win11 = "0.1"'; $('hinweis').textContent = t('Trag beide Abhängigkeiten ein.', 'Add both dependencies.'); }

// Die Farben, für die es Bilder gibt (siehe bilder.ps1)
const FARBEN = [['blau', '#0078D4', t('Blau aus Windows', 'Windows blue')], ['rot', '#E81123', t('Rot', 'Red')], ['orange', '#CA5010', 'Orange'], ['gruen', '#107C10', t('Grün', 'Green')], ['petrol', '#038387', t('Petrol', 'Teal')], ['violett', '#8764B8', t('Violett', 'Violet')]];
const root = document.documentElement, nacht = matchMedia('(prefers-color-scheme: dark)');
let farbe = FARBEN[0];
$('farben').innerHTML = FARBEN.map(f => `<button type="button" class="farbe" id="f-${f[0]}" style="--c:${f[1]}" aria-label="${f[2]}" title="${f[2]}">${icon('haken')}</button>`).join('');

function zeige() {
  const dunkel = root.dataset.theme ? root.dataset.theme === 'dark' : nacht.matches, m = dunkel ? 'dunkel' : 'hell';
  root.dataset.akzent = farbe[0]; root.style.setProperty('--a', farbe[1]);
  $('held').src = `bilder/eingaben-${m}-${farbe[0]}.png`;
  for (const i of document.querySelectorAll('[data-bild]')) i.src = `bilder/${i.dataset.bild}-${m}.png`;
  for (const f of FARBEN) $('f-' + f[0]).setAttribute('aria-pressed', f === farbe);
  $('hell').setAttribute('aria-pressed', !dunkel); $('dunkel').setAttribute('aria-pressed', dunkel);
  $('zeile').textContent = `theme(Mode::${dunkel ? 'Dark' : 'Light'}, &${farbe[0] === 'blau' ? 'system::accent()' : `Accent::from_color(color!(0x${farbe[1].slice(1)}))`})`;
}
for (const f of FARBEN) $('f-' + f[0]).onclick = () => { farbe = f; zeige(); };
$('hell').onclick = () => { root.dataset.theme = 'light'; };
$('dunkel').onclick = () => { root.dataset.theme = 'dark'; };
const beobachter = new MutationObserver(zeige); beobachter.observe(root, { attributes: true, attributeFilter: ['data-theme'] });
nacht.addEventListener('change', zeige);
zeige();
}
