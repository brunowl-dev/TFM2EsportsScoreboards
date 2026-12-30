// Personalizar a tela: liga e desliga cada parte do placar (Config.Parts), com uma prévia da partida que muda a cada escolha.
// A prévia é desenhada aqui, na escala da tela (1920x1080), com as imagens do mod. Desligadas, as partes do jogo aparecem como são nele.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Windows.Forms;

namespace TFM2ScoreboardPicker
{
    /// Uma folha de imagens do mod e as posições dela.
    class Sheet : IDisposable
    {
        readonly Image image;
        readonly string index;

        public Sheet(string ui, string name)
        {
            image = PickerForm.ReadImage(Path.Combine(ui, name + "#sheet.png"));
            index = File.ReadAllText(Path.Combine(ui, name + "#data.sprite_sheet"));
        }

        /// false = a folha não tem essa imagem.
        public bool Draw(Graphics g, string tag, Rectangle r)
        {
            Match m = Regex.Match(index, "\"" + Regex.Escape(tag) + "\"\\s*:\\s*\\{([^}]*)\\}");
            if (!m.Success) return false;
            Func<string, float> n = key => float.Parse(Regex.Match(m.Groups[1].Value, "\"" + key + "\"\\s*:\\s*([-0-9.eE]+)").Groups[1].Value, CultureInfo.InvariantCulture);
            g.DrawImage(image, r, new RectangleF(n("x") * image.Width, n("y") * image.Height, n("w") * image.Width, n("h") * image.Height), GraphicsUnit.Pixel);
            return true;
        }

        public void Dispose() { image.Dispose(); }
    }

    /// A tela da partida em visão ampla, com as medidas do mod e do jogo.
    static class MatchPreview
    {
        static readonly Color Dark = Color.FromArgb(22, 23, 33), Blue = Color.FromArgb(91, 115, 255), Red = Color.FromArgb(239, 100, 113), Ink = Color.FromArgb(244, 244, 244);
        static readonly string[] Names = { "KIIN", "CANYON", "CHOVY", "RULER", "DURO" }, Rivals = { "DORAN", "ONER", "FAKER", "PEYZ", "KERIA" };

        static void Fill(Graphics g, Color c, float x, float y, float w, float h) { using (var b = new SolidBrush(c)) g.FillRectangle(b, x, y, w, h); }

        /// Caixa do mod: borda, moldura e fundo.
        static void Box(Graphics g, Color line, Color back, float x, float y, float w, float h, int edge)
        {
            Fill(g, line, x, y, w, h);
            Fill(g, back, x + edge, y + edge, w - 2 * edge, h - 2 * edge);
        }

        /// Caixa do jogo, com cantos redondos.
        static void Round(Graphics g, Color line, float x, float y, float w, float h)
        {
            using (var path = new GraphicsPath())
            using (var back = new SolidBrush(Dark))
            using (var pen = new Pen(line, 2))
            {
                const int d = 20;
                path.AddArc(x, y, d, d, 180, 90); path.AddArc(x + w - d, y, d, d, 270, 90);
                path.AddArc(x + w - d, y + h - d, d, d, 0, 90); path.AddArc(x, y + h - d, d, d, 90, 90);
                path.CloseFigure();
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.FillPath(back, path); g.DrawPath(pen, path);
                g.SmoothingMode = SmoothingMode.None;
            }
        }

        /// Texto do jogo original.
        static void Text(Graphics g, string s, int size, Color c, float x, float y, float w, float h, StringAlignment align)
        {
            TextRenderingHint old = g.TextRenderingHint;
            g.TextRenderingHint = TextRenderingHint.AntiAlias;
            using (var f = new Font("Segoe UI", size, FontStyle.Bold, GraphicsUnit.Pixel))
            using (var b = new SolidBrush(c))
            using (var sf = new StringFormat { Alignment = align, LineAlignment = StringAlignment.Center, FormatFlags = StringFormatFlags.NoWrap })
                g.DrawString(s, f, b, new RectangleF(x, y, w, h), sf);
            g.TextRenderingHint = old;
        }

