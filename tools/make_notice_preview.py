"""Mostra os avisos de Morgard e Serpen de todos os placares sem abrir o jogo: previews/avisos.html, com as animações rodando. Os quadros
saem do próprio mod (o teste `dump_notices` do notice.rs), então o que aparece aqui é a conta que o jogo recebe.

Uso: python tools/make_notice_preview.py [8bit] [lados] [<segundos>...]
Com segundos, grava também dist/avisos_<s>.png com todos parados ali. "lados" troca o lado de quem matou e o monstro.
Precisa dos logos que o mod grava ao abrir um save.
"""
import base64
import csv
import json
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOD = ROOT / "mod/tfm2_esports_scoreboards"
UI = MOD / "aseprite_resources/ui"
DATA = Path(os.environ["APPDATA"]) / "TFM2EsportsScoreboards"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
# Placar, os dois times, quem matou (0 = azul), monstro (0 = Morgard).
SCENES = [("worlds", "T1", "Bilibili Gaming", 0, 0), ("msi", "Gen.G", "G2 Esports", 1, 1), ("lck", "Hanwha Life Esports", "T1", 0, 0), ("lpl", "Bilibili Gaming", "Top Esports", 1, 1),
          ("cblol", "paiN Gaming", "LOUD", 0, 1), ("lec", "G2 Esports", "Fnatic", 1, 0), ("lcs", "Cloud9", "FlyQuest", 0, 0), ("lcp", "FURIA", "Cloud9", 1, 1),
          ("chwest", "RED Canids", "FURIA", 0, 0), ("cheast", "T1 Esports Academy", "Gen.G", 0, 1), ("scrim", "LOUD", "paiN Gaming", 1, 0), ("user_1", "FURIA", "Fnatic", 0, 1)]
if "lados" in sys.argv:
    SCENES = [(i, a, b, 1 - s, 1 - m) for i, a, b, s, m in SCENES]
TEXT = {0: ("MINIONS: 40 AD, 200+200% HP, 20% AS/MS", "미니언: 40 AD, 200+200% 체력, 20% 공속/이속", "", "TROPAS: 40 AD, 200+200% HP, 20% VA/VM"),
        1: ("3% AD/AP/ARMOR/MR, 1% MOVE SPEED", "", "3% 攻击/法强/护甲/魔抗, 1% 移速", "3% AD/AP/ARMADURA/RM, 1% VEL. MOV.")}
COLUMN = {"lck": 1, "lpl": 2, "cblol": 3}

themes = {t["id"]: t for t in csv.DictReader(open(MOD / "src/themes.tsv", encoding="utf8"), delimiter="\t")}
themes["user_1"] = themes["scrim"] | {"event": "CRIADO NO SELETOR (usa o do SCRIM, com as suas cores)"}
teams = {l[0]: l[1:] for l in (r.split("\t") for r in (DATA / "teams.tsv").read_text(encoding="utf-8-sig").splitlines()) if len(l) == 3}


def uri(data, kind="image/png"):
    return f"data:{kind};base64,{base64.b64encode(data).decode()}"


def dump(scenes, pixel):
    """Cenas: (placar, lado de quem matou, monstro, nome, cor). {placar: [quadro: [nó, x, y, w, h, cor, imagem, texto, tamanho, fonte, alinhamento]...]}"""
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "notices.tsv"
        Path(f"{path}.in").write_text("\n".join("\t".join(map(str, (i, s, m, name, color, 1, TEXT[m][COLUMN.get(i, 0)], int(pixel)))) for i, s, m, name, color in scenes), encoding="utf8")
        env = os.environ | {"NOTICES": str(path), "PATH": rf"{os.environ['USERPROFILE']}\.cargo\bin;{os.environ['PATH']}"}
        subprocess.run(["cargo", "test", "--quiet", "dump_notices", "--", "--ignored"], cwd=MOD, env=env, check=True, capture_output=True)
        lines = path.read_text(encoding="utf8").splitlines()
    out = {}
    for l in lines:
        i, n, node, x, y, w, h, color, tag, text, font, align = l.split("\t")
        frames = out.setdefault(i, [])
        while len(frames) <= int(n):
            frames.append([])
        size, face = (re.search(r"size: (\d+)", font)[1], re.search(r"font/set/(\w+)", font)[1]) if font else (0, "")
        frames[-1].append([node, *map(float, (x, y, w, h)), color, tag, text, int(size), face, align])
    return out


