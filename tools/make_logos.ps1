# Logos oficiais: poe o simbolo de cada liga no meio das barras e monta aseprite_resources/ui/logos
# (<id> = quadro do evento; <id>_s = simbolo branco do cabecalho do bloco).
# Simbolos: referencias/simbolos/<id>.png (static.lolesports.com). Letreiros: recortes das referencias.
# Rodar sempre depois do make_bars.py: powershell -ExecutionPolicy Bypass -File tools\make_logos.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, PresentationCore, WindowsBase
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Drawing; using System.Drawing.Drawing2D; using System.Drawing.Imaging; using System.Runtime.InteropServices;
public static class Art {
  // Recorte ampliado para a altura h e virado mascara da cor c. mode: alpha, light (letra clara) ou dark (letra escura).
  public static Bitmap Mask(Image src, RectangleF r, int h, string mode, Color c, float lo, float hi) {
    int w = Math.Max(1, (int)Math.Round(r.Width * h / r.Height));
    var b = new Bitmap(w, h, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(b)) {
      g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.HighQuality;
      g.DrawImage(src, new RectangleF(0, 0, w, h), r, GraphicsUnit.Pixel);
    }
    var d = b.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
    var p = new byte[d.Stride * h]; Marshal.Copy(d.Scan0, p, 0, p.Length);
    for (int i = 0; i < p.Length; i += 4) {
      float a = p[i + 3] / 255f, v = a;
      if (mode != "alpha") {
        float l = (0.11f * p[i] + 0.59f * p[i + 1] + 0.3f * p[i + 2]) / 255f;
        if (mode == "dark") l = 1 - l;
        float t = Math.Max(0, Math.Min(1, (l - lo) / (hi - lo))); v = a * t * t * (3 - 2 * t);
      }
      p[i] = c.B; p[i + 1] = c.G; p[i + 2] = c.R; p[i + 3] = (byte)(v * 255);
    }
    Marshal.Copy(p, 0, d.Scan0, p.Length); b.UnlockBits(d); return b;
  }
  // Area com desenho, sem as bordas transparentes, ate a fracao maxY da altura.
  public static RectangleF Bounds(Bitmap b, float maxY) {
    int x0 = b.Width, y0 = b.Height, x1 = -1, y1 = -1;
    for (int y = 0; y < b.Height * maxY; y++) for (int x = 0; x < b.Width; x++) if (b.GetPixel(x, y).A > 40) {
      x0 = Math.Min(x0, x); x1 = Math.Max(x1, x); y0 = Math.Min(y0, y); y1 = Math.Max(y1, y); }
    return new RectangleF(x0, y0, x1 - x0 + 1, y1 - y0 + 1);
  }
}
'@

$root = Split-Path $PSScriptRoot -Parent
$mod = Join-Path $root 'mod\tfm2_esports_scoreboards'
$ui = Join-Path $mod 'aseprite_resources\ui'
$ref = Join-Path $root 'referencias'
$themes = @(Import-Csv (Join-Path $mod 'src\themes.tsv') -Delimiter "`t")
function Color($h) { [Drawing.ColorTranslator]::FromHtml($h) }

# O decodificador do WPF le tambem WebP (o lcs.png e um).
function Read-Image($path) {
  $in = [IO.File]::OpenRead($path)
  try {
    $enc = New-Object Windows.Media.Imaging.PngBitmapEncoder
    $enc.Frames.Add([Windows.Media.Imaging.BitmapDecoder]::Create($in, 'PreservePixelFormat', 'OnLoad').Frames[0])
    $mem = New-Object IO.MemoryStream
    $enc.Save($mem)
    return New-Object Drawing.Bitmap ([Drawing.Image]::FromStream($mem))
  } finally { $in.Close() }
}

