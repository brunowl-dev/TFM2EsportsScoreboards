// Desenho em pixel art, usado pelo seletor (build.bat) e por tools/make_logos.ps1.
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
  // Desenha a figura em pixels duros, com sombra de um pixel, na cor c (Color.Empty = nas cores dela).
  public static void Stamp(Bitmap dst, Bitmap src, int x, int y, int w, int h, Color c, int min) {
    using (var s = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
      using (var g = Graphics.FromImage(s)) {
        g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        g.DrawImage(src, new Rectangle(0, 0, w, h));
      }
      for (int pass = 0; pass < 2; pass++) for (int j = 0; j < h; j++) for (int i = 0; i < w; i++) if (s.GetPixel(i, j).A > min) {
        int px = x + i, py = y + j + 1 - pass;
        if (px >= 0 && py >= 0 && px < dst.Width && py < dst.Height) dst.SetPixel(px, py, pass == 0 ? Color.FromArgb(255, 6, 7, 11) : c.IsEmpty ? Color.FromArgb(255, s.GetPixel(i, j)) : c);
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