def packed(frames):
    """Cada nó diferente uma vez só; os quadros guardam os números deles."""
    pool, index, out = [], {}, []
    for f in frames:
        row = []
        for d in f:
            key = json.dumps(d, ensure_ascii=False, separators=(",", ":")).replace(".0,", ",")
            if key not in index:
                index[key] = len(pool)
                pool.append(key)
            row.append(index[key])
        out.append(row)
    return f'{{"pool":[{",".join(pool)}],"frames":{json.dumps(out, separators=(",", ":"))}}}'


def main():
    pixel = "8bit" in sys.argv
    frames = dump([(i, s, m, (a, b)[s], teams[(a, b)[s]][0]) for i, a, b, s, m in SCENES], pixel)
    sheets = {n: {"src": uri((UI / f"{n}#sheet.png").read_bytes()), "tags": {k: [round(v[c], 7) for c in "xywh"] for k, v in json.loads((UI / f"{n}#data.sprite_sheet").read_text(encoding="utf-8-sig"))["images"].items()
                                                                           if n in ("notices", "monsters", "icons") or k in themes or n == "brands"}}
              for n in ("notices", "monsters", "icons", "symbols_hd", "bars_plain", "brands")}
    faces = "".join(f'@font-face{{font-family:{n};src:url({uri((MOD / "font" / f"{n}.ttf").read_bytes(), "font/ttf")})}}' for n in ("barlow", "barlow_condensed", "bebas_neue", "encode_expanded"))
    faces += "".join(f'@font-face{{font-family:pixel{n};src:url({uri((MOD / "font" / f"fusion_pixel_{n}.ttf").read_bytes(), "font/ttf")})}}' for n in (10, 12))
    faces += '@font-face{font-family:sc;src:local("Microsoft YaHei Bold"),local("Microsoft YaHei")}@font-face{font-family:kr;src:local("Malgun Gothic Bold"),local("Malgun Gothic")}'
    scenes = ",".join(json.dumps({"id": i, "event": themes[i]["event"], "side": s, "colors": [teams[a][0], teams[b][0]], "logo": uri((DATA / "teams" / f"{teams[(a, b)[s]][1]}.png").read_bytes()),
                                  "teams": [a, b]}, ensure_ascii=False)[:-1] + f',"data":{packed(frames[i])}}}' for i, a, b, s, _ in SCENES)
    page = PAGE.replace("/*FACES*/", faces).replace("/*SHEETS*/", json.dumps(sheets)).replace("/*SCENES*/", scenes)
    out = ROOT / "previews"
    out.mkdir(exist_ok=True)
    html = out / f"avisos{'_8bit' * pixel}.html"
    html.write_text(page, encoding="utf8")
    print(html.name, html.stat().st_size // 1024, "KB")

    def shot(at):
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
            png = ROOT / "dist" / f"avisos_{at}{'_8bit' * pixel}.png"
            subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--user-data-dir={tmp}", "--window-size=1960,1130", "--virtual-time-budget=4000", f"--screenshot={png}",
                            f"{html.as_uri()}#{at}"], check=True, capture_output=True, timeout=60)
            print(png.name)

    with ThreadPoolExecutor(3) as pool:
        list(pool.map(shot, [a for a in sys.argv[1:] if a not in ("8bit", "lados")]))


