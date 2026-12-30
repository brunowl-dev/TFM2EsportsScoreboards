# Esports Scoreboards — Teamfight Manager 2

[Português](#português) · [English](#english)

> 🤖 **Todo o código deste mod é escrito pelo Claude** (IA da Anthropic). O autor, Bruno Wai Lu, coordena: define o que o mod faz, traz as referências, testa no jogo e decide o que muda.  
> **All of this mod's code is written by Claude** (Anthropic's AI). The author, Bruno Wai Lu, coordinates the project: defining what the mod does, providing the references, testing it in the game and deciding what changes.

---

## Português

**O placar das transmissões de LoL dentro do Teamfight Manager 2.**

> 🚧 Em desenvolvimento. A versão 0.7.1 funciona em partidas de exibição; faltam testes em séries oficiais e copas.

- **12 placares**: um neutro, para treinos (SCRIM), e os de Worlds, MSI, Challengers Cup (West e East), LCK, LPL, LEC, LCS, LCP, CBLOL e Circuitão. Dá para trocar com a partida aberta. O desenho é em
  pixel art, para combinar com o jogo.
- **Crie o seu placar**: no seletor, escolha as cores do degradê, da moldura e dos ícones e os seus logos. A imagem vira
  pixel art sozinha.
- **Personalize a tela**: ligue e desligue cada parte, com uma prévia que muda na hora, ou use os lados sempre em azul e
  vermelho. Desligados, o placar de cima, o painel e os botões voltam a ser os do jogo.
- **Câmeras dos jogadores**: a foto do jogador em foco e a do adversário direto da rota. Sem foto na
  database, aparece o campeão.
- **Jogador em foco**: vida, atributos, KDA e habilidades com a recarga, junto do logo do campeonato.
- **Patrocinadores**: o logo do campeonato se reveza com os dos patrocinadores da liga, que também aparecem no aviso de Morgard e Serpen e na entrada do Power Play.
- **Idioma da liga** (opcional): LCK em coreano, LPL em chinês, CBLOL e Circuitão em português. Sem ela, os textos saem no idioma do jogo.
- **Morgard e Serpen**: um aviso animado quando um time mata um deles, diferente em cada placar.
- **Morgard Power Play**: enquanto um time tem o buff, mostra o tempo que falta e o ouro que o time fez com ele.
- **Botões dos jogadores e janelas do mouse**: os do jogo, no mesmo estilo do placar.
- **Placar da série**: um quadrado por vitória necessária, preenchido a cada mapa vencido.
- **Painel de 6 itens**: as câmeras se ajustam ao Riot Games Item Expansion Pack.

As câmeras e o jogador em foco aparecem na partida em tela cheia.

### Como usar

1. Ative o mod no menu Mods do jogo.
2. Abra `TFM2ScoreboardPicker.exe`, na pasta do mod.
3. Clique em um placar, ou em **Criar placar** para fazer o seu. O jogo só carrega imagens ao abrir: depois de criar ou
   editar, reinicie o jogo.

### Limitações

- **Câmera automática:** o jogo não informa aos mods quem ela está seguindo. O mod mostra a rota com mais
  ação e pode errar. Ao clicar em um jogador ou usar F1 a F10, ele segue a sua escolha.
- **Outros mods de interface:** não use junto com mods que redesenham o topo da partida, como o Champion
  Panel (interface estilo Dota 2).
- **Siglas dos times:** o mod já traz as de times reais e usa as 4 primeiras letras do nome para os outros. Com o
  [Esports Names](https://github.com/brunowl-dev/EsportsNames), valem as que você escolher nele.

### Compilar

Precisa do Windows, do jogo instalado e do [Rust](https://rustup.rs). Feche o jogo e rode:

```bat
install.bat
```

Ele copia o SDK do jogo, roda os testes, compila o mod e o seletor e instala tudo. Se o jogo não estiver na
pasta padrão da Steam, passe o caminho: `install.bat "D:\Jogos\Teamfight Manager2"`.

| Pasta | Conteúdo |
|---|---|
| `mod/tfm2_esports_scoreboards/` | o mod, em Rust |
| `editor/` | o seletor de placar, em C# |
| `tools/` | scripts que geram as imagens (as referências usadas por eles não estão no repositório) |

---

## English

**LoL broadcast scoreboards inside Teamfight Manager 2.**

> 🚧 Work in progress. Version 0.7.1 works in exhibition matches; official series and cups still need testing.

- **12 scoreboards**: a neutral one for scrims (SCRIM), plus Worlds, MSI, Challengers Cup (West and East), LCK, LPL, LEC, LCS, LCP, CBLOL and Circuitão. You can switch during a match.
  Everything is drawn in pixel art to match the game.
- **Make your own scoreboard**: in the picker, choose the gradient, frame and icon colors and your own logos. Images are
  turned into pixel art automatically.
- **Customize the screen**: turn each part on or off with a live preview, or keep the sides always blue and red. When off,
  the top scoreboard, the panel and the buttons go back to the game's own.
- **Player cams**: the photo of the player in focus and of their direct lane opponent. If the database has
  no photo, the champion is shown instead.
- **Player in focus**: health, stats, KDA and skills with their cooldowns, with the event logo.
- **Sponsors**: the event logo takes turns with the logos of the league's sponsors, which also show up in the Morgard and Serpen alerts and in the Power Play intro.
- **League language** (optional): LCK in Korean, LPL in Chinese, CBLOL and Circuitão in Portuguese. Without it, the texts follow the game language.
- **Morgard and Serpen**: an animated banner when a team slays one of them, different on every scoreboard.
- **Morgard Power Play**: while a team has the buff, shows the time left and the gold the team made with it.
- **Player buttons and hover windows**: the game's own, restyled to match the scoreboard.
- **Series score**: one box per win needed, filled in as each game is won.
- **6-item panel**: the cams adjust to the Riot Games Item Expansion Pack.

The cams and the player in focus appear in the fullscreen match view.

### How to use

1. Enable the mod in the game's Mods menu.
2. Open `TFM2ScoreboardPicker.exe`, in the mod folder.
3. Click a scoreboard, or **Create scoreboard** to make your own. The game only loads images when it starts: after
   creating or editing one, restart the game.

### Limitations

- **Auto camera:** the game does not tell mods who it is following. The mod shows the lane with the most
  action and can be wrong. If you click a player or use F1 to F10, it follows your choice.
- **Other interface mods:** do not use it with mods that redraw the top of the match screen, such as
  Champion Panel (Dota 2 style interface).
- **Team tags:** the mod ships with tags for real teams and uses the first 4 letters of the name for the others. With
  [Esports Names](https://github.com/brunowl-dev/EsportsNames), the tags you pick there are used.

### Building

You need Windows, the game and [Rust](https://rustup.rs). Close the game and run `install.bat`. It copies the
game's SDK, runs the tests, builds the mod and the picker, and installs everything. If the game is not in
Steam's default folder, pass its path: `install.bat "D:\Games\Teamfight Manager2"`.

---

Fonte / Font: [Fusion Pixel Font](https://github.com/TakWolf/fusion-pixel-font), SIL OFL 1.1 (`font/OFL.txt`).

Mod de fã, sem vínculo com a Riot Games, a Team Samoyed ou as ligas. Os nomes e logos dos campeonatos
pertencem aos seus donos.  
Fan-made mod, not affiliated with Riot Games, Team Samoyed or the leagues. Event names and logos
belong to their owners.