$symbols = @{}
foreach ($t in $themes) {
  $img = Read-Image (Join-Path $ref "simbolos\$($t.id).png")
  # O arquivo da LCK tem o nome embaixo da asa: no placar vai so a asa.
  $symbols[$t.id] = @($img, [Art]::Bounds($img, $(if ($t.id -eq 'lck') { 0.58 } else { 1 })))
}
function Get-Symbol($id, $h, $color) { [Art]::Mask($symbols[$id][0], $symbols[$id][1], $h, 'alpha', (Color $color), 0, 1) }
function Get-Crop($file, $x, $y, $w, $h, $out, $color, $mode = 'light', $lo = 0.42, $hi = 0.68) {
  $img = Read-Image (Join-Path $ref $file)
  [Art]::Mask($img, [Drawing.RectangleF]::new($x, $y, $w, $h), $out, $mode, (Color $color), $lo, $hi)
  $img.Dispose()
}

# Barras: simbolo branco no meio da linha de cima.
$path = Join-Path $ui 'bars#sheet.png'
$bars = Read-Image $path
$g = [Drawing.Graphics]::FromImage($bars)
for ($i = 0; $i -lt $themes.Count; $i++) {
  $t = $themes[$i]
  $h = switch ($t.id) { 'lck' { 52 } 'lpl' { 36 } default { 60 } }  # 2 pixels da imagem por pixel da tela
  $s = Get-Symbol $t.id $h '#f0ece4'
  $g.DrawImage($s, [int]([int]$t.width - $s.Width / 2), [int]($i * 128 + 40 - $h / 2), $s.Width, $h)
}
$g.Dispose(); $bars.Save($path)

