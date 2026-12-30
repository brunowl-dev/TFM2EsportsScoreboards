// TFM2 Esports Scoreboards: escolha do placar (pt/en/ko/zh). Código escrito pelo Claude (IA).
// Compila com o csc do .NET Framework 4 que já vem no Windows (ver build.bat): C# 5, sem $"" nem ?.
// Grava theme=<id>, pixel=0|1 (fonte 8-bit), local=0|1 (idioma da liga), sides=0|1 (azul e vermelho), white=0|1 (logos dos times brancos) e as partes ligadas (Config.Parts) em
// %APPDATA%\TFM2EsportsScoreboards\config.ini; o mod relê a cada meio segundo, e as partes no começo de cada partida.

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
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

namespace TFM2ScoreboardPicker
{
    static class Config
    {
        public static string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "TFM2EsportsScoreboards");
        static string FilePath { get { return Path.Combine(Dir, "config.ini"); } }

        static string Read(string key)
        {
            if (!File.Exists(FilePath)) return "";
            foreach (string line in File.ReadAllLines(FilePath))
            {
                int i = line.IndexOf('=');
                if (i > 0 && line.Substring(0, i).Trim() == key) return line.Substring(i + 1).Trim();
            }
            return "";
        }

        /// Troca só a linha da chave.
        static void Write(string key, string value)
        {
            Directory.CreateDirectory(Dir);
            var lines = (File.Exists(FilePath) ? File.ReadAllLines(FilePath) : new string[0]).Where(l => l.Split('=')[0].Trim() != key);
            File.WriteAllText(FilePath, string.Concat(lines.Concat(new[] { key + "=" + value }).Select(l => l + "\r\n")), new UTF8Encoding(false));
        }

        /// As mesmas chaves do parts.rs. Ligadas para quem nunca escolheu.
        public static readonly string[] Parts = { "top", "panel", "buttons", "focus", "sponsors", "cams", "notices", "power", "timer", "intro" };
        public static bool On(string part) { return Read(part) != "0"; }
        public static void Turn(string key, bool on) { Write(key, on ? "1" : "0"); }

