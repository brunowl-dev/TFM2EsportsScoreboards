# Logos oficiais: poe o simbolo de cada liga no meio das barras e monta aseprite_resources/ui/logos
# Tudo em pixel art, com 2 pixels da tela por pixel da imagem. O fundo do logo e transparente: quem aparece
# atras dele e o painel do bloco.
# Simbolos: referencias/simbolos/<id>.png (static.lolesports.com). Letreiros: recortes das referencias.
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
$plainPath = Join-Path $ui 'bars_plain#sheet.png'  # a mesma barra, sem as cores dos lados
$plain = Read-Image $plainPath
$symbolsHd = New-Object Drawing.Bitmap 160, (70 * $themes.Count)
$symbolImages = [ordered]@{}
for ($i = 0; $i -lt $themes.Count; $i++) {
  $id = $themes[$i].id
  $h = switch ($id) { 'lck' { 14 } 'lpl' { 11 } { $_ -in 'chwest', 'cheast' } { 14 } default { 17 } }
  $s = Get-Symbol $id ($h * 8) '#ffffff'
  $w = [int]($s.Width / 8)
  $min = if ($id -eq 'lcs') { 165 } else { 110 }  # os vaos do simbolo da LCS sao finos
  # Versao lisa, para quando a fonte 8-bit esta desligada: 80x34 na tela, no dobro.
  $big = if (Test-Path (Join-Path $PSScriptRoot "art\$id.png")) { [Art]::Symbol($id) } else { Get-Symbol $id ($h * 16) '#ffffff' }
  $tall = [Math]::Min($h, 15) * 4  # 30 dos 32 pixels entre as linhas da moldura: com 34, pisava nelas
  $bw = $big.Width * $tall / $big.Height
  [Art]::Soft($symbolsHd, $big, [Drawing.RectangleF]::new((160 - $bw) / 2, $i * 70 + 36 - $tall / 2, $bw, $tall), (Color '#f0ece4'), 2)
  $symbolImages[$id] = [ordered]@{ x = 0; y = $i * 70 / $symbolsHd.Height; w = 1; h = 68 / $symbolsHd.Height }
  foreach ($sheet in $bars, $plain) { [Art]::Stamp($sheet, $s, [int][Math]::Floor(([int]$themes[$i].width / 2 - $w) / 2), ($i * 36 + [int][Math]::Floor((19 - $h) / 2)), $w, $h, (Color '#f0ece4'), $min) }
}
$bars.Save($path)
$plain.Save($plainPath)
function Save-Index($name, $images) { [IO.File]::WriteAllText((Join-Path $ui "$name#data.sprite_sheet"), (@{ images = $images } | ConvertTo-Json -Depth 4)) }
$symbolsHd.Save((Join-Path $ui 'symbols_hd#sheet.png'))
Save-Index 'symbols_hd' $symbolImages
$keep = New-Object Collections.ArrayList  # as fontes so valem enquanto a colecao delas existir
function Get-Font($name) {
  $c = New-Object Drawing.Text.PrivateFontCollection
  $c.AddFontFile((Join-Path $mod "font\$name.ttf"))
  [void]$keep.Add($c)
  $c.Families[0]
}
$condensed = Get-Font 'barlow_condensed'