        static void Person(Graphics g, Color c, float x, float y, float size)
        {
            using (var b = new SolidBrush(c)) { g.FillEllipse(b, x + size * 0.3f, y + size * 0.12f, size * 0.4f, size * 0.4f); g.FillPie(b, x + size * 0.1f, y + size * 0.56f, size * 0.8f, size * 0.88f, 180, 180); }
        }

        /// `on` = que partes estão ligadas; `turn` = vez do patrocinador embaixo do jogador em foco.
        public static Bitmap Draw(ThemeCard card, Func<string, bool> on, Dictionary<string, Sheet> sheets, bool turn)
        {
            var screen = new Bitmap(1920, 1080);
            string id = card.Theme["id"];
            Color panel = card.C("panel"), line = card.C("line");
            Color[] side = { card.C("side_b"), card.C("side_r") };
            using (var g = Graphics.FromImage(screen))
            {
                ThemeCard.Prepare(g);
                Map(g);
                if (on("top")) card.PaintBar(g, 310, 0); else GameTop(g);
                if (on("notices")) Notice(g, card, sheets, id, side[0], on("sponsors"));
                if (on("power")) Power(g, card, side[1]);
                if (on("timer")) Timers(g, card);
                for (int i = 0; i < 8; i++) Round(g, Color.FromArgb(74, 76, 86), 19 + i * 35.5f, on("top") ? 72 : 64, 31, 30); // botões de tempo
                Buttons(g, card, on("buttons"), on("focus"), panel, line, side);
                Panel(g, card, on("panel"), panel, line, side);
                if (on("cams"))
                    for (int s = 0; s < 2; s++)
                    {
                        float x = s == 0 ? 351 : 1305, w = s == 0 ? 265 : 255;
                        Box(g, line, Color.Black, x, 841, w, 183, 2);
                        Person(g, Color.FromArgb(96, 100, 120), x + w / 2 - 74, 845, 146);
                        Fill(g, Color.FromArgb(235, 0, 0, 0), x + 2, 990, w - 4, 34);
                        Fill(g, side[s], x, 1020, w, 4);
                        card.Write(g, (s == 0 ? Names : Rivals)[2], 24, Ink, new RectangleF(x, 989, w, 30), StringAlignment.Center);
                    }
                if (on("focus")) Focus(g, card, sheets, id, panel, line, side[0], on("sponsors") && turn);
                else Text(g, "Mid: Focus!\nJungle: On my way", 18, Color.FromArgb(200, 204, 216), 19, 860, 320, 60, StringAlignment.Near);
            }
            return screen;
        }

        static void Map(Graphics g)
        {
            g.Clear(Color.FromArgb(24, 40, 36));
            using (var lane = new Pen(Color.FromArgb(44, 64, 54), 90)) { g.DrawLine(lane, 300, 1000, 1620, 100); g.DrawLines(lane, new[] { new Point(420, 1000), new Point(420, 190), new Point(1500, 190) }); }
            using (var river = new Pen(Color.FromArgb(26, 62, 76), 70)) g.DrawLine(river, 520, 200, 1400, 900);
            Fill(g, Color.FromArgb(12, 14, 20), 1560, 720, 360, 360);
            Fill(g, Color.FromArgb(104, 94, 62), 1572, 732, 336, 336);
            using (var lane = new Pen(Color.FromArgb(66, 60, 44), 14)) { g.DrawRectangle(lane, 1600, 760, 280, 280); g.DrawLine(lane, 1600, 1040, 1880, 760); }
            for (int i = 0; i < 5; i++) { Fill(g, Blue, 1620 + i * 26, 1010 - i * 24, 14, 14); Fill(g, Red, 1700 + i * 34, 920 - i * 28, 14, 14); }
        }

