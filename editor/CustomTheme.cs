// Placares criados pelo jogador. As cores e os nomes ficam em %APPDATA%\TFM2EsportsScoreboards\custom.tsv, no
// formato do themes.tsv, com os logos ao lado; as imagens que o jogo lê vão para a pasta do mod.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

namespace TFM2ScoreboardPicker
{
    /// Desenho da barra: o mesmo do tools/make_bars.py.
    static class BarArt
    {
        public const int W = 650, H = 33, Row1 = 20;
        const int Plate = 44;
        static readonly int[] Bayer = { 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 };
        static readonly double[] Black = { 6, 7, 11 }, White = { 255, 255, 255 };

        public static double[] Rgb(string h)
        {
            return new[] { 1, 3, 5 }.Select(i => (double)Convert.ToInt32(h.Substring(i, 2), 16)).ToArray();
        }
        public static double[] Mix(double[] a, double[] b, double t) { return a.Select((v, i) => v + (b[i] - v) * t).ToArray(); }
        public static string Hex(double[] c) { return "#" + string.Concat(c.Select(v => ((int)Math.Round(v)).ToString("x2"))) + "ff"; }
        public static double Light(double[] c) { return 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; }

        /// glow e reach: força da cor do lado e até onde ela chega.
        static double[] Pixel(double[] side, double[] panel, double[] frame, double glow, int reach, int x, int y)
        {
            int edge = Math.Min(x, W - 1 - x);
            double mid = Math.Abs(x - (W - 1) / 2.0);
            if (y >= Row1)
            {
                int d = edge - (92 + (W - 450) * 3 / 8) - (y - Row1) / 2;
                if (d < 0) return null;
                if (d == 0 || y == H - 1) return Black;
                if (d == 1 || y == H - 2) return Mix(Black, frame, 0.7);
                return Mix(panel, Black, y > Row1 + 1 ? 0.35 : 0.6);
            }
            int rim = Math.Min(y, Row1 - 1 - y);
            if (edge + rim < 1) return null;
            if (rim == 0 || edge == 0) return Black;
            if (edge <= 2) return y == 1 ? Mix(side, White, 0.35) : y == Row1 - 2 ? Mix(side, Black, 0.35) : side;
            if (edge == 3) return Black;
            int slope = Plate - rim / 3;
            if (mid < slope) return mid > slope - 1.5 || rim == 1 ? frame : Mix(panel, Black, 0.45);
            if (mid < slope + 1) return Black;
            if (y == 1) return Mix(frame, White, 0.12);
            if (y == Row1 - 2) return Mix(frame, Black, 0.35);
            double level = Math.Max(0, 1 - (double)edge / reach) * 6;
            int step = (int)level + (level % 1 > (Bayer[y % 4 * 4 + x % 4] + 0.5) / 16 ? 1 : 0);
            double[] c = Mix(panel, side, glow * step / 6);
            return y < 6 ? Mix(c, White, 0.05) : y > 13 ? Mix(c, Black, 0.12) : c;
        }

        public static void Draw(Bitmap b, IDictionary<string, string> t, double glowBlue, double glowRed, int reach)
        {
            double[] blue = Rgb(t["side_b"]), red = Rgb(t["side_r"]), panel = Rgb(t["panel"]), frame = Rgb(t["line"]);
            for (int y = 0; y < H; y++)
                for (int x = 0; x < W; x++)
                {
                    bool right = x > W / 2.0;
                    double[] c = Pixel(right ? red : blue, panel, frame, right ? glowRed : glowBlue, reach, x, y);
                    if (c != null) b.SetPixel(x, y, Color.FromArgb((int)Math.Round(c[0]), (int)Math.Round(c[1]), (int)Math.Round(c[2])));
                }
        }
    }

