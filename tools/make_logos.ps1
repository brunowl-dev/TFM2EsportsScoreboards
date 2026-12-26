# Logos oficiais: poe o simbolo de cada liga no meio das barras e monta aseprite_resources/ui/logos
# Tudo em pixel art, com 2 pixels da tela por pixel da imagem. O fundo do logo e transparente: quem aparece
# atras dele e o painel do bloco.
# Simbolos: referencias/simbolos/<id>.png (static.lolesports.com). Letreiros: recortes das referencias, com o ano trocado para 27.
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
  // Junta o "2" recortado da transmissao de 2026 com um "7" desenhado por nos: x, y, x, y...
  public static Bitmap Seven(Bitmap two, int gap, Color c, float[] xy) {
    var pts = new PointF[xy.Length / 2]; float w = 0;
    for (int i = 0; i < pts.Length; i++) { pts[i] = new PointF(two.Width + gap + xy[2 * i], xy[2 * i + 1]); w = Math.Max(w, pts[i].X); }
    var b = new Bitmap((int)Math.Ceiling(w), two.Height, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(b)) using (var brush = new SolidBrush(c)) {
      g.DrawImage(two, new Rectangle(0, 0, two.Width, two.Height)); g.SmoothingMode = SmoothingMode.AntiAlias; g.FillPolygon(brush, pts);
    }
    return b;
  }
  // Apaga um pedaco da figura.
  public static Bitmap Cut(Bitmap b, float[] xy) {
    var pts = new PointF[xy.Length / 2];
    for (int i = 0; i < pts.Length; i++) pts[i] = new PointF(xy[2 * i], xy[2 * i + 1]);
    using (var g = Graphics.FromImage(b)) { g.CompositingMode = CompositingMode.SourceCopy; g.FillPolygon(Brushes.Transparent, pts); }
    return b;
  }
  static readonly int[] Bayer = { 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 };
  // Desenha a figura em pixels duros, na cor c, com sombra de um pixel.
  public static void Stamp(Bitmap dst, Bitmap src, int x, int y, int w, int h, Color c, int min) {
    using (var s = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
      using (var g = Graphics.FromImage(s)) {
        g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        g.DrawImage(src, new Rectangle(0, 0, w, h));
      }
      for (int pass = 0; pass < 2; pass++) for (int j = 0; j < h; j++) for (int i = 0; i < w; i++) if (s.GetPixel(i, j).A > min) {
        int px = x + i, py = y + j + 1 - pass;
        if (px >= 0 && py >= 0 && px < dst.Width && py < dst.Height) dst.SetPixel(px, py, pass == 0 ? Color.FromArgb(255, 6, 7, 11) : c);
      }
    }
  }
  // Brilho pontilhado na cor da liga, mais forte embaixo.
  public static void Glow(Bitmap dst, Rectangle r, Color c) {
    for (int y = 0; y < r.Height; y++) for (int x = 0; x < r.Width; x++) {
      double v = Math.Pow((double)y / r.Height, 1.6) * 4;
      int step = (int)v + (v % 1 > (Bayer[(y % 4) * 4 + x % 4] + 0.5) / 16 ? 1 : 0);
      if (step > 0) dst.SetPixel(r.X + x, r.Y + y, Color.FromArgb(step * 26, c));
    }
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
  # Os visuais sem liga de verdade tem desenho nosso (make_bars.py).
  $art = Join-Path $PSScriptRoot "art\$($t.id).png"
  $img = Read-Image $(if (Test-Path $art) { $art } else { Join-Path $ref "simbolos\$($t.id).png" })
  # O arquivo da LCK tem o nome embaixo da asa: no placar vai so a asa.
  $symbols[$t.id] = @($img, [Art]::Bounds($img, $(if ($t.id -eq 'lck') { 0.58 } else { 1 })))
}
function Get-Symbol($id, $h, $color) { [Art]::Mask($symbols[$id][0], $symbols[$id][1], $h, 'alpha', (Color $color), 0, 1) }
function Get-Crop($file, $x, $y, $w, $h, $out, $color, $mode = 'light', $lo = 0.42, $hi = 0.68) {
  $img = Read-Image (Join-Path $ref $file)
  [Art]::Mask($img, [Drawing.RectangleF]::new($x, $y, $w, $h), $out, $mode, (Color $color), $lo, $hi)
  $img.Dispose()
}

# Barras: simbolo no meio da linha de cima.
$path = Join-Path $ui 'bars#sheet.png'
$bars = Read-Image $path
for ($i = 0; $i -lt $themes.Count; $i++) {
  $id = $themes[$i].id
  $h = switch ($id) { 'lck' { 14 } 'lpl' { 11 } default { 17 } }
  $s = Get-Symbol $id ($h * 8) '#ffffff'
  $w = [int]($s.Width / 8)
  $min = if ($id -eq 'lcs') { 165 } else { 110 }  # os vaos do simbolo da LCS sao finos
  [Art]::Stamp($bars, $s, [int][Math]::Floor(([int]$themes[$i].width / 2 - $w) / 2), ($i * 36 + [int][Math]::Floor((19 - $h) / 2)), $w, $h, (Color '#f0ece4'), $min)
}
$bars.Save($path)