        static void GameTop(Graphics g)
        {
            Fill(g, Dark, 0, 0, 1920, 50);
            Fill(g, Blue, 0, 0, 4, 50); Fill(g, Red, 1916, 0, 4, 50);
            using (var b = new SolidBrush(Color.FromArgb(120, 200, 200, 200))) { g.FillEllipse(b, 20, 5, 40, 40); g.FillEllipse(b, 1860, 5, 40, 40); }
            Text(g, "Gen.G", 26, Ink, 65, 0, 300, 50, StringAlignment.Near); Text(g, "T1", 26, Ink, 1555, 0, 300, 50, StringAlignment.Far);
            Text(g, "0   0   3   38.0K", 18, Blue, 640, 0, 250, 50, StringAlignment.Far); Text(g, "35.2K   1   0   0", 18, Red, 1030, 0, 250, 50, StringAlignment.Near);
            Text(g, "5  x  3", 24, Ink, 890, 0, 140, 50, StringAlignment.Center);
            Text(g, "20:42", 18, Ink, 890, 48, 140, 26, StringAlignment.Center);
        }

        /// A caixa do Worlds. Cada placar tem a sua, mas o lugar é parecido.
        static void Notice(Graphics g, ThemeCard card, Dictionary<string, Sheet> sheets, string id, Color team, bool sponsors)
        {
            Box(g, Color.FromArgb(6, 7, 11), Color.FromArgb(20, 19, 31), 660, 66, 600, 50, 2);
            Box(g, team, Color.FromArgb(42, 26, 72), 662, 68, 596, 46, 2);
            sheets["monsters"].Draw(g, "morgard_box_idle_0", new Rectangle(666, 70, 100, 42));
            card.Write(g, "GEN.G", 24, Ink, new RectangleF(778, 69, 330, 23), StringAlignment.Near);
            card.Write(g, "MORGARD SLAIN", 20, Color.FromArgb(192, 140, 255), new RectangleF(778, 91, 330, 21), StringAlignment.Near);
            if (sponsors) sheets["brands"].Draw(g, id + "_0", new Rectangle(1118, 69, 134, 44));
        }

        static void Power(Graphics g, ThemeCard card, Color team)
        {
            Box(g, Color.Black, team, 1610, 0, 210, 62, 2);
            Fill(g, Color.FromArgb(20, 19, 31), 1614, 4, 202, 54);
            Fill(g, Color.FromArgb(42, 26, 72), 1614, 38, 202, 20);
            card.Icon(g, 30, 11, Color.FromArgb(192, 140, 255), new RectangleF(1621, 13, 22, 18));
            card.Icon(g, 10, 9, Color.FromArgb(255, 211, 90), new RectangleF(1660, 7, 18, 18));
            card.Write(g, "+3,400", 24, Ink, new RectangleF(1684, 4, 128, 25), StringAlignment.Near);
            Fill(g, Color.FromArgb(154, 61, 242), 1656, 31, 78, 6);
            card.Write(g, "MORGARD POWER PLAY", 12, Ink, new RectangleF(1614, 38, 202, 20), StringAlignment.Center);
        }

        static void Timers(Graphics g, ThemeCard card)
        {
            Color[] light = { Color.FromArgb(192, 140, 255), Color.FromArgb(143, 224, 138) }, edge = { Color.FromArgb(122, 63, 192), Color.FromArgb(60, 143, 66) }, back = { Color.FromArgb(23, 16, 42), Color.FromArgb(14, 26, 18) };
            for (int i = 0; i < 2; i++)
            {
                float x = 8 + i * 138;
                Box(g, Color.FromArgb(6, 7, 11), edge[i], x, 0, 136, 48, 2);
                Fill(g, back[i], x + 4, 4, 128, 40);
                card.Icon(g, i == 0 ? 30 : 20, 11, light[i], new RectangleF(x + 8, 10, 33, 27));
                card.Write(g, i == 0 ? "1:42" : "0:35", 36, Ink, new RectangleF(x + 42, 8, 90, 32), StringAlignment.Center);
            }
        }

