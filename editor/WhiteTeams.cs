// Logos brancos: mostra a versão automática de cada time (feita pela DLL do mod, em white.rs) e deixa trocar por uma imagem do jogador.
// Grava white_logos\<chave>.png e white_logos.tsv (nome do time, chave), que o mod relê sozinho. A chave sai do conteúdo do PNG.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

namespace TFM2ScoreboardPicker
{
    class WhiteTeams : Form
    {
        static string TablePath { get { return Path.Combine(Config.Dir, "white_logos.tsv"); } }
        static string Folder { get { return Path.Combine(Config.Dir, "white_logos"); } }
        static string ImagePath(string key) { return Path.Combine(Folder, key + ".png"); }

        readonly string ui;
        readonly Func<Action, bool> attempt;
        readonly Dictionary<string, string> chosen = new Dictionary<string, string>();
        readonly FlowLayoutPanel list = new FlowLayoutPanel { Dock = DockStyle.Fill, AutoScroll = true, Padding = new Padding(8, 0, 0, 0) };
        readonly ToolTip tip = new ToolTip();
        List<Sheet> sheets = new List<Sheet>();

        /// CRC-32 e tamanho, como o `key` do white.rs.
        public static string Key(byte[] png)
        {
            uint crc = 0xFFFFFFFF;
            foreach (byte b in png)
            {
                crc ^= b;
                for (int k = 0; k < 8; k++) crc = (crc & 1) != 0 ? (crc >> 1) ^ 0xEDB88320 : crc >> 1;
            }
            return (~crc).ToString("x8") + png.Length.ToString("x");
        }

