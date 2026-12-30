// Cores dos times: a automática sai do logo (quem lê é o mod, em logos.rs) e o jogador pode trocar.
// Lê teams.tsv (nome, cor automática, número do logo) e teams\<n>.png; grava team_colors.tsv (nome, #rrggbb), que o mod relê sozinho.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

namespace TFM2ScoreboardPicker
{
    class TeamColors : Form
    {
        static string ListPath { get { return Path.Combine(Config.Dir, "teams.tsv"); } }
        static string ChosenPath { get { return Path.Combine(Config.Dir, "team_colors.tsv"); } }

        readonly Dictionary<string, string> chosen = new Dictionary<string, string>();
        readonly FlowLayoutPanel list = new FlowLayoutPanel { Dock = DockStyle.Fill, AutoScroll = true, Padding = new Padding(8, 0, 0, 0) };
        readonly List<IDisposable> images = new List<IDisposable>();
        readonly ToolTip tip = new ToolTip();

        public static string[][] ReadTable(string path)
        {
            return File.Exists(path) ? File.ReadAllLines(path).Select(l => l.Split('\t')).Where(v => v.Length > 1 && v[0] != "").ToArray() : new string[0][];
        }

        static bool IsColor(string s) { return Regex.IsMatch(s, "^#[0-9a-fA-F]{6}$"); }

        public TeamColors()
        {
            Text = PickerForm.L("Cores dos times", "Team colors", "팀 색상", "队伍颜色");
            BackColor = Color.FromArgb(22, 23, 33);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            MinimizeBox = ShowInTaskbar = false;
            StartPosition = FormStartPosition.CenterParent;
            Rectangle screen = Screen.PrimaryScreen.WorkingArea;
            ClientSize = new Size(Math.Min(1130, screen.Width - 40), Math.Min(720, screen.Height - 80));

            string[][] teams = ReadTable(ListPath);
            foreach (string[] v in ReadTable(ChosenPath).Where(v => IsColor(v[1]))) chosen[v[0]] = v[1];

            var top = new Panel { Dock = DockStyle.Top, Height = 76 };
            var search = new TextBox { Location = new Point(12, 10), Size = new Size(240, 28), AccessibleName = PickerForm.L("Procurar time", "Find team", "팀 찾기", "查找队伍") };
            top.Controls.Add(search);
            top.Controls.Add(new Label { AutoSize = true, Location = new Point(262, 13), Text = search.AccessibleName });
            top.Controls.Add(new Label
            {
                AutoSize = true, Location = new Point(12, 46), ForeColor = Color.Silver,
                Text = teams.Length == 0
                    ? PickerForm.L("Abra um save no jogo com o mod ligado: os times dele aparecem aqui.", "Load a save in the game with the mod on: its teams will show up here.",
                        "모드를 켠 상태로 게임에서 세이브를 불러오면 팀이 여기에 표시됩니다.", "启用模组并在游戏中载入存档后，队伍会显示在这里。")
                    : PickerForm.L("Clique no time para trocar a cor; X volta para a do logo. Se os dois times tiverem cores parecidas, um deles fica com a do lado (azul ou vermelho).",
                        "Click a team to change its color; X goes back to the logo's color. If both teams have similar colors, one of them gets the color of its side (blue or red).",
                        "팀을 클릭해 색을 바꾸세요. X는 로고 색으로 되돌립니다. 두 팀의 색이 비슷하면 한 팀은 진영 색(파란색 또는 빨간색)을 사용합니다.",
                        "点击队伍更换颜色；X 恢复为徽标颜色。若两队颜色相近，其中一队将使用所在方的颜色（蓝色或红色）。")
            });
            // O que ocupa o resto da janela entra primeiro.
            Controls.Add(list);
            Controls.Add(top);
            foreach (string[] v in teams.OrderBy(v => v[0], StringComparer.CurrentCultureIgnoreCase)) AddTeam(v[0], v[1], v.Length > 2 ? v[2] : "");
            search.TextChanged += delegate
            {
                list.SuspendLayout();
                foreach (Control c in list.Controls) c.Visible = c.Name.IndexOf(search.Text.Trim(), StringComparison.CurrentCultureIgnoreCase) >= 0;
                list.ResumeLayout();
            };
        }