    /// Um placar do jogador: a linha da tabela e os dois logos, já sem fundo. Sem logo, vai o nome escrito.
    class CustomTheme
    {
        public const string Prefix = "user_";
        public static readonly Rectangle BarRect = new Rectangle(0, 0, BarArt.W, BarArt.H), LogoRect = new Rectangle(0, 36, 175, 64);
        /// Na folha lisa, no dobro do tamanho da tela.
        public static readonly Rectangle LogoHd = new Rectangle(0, 0, 700, 256), SymbolHd = new Rectangle(0, 260, 160, 68);
        static readonly Color Ink = Color.FromArgb(240, 236, 228);

        public Dictionary<string, string> Row;
        public Bitmap Symbol, Logo;

        public string Id { get { return Row["id"]; } }
        static string TablePath { get { return Path.Combine(Config.Dir, "custom.tsv"); } }
        static string LogoPath(string id, string kind) { return Path.Combine(Config.Dir, id + "_" + kind + ".png"); }
        static string SheetPath(string ui, string id) { return Path.Combine(ui, id + "#sheet.png"); }
        static string IndexPath(string ui, string id) { return Path.Combine(ui, id + "#data.sprite_sheet"); }
        string HdId { get { return Id + "_hd"; } }

        public static List<CustomTheme> LoadAll(string[] keys)
        {
            var all = new List<CustomTheme>();
            if (!File.Exists(TablePath)) return all;
            foreach (string line in File.ReadAllLines(TablePath).Skip(1))
            {
                string[] v = line.Split('\t');
                // De antes de haver escolha de fonte: as mesmas do theme.rs.
                if (v.Length == keys.Length - 2) v = v.Concat(new[] { "barlow", "barlow_condensed" }).ToArray();
                if (v.Length != keys.Length || !Regex.IsMatch(v[0], "^" + Prefix + "[0-9]+$") || v[2] != BarArt.W * 2 + ""
                    || !v.Skip(3).Take(18).All(c => Regex.IsMatch(c, "^#[0-9a-fA-F]{8}$")) || !v.Skip(21).All(ThemeCard.FontScale.ContainsKey)) continue;
                all.Add(new CustomTheme
                {
                    Row = keys.Select((k, n) => n).ToDictionary(n => keys[n], n => v[n]),
                    Symbol = Read(LogoPath(v[0], "symbol")), Logo = Read(LogoPath(v[0], "logo"))
                });
            }
            return all;
        }

        /// Um logo perdido ou estragado não pode impedir o programa de abrir.
        static Bitmap Read(string path)
        {
            try { return File.Exists(path) ? new Bitmap(PickerForm.ReadImage(path)) : null; }
            catch (ArgumentException) { return null; }
        }

        /// A primeira linha diz ao mod onde estão as imagens.
        public static void SaveTable(IEnumerable<CustomTheme> all, string[] keys, string ui)
        {
            var lines = new[] { ui }.Concat(all.Select(t => string.Join("\t", keys.Select(k => t.Row[k]))));
            File.WriteAllText(TablePath, string.Join("\r\n", lines) + "\r\n", new UTF8Encoding(false));
        }

        public static string NewId(IEnumerable<CustomTheme> all)
        {
            return Prefix + (all.Select(t => long.Parse(t.Id.Substring(Prefix.Length))).DefaultIfEmpty(0).Max() + 1);
        }

        public void SaveLogos()
        {
            foreach (var p in new[] { new { path = LogoPath(Id, "symbol"), image = Symbol }, new { path = LogoPath(Id, "logo"), image = Logo } })
                if (p.image == null) File.Delete(p.path); else WritePng(p.image, p.path);
        }

        static void WritePng(Image image, string path)
        {
            using (var m = new MemoryStream())
            {
                image.Save(m, ImageFormat.Png);
                File.WriteAllBytes(path, m.ToArray());
            }
        }

        public bool HasSheet(string ui) { return File.Exists(SheetPath(ui, Id)) && File.Exists(IndexPath(ui, Id))
            && File.ReadAllText(IndexPath(ui, Id)).Contains("\"bar_low\"")
            && File.Exists(SheetPath(ui, HdId)) && File.Exists(IndexPath(ui, HdId)); }