# Logo do evento: 350x128 na tela.
$W = 175; $H = 64; $K = 4; $gap = 1
$sheetH = ($H + $gap) * $themes.Count
$sheet = New-Object Drawing.Bitmap $W, $sheetH
$images = [ordered]@{}
# Os mesmos, lisos, no dobro do tamanho da tela.
$hd = New-Object Drawing.Bitmap ($W * $K), (($H * $K + 4) * $themes.Count)
$hdImages = [ordered]@{}
$white = '#f2f2f2'
for ($i = 0; $i -lt $themes.Count; $i++) {
  $id = $themes[$i].id; $y = $i * ($H + $gap); $color = $white
  [Art]::Glow($sheet, [Drawing.Rectangle]::new(0, $y, $W, $H), (Color $themes[$i].line.Substring(0, 7)))
  switch ($id) {
    'worlds' { $parts = @((Get-Crop 'worlds\worlds.png' 24 692.5 88 36.5 140 $white), (Get-Symbol $id 164 $white)); $space = 12 }
    'msi' { $parts = @((Get-Crop 'msi\msi2.png' 29 699 69 21 108 $white 'light' 0.5 0.74), (Get-Symbol $id 160 $white)); $space = 8 }
    'lck' { # O nome fica embaixo da asa no arquivo.
      $name = [Art]::Mask($symbols[$id][0], [Drawing.RectangleF]::new(150, 640, 700, 220), 220, 'alpha', (Color $white), 0, 1)
      $parts = @((Get-Symbol $id 116 $white), ([Art]::Mask($name, [Art]::Bounds($name, 1), 72, 'alpha', (Color $white), 0, 1))); $space = 20 }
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
    'circuitao' { # O letreiro do arquivo oficial, em branco como na transmissao.
      $img = Read-Image (Join-Path $ref 'circuitao\800px-Circuito_Desafiante_2025_allmode.png')
      $parts = @((Get-Symbol $id 212 $white), ([Art]::Mask($img, [Drawing.RectangleF]::new(300, 166, 500, 250), 180, 'alpha', (Color $white), 0, 1))); $space = 28 }
    'cblol' { $color = '#eceee4'; $parts = @((Get-Symbol $id 188 $white), (Get-Crop 'cblol\cblol2.png' 63 706.5 116 22 84 $white)); $space = 18 }
  }
  $total = ($parts | Measure-Object Width -Sum).Sum + $space * ($parts.Count - 1)
  $x = ($W * $K - $total) / 2
  foreach ($p in $parts) {
    $pw = [int]($p.Width / $K); $ph = [int]($p.Height / $K)
    [Art]::Stamp($sheet, $p, [int]($x / $K), ($y + [int](($H - $ph) / 2)), $pw, $ph, (Color $color), 110)
    $x += $p.Width + $space
  }
  $hy = $i * ($H * $K + 4)
  if ($id -in 'scrim', 'chwest', 'cheast') {
    $words = @{ scrim = 'TFM2', 'SCRIM'; chwest = 'WEST', 'CHALLENGERS'; cheast = 'EAST', 'CHALLENGERS' }[$id]
    $a = [Art]::Text($words[0], $condensed, 84); $b = [Art]::Text($words[1], $condensed, 36)
    $text = New-Object Drawing.Bitmap ([Math]::Max($a.Width, $b.Width)), 136
    $g = [Drawing.Graphics]::FromImage($text); $g.DrawImage($a, 0, 0, $a.Width, 84); $g.DrawImage($b, 0, 100, $b.Width, 36); $g.Dispose()
    $s = [Art]::Symbol($id); $s = [Art]::Mask($s, [Art]::Bounds($s, 1), 150, 'alpha', (Color $white), 0, 1)
    $parts = @($s, $text); $space = 32
  }
  # Os recortes do MSI e do Worlds sao pequenos e ficam tortos lisos. Os letreiros oficiais, com a mesma letra
  # (referencias/letreiros, da Wikipedia), servem de base.
  if ($id -eq 'worlds') {
    $parts = @(, ([Art]::Mask((Read-Image (Join-Path $ref 'letreiros\worlds26.png')), [Drawing.RectangleF]::new(0, 0, 536, 155), 152, 'alpha', (Color $white), 0, 1))); $space = 0
  }
  if ($id -eq 'msi') { $parts = @(, ([Art]::Msi((Read-Image (Join-Path $ref 'letreiros\msi24.png')), 6))); $space = 0 }
  $total = ($parts | Measure-Object Width -Sum).Sum + $space * ($parts.Count - 1)
  [Art]::SoftGlow($hd, [Drawing.Rectangle]::new(0, $hy, $W * $K, $H * $K), (Color $themes[$i].line.Substring(0, 7)))
  $x = ($W * $K - $total) / 2
  foreach ($p in $parts) {
    [Art]::Soft($hd, $p, [Drawing.RectangleF]::new($x, $hy + ($H * $K - $p.Height) / 2, $p.Width, $p.Height), (Color $color), 4)
    $x += $p.Width + $space
  }
  $hdImages[$id] = [ordered]@{ x = 0; y = $hy / $hd.Height; w = 1; h = $H * $K / $hd.Height }
  $images[$id] = [ordered]@{ x = 0; y = $y / $sheetH; w = $W / $sheet.Width; h = $H / $sheetH }
  "${id}: letreiro com $([int]($total / $K)) de $W pixels"
}
$sheet.Save((Join-Path $ui 'logos#sheet.png'))
Save-Index 'logos' $images
$hd.Save((Join-Path $ui 'logos_hd#sheet.png'))
Save-Index 'logos_hd' $hdImages
