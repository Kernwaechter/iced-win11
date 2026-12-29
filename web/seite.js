// Gemeinsam für Startseite und Handbuch: Syntaxfarben, Kopierknöpfe, Downloads und der gemerkte Modus.
{
const en = document.documentElement.lang === 'en';
const t = (de, english) => en ? english : de;
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');

// Reihenfolge zählt: Kommentare und Zeichenketten zuerst, damit in ihnen nichts weiter eingefärbt wird.
const RUST = [
  ['k', /\/\/.*/],
  ['s', /"(?:\\[\s\S]|[^"\\])*"|'(?:\\u\{[0-9A-Fa-f]+\}|\\.|[^'\\\n])'/],
  ['a', /#!?\[[^\]\n]*\]/],
  ['l', /'[a-z_]\w*/],
  ['z', /\b(?:0x[0-9A-Fa-f_]+|\d[\d_]*(?:\.\d+)?(?:_?(?:f32|f64|u8|u16|u32|i32|usize))?)\b/],
  ['w', /\b(?:as|async|await|break|const|continue|crate|dyn|else|enum|extern|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|Self|static|struct|super|trait|true|type|unsafe|use|where|while)\b/],
  ['m', /\b[a-z_]\w*!(?!=)/],
  ['t', /\b(?:[A-Z]\w*|bool|char|str|f32|f64|u8|u16|u32|u64|i32|i64|usize)\b/],
  ['f', /\b[a-z_]\w*(?=\s*(?:\(|::<))/],
  ['', /[A-Za-z_]\w*/],
];
const TOML = [
  ['k', /#.*/],
  ['s', /"(?:\\.|[^"\\\n])*"/],
  ['t', /^\[[^\]\n]*\]/],
  ['f', /[\w-]+(?=\s*=)/],
  ['w', /\b(?:true|false)\b/],
  ['z', /\b\d+(?:\.\d+)?\b/],
];

function faerben(text, regeln) {
  const suche = new RegExp(regeln.map(r => `(${r[1].source})`).join('|'), 'gm');
  let aus = '', ende = 0;
  for (const t of text.matchAll(suche)) {
    const art = regeln[t.slice(1).findIndex(g => g !== undefined)][0];
    aus += esc(text.slice(ende, t.index)) + (art ? `<span class="c-${art}">${esc(t[0])}</span>` : esc(t[0]));
    ende = t.index + t[0].length;
  }
  return aus + esc(text.slice(ende));
}

for (const pre of document.querySelectorAll('pre')) {
  const toml = pre.id === 'toml' || pre.classList.contains('language-toml');
  pre.innerHTML = faerben(pre.textContent, toml ? TOML : RUST);
}

for (const c of document.querySelectorAll('.code')) {
  const k = document.createElement('button'); k.type = 'button'; k.textContent = t('Kopieren', 'Copy');
  k.onclick = async () => {
    try { await navigator.clipboard.writeText(c.querySelector('pre').textContent); k.textContent = t('Kopiert', 'Copied'); }
    catch { getSelection().selectAllChildren(c.querySelector('pre')); k.textContent = t('Markiert, Strg+C', 'Selected, Ctrl+C'); }
    setTimeout(() => k.textContent = t('Kopieren', 'Copy'), 1800);
  };
  c.append(k);
}

// Der auf der Startseite gewählte Modus gilt auch im Handbuch.
try {
  const modus = localStorage.getItem('modus');
  if (modus) document.documentElement.dataset.theme = modus;
  for (const [id, wert] of [['hell', 'light'], ['dunkel', 'dark']])
    document.getElementById(id)?.addEventListener('click', () => localStorage.setItem('modus', wert));
} catch {}

}