        static string Part(Bitmap sheet, Rectangle r)
        {
            return string.Format(CultureInfo.InvariantCulture, "{{\"x\": {0}, \"y\": {1}, \"w\": {2}, \"h\": {3}}}",
                (double)r.X / sheet.Width, (double)r.Y / sheet.Height, (double)r.Width / sheet.Width, (double)r.Height / sheet.Height);
        }

        public void WriteSheet(string ui, IDictionary<string, FontFamily> fonts)
        {
            using (Bitmap sheet = DrawHd(fonts))
            {
                WritePng(sheet, SheetPath(ui, HdId));
                File.WriteAllText(IndexPath(ui, HdId), "{\"images\": {\"logo\": " + Part(sheet, LogoHd) + ", \"symbol\": " + Part(sheet, SymbolHd) + "}}");
            }
            using (Bitmap sheet = Draw(fonts["fusion_pixel_12"]))
            {
                Func<Rectangle, string> rect = r => Part(sheet, r);
                WritePng(sheet, SheetPath(ui, Id));
                // Recortes do meio para fora: a barra se formando na abertura, como no make_bars.py.
                string steps = string.Concat(Enumerable.Range(1, BarArt.W / 10).Select(n =>
                    ", \"bar_" + n + "\": " + rect(new Rectangle(BarArt.W / 2 - 5 * n, 0, 10 * n, BarArt.Row1))))
                    + ", \"bar_low\": " + rect(new Rectangle(0, BarArt.Row1, BarArt.W, BarArt.H - BarArt.Row1));
                File.WriteAllText(IndexPath(ui, Id), "{\"images\": {\"bar\": " + rect(BarRect) + ", \"logo\": " + rect(LogoRect) + steps + "}}");
            }
        }

        public void Delete(string ui)
        {
            foreach (string f in new[] { LogoPath(Id, "symbol"), LogoPath(Id, "logo"), SheetPath(ui, Id), IndexPath(ui, Id), SheetPath(ui, HdId), IndexPath(ui, HdId) }) File.Delete(f);
        }

        /// As outras cores saem das cinco que o jogador escolhe. Os textos do jogo são claros: o fundo não pode ser.
        public void Derive()
        {
            double[] panel = BarArt.Rgb(Row["panel"]);
            double light = BarArt.Light(panel);
            if (light > 60) Row["panel"] = BarArt.Hex(panel.Select(v => v * 60 / light).ToArray());
            foreach (string s in new[] { "b", "r" })
            {
                double[] back = BarArt.Mix(BarArt.Rgb(Row["side_" + s]), new double[] { 6, 7, 11 }, 0.35);
                Row["leadbg_" + s] = BarArt.Hex(back);
                Row["lead_" + s] = BarArt.Light(back) > 120 ? "#101118ff" : "#ffffffff";
                Row["tag_" + s] = "#ffffffff";
                Row["num_" + s] = "#f4f4f4ff";
                Row["icon_" + s] = Row["won_" + s] = Row["icon_b"];
            }
            Row["slot"] = "#ffffff4a";
            Row["slotbg"] = "#00000000";
            Row["width"] = BarArt.W * 2 + "";
        }


        /// Força da cor no degradê: menor nas cores claras, para o nome e os números continuarem legíveis.
        double Glow(string side)
        {
            double panel = BarArt.Light(BarArt.Rgb(Row["panel"])), light = BarArt.Light(BarArt.Rgb(Row[side]));
            return light <= panel ? 0.7 : Math.Min(0.7, (115 - panel) / (light - panel));
        }

        public Bitmap Draw(FontFamily font)
        {
            var b = new Bitmap(BarArt.W, LogoRect.Bottom, PixelFormat.Format32bppArgb);
            BarArt.Draw(b, Row, Glow("side_b"), Glow("side_r"), 250);
            Color line = ColorTranslator.FromHtml(Row["line"].Substring(0, 7));
            Art.Glow(b, LogoRect, line);
            string name = Row["event"];
            Bitmap logo = Logo ?? Symbol;
            // No meio da barra cabem 40 pixels: depois vêm os abates.
            Put(b, new Rectangle((BarArt.W - 40) / 2, 1, 40, 17), Symbol ?? Logo, Initials(name), font);
            Put(b, Rectangle.Inflate(LogoRect, -7, -5), logo, name, font);
            return b;
        }

