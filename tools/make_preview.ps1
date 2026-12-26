# Imagem do Workshop (preview.png, 1024x1024), com os cartoes do seletor. Rodar depois do editor\build.bat.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$mod = Join-Path (Split-Path $PSScriptRoot -Parent) 'mod\tfm2_esports_scoreboards'
$asm = [Reflection.Assembly]::LoadFile((Join-Path $mod 'TFM2ScoreboardPicker.exe'))
# Pasta vazia: os placares pessoais nao entram.
$asm.GetType('TFM2ScoreboardPicker.Config').GetField('Dir').SetValue($null, (Join-Path $env:TEMP 'tfm2_preview_vazio'))
$form = [Activator]::CreateInstance($asm.GetType('TFM2ScoreboardPicker.PickerForm'))
$out = New-Object Drawing.Bitmap 1024, 1024, 'Format24bppRgb'
$g = [Drawing.Graphics]::FromImage($out)
$g.Clear([Drawing.Color]::FromArgb(22, 23, 33))
$g.TextRenderingHint = 'SingleBitPerPixelGridFit'
$fonts = New-Object Drawing.Text.PrivateFontCollection
$fonts.AddFontFile((Join-Path $mod 'font\fusion_pixel_12.ttf'))
$center = New-Object Drawing.StringFormat
$center.Alignment = 'Center'
$g.DrawString('ESPORTS SCOREBOARDS', (New-Object Drawing.Font $fonts.Families[0], 84, 0, 'Pixel'), [Drawing.Brushes]::White, [Drawing.RectangleF]::new(0, 26, 1024, 110), $center)
$teal = New-Object Drawing.SolidBrush ([Drawing.Color]::FromArgb(143, 240, 220))
$g.DrawString('Teamfight Manager 2', (New-Object Drawing.Font $fonts.Families[0], 48, 0, 'Pixel'), $teal, [Drawing.RectangleF]::new(0, 130, 1024, 70), $center)
$list = $form.GetType().GetField('cards', 'NonPublic,Instance').GetValue($form)
$y = 218
foreach ($card in $list) {
  if ($card.Theme['id'] -in 'chwest', 'cheast') { continue }
  $card.Selected = $false
  $b = New-Object Drawing.Bitmap $card.Width, $card.Height
  $card.DrawToBitmap($b, [Drawing.Rectangle]::new(0, 0, $card.Width, $card.Height))
  # So a barra (1300 px a partir de x=196), pelo meio.
  $g.DrawImage($b, [Drawing.Rectangle]::new(0, $y, 1024, 66), 334, 6, 1024, 66, 'Pixel')
  $y += 88
}
$form.Dispose()
$out.Save((Join-Path $mod 'preview.png'))
