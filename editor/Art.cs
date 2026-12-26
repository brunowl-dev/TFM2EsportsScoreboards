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
  // O preto e o quase preto viram branco; as outras cores ficam.
  // Marca em branco, para qualquer cor de fundo: o que era mais escuro nela fica mais transparente, para as partes nao se juntarem.
  public static void Mono(Bitmap b) {
    float max = 0;
    for (int pass = 0; pass < 2; pass++) for (int y = 0; y < b.Height; y++) for (int x = 0; x < b.Width; x++) {
      var c = b.GetPixel(x, y);
      if (c.A == 0) continue;
      float light = 0.3f * c.R + 0.59f * c.G + 0.11f * c.B;
      if (pass == 0) { if (c.A > 200) max = Math.Max(max, light); }
      else b.SetPixel(x, y, Color.FromArgb((int)(c.A * (max < 1 ? 1 : 0.6f + 0.4f * Math.Min(1, light / max))), 255, 255, 255));
    }
  }

  public static void Lighten(Bitmap b) {
    for (int y = 0; y < b.Height; y++) for (int x = 0; x < b.Width; x++) {
      Color c = b.GetPixel(x, y);
      if (c.A > 0 && Math.Max(c.R, Math.Max(c.G, c.B)) < 90) b.SetPixel(x, y, Color.FromArgb(c.A, 242, 242, 242));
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
  static void Quality(Graphics g) {
    g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.HighQuality; g.SmoothingMode = SmoothingMode.AntiAlias;
  }
  // Desenha a figura lisa, com sombra, na cor c (Color.Empty = nas cores dela).
  public static void Soft(Bitmap dst, Image src, RectangleF r, Color c, int shadow) {
    using (var g = Graphics.FromImage(dst)) {
      Quality(g);
      for (int pass = 0; pass < 2; pass++) using (var a = new ImageAttributes()) {
        Color k = pass == 0 ? Color.FromArgb(6, 7, 11) : c;
        if (!k.IsEmpty) a.SetColorMatrix(new ColorMatrix(new[] { new float[5], new float[5], new float[5], new float[] { 0, 0, 0, 1, 0 },
          new float[] { k.R / 255f, k.G / 255f, k.B / 255f, 0, 1 } }));
        float y = r.Y + (pass == 0 ? shadow : 0);
        g.DrawImage(src, new[] { new PointF(r.X, y), new PointF(r.Right, y), new PointF(r.X, y + r.Height) },
          new RectangleF(0, 0, src.Width, src.Height), GraphicsUnit.Pixel, a);
      }
    }
  }
  // O mesmo brilho do Glow, sem pontilhado.
  public static void SoftGlow(Bitmap dst, Rectangle r, Color c) {
    for (int y = 0; y < r.Height; y++) {
      Color k = Color.FromArgb((int)(Math.Pow((double)y / r.Height, 1.6) * 104), c);
      for (int x = 0; x < r.Width; x++) dst.SetPixel(r.X + x, r.Y + y, k);
    }
  }
  // Nossos simbolos em versao lisa, 256x256: espadas cruzadas, ou taca com estrela (chwest) ou circulo (cheast).
  public static Bitmap Symbol(string id) {
    var b = new Bitmap(256, 256, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(b)) {
      Quality(g);
      if (id == "scrim") {
        foreach (int side in new[] { -1, 1 }) {
          g.ResetTransform(); g.TranslateTransform(128, 128); g.RotateTransform(45 * side);
          g.FillPolygon(Brushes.White, new[] { new PointF(0, -165), new PointF(11, -145), new PointF(11, 72), new PointF(-11, 72), new PointF(-11, -145) });
          g.FillRectangle(Brushes.White, -36, 78, 72, 14); g.FillRectangle(Brushes.White, -7, 92, 14, 44); g.FillEllipse(Brushes.White, -13, 132, 26, 26);
        }
        return b;
      }
      using (var pen = new Pen(Color.White, 15)) { g.DrawEllipse(pen, 22, 40, 72, 78); g.DrawEllipse(pen, 162, 40, 72, 78); }
      using (var cup = new GraphicsPath()) {
        cup.AddLine(60, 14, 196, 14); cup.AddBezier(196, 14, 196, 105, 182, 142, 140, 160); cup.AddLine(140, 160, 146, 200);
        cup.AddLine(110, 200, 116, 160); cup.AddBezier(116, 160, 74, 142, 60, 105, 60, 14); cup.CloseFigure();
        g.FillPath(Brushes.White, cup);
      }
      g.FillRectangle(Brushes.White, 90, 196, 76, 18); g.FillRectangle(Brushes.White, 72, 220, 112, 26);
      g.CompositingMode = CompositingMode.SourceCopy;
      if (id == "cheast") g.FillEllipse(Brushes.Transparent, 102, 46, 52, 52);
      else {
        var star = new PointF[10];
        for (int i = 0; i < 10; i++) { double k = Math.PI * (i / 5.0 - 0.5), d = i % 2 == 0 ? 36 : 15; star[i] = new PointF((float)(128 + d * Math.Cos(k)), (float)(74 + d * Math.Sin(k))); }
        g.FillPolygon(Brushes.Transparent, star);
      }
    }
    return b;
  }
  static PointF[] Points(params float[] xy) {
    var p = new PointF[xy.Length / 2];
    for (int i = 0; i < p.Length; i++) p[i] = new PointF(xy[2 * i], xy[2 * i + 1]);
    return p;
  }
  // Letreiro do MSI. As letras foram contornadas sobre o print (1 unidade = 1 pixel dele); o disco vem do logo oficial
  // de 2024, onde esta colado no ano. k: pixels por unidade.
  public static Bitmap Msi(Bitmap y24, float k) {
    var b = new Bitmap((int)(87 * k), (int)(22 * k), PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(b)) {
      Quality(g);
      g.ScaleTransform(k, k); g.TranslateTransform(-3.8f, -2.5f);
      g.FillPolygon(Brushes.White, Points(3.8f, 4.3f, 16.6f, 4.3f, 20, 12.8f, 23.2f, 4.3f, 36.2f, 4.3f, 36.2f, 23, 27.3f, 23, 27.3f, 12, 23, 23, 16.5f, 23, 11.9f, 12, 11.9f, 23, 3.8f, 23));
      g.FillRectangle(Brushes.White, 62.2f, 4.3f, 8.5f, 18.7f);
      using (var s = new GraphicsPath()) {
        s.AddBezier(36, 6.8f, 38.5f, 4.7f, 42, 3.7f, 47, 3.7f); s.AddLine(47, 3.7f, 52, 3.7f); s.AddBezier(52, 3.7f, 57, 3.7f, 60, 5, 62.4f, 7.6f);
        s.AddLine(62.4f, 7.6f, 62.4f, 20.5f); s.AddBezier(62.4f, 20.5f, 60, 22.6f, 57, 23.6f, 52, 23.6f); s.AddLine(52, 23.6f, 47, 23.6f);
        s.AddBezier(47, 23.6f, 41.5f, 23.6f, 38, 22.8f, 36, 20.8f); s.CloseFigure();
        // Buracos no mesmo desenho: abertura de cima do S, e a de baixo.
        s.AddBezier(45.2f, 9.6f, 45.2f, 8.7f, 46, 8.4f, 47.5f, 8.4f); s.AddBezier(47.5f, 8.4f, 50.5f, 8.4f, 51.6f, 8.6f, 52.2f, 9.9f);
        s.AddLine(52.2f, 9.9f, 58.5f, 10); s.AddBezier(58.5f, 10, 60.6f, 10.1f, 61.6f, 11, 62.2f, 12.3f); s.AddLine(62.2f, 12.3f, 62.2f, 13.5f);
        s.AddBezier(62.2f, 13.5f, 60.8f, 12.3f, 59.5f, 11.8f, 57, 11.6f); s.AddBezier(57, 11.6f, 53, 11.4f, 50, 11.2f, 47.5f, 10.9f);
        s.AddBezier(47.5f, 10.9f, 46, 10.8f, 45.2f, 10.6f, 45.2f, 9.6f); s.CloseFigure();
        s.AddLine(36.2f, 12.9f, 36.2f, 14.6f); s.AddBezier(36.2f, 14.6f, 38, 16.4f, 40, 17, 45, 17.1f);
        s.AddBezier(45, 17.1f, 45.8f, 18.8f, 47.5f, 19.2f, 50, 19.2f); s.AddBezier(50, 19.2f, 52, 19.2f, 52.9f, 18.7f, 52.9f, 17.7f);
        s.AddBezier(52.9f, 17.7f, 52.9f, 16.7f, 52, 16.4f, 50, 16.3f); s.AddBezier(50, 16.3f, 45, 15.8f, 42, 15.6f, 40, 15.3f);
        s.AddBezier(40, 15.3f, 38, 14.8f, 37, 14.2f, 36.2f, 12.9f); s.CloseFigure();
        g.FillPath(Brushes.White, s);
      }
      g.TranslateTransform(70.2f, 3.7f);
      using (Bitmap disc = Mask(y24, new RectangleF(0, 0, 178, 178), 712, "alpha", Color.White, 0, 1)) {
        // Tira o que passa do circulo. Ampliado, para o corte sair liso.
        using (var ring = new GraphicsPath()) using (var t = Graphics.FromImage(disc)) {
          ring.AddRectangle(new Rectangle(-1, -1, 714, 714)); ring.AddEllipse(2, 2, 704, 704);
          t.CompositingMode = CompositingMode.SourceCopy; t.FillPath(Brushes.Transparent, ring);
        }
        g.DrawImage(disc, 0f, 0f, 20f, 20f);
      }
    }
    return b;
  }
  // Uma linha de texto branco, sem bordas vazias, com a altura h.
  public static Bitmap Text(string s, FontFamily font, int h) {
    using (var b = new Bitmap(300 * (s.Length + 1), 400, PixelFormat.Format32bppArgb)) {
      using (var g = Graphics.FromImage(b)) using (var p = new GraphicsPath()) {
        Quality(g);
        p.AddString(s, font, (int)(font.IsStyleAvailable(FontStyle.Regular) ? FontStyle.Regular : FontStyle.Bold), 220, new PointF(30, 30), StringFormat.GenericTypographic);
        g.FillPath(Brushes.White, p);
      }
      RectangleF r = Bounds(b, 1);
      return r.Width > 0 ? Mask(b, r, h, "alpha", Color.White, 0, 1) : null;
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