        static void Buttons(Graphics g, ThemeCard card, bool mod, bool focus, Color panel, Color line, Color[] side)
        {
            // A coluna do jogo sobe para o bloco do jogador em foco não cobrir a câmera automática.
            float top = mod ? 379 : focus ? 350 : 382;
            for (int s = 0; s < 2; s++)
                for (int i = 0; i < 5; i++)
                {
                    float y = top + i * 67, w = !mod ? 300 : s == 0 ? 350 : 360, x = s == 0 ? (mod ? 0 : 10) : 1920 - w - (mod ? 0 : 10);
                    string name = (s == 0 ? Names : Rivals)[i];
                    if (mod) { Box(g, line, panel, x, y, w, 60, 2); Fill(g, side[s], s == 0 ? x + 2 : x + w - 6, y + 2, 4, 56); }
                    else Round(g, Color.FromArgb(74, 76, 86), x, y, w, 60);
                    Person(g, Color.FromArgb(150, 154, 172), x + 12, y + 10, 40);
                    if (mod) card.Write(g, name, 20, Ink, new RectangleF(x + 60, y + 11, w - 130, 24), StringAlignment.Near);
                    else Text(g, "Lv.9 " + name + " (F" + (s * 5 + i + 1) + ")", 16, Ink, x + 56, y + 9, 200, 28, StringAlignment.Near);
                    Fill(g, Color.FromArgb(28, 42, 34), x + 60, y + 39, w - 70, 10);
                    Fill(g, mod ? Color.FromArgb(63, 174, 85) : Color.FromArgb(34, 202, 173), x + 60, y + 39, (w - 70) * (1 - 0.13f * ((i * 2 + s) % 4)), 10);
                }
            if (mod) { Box(g, line, panel, 0, top + 330, 350, 26, 2); card.Write(g, "AUTO CAMERA (R)", 20, Ink, new RectangleF(0, top + 331, 350, 24), StringAlignment.Center); }
            else { Round(g, Color.FromArgb(74, 76, 86), 10, top + 335, 300, 50); Text(g, "Auto Camera(R)", 18, Ink, 10, top + 335, 300, 50, StringAlignment.Center); }
        }

        static void Panel(Graphics g, ThemeCard card, bool mod, Color panel, Color line, Color[] side)
        {
            if (mod) { Fill(g, panel, 0, 1024, 1560, 56); Box(g, line, panel, 616, 841, 689, 183, 2); }
            else { Fill(g, Dark, 0, 1024, 1560, 56); Round(g, Dark, 616, 841, 689, 194); }
            Color soft = Color.FromArgb(60, 64, 80);
            string[] kda = { "2/0/3", "1/1/4", "2/0/1", "0/1/3", "0/1/5" }, diff = { "412", "1.2K", "356", "890", "77" };
            for (int i = 0; i < 5; i++)
            {
                float y = 851 + i * 34.5f;
                if (mod && i > 0) Fill(g, Color.FromArgb(96, line), 618, y - 3, 685, 1);
                for (int s = 0; s < 2; s++)
                {
                    Func<float, float, float> at = (x, w) => s == 0 ? 616 + x : 1305 - x - w;
                    for (int n = 0; n < 4; n++) Fill(g, mod ? line : soft, at(12 + n * 25, 23), y + 2, 23, 23);
                    for (int n = 0; mod && n < 4; n++) Fill(g, Color.FromArgb(11, 12, 18), at(13 + n * 25, 21), y + 3, 21, 21);
                    Fill(g, mod ? side[s] : s == 0 ? Color.FromArgb(38, 60, 191) : Color.FromArgb(176, 46, 58), at(256, 28), y, 28, 28);
                    Person(g, Color.FromArgb(220, 222, 232), at(256, 28), y, 28);
                    string cs = (58 - i * 9 + s * 3).ToString();
                    if (mod) { card.Write(g, kda[i], 20, Ink, new RectangleF(at(112, 80), y, 80, 28), StringAlignment.Center); card.Write(g, cs, 20, Ink, new RectangleF(at(194, 56), y, 56, 28), StringAlignment.Center); }
                    else { Text(g, kda[i], 18, Ink, at(112, 80), y, 80, 28, StringAlignment.Center); Text(g, cs, 18, Ink, at(194, 56), y, 56, 28, StringAlignment.Center); }
                }
                if (mod)
                {
                    // Número e seta na cor de quem está na frente.
                    int s = i % 2, x = s == 0 ? 922 : 998, tip = s == 0 ? -8 : 8;
                    card.Write(g, diff[i], 20, side[s], new RectangleF(925, y, 70, 28), StringAlignment.Center);
                    using (var b = new SolidBrush(side[s])) g.FillPolygon(b, new[] { new PointF(x, y + 7), new PointF(x, y + 21), new PointF(x + tip, y + 14) });
                }
                else Text(g, diff[i], 18, i % 2 == 0 ? Blue : Red, 920, y, 80, 28, StringAlignment.Center);
            }
        }