# Logo do evento: 350x128 na tela.
$W = 175; $H = 64; $K = 4; $gap = 1
$sheetH = ($H + $gap) * $themes.Count
$sheet = New-Object Drawing.Bitmap ($W + 5 + 46), $sheetH
$images = [ordered]@{}
$white = '#f2f2f2'
for ($i = 0; $i -lt $themes.Count; $i++) {
  $id = $themes[$i].id; $y = $i * ($H + $gap); $color = $white
  [Art]::Glow($sheet, [Drawing.Rectangle]::new(0, $y, $W, $H), (Color $themes[$i].line.Substring(0, 7)))
  switch ($id) {
    'worlds' { $parts = @((Get-Crop 'worlds\worlds.png' 24 692.5 88 36.5 128 $white), (Get-Symbol $id 148 $white), ([Art]::Seven((Get-Crop 'worlds\worlds.png' 148 692.5 15 36.5 128 $white), 2, (Color $white), @(0,1, 44,1, 44,30, 27,124, 10,124, 28,16, 0,16)))); $space = 8 }
    'msi' { $parts = @((Get-Crop 'msi\msi2.png' 29 699 69 21 84 $white 'light' 0.5 0.74), (Get-Symbol $id 132 $white), ([Art]::Seven((Get-Crop 'msi\msi2.png' 115 699 25 21 84 $white 'light' 0.5 0.74), 6, (Color $white), @(0,8, 104,8, 104,29, 64,82, 22,82, 66,28, 0,28)))); $space = 6 }
    'lck' { $parts = @((Get-Symbol $id 116 $white), ([Art]::Seven((Get-Crop 'lck\lck2.png' 103 689 34 29.5 116 $white), 6, (Color $white), @(0,7, 122,7, 122,34, 72,107, 32,107, 80,32, 0,32)))); $space = 10 }
    'lpl' { # So "LPL": o recorte 7..100 pega o comeco da moldura do "ENG", que sai na diagonal da letra. 5 pixels por pixel do print.
      $parts = @(, ([Art]::Cut((Get-Crop 'lpl\lpl.png' 7 698 93 28 140 $white), @(433,0, 470,0, 470,140, 446,140, 459,99, 433,99)))); $space = 0 }
    'lec' { $color = '#35e0c4'; $parts = @((Get-Symbol $id 180 $white), (Get-Crop 'logos\lec2.jpg' 172 408 174 53 104 $white 'dark' 0.5 0.8)); $space = 32 }
    'lcs' {
      $img = Read-Image (Join-Path $ref 'logos\lcs.png')
      $parts = @(, ([Art]::Mask($img, [Art]::Bounds($img, 1), 184, 'alpha', (Color $white), 0, 1))); $space = 0
    }
    'lcp' { $color = '#f78a4b'; $parts = @((Get-Symbol $id 212 $white), (Get-Crop 'lcp\lcp.png' 94 685 76 50 156 $white 'light' 0.3 0.5)); $space = 24 }
    { $_ -in 'scrim', 'chwest', 'cheast' } {
      $color = @{ scrim = '#8ff0dc'; chwest = '#ffc36b'; cheast = '#ff9dbb' }[$id]
      $img = Read-Image (Join-Path $PSScriptRoot "art\${id}_logo.png")
      $parts = @(, ([Art]::Mask($img, [Art]::Bounds($img, 1), 136, 'alpha', (Color $white), 0, 1))); $space = 0
    }
    'cblol' { $color = '#eceee4'; $parts = @((Get-Symbol $id 188 $white), (Get-Crop 'cblol\cblol2.png' 63 706.5 116 22 84 $white)); $space = 18 }
  }
  $total = ($parts | Measure-Object Width -Sum).Sum + $space * ($parts.Count - 1)
  $x = ($W * $K - $total) / 2
  foreach ($p in $parts) {
    $pw = [int]($p.Width / $K); $ph = [int]($p.Height / $K)
    [Art]::Stamp($sheet, $p, [int]($x / $K), ($y + [int](($H - $ph) / 2)), $pw, $ph, (Color $color), 110)
    $x += $p.Width + $space
  }
  $images[$id] = [ordered]@{ x = 0; y = $y / $sheetH; w = $W / $sheet.Width; h = $H / $sheetH }
  "${id}: letreiro com $([int]($total / $K)) de $W pixels"
}
# Patrocinio do Power Play (recorte do print do autor), em tamanho real.
$ad = Read-Image (Join-Path $ref 'patrocinio\powerplay.png')
$g = [Drawing.Graphics]::FromImage($sheet)
$g.InterpolationMode = 'HighQualityBicubic'
$g.DrawImage($ad, [Drawing.Rectangle]::new(($W + 5), 0, 45, 22), 86, 110, 98, 47, 'Pixel')
$g.Dispose()
$images['sponsor'] = [ordered]@{ x = ($W + 5) / $sheet.Width; y = 0; w = 45 / $sheet.Width; h = 22 / $sheetH }
$sheet.Save((Join-Path $ui 'logos#sheet.png'))
[IO.File]::WriteAllText((Join-Path $ui 'logos#data.sprite_sheet'), (@{ images = $images } | ConvertTo-Json -Depth 4))
