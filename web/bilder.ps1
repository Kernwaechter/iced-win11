# Nimmt die Bilder der Landingpage neu auf: fotografiert nur die Fenster, die dieses Skript selbst startet.
# Vorher: cargo build --examples
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L,T,Ri,B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr z, int x, int y, int w, int he, uint f);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
'@
[void][W]::SetProcessDPIAware()
$beispiele = Join-Path $PSScriptRoot '..\target\debug\examples'
$ziel = Join-Path $PSScriptRoot 'bilder'
New-Item -ItemType Directory -Force $ziel | Out-Null

$auftraege = @()
foreach ($m in 'hell', 'dunkel') {
  $d = if ($m -eq 'hell') { '--light' } else { '--dark' }
  $auftraege += , @("eingaben-$m-blau", 'gallery', "$d --page=input", 1100, 760)
  foreach ($a in @('rot', 'E81123'), @('orange', 'CA5010'), @('gruen', '107C10'), @('petrol', '038387'), @('violett', '8764B8')) {
    $auftraege += , @("eingaben-$m-$($a[0])", 'gallery', "$d --page=input --accent=#$($a[1])", 1100, 760)
  }
  $auftraege += , @("einstellungen-$m", 'gallery', "$d --page=settings", 900, 560)
  $auftraege += , @("dialog-$m", 'gallery', "$d --page=messages --dialog", 900, 560)
  $auftraege += , @("symbole-$m", 'gallery', "$d --page=icons --compact", 900, 560)
}
$auftraege += , @('vergleich-iced', 'compare', '--iced', 0, 0)
$auftraege += , @('vergleich-win11', 'compare', '--win11', 0, 0)

for ($i = 0; $i -lt $auftraege.Count; $i += 5) {
  $gruppe = $auftraege[$i..([Math]::Min($i + 4, $auftraege.Count - 1))]
  $laufend = foreach ($x in $gruppe) { [pscustomobject]@{ X = $x; P = Start-Process "$beispiele\$($x[1]).exe" -ArgumentList $x[2] -PassThru } }
  try {
    Start-Sleep 4
    foreach ($l in $laufend) {
      $l.P.Refresh(); $h = $l.P.MainWindowHandle
      if ($l.X[3] -and $h -ne 0) { $d = [W]::GetDpiForWindow($h) / 96; [void][W]::SetWindowPos($h, 0, 0, 0, [int]($l.X[3] * $d), [int]($l.X[4] * $d), 0x16) }
    }
    Start-Sleep 2
    foreach ($l in $laufend) {
      $h = $l.P.MainWindowHandle
      if ($l.P.HasExited -or $h -eq 0) { "$($l.X[0]): kein Fenster"; continue }
      $r = New-Object W+R; [void][W]::GetWindowRect($h, [ref]$r)
      $s = New-Object W+R; [void][W]::DwmGetWindowAttribute($h, 9, [ref]$s, 16)
      $b = New-Object Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
      $g = [Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc(); $ok = [W]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
      # Den unsichtbaren Rand um das Fenster und die 1-px-Rahmenlinie abschneiden
      $k = New-Object Drawing.Rectangle ($s.L - $r.L + 2), ($s.T - $r.T + 2), ($s.Ri - $s.L - 4), ($s.B - $s.T - 4)
      $c = $b.Clone($k, [Drawing.Imaging.PixelFormat]::Format24bppRgb)
      $c.Save("$ziel\$($l.X[0]).png"); $c.Dispose(); $b.Dispose(); "$($l.X[0]): $ok $($k.Width)x$($k.Height)"
    }
  } finally { $laufend | ForEach-Object { if (-not $_.P.HasExited) { Stop-Process -Id $_.P.Id -Force } } }
}