        /// Os logos lisos, para quando a fonte 8-bit está desligada.
        public Bitmap DrawHd(IDictionary<string, FontFamily> fonts)
        {
            var b = new Bitmap(LogoHd.Width, SymbolHd.Bottom, PixelFormat.Format32bppArgb);
            Art.SoftGlow(b, LogoHd, ColorTranslator.FromHtml(Row["line"].Substring(0, 7)));
            FontFamily font = fonts[Row["title"]];
            PutHd(b, SymbolHd, Symbol ?? Logo, Initials(Row["event"]), font, 40, 2);
            PutHd(b, Rectangle.Inflate(LogoHd, -28, -20), Logo ?? Symbol, Row["event"], font, 110, 4);
            return b;
        }

        static void PutHd(Bitmap b, Rectangle box, Bitmap image, string text, FontFamily font, int textHeight, int shadow)
        {
            Bitmap words = image == null ? Art.Text(text, font, textHeight) : null;
            Bitmap source = image ?? words;
            if (source == null) return;
            float k = Math.Min((float)box.Width / source.Width, (float)box.Height / source.Height);
            if (words != null) k = Math.Min(1, k);
            float w = source.Width * k, h = source.Height * k;
            Art.Soft(b, source, new RectangleF(box.X + (box.Width - w) / 2, box.Y + (box.Height - h) / 2, w, h), words != null || IsDark(image) ? Ink : Color.Empty, shadow);
            if (words != null) words.Dispose();
        }

        static string Initials(string name)
        {
            string[] words = name.Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
            string s = words.Length > 1 ? string.Concat(words.Select(w => w.Substring(0, 1))) : name;
            return s.Substring(0, Math.Min(4, s.Length)).ToUpperInvariant();
        }

        static void Put(Bitmap b, Rectangle box, Bitmap image, string text, FontFamily font)
        {
            if (image == null)
            {
                using (Bitmap t = Write(text, box.Size, font))
                    if (t != null) Art.Stamp(b, t, box.X + (box.Width - t.Width) / 2, box.Y + (box.Height - t.Height) / 2, t.Width, t.Height, Ink, 110);
                return;
            }
            double k = Math.Min((double)box.Width / image.Width, (double)box.Height / image.Height);
            int w = Math.Max(1, (int)(image.Width * k)), h = Math.Max(1, (int)(image.Height * k));
            Art.Stamp(b, image, box.X + (box.Width - w) / 2, box.Y + (box.Height - h) / 2, w, h, IsDark(image) ? Ink : Color.Empty, 110);
        }

        /// Texto na maior letra que couber, sem as bordas vazias; na menor, corta o que sobrar.
        static Bitmap Write(string text, Size box, FontFamily font)
        {
            foreach (int size in new[] { 36, 24, 12 })
                using (var b = new Bitmap(size * (text.Length + 1) + 8, size * 2, PixelFormat.Format32bppArgb))
                {
                    using (var g = Graphics.FromImage(b))
                    using (var f = new Font(font, size, FontStyle.Regular, GraphicsUnit.Pixel))
                    {
                        g.TextRenderingHint = TextRenderingHint.SingleBitPerPixelGridFit;
                        g.DrawString(text, f, Brushes.White, 0, 0);
                    }
                    RectangleF r = Art.Bounds(b, 1);
                    if (r.Width <= 0) return null;
                    if (size > 12 && (r.Width > box.Width || r.Height > box.Height)) continue;
                    r.Width = Math.Min(r.Width, box.Width);
                    r.Height = Math.Min(r.Height, box.Height);
                    return b.Clone(r, PixelFormat.Format32bppArgb);
                }
            return null;
        }