        public static string Theme { get { return Read("theme"); } set { Write("theme", value); } }
        /// Fonte 8-bit por cima de qualquer placar. Ligada para quem nunca escolheu.
        public static bool Pixel { get { return Read("pixel") != "0"; } set { Turn("pixel", value); } }
        /// Textos em coreano na LCK, chinês na LPL e português no CBLOL; o resto em inglês. A mesma chave do EsportsDraft.
        public static bool Local { get { return Read("local") == "1"; } set { Turn("local", value); } }
        /// Azul e vermelho em toda partida, no lugar das cores dos times.
        public static bool Sides { get { return Read("sides") == "1"; } set { Turn("sides", value); } }
        /// Logos dos times todos brancos.
        public static bool White { get { return Read("white") == "1"; } set { Turn("white", value); } }
    }

    /// Quem faz a versão branca dos logos é a DLL do mod (white.rs), a partir da database e dos saves deste PC.
    static class WhiteLogos
    {
        [DllImport("tfm2_esports_scoreboards.dll", CallingConvention = CallingConvention.Cdecl)]
        static extern int tfm2_white_logos();

        /// Só faz o que falta. IOException = não deu para gravar.
        public static void Make()
        {
            int made;
            try { made = tfm2_white_logos(); }
            catch (Exception ex)
            {
                if (!(ex is DllNotFoundException || ex is EntryPointNotFoundException || ex is BadImageFormatException)) throw;
                throw new IOException(ex.Message, ex);
            }
            if (made < 0) throw new IOException(PickerForm.L("Não foi possível gravar os logos brancos na pasta do mod.", "Could not write the white logos to the mod folder.",
                "모드 폴더에 흰색 로고를 저장할 수 없습니다.", "无法将白色徽标写入模组文件夹。"));
        }
    }

    /// Um placar: a barra real (imagem do mod) com textos de exemplo.
    class ThemeCard : Control
    {
        public readonly Dictionary<string, string> Theme;
        public bool Selected;
        readonly Image bars, logos, icons;
        /// Todos os cartões com a fonte 8-bit, e não a de cada placar.
        public static bool Pixel = true;
        /// Logos dos times em branco.
        public static bool White;
        /// Fontes lisas e o tamanho em relação ao da 8-bit: o mesmo `scale` do theme.rs.
        public static readonly Dictionary<string, float> FontScale = new Dictionary<string, float>
            { { "barlow", 0.92f }, { "barlow_condensed", 1.05f }, { "bebas_neue", 1.1f }, { "encode_expanded", 0.7f } };
        readonly Dictionary<string, FontFamily> fonts;
        readonly Rectangle barRect, logoRect;
        /// Logos lisos, usados quando a fonte 8-bit está desligada.
        public Image LogosHd, SymbolsHd;
        public Rectangle LogoHd, SymbolHd;
        /// Degradê branco de cada lado, pintado com a cor do time por cima da barra sem lados. null = os lados já estão na barra.
        public Image Glow;
        public int GlowRow;

        public ThemeCard(Dictionary<string, string> theme, Image bars, Rectangle barRect, Image logos, Rectangle logoRect, Image icons, Dictionary<string, FontFamily> fonts)
        {
            this.fonts = fonts; Theme = theme; this.bars = bars; this.logos = logos; this.icons = icons; this.barRect = barRect; this.logoRect = logoRect;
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

        /// O placar com as cores dos times, com a mesma conta do `dye` do theme.rs.
        public static Dictionary<string, string> Dye(Dictionary<string, string> row, string[] teams)
        {
            var dyed = new Dictionary<string, string>(row);
            string[] side = { "b", "r" };
            for (int s = 0; s < 2; s++)
            {
                double[] c = BarArt.Rgb(teams[s]);
                foreach (string key in new[] { "tag_", "num_", "icon_" })
                    if (row[key + "b"] != row[key + "r"]) dyed[key + side[s]] = BarArt.Hex(BarArt.Mix(c, new double[] { 255, 255, 255 }, 0.45));
                dyed["side_" + side[s]] = BarArt.Hex(c);
                dyed["lead_" + side[s]] = "#f4f4f4ff";
                dyed["leadbg_" + side[s]] = BarArt.Hex(BarArt.Mix(c, new double[] { 6, 7, 11 }, 1 - 0.7 * Tone(c)));
            }
            return dyed;
        }

        /// Quanto usar de uma cor atrás de textos claros, como no theme.rs.
        static double Tone(double[] c) { return Math.Min(1, 125 / Math.Max(1, 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2])); }

        public Color C(string key)
        {
            string h = Theme[key];
            return Color.FromArgb(Convert.ToInt32(h.Substring(7, 2), 16), Convert.ToInt32(h.Substring(1, 2), 16),
                Convert.ToInt32(h.Substring(3, 2), 16), Convert.ToInt32(h.Substring(5, 2), 16));
        }

        public void Write(Graphics g, string s, float size, Color c, RectangleF r, StringAlignment align)
        {
            string name = Pixel ? (size % 10 == 0 ? "fusion_pixel_10" : "fusion_pixel_12") : Theme["title"];
            FontFamily family = fonts[name];
            FontStyle style = new[] { FontStyle.Regular, FontStyle.Bold }.First(family.IsStyleAvailable);
            if (!Pixel) size = Math.Max(10, (float)Math.Round(size * FontScale[name]));
            using (var f = new Font(family, size, style, GraphicsUnit.Pixel))
            using (var b = new SolidBrush(c))
            using (var sf = new StringFormat(StringFormat.GenericTypographic) { Alignment = align })
            {
                // Linha de base como no jogo. O Windows centraliza por outras medidas, e cada fonte sairia numa altura.
                float rise = size * family.GetCellAscent(style) / family.GetEmHeight(style);
                float y = (float)Math.Round(r.Y + r.Height / 2 + 0.3f * size) - rise;
                sf.FormatFlags |= StringFormatFlags.NoWrap | StringFormatFlags.NoClip;
                g.DrawString(s, f, b, new RectangleF(r.X, y, r.Width, size * 2), sf);
            }
        }

        /// Ícone branco do mod, pintado com a cor do visual. y e w: posição e largura na imagem, em pixels.
        public void Icon(Graphics g, int y, int w, Color c, RectangleF r) { Tint(g, icons, new Rectangle(0, y, w, 9), c, r); }

        static void Tint(Graphics g, Image image, Rectangle from, Color c, RectangleF r)
        {
            var m = new ColorMatrix { Matrix00 = c.R / 255f, Matrix11 = c.G / 255f, Matrix22 = c.B / 255f, Matrix33 = c.A / 255f };
            using (var a = new ImageAttributes())
            {
                a.SetColorMatrix(m);
                g.DrawImage(image, Rectangle.Round(r), from.X, from.Y, from.Width, from.Height, GraphicsUnit.Pixel, a);
            }
        }

        /// Logo do evento, no fundo do placar.
        public void PaintLogo(Graphics g, Rectangle r)
        {
            using (var back = new SolidBrush(C("panel"))) g.FillRectangle(back, r);
            if (Pixel) { g.DrawImage(logos, r, logoRect, GraphicsUnit.Pixel); return; }
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.DrawImage(LogosHd, r, LogoHd, GraphicsUnit.Pixel);
            g.InterpolationMode = InterpolationMode.NearestNeighbor;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            Prepare(g);
            g.Clear(Selected ? Color.FromArgb(44, 74, 60) : Color.FromArgb(38, 48, 40));
            PaintLogo(g, new Rectangle(10, 7, 175, 64));
            PaintBar(g, 196 + (1300 - int.Parse(Theme["width"])) / 2f, 6);
            if (Selected || Focused)
                using (var p = new Pen(Selected ? Color.FromArgb(70, 220, 150) : Color.White, Selected ? 3 : 1))
                    g.DrawRectangle(p, 1, 1, Width - 3, Height - 3);
        }

        public static void Prepare(Graphics g)
        {
            g.InterpolationMode = InterpolationMode.NearestNeighbor;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            g.TextRenderingHint = Pixel ? TextRenderingHint.SingleBitPerPixelGridFit : TextRenderingHint.AntiAliasGridFit;
        }

        /// Logo de exemplo: um escudo vazado.
        static void Emblem(Graphics g, Color c, RectangleF r)
        {
            Func<float, float, PointF> p = (x, y) => new PointF(r.X + r.Width * x, r.Y + r.Height * y);
            using (var path = new GraphicsPath())
            using (var b = new SolidBrush(c))
            {
                path.AddPolygon(new[] { p(0.08f, 0.08f), p(0.92f, 0.08f), p(0.92f, 0.55f), p(0.5f, 1), p(0.08f, 0.55f) });
                path.AddPolygon(new[] { p(0.28f, 0.28f), p(0.5f, 0.42f), p(0.72f, 0.28f), p(0.72f, 0.5f), p(0.5f, 0.74f), p(0.28f, 0.5f) });
                SmoothingMode old = g.SmoothingMode;
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.FillPath(b, path);
                g.SmoothingMode = old;
            }
        }

        /// A barra do topo com textos de exemplo.
        public void PaintBar(Graphics g, float left, float top)
        {
            // Mesmas medidas do theme.rs.
            int w = int.Parse(Theme["width"]);
            float half = w / 2f, extra = half - 450f;
            g.DrawImage(bars, new RectangleF(left, top, w, 66), barRect, GraphicsUnit.Pixel);
            for (int s = 0; Glow != null && s < 2; s++)
            {
                Color c = C(s == 0 ? "side_b" : "side_r");
                Color soft = Color.FromArgb((int)(255 * Tone(new double[] { c.R, c.G, c.B })), c);
                Tint(g, Glow, new Rectangle(s * 167, GlowRow * 17, 166, 16), soft, new RectangleF(s == 0 ? left + 8 : left + w - 340, top + 4, 332, 32));
                using (var tip = new SolidBrush(c)) g.FillRectangle(tip, s == 0 ? left + 2 : left + w - 6, top + 2, 4, 36);
            }
            if (!Pixel)
            {
                // Um pedaço de placa cobre o símbolo pixelado, como no theme.rs.
                double[] plate = BarArt.Mix(BarArt.Rgb(Theme["panel"]), new double[] { 6, 7, 11 }, 0.45);
                using (var line = new SolidBrush(C("line"))) g.FillRectangle(line, left + half - 40, top + 2, 80, 36);
                using (var back = new SolidBrush(Color.FromArgb((int)Math.Round(plate[0]), (int)Math.Round(plate[1]), (int)Math.Round(plate[2]))))
                    g.FillRectangle(back, left + half - 40, top + 4, 80, 32);
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                g.DrawImage(SymbolsHd, new RectangleF(left + half - 40, top + 2, 80, 34), SymbolHd, GraphicsUnit.Pixel);
                g.InterpolationMode = InterpolationMode.NearestNeighbor;
            }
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
                Icon(g, 0, 8, icon, at(204 + extra * 0.75f, 6, 16, 18)); // torre
                Icon(g, 10, 9, icon, at(252 + extra * 0.8f, 6, 18, 18)); // ouro
                Icon(g, 20, 11, icon, at(204 + extra * 0.75f, 42, 22, 18)); // Serpen
                Icon(g, 30, 11, icon, at(266 + extra * 0.8f, 42, 22, 18)); // Morgard
                Emblem(g, White ? Color.White : C("side_" + side[s]), at(28, 6, 28, 28));
                for (int i = 0; i < 3; i++)
                {
                    bool won = i < 2 - s;
                    RectangleF r = at(9, 3 + i * 12, 8, 10);
                    using (var fill = new SolidBrush(C(won ? "side_" + side[s] : "slotbg"))) g.FillRectangle(fill, r);
                    using (var line = new Pen(won ? ControlPaint.Light(C("side_" + side[s])) : C("slot"))) g.DrawRectangle(line, r.X, r.Y, r.Width, r.Height);
                }
                Write(g, tag[s], 24, C("tag_" + side[s]), at(64, 4, 138 + extra * 0.7f, 32), near);
                Write(g, towers[s], 24, num, at(232 + extra * 0.75f, 4, 28, 25), near);
                Write(g, gold[s], 24, num, at(280 + extra * 0.8f, 4, 80, 25), near);
                Write(g, kills[s], 36, Color.WhiteSmoke, at(half - 76 - extra * 0.1f, 3, 50, 35), far);
                Write(g, "0", 20, num, at(232 + extra * 0.75f, 40, 28, 25), near);
                Write(g, "0", 20, num, at(294 + extra * 0.8f, 40, 28, 25), near);
            }
            var lead = new RectangleF(left + 344 + extra * 0.8f, top + 6, 56, 22);
            using (var b = new SolidBrush(C("leadbg_b"))) g.FillRectangle(b, lead);
            Write(g, "+2.8K", 20, C("lead_b"), lead, StringAlignment.Center);
            Write(g, "20:42", 20, Color.WhiteSmoke, new RectangleF(left + half - 45, top + 40, 90, 25), StringAlignment.Center);
        }
    }

    public class PickerForm : Form
    {
        readonly List<ThemeCard> cards = new List<ThemeCard>();
        readonly Label status = new Label();
        readonly Panel list = new Panel { Dock = DockStyle.Fill, AutoScroll = true };
        readonly Button edit, delete;
        readonly string ui;
        readonly string[] keys;
        readonly List<Dictionary<string, string>> builtIn;
        readonly Image bars, barsPlain, glow, logos, icons, logosHd, symbolsHd;
        readonly Dictionary<string, FontFamily> families = new Dictionary<string, FontFamily>();
        List<CustomTheme> custom;
        readonly List<PrivateFontCollection> fonts = new List<PrivateFontCollection>(); // vivas enquanto a janela existir

        public static string L(string pt, string en, string ko, string zh)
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
        public static Image ReadImage(string path) { return Image.FromStream(new MemoryStream(File.ReadAllBytes(path))); }

        public PickerForm()
        {
            Text = "TFM2 Esports Scoreboards";
            BackColor = Color.FromArgb(22, 23, 33);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            FormBorderStyle = FormBorderStyle.FixedSingle;
            MaximizeBox = false;
            StartPosition = FormStartPosition.CenterScreen;

            string mod = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
            ui = Path.Combine(mod, "aseprite_resources", "ui");
            foreach (string n in ThemeCard.FontScale.Keys.Concat(new[] { "fusion_pixel_10", "fusion_pixel_12" }))
            {
                var c = new PrivateFontCollection();
                c.AddFontFile(Path.Combine(mod, "font", n + ".ttf"));
                fonts.Add(c);
                families[n] = c.Families[0];
            }
            bars = ReadImage(Path.Combine(ui, "bars#sheet.png"));
            barsPlain = ReadImage(Path.Combine(ui, "bars_plain#sheet.png"));
            glow = ReadImage(Path.Combine(ui, "glow#sheet.png"));
            logos = ReadImage(Path.Combine(ui, "logos#sheet.png"));
            logosHd = ReadImage(Path.Combine(ui, "logos_hd#sheet.png"));
            symbolsHd = ReadImage(Path.Combine(ui, "symbols_hd#sheet.png"));
            icons = ReadImage(Path.Combine(ui, "icons#sheet.png"));
            string[] lines;
            using (var r = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("themes.tsv")))
                lines = r.ReadToEnd().Split(new[] { '\n' }, StringSplitOptions.RemoveEmptyEntries);
            keys = lines[0].Trim().Split('\t');

            builtIn = lines.Skip(1).Select(l => l.TrimEnd('\r').Split('\t'))
                .Select(v => keys.Select((k, n) => n).ToDictionary(n => keys[n], n => v[n])).ToList();

            var top = new Panel { Dock = DockStyle.Top, Height = 48 };
            var hint = new Label { AutoSize = true, Location = new Point(1010, 14) };
            hint.Text = L("Clique em um placar. Ele muda na hora, mesmo com a partida aberta.",
                "Click a scoreboard. It changes right away, even during a match.",
                "스코어보드를 클릭하세요. 경기 중에도 바로 바뀝니다.",
                "点击一个记分牌，比赛进行中也会立即切换。");
            Button create = MakeButton(L("Criar placar", "Create scoreboard", "스코어보드 만들기", "创建记分牌"), 170);
            edit = MakeButton(L("Editar", "Edit", "편집", "编辑"), 110);
            delete = MakeButton(L("Excluir", "Delete", "삭제", "删除"), 110);
            create.Location = new Point(12, 9);
            edit.Location = new Point(190, 9);
            delete.Location = new Point(308, 9);
            create.Click += delegate { Edit(null); };
            edit.Click += delegate { Edit(SelectedCustom()); };
            delete.Click += delegate { Delete(SelectedCustom()); };
            ThemeCard.Pixel = Config.Pixel;
            ThemeCard.White = Config.White;
            // Saves novos, ou uma atualização que apagou as folhas. Se não der, os logos ficam nas cores deles.
            if (ThemeCard.White) ThreadPool.QueueUserWorkItem(delegate { try { WhiteLogos.Make(); } catch (IOException) { } });
            var pixel = new CheckBox { AutoSize = true, Location = new Point(436, 13), Text = L("Fonte 8-bit", "8-bit font", "8비트 글꼴", "8 位像素字体"), Checked = ThemeCard.Pixel };
            pixel.CheckedChanged += delegate
            {
                if (pixel.Checked == ThemeCard.Pixel) return;
                if (Try(() => Config.Pixel = pixel.Checked)) ThemeCard.Pixel = pixel.Checked;
                else pixel.Checked = ThemeCard.Pixel;
                foreach (var c in cards) c.Invalidate();
            };
            Button teams = MakeButton(L("Cores dos times", "Team colors", "팀 색상", "队伍颜色"), 160);
            teams.Location = new Point(574, 9);
            teams.Click += delegate { Try(() => { using (var f = new TeamColors()) f.ShowDialog(this); }); };
            Button customize = MakeButton(L("Personalizar a tela", "Customize the screen", "화면 맞춤 설정", "自定义界面"), 200);
            customize.Location = new Point(742, 9);
            customize.Click += delegate { Try(() => { using (var f = new Customize(ui, SelectedCustom() != null, PreviewCard, Try)) f.ShowDialog(this); }); foreach (var c in cards) c.Invalidate(); };
            top.Controls.AddRange(new Control[] { hint, create, edit, delete, pixel, teams, customize });
            var bottom = new Panel { Dock = DockStyle.Bottom, Height = 34 };
            status.AutoSize = true;
            status.Location = new Point(12, 7);
            bottom.Controls.Add(status);
            // O que ocupa o resto da janela entra primeiro.
            Controls.AddRange(new Control[] { list, top, bottom });

            custom = CustomTheme.LoadAll(keys);
            // Uma atualização do mod pode apagar as imagens dos placares do jogador, ou mudar a pasta.
            if (custom.Count > 0)
                Try(() =>
                {
                    foreach (var t in custom.Where(t => !t.HasSheet(ui))) t.WriteSheet(ui, families);
                    CustomTheme.SaveTable(custom, keys, ui);
                });
            Fill();
            ClientSize = new Size(Math.Min(1534 + SystemInformation.VerticalScrollBarWidth, Screen.PrimaryScreen.WorkingArea.Width - 20),
                Math.Min(88 + cards.Count * 84, Screen.PrimaryScreen.WorkingArea.Height - 60));
        }

        public static Button MakeButton(string text, int width)
        {
            var b = new Button { Text = text, Size = new Size(width, 30), FlatStyle = FlatStyle.Flat, BackColor = Color.FromArgb(44, 47, 66), ForeColor = Color.White };
            b.FlatAppearance.BorderColor = Color.FromArgb(96, 100, 128);
            return b;
        }

        ThemeCard CustomCard(CustomTheme t)
        {
            Bitmap sheet = t.Draw(families["fusion_pixel_12"]), hd = t.DrawHd(families);
            var card = new ThemeCard(t.Row, sheet, CustomTheme.BarRect, sheet, CustomTheme.LogoRect, icons, families)
                { LogosHd = hd, SymbolsHd = hd, LogoHd = CustomTheme.LogoHd, SymbolHd = CustomTheme.SymbolHd };
            card.Disposed += delegate { sheet.Dispose(); hd.Dispose(); };
            return card;
        }

        /// Cores de exemplo da prévia: as de Gen.G e T1.
        static readonly string[] SampleTeams = { "#d9a92f", "#e2012d" };

        /// O placar em uso como na partida: com as cores dos times ou, com `sides`, em azul e vermelho. Os do jogador têm as deles.
        ThemeCard PreviewCard(bool sides)
        {
            CustomTheme mine = SelectedCustom();
            if (mine != null) return CustomCard(mine);
            Dictionary<string, string> row = cards.First(c => c.Selected).Theme;
            int i = builtIn.IndexOf(row);
            ThemeCard card = BuiltInCard(sides ? row : ThemeCard.Dye(row, SampleTeams), sides ? bars : barsPlain, i);
            if (!sides) { card.Glow = glow; card.GlowRow = i; }
            return card;
        }

        ThemeCard BuiltInCard(Dictionary<string, string> row, Image bar, int i)
        {
            return new ThemeCard(row, bar, new Rectangle(0, i * 36, int.Parse(row["width"]) / 2, 33), logos, new Rectangle(0, i * 65, 175, 64), icons, families)
                { LogosHd = logosHd, SymbolsHd = symbolsHd, LogoHd = new Rectangle(0, i * 260, 700, 256), SymbolHd = new Rectangle(0, i * 70, 160, 68) };
        }

        /// Os do jogador primeiro. Sem escolha, ou com id desconhecido, o mod usa o primeiro dos dele.
        void Fill()
        {
            foreach (var c in cards) c.Dispose();
            cards.Clear();
            cards.AddRange(custom.Select(CustomCard));
            cards.AddRange(builtIn.Select((t, i) => BuiltInCard(t, bars, i)));
            for (int i = 0; i < cards.Count; i++)
            {
                ThemeCard card = cards[i];
                card.Location = new Point(12, i * 84 + list.AutoScrollPosition.Y);
                card.Click += delegate { Pick(card); };
                list.Controls.Add(card);
            }
            Mark(cards.FirstOrDefault(c => c.Theme["id"] == Config.Theme) ?? cards[custom.Count]);
        }

        CustomTheme SelectedCustom()
        {
            ThemeCard card = cards.First(c => c.Selected);
            return custom.FirstOrDefault(t => t.Row == card.Theme);
        }

        void Mark(ThemeCard picked)
        {
            foreach (var c in cards) { c.Selected = c == picked; c.Invalidate(); }
            status.Text = L("Placar em uso: ", "Current scoreboard: ", "현재 스코어보드: ", "当前记分牌：") + picked.Theme["event"];
            edit.Enabled = delete.Enabled = SelectedCustom() != null;
        }

        bool Try(Action action)
        {
            try { action(); return true; }
            catch (IOException ex) { Fail(ex); }
            catch (UnauthorizedAccessException ex) { Fail(ex); }
            return false;
        }

        void Fail(Exception ex) { MessageBox.Show(this, ex.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Error); }

        void Pick(ThemeCard card)
        {
            if (Try(() => Config.Theme = card.Theme["id"])) Mark(card);
        }

        /// null = novo, a partir das cores do placar em uso.
        void Edit(CustomTheme old)
        {
            var row = new Dictionary<string, string>(cards.First(c => c.Selected).Theme);
            if (old == null) { row["id"] = CustomTheme.NewId(custom); row["event"] = L("MEU PLACAR", "MY SCOREBOARD", "내 스코어보드", "我的记分牌"); }
            var draft = new CustomTheme { Row = row, Symbol = old == null ? null : old.Symbol, Logo = old == null ? null : old.Logo };
            using (var f = new ThemeEditor(draft, CustomCard))
                if (f.ShowDialog(this) == DialogResult.OK) Save(old, draft);
        }

        void Save(CustomTheme old, CustomTheme draft)
        {
            List<CustomTheme> next = old == null ? custom.Concat(new[] { draft }).ToList() : custom.Select(t => t == old ? draft : t).ToList();
            bool saved = Try(() =>
            {
                Directory.CreateDirectory(Config.Dir);
                draft.SaveLogos();
                draft.WriteSheet(ui, families);
                CustomTheme.SaveTable(next, keys, ui);
                Config.Theme = draft.Id;
            });
            if (!saved) return;
            custom = next;
            Fill();
            status.Text += L("  |  Reinicie o jogo para ele aparecer.", "  |  Restart the game to see it.", "  |  게임을 다시 시작하면 나타납니다.", "  |  重启游戏后生效。");
        }

        void Delete(CustomTheme t)
        {
            string ask = L("Excluir este placar? Não dá para desfazer.", "Delete this scoreboard? This cannot be undone.", "이 스코어보드를 삭제할까요? 되돌릴 수 없습니다.", "删除该记分牌？此操作无法撤销。");
            if (MessageBox.Show(this, ask + "\n\n" + t.Row["event"], Text, MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2) == DialogResult.Yes) Remove(t);
        }

        void Remove(CustomTheme t)
        {
            List<CustomTheme> next = custom.Where(c => c != t).ToList();
            // A tabela primeiro: se apagar as imagens falhar, sobra só um arquivo sem uso.
            if (!Try(() => { Config.Theme = builtIn[0]["id"]; CustomTheme.SaveTable(next, keys, ui); })) return;
            custom = next;
            Fill();
            Try(() => t.Delete(ui));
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
