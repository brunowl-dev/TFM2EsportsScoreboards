// TFM2 Esports Scoreboards: escolha do placar (pt/en/ko/zh). Código escrito pelo Claude (IA).
// Compila com o csc do .NET Framework 4 que já vem no Windows (ver build.bat): C# 5, sem $"" nem ?.
// Grava theme=<id> em %APPDATA%\TFM2EsportsScoreboards\config.ini; o mod relê a cada meio segundo.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Windows.Forms;

namespace TFM2ScoreboardPicker
{
    static class Config
    {
        static string FilePath
        {
            get
            {
                string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "TFM2EsportsScoreboards");
                Directory.CreateDirectory(dir);
                return Path.Combine(dir, "config.ini");
            }
        }

        public static string Theme
        {
            get
            {
                if (!File.Exists(FilePath)) return "";
                foreach (string line in File.ReadAllLines(FilePath))
                {
                    int i = line.IndexOf('=');
                    if (i > 0 && line.Substring(0, i).Trim() == "theme") return line.Substring(i + 1).Trim();
                }
                return "";
            }
            set { File.WriteAllText(FilePath, "theme=" + value + "\r\n", new UTF8Encoding(false)); }
        }
    }

    /// Um placar: a barra real (imagem do mod) com textos de exemplo.
    class ThemeCard : Control
    {
        public readonly Dictionary<string, string> Theme;
        public bool Selected;
        readonly Image bars, logos, icons;
        readonly FontFamily[] pixel; // desenhos de 10 e de 12 pixels
        readonly int index;

        public ThemeCard(Dictionary<string, string> theme, int index, Image bars, Image logos, Image icons, FontFamily[] pixel)
        {
            this.pixel = pixel; Theme = theme; this.index = index; this.bars = bars; this.logos = logos; this.icons = icons;
            Size = new Size(1510, 78);
            DoubleBuffered = true;
            Cursor = Cursors.Hand;
            TabStop = true;
            AccessibleRole = AccessibleRole.RadioButton;
            AccessibleName = theme["event"];
        }

        protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
        protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }
        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.KeyCode == Keys.Space || e.KeyCode == Keys.Enter) OnClick(EventArgs.Empty);
        }

        Color C(string key)
        {
            string h = Theme[key];
            return Color.FromArgb(Convert.ToInt32(h.Substring(7, 2), 16), Convert.ToInt32(h.Substring(1, 2), 16),
                Convert.ToInt32(h.Substring(3, 2), 16), Convert.ToInt32(h.Substring(5, 2), 16));
        }

        void Write(Graphics g, string s, float size, Color c, RectangleF r, StringAlignment align)
        {
            using (var f = new Font(pixel[size % 10 == 0 ? 0 : 1], size, FontStyle.Regular, GraphicsUnit.Pixel))
            using (var b = new SolidBrush(c))
            using (var sf = new StringFormat(StringFormatFlags.NoWrap) { Alignment = align, LineAlignment = StringAlignment.Center })
                g.DrawString(s, f, b, r, sf);
        }

        /// Ícone branco do mod, pintado com a cor do visual. y e w: posição e largura na imagem, em pixels.
        void Icon(Graphics g, int y, int w, Color c, RectangleF r)
        {
            var m = new ColorMatrix { Matrix00 = c.R / 255f, Matrix11 = c.G / 255f, Matrix22 = c.B / 255f };
            using (var a = new ImageAttributes())
            {
                a.SetColorMatrix(m);
                g.DrawImage(icons, Rectangle.Round(r), 0, y, w, 9, GraphicsUnit.Pixel, a);
            }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            g.InterpolationMode = InterpolationMode.NearestNeighbor;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            g.TextRenderingHint = System.Drawing.Text.TextRenderingHint.SingleBitPerPixelGridFit;
            g.Clear(Selected ? Color.FromArgb(44, 74, 60) : Color.FromArgb(38, 48, 40));

            // Mesmas medidas do theme.rs.
            int w = int.Parse(Theme["width"]);
            float half = w / 2f, extra = half - 450f, left = 196 + (1300 - w) / 2f, top = 6;
            var tile = new Rectangle(10, 7, 175, 64);
            using (var back = new SolidBrush(C("panel"))) g.FillRectangle(back, tile);
            g.DrawImage(logos, tile, new Rectangle(0, index * 65, 175, 64), GraphicsUnit.Pixel);
            g.DrawImage(bars, new RectangleF(left, top, w, 66), new RectangleF(0, index * 36, w / 2, 33), GraphicsUnit.Pixel);
            string[] tag = { "GEN", "T1" }, gold = { "38.0K", "35.2K" }, kills = { "5", "3" }, towers = { "3", "1" };
            string[] side = { "b", "r" };
            for (int s = 0; s < 2; s++)
            {
                StringAlignment near = s == 0 ? StringAlignment.Near : StringAlignment.Far;
                StringAlignment far = s == 0 ? StringAlignment.Far : StringAlignment.Near;
                Func<float, float, float, float, RectangleF> at = (x, y, rw, rh) =>
                    new RectangleF(s == 0 ? left + x : left + w - x - rw, top + y, rw, rh);
                Color num = C("num_" + side[s]);
                Color icon = C("icon_" + side[s]);
                Icon(g, 0, 9, icon, at(204 + extra * 0.75f, 6, 18, 18)); // torre
                Icon(g, 10, 9, icon, at(266 + extra * 0.8f, 6, 18, 18)); // ouro
                Icon(g, 20, 11, icon, at(204 + extra * 0.75f, 42, 22, 18)); // Serpen
                Icon(g, 30, 11, icon, at(266 + extra * 0.8f, 42, 22, 18)); // Morgard
                using (var logo = new SolidBrush(Color.FromArgb(120, 200, 200, 200)))
                    g.FillEllipse(logo, at(28, 6, 28, 28));
                for (int i = 0; i < 3; i++)
                {
                    bool won = i < 2 - s;
                    RectangleF r = at(9, 3 + i * 12, 8, 10);
                    using (var fill = new SolidBrush(C(won ? "won_" + side[s] : "slotbg"))) g.FillRectangle(fill, r);
                    using (var line = new Pen(C(won ? "won_" + side[s] : "slot"))) g.DrawRectangle(line, r.X, r.Y, r.Width, r.Height);
                }
                Write(g, tag[s], 24, C("tag_" + side[s]), at(64, 4, 138 + extra * 0.7f, 32), near);
                Write(g, towers[s], 24, num, at(232 + extra * 0.75f, 4, 28, 25), near);
                Write(g, gold[s], 24, num, at(294 + extra * 0.8f, 4, 80, 25), near);
                Write(g, kills[s], 36, Color.WhiteSmoke, at(half - 76 - extra * 0.1f, 4, 50, 32), far);
                Write(g, "0", 20, num, at(232 + extra * 0.75f, 40, 28, 25), near);
                Write(g, "0", 20, num, at(294 + extra * 0.8f, 40, 28, 25), near);
            }
            var lead = new RectangleF(left + 292 + extra * 0.8f, top + 27, 46, 12);
            using (var b = new SolidBrush(C("leadbg_b"))) g.FillRectangle(b, lead);
            Write(g, "+2.8K", 10, C("lead_b"), lead, StringAlignment.Center);
            Write(g, "20:42", 20, Color.WhiteSmoke, new RectangleF(left + half - 45, top + 40, 90, 25), StringAlignment.Center);

            if (Selected || Focused)
                using (var p = new Pen(Selected ? Color.FromArgb(70, 220, 150) : Color.White, Selected ? 3 : 1))
                    g.DrawRectangle(p, 1, 1, Width - 3, Height - 3);
        }
    }

    public class PickerForm : Form
    {
        readonly List<ThemeCard> cards = new List<ThemeCard>();
        readonly Label status = new Label();
        readonly List<PrivateFontCollection> fonts = new List<PrivateFontCollection>(); // vivas enquanto a janela existir

        static string L(string pt, string en, string ko, string zh)
        {
            switch (CultureInfo.CurrentUICulture.TwoLetterISOLanguageName)
            {
                case "pt": return pt;
                case "ko": return ko;
                case "zh": return zh;
                default: return en;
            }
        }

        /// Pela memória: Image.FromFile travaria o arquivo enquanto a janela estivesse aberta.
        static Image Load(string path) { return Image.FromStream(new MemoryStream(File.ReadAllBytes(path))); }

        public PickerForm()
        {
            Text = "TFM2 Esports Scoreboards";
            BackColor = Color.FromArgb(22, 23, 33);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            FormBorderStyle = FormBorderStyle.FixedSingle;
            MaximizeBox = false;
            StartPosition = FormStartPosition.CenterScreen;
            AutoScroll = true;

            string mod = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
            string ui = Path.Combine(mod, "aseprite_resources", "ui");
            FontFamily[] pixel = new[] { "10", "12" }.Select(n =>
            {
                var c = new PrivateFontCollection();
                c.AddFontFile(Path.Combine(mod, "font", "fusion_pixel_" + n + ".ttf"));
                fonts.Add(c);
                return c.Families[0];
            }).ToArray();
            Image bars = Load(Path.Combine(ui, "bars#sheet.png"));
            Image logos = Load(Path.Combine(ui, "logos#sheet.png"));
            Image icons = Load(Path.Combine(ui, "icons#sheet.png"));
            string[] lines;
            using (var r = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("themes.tsv")))
                lines = r.ReadToEnd().Split(new[] { '\n' }, StringSplitOptions.RemoveEmptyEntries);
            string[] keys = lines[0].Trim().Split('\t');

            var hint = new Label { AutoSize = true, Location = new Point(12, 10) };
            hint.Text = L("Clique em um placar. Ele muda na hora, mesmo com a partida aberta.",
                "Click a scoreboard. It changes right away, even during a match.",
                "스코어보드를 클릭하세요. 경기 중에도 바로 바뀝니다.",
                "点击一个记分牌，比赛进行中也会立即切换。");
            Controls.Add(hint);
            for (int i = 1; i < lines.Length; i++)
            {
                string[] v = lines[i].TrimEnd('\r').Split('\t');
                var card = new ThemeCard(keys.Select((k, n) => n).ToDictionary(n => keys[n], n => v[n]), i - 1, bars, logos, icons, pixel);
                card.Location = new Point(12, 40 + (i - 1) * 84);
                card.Click += delegate { Pick(card); };
                cards.Add(card);
                Controls.Add(card);
            }
            status.AutoSize = true;
            status.Location = new Point(12, 44 + cards.Count * 84);
            Controls.Add(status);
            ClientSize = new Size(1534 + SystemInformation.VerticalScrollBarWidth,
                Math.Min(74 + cards.Count * 84, Screen.PrimaryScreen.WorkingArea.Height - 60));
            // Sem arquivo ou com id desconhecido o mod usa o primeiro.
            Mark(cards.FirstOrDefault(c => c.Theme["id"] == Config.Theme) ?? cards[0]);
        }

        void Mark(ThemeCard picked)
        {
            foreach (var c in cards) { c.Selected = c == picked; c.Invalidate(); }
            status.Text = L("Placar em uso: ", "Current scoreboard: ", "현재 스코어보드: ", "当前记分牌：") + picked.Theme["event"];
        }

        void Pick(ThemeCard card)
        {
            try { Config.Theme = card.Theme["id"]; }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Error);
                return;
            }
            Mark(card);
        }

        [STAThread]
        static void Main()
        {
            Application.EnableVisualStyles();
            try { Application.Run(new PickerForm()); }
            catch (IOException)
            {
                MessageBox.Show(L("Deixe este programa na pasta do mod, junto das imagens.", "Keep this program in the mod's folder, next to its images.",
                    "이 프로그램을 모드 폴더에 두세요.", "请将本程序放在模组文件夹内。"), "TFM2 Esports Scoreboards");
            }
        }
    }
}