        /// Logo quase preto some no fundo escuro: vai em branco.
        static bool IsDark(Bitmap b)
        {
            double sum = 0; int n = 0;
            for (int y = 0; y < b.Height; y += 2)
                for (int x = 0; x < b.Width; x += 2)
                {
                    Color c = b.GetPixel(x, y);
                    if (c.A > 110) { sum += BarArt.Light(new double[] { c.R, c.G, c.B }); n++; }
                }
            return n > 0 && sum / n < 45;
        }

        /// Lê um logo: reduz, tira o fundo liso e as bordas vazias. null = não sobrou nada.
        public static Bitmap Import(string path)
        {
            using (Image source = PickerForm.ReadImage(path))
            {
                double k = Math.Min(1, 400.0 / Math.Max(source.Width, source.Height));
                using (var b = new Bitmap(Math.Max(1, (int)(source.Width * k)), Math.Max(1, (int)(source.Height * k)), PixelFormat.Format32bppArgb))
                {
                    using (var g = Graphics.FromImage(b))
                    using (var wrap = new ImageAttributes())
                    {
                        // Sem isto a borda da imagem fica meio transparente e o fundo não é reconhecido.
                        wrap.SetWrapMode(WrapMode.TileFlipXY);
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                        g.DrawImage(source, new Rectangle(0, 0, b.Width, b.Height), 0, 0, source.Width, source.Height, GraphicsUnit.Pixel, wrap);
                    }
                    RemoveBackground(b);
                    RectangleF r = Art.Bounds(b, 1);
                    return r.Width > 0 ? b.Clone(r, PixelFormat.Format32bppArgb) : null;
                }
            }
        }

        static bool Near(Color a, Color b) { return Math.Abs(a.R - b.R) + Math.Abs(a.G - b.G) + Math.Abs(a.B - b.B) < 60; }

        /// Apaga, a partir das bordas, a cor dos quatro cantos, se for a mesma. Fotos e imagens já transparentes ficam como estão.
        static void RemoveBackground(Bitmap b)
        {
            int w = b.Width, h = b.Height;
            Color back = b.GetPixel(0, 0);
            if (new[] { back, b.GetPixel(w - 1, 0), b.GetPixel(0, h - 1), b.GetPixel(w - 1, h - 1) }.Any(c => c.A < 250 || !Near(c, back))) return;
            var todo = new Stack<Point>();
            for (int x = 0; x < w; x++) { todo.Push(new Point(x, 0)); todo.Push(new Point(x, h - 1)); }
            for (int y = 0; y < h; y++) { todo.Push(new Point(0, y)); todo.Push(new Point(w - 1, y)); }
            while (todo.Count > 0)
            {
                Point p = todo.Pop();
                if (p.X < 0 || p.Y < 0 || p.X >= w || p.Y >= h) continue;
                Color c = b.GetPixel(p.X, p.Y);
                if (c.A == 0 || !Near(c, back)) continue;
                b.SetPixel(p.X, p.Y, Color.Transparent);
                todo.Push(new Point(p.X + 1, p.Y)); todo.Push(new Point(p.X - 1, p.Y));
                todo.Push(new Point(p.X, p.Y + 1)); todo.Push(new Point(p.X, p.Y - 1));
            }
        }
    }

    /// Janela de criar e editar, com o placar desenhado a cada mudança.
    class ThemeEditor : Form
    {
        public readonly CustomTheme Theme;
        readonly Func<CustomTheme, ThemeCard> preview;
        readonly TextBox name = new TextBox();
        ThemeCard card;