        static void Focus(Graphics g, ThemeCard card, Dictionary<string, Sheet> sheets, string id, Color panel, Color line, Color team, bool sponsor)
        {
            Fill(g, panel, 0, 740, 350, 284);
            Fill(g, line, 0, 740, 350, 2); Fill(g, line, 0, 768, 350, 2);
            card.Write(g, "PATCH 26.3", 20, Ink, new RectangleF(0, 742, 350, 26), StringAlignment.Center);
            Fill(g, team, 0, 770, 4, 126);
            Fill(g, team, 10, 778, 60, 60); Fill(g, Color.FromArgb(150, 10, 11, 17), 12, 780, 56, 56);
            Person(g, Ink, 14, 782, 52);
            card.Write(g, "Chovy", 24, Ink, new RectangleF(76, 774, 170, 27), StringAlignment.Near);
            card.Write(g, "2/0/1", 20, Color.FromArgb(255, 211, 90), new RectangleF(240, 774, 100, 27), StringAlignment.Far);
            Fill(g, Color.FromArgb(28, 42, 34), 76, 802, 264, 22); Fill(g, Color.FromArgb(63, 174, 85), 76, 802, 218, 22);
            card.Write(g, "1820 / 2200", 20, Ink, new RectangleF(76, 802, 264, 22), StringAlignment.Center);
            Fill(g, Color.FromArgb(63, 127, 224), 76, 826, 264, 14);
            for (int i = 0; i < 3; i++)
            {
                Box(g, line, Color.FromArgb(10, 11, 17), 10 + 52 * i, 844, 48, 48, 2);
                card.Write(g, "12R".Substring(i, 1), 24, Color.FromArgb(138, 143, 166), new RectangleF(10 + 52 * i, 844, 48, 48), StringAlignment.Center);
                card.Write(g, new[] { "310", "96", "172" }[i], 20, Ink, new RectangleF(186 + 60 * i, 845, 40, 23), StringAlignment.Near);
                card.Write(g, new[] { "0", "58", "113" }[i], 20, Ink, new RectangleF(186 + 60 * i, 869, 40, 23), StringAlignment.Near);
            }
            var logo = new Rectangle(0, 896, 350, 128);
            if (!sponsor || !sheets[ThemeCard.Pixel ? "sponsors" : "sponsors_hd"].Draw(g, id + "_0", logo)) card.PaintLogo(g, logo);
            Fill(g, line, 0, 894, 350, 2);
        }
    }

    class Customize : Form
    {
        readonly Dictionary<string, CheckBox> parts = new Dictionary<string, CheckBox>();
        readonly Dictionary<string, Sheet> sheets;
        readonly PictureBox preview = new PictureBox { SizeMode = PictureBoxSizeMode.Zoom };
        readonly Timer timer = new Timer { Interval = 2500 };
        readonly CheckBox sides;
        readonly Button byTeam;
        readonly Func<bool, ThemeCard> makeCard;
        bool turn = true;