        void AddTeam(string name, string auto, string logo)
        {
            var row = new Panel { Name = name, Size = new Size(264, 60), Margin = new Padding(4) };
            Button pick = PickerForm.MakeButton(name.Replace("&", "&&"), 228), reset = PickerForm.MakeButton("X", 32);
            pick.Height = reset.Height = 60;
            pick.BackColor = Color.FromArgb(62, 66, 88); // logos pretos também aparecem
            pick.ImageAlign = pick.TextAlign = ContentAlignment.MiddleLeft;
            pick.TextImageRelation = TextImageRelation.ImageBeforeText;
            pick.AccessibleName = name;
            reset.Left = 232;
            reset.AccessibleName = PickerForm.L("Cor do logo: ", "Logo color: ", "로고 색상: ", "徽标颜色：") + name;
            tip.SetToolTip(pick, name);
            Bitmap small = ReadLogo(logo);
            if (small != null) images.Add(small);
            Func<string> now = () => chosen.ContainsKey(name) ? chosen[name] : auto;
            Action show = () =>
            {
                Image old = pick.Image;
                pick.Image = Swatch(small, now());
                if (old != null) old.Dispose();
                reset.Enabled = chosen.ContainsKey(name);
            };
            show();
            pick.Disposed += delegate { pick.Image.Dispose(); };
            pick.Click += delegate
            {
                using (var d = new ColorDialog { FullOpen = true, Color = IsColor(now()) ? ColorTranslator.FromHtml(now()) : Color.White })
                    if (d.ShowDialog(this) == DialogResult.OK) Change(name, string.Format("#{0:x2}{1:x2}{2:x2}", d.Color.R, d.Color.G, d.Color.B), show);
            };
            reset.Click += delegate { Change(name, null, show); };
            row.Controls.AddRange(new Control[] { pick, reset });
            list.Controls.Add(row);
        }

        /// Grava na hora, como a escolha do placar. null = a cor do logo.
        void Change(string name, string color, Action show)
        {
            string before = chosen.ContainsKey(name) ? chosen[name] : null;
            Put(name, color);
            try
            {
                Directory.CreateDirectory(Config.Dir);
                File.WriteAllLines(ChosenPath, chosen.Select(c => c.Key + "\t" + c.Value), new UTF8Encoding(false));
            }
            catch (Exception ex)
            {
                if (!(ex is IOException || ex is UnauthorizedAccessException)) throw;
                Put(name, before);
                MessageBox.Show(this, ex.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
            show();
        }

        void Put(string name, string color)
        {
            if (color == null) chosen.Remove(name);
            else chosen[name] = color;
        }

        public static Bitmap ReadLogo(string number)
        {
            string path = Path.Combine(Config.Dir, "teams", number + ".png");
            if (number == "" || !File.Exists(path)) return null;
            try
            {
                using (Image full = PickerForm.ReadImage(path))
                {
                    float k = 48f / Math.Max(full.Width, full.Height);
                    var b = new Bitmap(48, 48);
                    using (Graphics g = Graphics.FromImage(b))
                    {
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.DrawImage(full, (48 - full.Width * k) / 2, (48 - full.Height * k) / 2, full.Width * k, full.Height * k);
                    }
                    return b;
                }
            }
            catch (IOException) { return null; } // o mod está gravando
            catch (ArgumentException) { return null; }
        }

        /// A cor numa faixa ao lado do logo. Sem cor, metade azul e metade vermelha.
        static Bitmap Swatch(Bitmap logo, string color)
        {
            var b = new Bitmap(74, 48);
            using (Graphics g = Graphics.FromImage(b))
            {
                bool known = IsColor(color);
                using (var up = new SolidBrush(ColorTranslator.FromHtml(known ? color : "#3f6bff"))) g.FillRectangle(up, 0, 0, 14, 48);
                if (!known) using (var down = new SolidBrush(ColorTranslator.FromHtml("#f0404f"))) g.FillRectangle(down, 0, 24, 14, 24);
                if (logo != null) g.DrawImage(logo, 20, 0, 48, 48);
            }
            return b;
        }

        protected override void Dispose(bool disposing)
        {
            base.Dispose(disposing);
            if (!disposing) return;
            tip.Dispose();
            foreach (var i in images) i.Dispose();
        }
    }
}