        public ThemeEditor(CustomTheme theme, Func<CustomTheme, ThemeCard> preview)
        {
            Theme = theme;
            this.preview = preview;
            Text = PickerForm.L("Seu placar", "Your scoreboard", "내 스코어보드", "我的记分牌");
            BackColor = Color.FromArgb(22, 23, 33);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = MinimizeBox = ShowInTaskbar = false;
            StartPosition = FormStartPosition.CenterParent;
            // Em telas estreitas sobra só a ponta direita do desenho.
            AutoScroll = true;
            ClientSize = new Size(Math.Min(1534, Screen.PrimaryScreen.WorkingArea.Width - 20), 266);

            name.Text = theme.Row["event"];
            name.MaxLength = 24;
            name.Size = new Size(220, 28);
            name.TextChanged += delegate { ReadName(); Redraw(); };
            int x = 12;
            Field(ref x, PickerForm.L("Nome", "Name", "이름", "名称"), name);
            ColorField(ref x, PickerForm.L("Lado esquerdo", "Left side", "왼쪽", "左侧"), "side_b");
            ColorField(ref x, PickerForm.L("Meio (fundo)", "Middle (back)", "가운데 (배경)", "中间（背景）"), "panel");
            ColorField(ref x, PickerForm.L("Lado direito", "Right side", "오른쪽", "右侧"), "side_r");
            ColorField(ref x, PickerForm.L("Moldura", "Frame", "테두리", "边框"), "line");
            ColorField(ref x, PickerForm.L("Ícones", "Icons", "아이콘", "图标"), "icon_b");
            string[] files = ThemeCard.FontScale.Keys.ToArray();
            var font = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Size = new Size(170, 28) };
            font.Items.AddRange(new object[] { "Barlow", "Barlow Condensed", "Bebas Neue", "Encode Expanded" });
            font.SelectedIndex = Array.IndexOf(files, theme.Row["title"]);
            font.SelectedIndexChanged += delegate { Theme.Row["font"] = Theme.Row["title"] = files[font.SelectedIndex]; Redraw(); };
            // Com a 8-bit ligada, a escolha não apareceria.
            font.Enabled = !ThemeCard.Pixel;
            Field(ref x, PickerForm.L("Fonte (sem a 8-bit)", "Font (8-bit off)", "글꼴 (8비트 끔)", "字体（关闭 8 位）"), font);
            LogoField(ref x, PickerForm.L("Logo do topo", "Top logo", "상단 로고", "顶部徽标"), () => Theme.Symbol, b => Theme.Symbol = b);
            LogoField(ref x, PickerForm.L("Logo do bloco do jogador", "Player block logo", "선수 블록 로고", "选手栏徽标"), () => Theme.Logo, b => Theme.Logo = b);

            Controls.Add(new Label
            {
                AutoSize = true, Location = new Point(12, 172), ForeColor = Color.Silver,
                Text = PickerForm.L("Com um logo só, ele vai nos dois lugares. Sem logo, aparece o nome. Fundo liso sai sozinho; cores claras são suavizadas para o texto continuar legível.",
                    "A single logo is used in both places. With no logo, the name is shown. Plain backgrounds are removed; bright colors are toned down so the text stays readable.",
                    "로고가 하나면 두 곳에 모두 사용됩니다. 로고가 없으면 이름이 표시됩니다. 단색 배경은 자동으로 제거되고, 밝은 색은 글자가 보이도록 조정됩니다.",
                    "只有一个徽标时，两处都会使用；没有徽标时显示名称。纯色背景会自动去除，过亮的颜色会调暗以保证文字清晰。")
            });
            Controls.Add(new Label
            {
                AutoSize = true, Location = new Point(276, 208), ForeColor = Color.FromArgb(255, 200, 110),
                Text = PickerForm.L("O jogo carrega as imagens ao abrir: depois de salvar, reinicie o jogo.",
                    "The game loads images when it starts: after saving, restart the game.",
                    "게임은 시작할 때 이미지를 불러옵니다. 저장한 뒤 게임을 다시 시작하세요.",
                    "游戏在启动时加载图片：保存后请重启游戏。")
            });
            Button save = PickerForm.MakeButton(PickerForm.L("Salvar", "Save", "저장", "保存"), 120), cancel = PickerForm.MakeButton(PickerForm.L("Cancelar", "Cancel", "취소", "取消"), 120);
            save.Location = new Point(12, 202);
            cancel.Location = new Point(140, 202);
            save.DialogResult = DialogResult.OK;
            cancel.DialogResult = DialogResult.Cancel;
            Controls.Add(save);
            Controls.Add(cancel);
            AcceptButton = save;
            CancelButton = cancel;
            Redraw();
        }

