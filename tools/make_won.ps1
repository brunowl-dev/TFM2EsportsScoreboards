# Logo do WON (Woori Bank) para fundo escuro, deitado: referencias/patrocinadores/won.png, a partir do icone de 512x512 em fundo branco.
# powershell -ExecutionPolicy Bypass -File tools\make_won.ps1 <icone.png>
param([Parameter(Mandatory)][string]$icon)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Drawing;
public static class Won {
  public static Bitmap Make(Bitmap b) {
    // O simbolo (x 106 a 406, y 90 a 292) a esquerda e as letras (x 111 a 400, y 333 a 423), no dobro, a direita.
    var o = new Bitmap(960, 220);
    for (int y = 0; y < 220; y++) for (int x = 0; x < 960; x++) {
      if (x < 320) {
        double disc = 0, pill = 0;
        for (int i = 0; i < 16; i++) {
          double px = 100 + x + (i % 4 + .5) / 4, py = 81 + y + (i / 4 + .5) / 4;
          if (Math.Pow(px - 304.5, 2) + Math.Pow(py - 191, 2) < 101 * 101) disc++;
          else if (Math.Pow(Math.Min(px, 187.5) - px, 2) + Math.Pow(py - 191, 2) < 81.5 * 81.5 && px >= 187.5 && px < 304
            || Math.Pow(px - 187.5, 2) + Math.Pow(py - 191, 2) < 81.5 * 81.5) pill++;
        }
        double k = Math.Max(0, Math.Min(1, (x - 6) / 130.0)), all = disc + pill;
        if (all == 0) continue;
        Func<double, double, int> mix = (a, c) => (int)((disc * 242 + pill * (a + (c - a) * k)) / all);
        o.SetPixel(x, y, Color.FromArgb((int)(all / 16 * 255), mix(40, 150), mix(200, 240), mix(245, 255)));
      } else if (x >= 350 && x < 940 && y >= 18 && y < 204) {
        var c = b.GetPixel(108 + (x - 350) / 2, 331 + (y - 18) / 2);
        o.SetPixel(x, y, Color.FromArgb(255 - c.R, 242, 242, 242));
      }
    }
    return o;
  }
}
'@
$b = New-Object Drawing.Bitmap $icon
[Won]::Make($b).Save((Join-Path $PSScriptRoot '..\referencias\patrocinadores\won.png'))
