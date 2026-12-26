# Logos oficiais: poe o simbolo de cada liga no meio das barras e monta aseprite_resources/ui/logos
# Tudo em pixel art, com 2 pixels da tela por pixel da imagem. O fundo do logo e transparente: quem aparece
# atras dele e o painel do bloco.
# Simbolos: referencias/simbolos/<id>.png (static.lolesports.com). Letreiros: recortes das referencias, com o ano trocado para 27.
# Rodar sempre depois do make_bars.py: powershell -ExecutionPolicy Bypass -File tools\make_logos.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, PresentationCore, WindowsBase
Add-Type -ReferencedAssemblies System.Drawing -Path (Join-Path $PSScriptRoot '..\editor\Art.cs')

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
