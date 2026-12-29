# Erzeugt die Handbuchseiten beider Sprachen (Text von rustdoc, Rahmen der Website) und die Markdown-Dateien zum
# Herunterladen. Englisch ist docs/handbook.md, Deutsch web/handbuch.de.md.
$web = $PSScriptRoot
$crate = Split-Path $web
$utf = New-Object Text.UTF8Encoding $false
$temp = Join-Path $env:TEMP 'iced-win11-handbuch'

foreach ($s in @(
    @{ quelle = "$web\handbuch.de.md"; vorlage = 'handbuch.vorlage.html'; seite = 'handbuch.html'; md = 'iced-win11-handbuch.md' },
    @{ quelle = "$crate\docs\handbook.md"; vorlage = 'handbuch.en.vorlage.html'; seite = 'handbuch.en.html'; md = 'iced-win11-handbook.md' }
)) {
    $quelle = [IO.File]::ReadAllText($s.quelle, $utf)

    # Zum Herunterladen: ohne die Zeilen, die rustdoc in Beispielen versteckt ("# ..." in rust-Blöcken)
    $inRust = $false
    $zeilen = foreach ($z in $quelle -split "`r?`n") {
        if ($z -match '^```') { $inRust = -not $inRust -and $z -match '^```rust'; $z; continue }
        if ($inRust -and $z -match '^\s*#(\s|$)') { continue }
        $z
    }
    [IO.File]::WriteAllText("$web\$($s.md)", ($zeilen -join "`n"), $utf)

    & "$HOME\.cargo\bin\rustdoc.exe" --edition 2024 --markdown-no-toc --crate-name handbuch -o $temp $s.quelle
    if ($LASTEXITCODE) { throw 'rustdoc' }
    $roh = [IO.File]::ReadAllText("$temp\$([IO.Path]::GetFileNameWithoutExtension($s.quelle)).html", $utf)
    $text = [regex]::Match($roh, '(?s)<h1 class="title">.*(?=</body>)').Value
    if (-not $text) { throw 'Aufbau der rustdoc-Ausgabe unbekannt' }
    $text = $text -replace '<a class="doc-anchor"[^>]*>[^<]*</a>', ''
    # Das Inhaltsverzeichnis im Text ersetzt die Leiste am Rand
    $text = ([regex]'(?s)<ol>.*?</ol>').Replace($text, '', 1)
    $inhalt = [regex]::Matches($text, '<h2 id="([^"]+)">(.*?)</h2>') | ForEach-Object { "<a href=`"#$($_.Groups[1].Value)`">$($_.Groups[2].Value)</a>" }

    $vorlage = [IO.File]::ReadAllText("$web\$($s.vorlage)", $utf)
    [IO.File]::WriteAllText("$web\$($s.seite)", $vorlage.Replace('<!--inhalt-->', $inhalt -join "`n").Replace('<!--text-->', $text), $utf)
    "$($s.seite): $(@($inhalt).Count) Kapitel"
}