# Quadros do evento, na proporcao das transmissoes, no dobro do tamanho da tela.
$W = 720; $H = 262; $gap = 4; $SW = 128; $SH = 64
$sheetH = ($H + $gap) * $themes.Count
$sheet = New-Object Drawing.Bitmap ($W + $gap + $SW), $sheetH
$g = [Drawing.Graphics]::FromImage($sheet)
$g.SmoothingMode = 'AntiAlias'
$images = [ordered]@{}
$white = '#f2f2f2'
for ($i = 0; $i -lt $themes.Count; $i++) {
  $id = $themes[$i].id; $y = $i * ($H + $gap)
  $box = [Drawing.Rectangle]::new(0, $y, $W, $H)
  $g.SetClip($box)
  $g.Clear((Color $(switch ($id) { 'lck' { '#0a1413' } 'msi' { '#131315' } default { '#000000' } })))
  switch ($id) {
    'worlds' {
      $b = New-Object Drawing.Drawing2D.LinearGradientBrush $box, (Color '#04061c'), (Color '#020210'), 90
      $g.FillRectangle($b, $box)
      # Horizonte iluminado: elipses finas, cada vez mais claras.
      for ($k = 40; $k -ge 0; $k--) {
        $a = [int](1 + 26 * [Math]::Pow(1 - $k / 40, 3))
        $g.DrawEllipse((New-Object Drawing.Pen ([Drawing.Color]::FromArgb($a, 40, 90, 255)), (2 + $k * 3)), -260, ($y + 34), 1240, 900)
      }
      $g.DrawEllipse((New-Object Drawing.Pen ([Drawing.Color]::FromArgb(190, 150, 190, 255)), 2), -260, ($y + 34), 1240, 900)
      $parts = @((Get-Crop 'worlds\worlds.png' 24 692.5 88 36.5 132 $white), (Get-Symbol $id 146 $white), (Get-Crop 'worlds\worlds.png' 148 692.5 29 36.5 132 $white)); $space = 6
    }
    'msi' {
      $rnd = New-Object Random 26
      for ($k = 0; $k -lt 26; $k++) {
        $ang = $k * 6.2832 / 26 + $rnd.NextDouble() * 0.2; $px = 360.0; $py = $y + 131.0; $width = 4.5
        while ($width -gt 0.5) {
          $nx = $px + [Math]::Cos($ang) * 46; $ny = $py + [Math]::Sin($ang) * 26
          $g.DrawLine((New-Object Drawing.Pen (Color '#8f1c26'), $width), [single]$px, [single]$py, [single]$nx, [single]$ny)
          $px = $nx; $py = $ny; $width -= 0.55; $ang += ($rnd.NextDouble() - 0.5) * 1.1
        }
      }
      $parts = @((Get-Crop 'msi\msi2.png' 29 699 69 21 80 $white 'light' 0.5 0.74), (Get-Symbol $id 88 $white), (Get-Crop 'msi\msi2.png' 115 699 53 21 80 $white 'light' 0.5 0.74)); $space = 2
    }
    'lck' { $parts = @((Get-Symbol $id 116 $white), (Get-Crop 'lck\lck2.png' 103 689 68 29.5 116 $white)); $space = 10 }
    'lpl' {
      $g.FillRectangle((New-Object Drawing.SolidBrush (Color '#d5121a')), 0, ($y + $H - 8), $W, 8)
      $parts = @(, (Get-Crop 'lpl\lpl.png' 7 698 181 28 100 $white)); $space = 0
    }
    'lec' {
      $b = New-Object Drawing.Drawing2D.LinearGradientBrush $box, (Color '#5b86ea'), (Color '#02e8c2'), -20
      $g.FillRectangle($b, $box)
      $parts = @((Get-Symbol $id 184 '#02021c'), (Get-Crop 'logos\lec2.jpg' 172 408 174 53 104 '#02021c' 'dark' 0.5 0.8)); $space = 34
    }
    'lcs' {
      $img = Read-Image (Join-Path $ref 'logos\lcs.png')
      $parts = @(, ([Art]::Mask($img, [Art]::Bounds($img, 1), 184, 'alpha', (Color $white), 0, 1))); $space = 0
    }
    'lcp' {
      $g.DrawRectangle((New-Object Drawing.Pen (Color '#3a3a3a'), 2), 1, ($y + 1), $W - 3, $H - 3)
      $parts = @((Get-Symbol $id 226 '#f78a4b'), (Get-Crop 'lcp\lcp.png' 94 685 76 50 160 '#f78a4b' 'light' 0.3 0.5)); $space = 26
    }
    'cblol' { $parts = @((Get-Symbol $id 190 '#eceee4'), (Get-Crop 'cblol\cblol2.png' 63 706.5 116 22 80 '#eceee4')); $space = 20 }
  }
  $total = ($parts | Measure-Object Width -Sum).Sum + $space * ($parts.Count - 1)
  $x = ($W - $total) / 2
  foreach ($p in $parts) {
    $g.DrawImage($p, [int]$x, [int]($y + ($H - $p.Height) / 2), $p.Width, $p.Height)
    $x += $p.Width + $space
  }
  $g.ResetClip()
  $k = [Math]::Min($SH, $SW * $symbols[$id][1].Height / $symbols[$id][1].Width)
  $s = Get-Symbol $id ([int]$k) $white
  $g.DrawImage($s, ($W + $gap), [int]($y + ($SH - $s.Height) / 2), $s.Width, $s.Height)
  $images[$id] = [ordered]@{ x = 0; y = $y / $sheetH; w = $W / $sheet.Width; h = $H / $sheetH }
  $images["${id}_s"] = [ordered]@{ x = ($W + $gap) / $sheet.Width; y = $y / $sheetH; w = $SW / $sheet.Width; h = $SH / $sheetH }
  "${id}: letreiro com $([int]$total) px"
}
# Patrocinio do Power Play (recorte do print do autor), na sobra ao lado do primeiro quadro.
$ad = Read-Image (Join-Path $ref 'patrocinio\powerplay.png')
$g.InterpolationMode = 'HighQualityBicubic'
$g.DrawImage($ad, [Drawing.Rectangle]::new(($W + $gap), 100, 98, 48), 86, 110, 98, 47, 'Pixel')
$images['sponsor'] = [ordered]@{ x = ($W + $gap) / $sheet.Width; y = 100 / $sheetH; w = 98 / $sheet.Width; h = 48 / $sheetH }
$g.Dispose()
$sheet.Save((Join-Path $ui 'logos#sheet.png'))
[IO.File]::WriteAllText((Join-Path $ui 'logos#data.sprite_sheet'), (@{ images = $images } | ConvertTo-Json -Depth 4))
