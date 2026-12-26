# Patrocinadores do bloco do jogador em foco: monta aseprite_resources/ui/sponsors e sponsors_hd, um quadro por marca de
# cada liga (src/sponsors.tsv), do mesmo tamanho e com o mesmo brilho dos logos do evento.
# Marcas: referencias/patrocinadores/<marca>.png (Wikipedia e Wikimedia Commons, 960 px).
# Rodar ao mudar a tabela: powershell -ExecutionPolicy Bypass -File tools\make_sponsors.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path (Join-Path $PSScriptRoot '..\editor\Art.cs')
$root = Split-Path $PSScriptRoot -Parent
$mod = Join-Path $root 'mod\tfm2_esports_scoreboards'
$ui = Join-Path $mod 'aseprite_resources\ui'
$line = @{}
Import-Csv (Join-Path $mod 'src\themes.tsv') -Delimiter "`t" | ForEach-Object { $line[$_.id] = [Drawing.ColorTranslator]::FromHtml($_.line.Substring(0, 7)) }
# Marcas escuras, que sumiriam no fundo: inteiras em branco, ou so as letras pretas.
$white = 'kia', 'gillette', 'logitech', 'samsung'
$light = 'aws', 'operagx'

$cells = foreach ($l in Get-Content (Join-Path $mod 'src\sponsors.tsv')) {
  $id, $brands = $l.Trim() -split "`t"; $n = 0
  foreach ($b in $brands -split ',') { [pscustomobject]@{ tag = "${id}_$n"; id = $id; brand = $b }; $n++ }
}
$W = 175; $H = 64; $K = 4
# Duas colunas: numa so, a folha lisa teria 5720 px de altura, bem mais que as outras do mod.
$rows = [int][Math]::Ceiling($cells.Count / 2)
$sheet = New-Object Drawing.Bitmap (($W + 1) * 2), (($H + 1) * $rows)
$hd = New-Object Drawing.Bitmap (($W * $K + 4) * 2), (($H * $K + 4) * $rows)
$images = [ordered]@{}; $hdImages = [ordered]@{}
for ($i = 0; $i -lt $cells.Count; $i++) {
  $c = $cells[$i]; $row = [Math]::Floor($i / 2); $y = $row * ($H + 1); $hy = $row * ($H * $K + 4); $x = ($i % 2) * ($W + 1); $hx = ($i % 2) * ($W * $K + 4)
  $src = New-Object Drawing.Bitmap (Join-Path $root "referencias\patrocinadores\$($c.brand).png")
  if ($c.brand -in $light) { [Art]::Lighten($src) }
  $color = if ($c.brand -in $white) { [Drawing.ColorTranslator]::FromHtml('#f2f2f2') } else { [Drawing.Color]::Empty }
  $box = [Art]::Bounds($src, 1)
  $logo = $src.Clone($box, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
  # As marcas compridas ficam mais baixas, para todas terem peso parecido.
  $scale = [Math]::Min([Math]::Min(500 / $box.Width, 160 / $box.Height), [Math]::Sqrt(48000 / ($box.Width * $box.Height)))
  $lw = $box.Width * $scale; $lh = $box.Height * $scale
  [Art]::Glow($sheet, [Drawing.Rectangle]::new($x, $y, $W, $H), $line[$c.id])
  $pw = [int]($lw / $K); $ph = [int]($lh / $K)
  [Art]::Stamp($sheet, $logo, ($x + [int](($W - $pw) / 2)), ($y + [int](($H - $ph) / 2)), $pw, $ph, $color, 110)
  [Art]::SoftGlow($hd, [Drawing.Rectangle]::new($hx, $hy, $W * $K, $H * $K), $line[$c.id])
  [Art]::Soft($hd, $logo, [Drawing.RectangleF]::new($hx + ($W * $K - $lw) / 2, $hy + ($H * $K - $lh) / 2, $lw, $lh), $color, 4)
  $images[$c.tag] = [ordered]@{ x = $x / $sheet.Width; y = $y / $sheet.Height; w = $W / $sheet.Width; h = $H / $sheet.Height }
  $hdImages[$c.tag] = [ordered]@{ x = $hx / $hd.Width; y = $hy / $hd.Height; w = $W * $K / $hd.Width; h = $H * $K / $hd.Height }
  $logo.Dispose(); $src.Dispose()
}
foreach ($s in @(@('sponsors', $sheet, $images), @('sponsors_hd', $hd, $hdImages))) {
  $s[1].Save((Join-Path $ui "$($s[0])#sheet.png"))
  [IO.File]::WriteAllText((Join-Path $ui "$($s[0])#data.sprite_sheet"), (@{ images = $s[2] } | ConvertTo-Json -Depth 4))
}

# Os dois primeiros de cada liga, em branco e sem fundo: o do aviso de Morgard e Serpen (_0) e o do Power Play (_1). 134x44 na tela, no dobro.
$main = @($cells | Where-Object { $_.tag -match '_[01]$' })
$brands = New-Object Drawing.Bitmap 268, (92 * $main.Count)
$tags = [ordered]@{}
for ($i = 0; $i -lt $main.Count; $i++) {
  $b = $main[$i].brand
  $src = New-Object Drawing.Bitmap (Join-Path $root "referencias\patrocinadores\$b.png")
  if ($b -in $light) { [Art]::Lighten($src) }
  $color = [Drawing.Color]::Empty
  $box = [Art]::Bounds($src, 1)
  $logo = $src.Clone($box, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
  [Art]::Mono($logo)
  $scale = [Math]::Min(228 / $box.Width, 68 / $box.Height)
  $lw = $box.Width * $scale; $lh = $box.Height * $scale
  [Art]::Soft($brands, $logo, [Drawing.RectangleF]::new((268 - $lw) / 2, $i * 92 + (88 - $lh) / 2, $lw, $lh), $color, 0)
  $tags[$main[$i].tag] = [ordered]@{ x = 0; y = $i * 92 / $brands.Height; w = 1; h = 88 / $brands.Height }
  $logo.Dispose(); $src.Dispose()
}
$brands.Save((Join-Path $ui 'brands#sheet.png'))
[IO.File]::WriteAllText((Join-Path $ui 'brands#data.sprite_sheet'), (@{ images = $tags } | ConvertTo-Json -Depth 4))
"$($cells.Count) quadros, $($main.Count) principais"