        static readonly string[] AroundTheBar = { "notices", "power", "timer" };

        /// `ownColors` = placar criado pelo jogador, que fica com as cores que ele escolheu. `makeCard` = o placar em uso, com ou sem as cores dos times; `attempt` grava e avisa se der erro.
        public Customize(string ui, bool ownColors, Func<bool, ThemeCard> makeCard, Func<Action, bool> attempt)
        {
            this.makeCard = makeCard;
            Text = PickerForm.L("Personalizar a tela", "Customize the screen", "화면 맞춤 설정", "自定义界面");
            BackColor = Color.FromArgb(22, 23, 33);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MinimizeBox = MaximizeBox = ShowInTaskbar = false;
            StartPosition = FormStartPosition.CenterParent;
            // Metade da tela do jogo, ou menos em monitores pequenos.
            int width = Math.Min(960, Screen.PrimaryScreen.WorkingArea.Width - 410);
            preview.Bounds = new Rectangle(370, 14, width, width * 9 / 16);
            preview.AccessibleName = PickerForm.L("Prévia da partida", "Match preview", "경기 미리보기", "比赛预览");

            int y = 12;
            Action<string> title = text => { Controls.Add(new Label { AutoSize = true, Location = new Point(12, y), MaximumSize = new Size(346, 0), ForeColor = Color.Silver, Text = text }); y += 24; };
            Func<string, bool, Action<bool>, CheckBox> add = (text, now, save) =>
            {
                var box = new CheckBox { AutoSize = true, Location = new Point(18, y), Text = text, Checked = now };
                box.CheckedChanged += delegate
                {
                    if (box.Checked != now && attempt(() => save(box.Checked))) now = box.Checked;
                    box.Checked = now;
                    Redraw();
                };
                Controls.Add(box);
                y += 27;
                return box;
            };
            Action<string, string> part = (key, text) => parts[key] = add(text, Config.On(key), v => Config.Turn(key, v));

            title(PickerForm.L("Desligadas, voltam a ser as do jogo:", "Off = the game's original:", "끄면 게임 기본 화면으로 돌아갑니다:", "关闭后恢复游戏原版："));
            part("top", PickerForm.L("Placar de cima", "Top scoreboard", "상단 스코어보드", "顶部记分牌"));
            part("panel", PickerForm.L("Painel de stats do meio", "Bottom stats panel", "하단 스탯 패널", "底部数据面板"));
            part("buttons", PickerForm.L("Botões dos jogadores e janelas do mouse", "Player buttons and hover windows", "선수 버튼과 마우스 창", "选手按钮和悬停窗口"));
            y += 8;
            title(PickerForm.L("Desligadas, somem:", "Off = hidden:", "끄면 표시되지 않습니다:", "关闭后隐藏："));
            part("focus", PickerForm.L("Jogador em foco (canto de baixo)", "Player in focus (bottom left)", "주목 선수 (왼쪽 아래)", "焦点选手（左下角）"));
            part("sponsors", PickerForm.L("Patrocinadores", "Sponsors", "스폰서", "赞助商"));
            part("cams", PickerForm.L("Câmeras dos jogadores", "Player cams", "선수 캠", "选手镜头"));
            part("notices", PickerForm.L("Avisos de Morgard e Serpen", "Morgard and Serpen alerts", "모르가드/서펜 알림", "Morgard 和 Serpen 提示"));
            part("power", PickerForm.L("Morgard Power Play", "Morgard Power Play", "Morgard Power Play", "Morgard Power Play"));
            part("timer", PickerForm.L("Relógio dos objetivos", "Objective timers", "오브젝트 타이머", "目标计时器"));
            part("intro", PickerForm.L("Animação de entrada (fora da prévia)", "Intro animation (not in the preview)", "시작 애니메이션 (미리보기에 없음)", "开场动画（预览中不显示）"));
            y += 8;
            title(PickerForm.L("Cores e idioma:", "Colors and language:", "색상과 언어:", "颜色和语言："));
            sides = add(PickerForm.L("Lados sempre azul e vermelho", "Always blue and red sides", "항상 파란색/빨간색 진영", "始终使用蓝红双方颜色"), Config.Sides, v => Config.Sides = v);
            sides.Enabled = !ownColors;
            add(PickerForm.L("Logos dos times todos brancos", "All-white team logos", "팀 로고를 모두 흰색으로", "队伍徽标全部白色"), Config.White, v =>
            {
                Cursor.Current = Cursors.WaitCursor;
                if (v) WhiteLogos.Make();
                Config.White = ThemeCard.White = v;
            });
            byTeam = PickerForm.MakeButton(PickerForm.L("Logos brancos por time", "White logos by team", "팀별 흰색 로고", "各队白色徽标"), 210);
            byTeam.Location = new Point(36, y);
            byTeam.Click += delegate { attempt(() => { using (var f = new WhiteTeams(ui, attempt)) f.ShowDialog(this); }); };
            Controls.Add(byTeam);
            y += 38;
            add(PickerForm.L("Idioma da liga (LCK, LPL, CBLOL)", "League language (LCK, LPL, CBLOL)", "리그 언어 (LCK, LPL, CBLOL)", "赛区语言（LCK、LPL、CBLOL）"), Config.Local, v => Config.Local = v);

            var note = new Label { AutoSize = true, Location = new Point(370, preview.Bottom + 10), MaximumSize = new Size(width, 0), ForeColor = Color.Silver };
            note.Text = PickerForm.L("Cores e idioma mudam na hora; as partes, a partir da próxima partida aberta. Logos brancos: se o jogo estiver aberto, reabra-o. Avisos, Power Play e relógio precisam do placar de cima. Prévia ilustrativa.",
                "Colors and language change right away; the parts, from the next match you open. White logos: if the game is open, restart it. Alerts, Power Play and timers need the top scoreboard. The preview is illustrative.",
                "색상과 언어는 바로 바뀌고, 각 요소는 다음 경기 화면부터 적용됩니다. 흰색 로고는 게임이 켜져 있으면 다시 시작해야 적용됩니다. 알림, Power Play, 타이머는 상단 스코어보드가 필요합니다. 미리보기는 예시입니다.",
                "颜色和语言立即生效；各部分从下一场打开的比赛开始生效。白色徽标：若游戏已打开，请重启游戏。提示、Power Play 和计时器依附于顶部记分牌。预览仅供参考。");
            Controls.Add(note);
            Controls.Add(preview);
            ClientSize = new Size(preview.Right + 14, Math.Max(y + 8, note.Top + 56));

            sheets = new[] { "monsters", "brands", "sponsors", "sponsors_hd" }.ToDictionary(n => n, n => new Sheet(ui, n));
            // Na partida, o logo do evento e os patrocinadores também se revezam.
            timer.Tick += delegate { turn = !turn; Redraw(); };
            timer.Start();
            Redraw();
        }

        /// O que vai aparecer: o que fica em volta da barra depende dela, como no parts.rs.
        bool IsOn(string part) { return parts[part].Checked && (parts["top"].Checked || !AroundTheBar.Contains(part)); }

        void Redraw()
        {
            if (sheets == null) return;
            foreach (string p in AroundTheBar) parts[p].Enabled = parts["top"].Checked;
            byTeam.Enabled = ThemeCard.White;
            Image old = preview.Image;
            using (ThemeCard card = makeCard(sides.Checked)) preview.Image = MatchPreview.Draw(card, IsOn, sheets, turn);
            if (old != null) old.Dispose();
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                timer.Dispose();
                if (preview.Image != null) preview.Image.Dispose();
                if (sheets != null) foreach (Sheet s in sheets.Values) s.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