PAGE = """<!doctype html><html lang="pt"><meta charset="utf8"><meta name="viewport" content="width=device-width"><title>Avisos dos placares</title>
<style>/*FACES*/
body{margin:0;background:#0d0f16;color:#eee;font:16px barlow,sans-serif;padding:14px}
main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,900px),1fr));gap:10px 14px}
figure{margin:0;background:#161a24;padding:6px 8px 8px}figcaption{font-size:15px;margin-bottom:4px;color:#c9cede}
canvas{width:100%;display:block}</style>
<main></main>
<script>
const SHEETS=/*SHEETS*/,SCENES=[/*SCENES*/],W=1320,H=164,X=10,TIME=5.9,PAUSE=1.4
const load=src=>new Promise(ok=>{const i=new Image;i.onload=()=>ok(i);i.src=src})
const tints=new Map
// O jogo multiplica a imagem pela cor do nó.
function tinted(sheet,tag,color){
  const key=sheet+tag+color.slice(0,7);let c=tints.get(key)
  if(!c){const s=SHEETS[sheet],[x,y,w,h]=s.tags[tag],I=s.img,q=[x*I.width,y*I.height,w*I.width,h*I.height].map(Math.round)
    c=document.createElement('canvas');c.width=q[2];c.height=q[3];const g=c.getContext('2d');g.drawImage(I,...q,0,0,q[2],q[3])
    if(color.slice(0,7)!='#ffffff'){g.globalCompositeOperation='multiply';g.fillStyle=color.slice(0,7);g.fillRect(0,0,q[2],q[3]);g.globalCompositeOperation='destination-in';g.drawImage(I,...q,0,0,q[2],q[3])}
    if(tints.size>6000)tints.clear();tints.set(key,c)}
  return c}
function draw(s,n){
  const g=s.g;g.globalAlpha=1;g.fillStyle='#24382c';g.fillRect(0,0,W,H);
  for(const k of s.data.frames[n]||[]){
    const [node,x0,y,w,h,color,tag,text,size,face,align]=s.data.pool[k],x=X+(s.side?1300-x0-w:x0),top=y+40
    g.globalAlpha=parseInt(color.slice(7)||'ff',16)/255;g.imageSmoothingEnabled=false
    if(text){g.font=`${size}px ${/[\\uac00-\\ud7a3]/.test(text)?face+',kr':/[\\u4e00-\\u9fff]/.test(text)?face+',sc':face}`;g.fillStyle=color.slice(0,7);g.textBaseline='alphabetic';g.textAlign=align.toLowerCase();g.fillText(text,x+(align=='Left'?0:align=='Right'?w:w/2),top+h/2+size*.33)}
    else if(node.startsWith('logo')){g.imageSmoothingEnabled=true;const k=Math.min(w/s.img.width,h/s.img.height),a=s.img.width*k,b=s.img.height*k;g.drawImage(s.img,x+(w-a)/2,top+(h-b)/2,a,b)}
    else if(node.startsWith('symbol'))g.drawImage(tinted('symbols_hd',s.id,color),x,top,w,h)
    else if(node=='brand'){g.imageSmoothingEnabled=true;g.drawImage(tinted('brands',s.id+'_0',color),x,top,w,h)}
    else if(tag)g.drawImage(tinted(node=='face'?'monsters':node=='icon'?'icons':'notices',tag,color),x,top,w,h)
    else{g.fillStyle=color.slice(0,7);g.fillRect(x,top,w,h)}}
  g.globalAlpha=1;g.imageSmoothingEnabled=false;g.drawImage(tinted('bars_plain',s.id=='user_1'?'scrim':s.id,'#ffffff'),X,0,1300,66)
  s.colors.forEach((c,i)=>{const e=g.createLinearGradient(i?X+1296:X+4,0,i?X+960:X+340,0);e.addColorStop(0,c+'b0');e.addColorStop(1,c+'00');g.fillStyle=e;g.fillRect(i?X+960:X+4,4,336,32)
    g.fillStyle='#fff';g.font='24px barlow_condensed';g.textAlign=i?'right':'left';g.fillText(s.teams[i],i?X+1280:X+20,28)})
  g.imageSmoothingEnabled=true;g.fillStyle='#06070b';g.drawImage(tinted('symbols_hd',s.id=='user_1'?'scrim':s.id,'#ffffff'),X+610,2,80,34)
  g.strokeStyle='#ffffff70';g.setLineDash([6,6]);g.beginPath();g.moveTo(0,141.5);g.lineTo(W,141.5);g.stroke();g.setLineDash([]);g.font='13px barlow';g.textAlign='right';g.fillStyle='#ffffff90';g.fillText('aqui começa a lista de abates do jogo',W-8,156)}
(async()=>{
  for(const n in SHEETS)SHEETS[n].img=await load(SHEETS[n].src)
  for(const f of ['barlow','barlow_condensed','bebas_neue','encode_expanded','pixel10','pixel12','sc','kr'])await document.fonts.load('20px '+f,f=='sc'?'击':f=='kr'?'모':'A').catch(()=>0)
  for(const s of SCENES){const f=document.createElement('figure');f.innerHTML=`<figcaption>${s.event}</figcaption><canvas width=${W} height=${H}></canvas>`;document.querySelector('main').append(f);s.g=f.querySelector('canvas').getContext('2d');s.img=await load(s.logo)}
  const at=parseFloat(location.hash.slice(1))
  if(at>=0)return SCENES.forEach(s=>draw(s,Math.round(at*30)))
  const t0=performance.now();let last=-1
  const step=()=>{const n=Math.floor((performance.now()-t0)/1000%(TIME+PAUSE)*30);if(n!=last){last=n;SCENES.forEach(s=>draw(s,n))}requestAnimationFrame(step)};step()
})()
</script></html>"""

if __name__ == "__main__":
    main()