        public WhiteTeams(string ui, Func<Action, bool> attempt)
        {
            this.ui = ui;
            this.attempt = attempt;
            Text = PickerForm.L("Logos brancos por time", "White logos by team", "팀별 흰색 로고", "各队白色徽标");
            BackColor = Color.FromArgb(22, 23, 33);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            MinimizeBox = ShowInTaskbar = false;
            StartPosition = FormStartPosition.CenterParent;
            Rectangle screen = Screen.PrimaryScreen.WorkingArea;
            ClientSize = new Size(Math.Min(1260, screen.Width - 40), Math.Min(720, screen.Height - 80));

            string[][] teams = TeamColors.ReadTable(Path.Combine(Config.Dir, "teams.tsv"));
            foreach (string[] v in TeamColors.ReadTable(TablePath).Where(v => Regex.IsMatch(v[1], "^[0-9a-f]+$") && File.Exists(ImagePath(v[1])))) chosen[v[0]] = v[1];
            LoadSheets();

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
                    : PickerForm.L("Clique no time para usar uma imagem sua (de preferência PNG com fundo transparente); X volta para a automática. Se o jogo estiver aberto, reabra-o.",
                        "Click a team to use your own image (preferably a PNG with a transparent background); X goes back to the automatic one. If the game is open, restart it.",
                        "팀을 클릭해 원하는 이미지를 사용하세요(투명 배경 PNG 권장). X는 자동 로고로 되돌립니다. 게임이 켜져 있으면 다시 시작하세요.",
                        "点击队伍使用自己的图片（建议使用透明背景的 PNG）；X 恢复为自动徽标。若游戏已打开，请重启游戏。")
            });
            // O que ocupa o resto da janela entra primeiro.
            Controls.Add(list);
            Controls.Add(top);
            foreach (string[] v in teams.OrderBy(v => v[0], StringComparer.CurrentCultureIgnoreCase)) AddTeam(v[0], v.Length > 2 ? v[2] : "");
            search.TextChanged += delegate
            {
                list.SuspendLayout();
                foreach (Control c in list.Controls) c.Visible = c.Name.IndexOf(search.Text.Trim(), StringComparison.CurrentCultureIgnoreCase) >= 0;
                list.ResumeLayout();
            };
        }

        /// As folhas que a DLL fez, da mais nova para a mais velha.
        void LoadSheets()
        {
            var next = new List<Sheet>();
            foreach (FileInfo f in new DirectoryInfo(ui).GetFiles("user_logos_*#sheet.png").OrderByDescending(f => f.LastWriteTimeUtc))
                try { next.Add(new Sheet(ui, f.Name.Replace("#sheet.png", ""))); }
                catch (IOException) { } // sendo gravada
                catch (ArgumentException) { }
            foreach (Sheet s in sheets) s.Dispose();
            sheets = next;
        }

        void AddTeam(string name, string logo)
        {
            var row = new Panel { Name = name, Size = new Size(300, 60), Margin = new Padding(4) };
            Button pick = PickerForm.MakeButton(name.Replace("&", "&&"), 264), reset = PickerForm.MakeButton("X", 32);
            pick.Height = reset.Height = 60;
            pick.BackColor = Color.FromArgb(62, 66, 88); // logos pretos também aparecem
            pick.ImageAlign = pick.TextAlign = ContentAlignment.MiddleLeft;
            pick.TextImageRelation = TextImageRelation.ImageBeforeText;
            pick.AccessibleName = name;
            reset.Left = 268;
            reset.AccessibleName = PickerForm.L("Logo automático: ", "Automatic logo: ", "자동 로고: ", "自动徽标：") + name;
            tip.SetToolTip(pick, name);
            string file = Path.Combine(Config.Dir, "teams", logo + ".png"), auto = "";
            try { if (logo != "" && File.Exists(file)) auto = Key(File.ReadAllBytes(file)); }
            catch (IOException) { } // o mod está gravando
            Action show = () =>
            {
                Image old = pick.Image;
                pick.Image = Both(logo, chosen.ContainsKey(name) ? chosen[name] : auto);
                if (old != null) old.Dispose();
                reset.Enabled = chosen.ContainsKey(name);
            };
            show();
            pick.Disposed += delegate { pick.Image.Dispose(); };
            pick.Click += delegate
            {
                Bitmap image = ThemeEditor.PickImage(this);
                if (image == null) return;
                using (image) Change(name, image);
                show();
            };
            reset.Click += delegate { Change(name, null); show(); };
            row.Controls.AddRange(new Control[] { pick, reset });
            list.Controls.Add(row);
        }

        /// O logo do time e, ao lado, o branco.
        Bitmap Both(string logo, string key)
        {
            var b = new Bitmap(104, 48);
            using (Graphics g = Graphics.FromImage(b))
            using (Bitmap small = TeamColors.ReadLogo(logo))
            {
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                if (small != null) g.DrawImage(small, 0, 0, 48, 48);
                foreach (Sheet s in sheets) if (key != "" && s.Draw(g, key, new Rectangle(54, 0, 48, 48))) break;
            }
            return b;
        }

        /// null = volta para o automático. Se não der para gravar, fica como estava.
        void Change(string name, Bitmap image)
        {
            string before = chosen.ContainsKey(name) ? chosen[name] : null, key = null;
            Cursor.Current = Cursors.WaitCursor;
            bool saved = attempt(() =>
            {
                if (image != null)
                    using (var m = new MemoryStream())
                    {
                        image.Save(m, ImageFormat.Png);
                        key = Key(m.ToArray());
                        Directory.CreateDirectory(Folder);
                        File.WriteAllBytes(ImagePath(key), m.ToArray());
                    }
                Put(name, key);
                File.WriteAllLines(TablePath, chosen.Select(c => c.Key + "\t" + c.Value), new UTF8Encoding(false));
                if (key != null) WhiteLogos.Make();
            });
            if (!saved) { Put(name, before); return; }
            if (before != null && !chosen.ContainsValue(before)) attempt(() => File.Delete(ImagePath(before)));
            LoadSheets();
        }

        void Put(string name, string key)
        {
            if (key == null) chosen.Remove(name);
            else chosen[name] = key;
        }

        protected override void Dispose(bool disposing)
        {
            base.Dispose(disposing);
            if (!disposing) return;
            tip.Dispose();
            foreach (Sheet s in sheets) s.Dispose();
        }
    }
}