        void ReadName()
        {
            string s = Regex.Replace(name.Text, @"[\p{C}\s]+", " ").Trim();
            Theme.Row["event"] = s == "" ? PickerForm.L("MEU PLACAR", "MY SCOREBOARD", "내 스코어보드", "我的记分牌") : s;
        }

        void Field(ref int x, string label, Control c)
        {
            Controls.Add(new Label { Text = label, AutoSize = true, Location = new Point(x, 100) });
            c.Location = new Point(x, 124);
            c.AccessibleName = label;
            Controls.Add(c);
            x += c.Width + 14;
        }

        void ColorField(ref int x, string label, string key)
        {
            Button b = PickerForm.MakeButton("", 112);
            Func<Color> now = () => ColorTranslator.FromHtml(Theme.Row[key].Substring(0, 7));
            b.BackColor = now();
            b.Click += delegate
            {
                using (var d = new ColorDialog { Color = now(), FullOpen = true })
                {
                    if (d.ShowDialog(this) != DialogResult.OK) return;
                    Theme.Row[key] = string.Format("#{0:x2}{1:x2}{2:x2}ff", d.Color.R, d.Color.G, d.Color.B);
                }
                Redraw();
                b.BackColor = now();
            };
            Field(ref x, label, b);
        }

        void LogoField(ref int x, string label, Func<Bitmap> get, Action<Bitmap> put)
        {
            string choose = PickerForm.L("Escolher...", "Choose...", "선택...", "选择..."), change = PickerForm.L("Trocar...", "Change...", "변경...", "更换...");
            Button b = PickerForm.MakeButton(get() == null ? choose : change, 120), clear = PickerForm.MakeButton("X", 32);
            clear.Enabled = get() != null;
            Action<Bitmap> use = image =>
            {
                put(image);
                b.Text = image == null ? choose : change;
                clear.Enabled = image != null;
                Redraw();
            };
            b.Click += delegate
            {
                Bitmap image = PickImage(this);
                if (image != null) use(image);
            };
            clear.Click += delegate { use(null); };
            Field(ref x, label, b);
            x -= 10;
            clear.Location = new Point(x, 124);
            clear.AccessibleName = PickerForm.L("Remover: ", "Remove: ", "제거: ", "移除：") + label;
            Controls.Add(clear);
            x += 62;
        }

        /// Pede uma imagem de logo. null = desistiu, ou não dá para usar (com aviso).
        public static Bitmap PickImage(Form owner)
        {
            using (var d = new OpenFileDialog { Filter = "PNG, JPG, BMP, GIF|*.png;*.jpg;*.jpeg;*.bmp;*.gif" })
            {
                if (d.ShowDialog(owner) != DialogResult.OK) return null;
                Bitmap image = null;
                try { image = CustomTheme.Import(d.FileName); }
                catch (ArgumentException) { } // não é uma imagem que o Windows conheça
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
                if (image == null)
                    MessageBox.Show(owner, PickerForm.L("Não consegui usar essa imagem. Tente um PNG ou JPG com o logo.", "This image cannot be used. Try a PNG or JPG with the logo.",
                        "이 이미지를 사용할 수 없습니다. 로고가 있는 PNG 또는 JPG를 선택하세요.", "无法使用该图片，请选择带有徽标的 PNG 或 JPG。"), owner.Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
                return image;
            }
        }

        void Redraw()
        {
            Theme.Derive();
            ThemeCard old = card;
            card = preview(Theme);
            card.Location = new Point(12, 12);
            card.TabStop = false;
            card.Cursor = Cursors.Default;
            Controls.Add(card);
            if (old != null) old.Dispose();
        }
    }
}
