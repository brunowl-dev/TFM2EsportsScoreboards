# TFM2 Esports Scoreboards — contexto para o Claude Code

Mod para **Teamfight Manager 2** que troca o visual do placar da partida pelo estilo de
transmissões de LoL (Mundial, LEC, LCK, LPL). O jogador escolhe o placar em um `.exe`.
Mod separado do `../EsportsNames` (tags e nomes de ligas): ler o CLAUDE.md dele para as regras da
API, o install e a publicação no Workshop.

Repositório: https://github.com/brunowl-dev/TFM2EsportsScoreboards

**Modo: vibecoding** (decidido pelo autor em 2026-12-25): o Claude implementa tudo; perguntar só o que
for decisão do autor.

## Estado (2026-12-26)

Publicado no Workshop em 2026-12-26 (v0.7.1, item 3863366682). O autor assinou e confirmou no jogo. Atualizado para a v0.23.0 no mesmo dia e para a v0.24.0 em 2026-12-28.

v0.25.2 (2026-12-31): o chat não cobre mais o ícone do perfil do top azul na visão ampla. **Falta ver** no jogo (log: `chat:`).

v0.25.1 (2026-12-31): ícones de skill do Harpooner, campeão novo da 0.8.1. **Falta ver** no jogo.

v0.25.0 (2026-12-30): opção "Logos dos times todos brancos". **Falta ver** no jogo no topo e nos avisos, e a imagem própria (log: `logos brancos` no `init`, `logo branco blue:`).

v0.24.2 (2026-12-28): partidas que o jogo mostra como replay (`ClientReplay`) ficavam sem a simulação: câmera só com o nome, foco vazio e relógio parado em 0 depois do
1º nascimento. O `is_screen_sim` só aceitava `ClientMatchView` e `ClientSpectate`. Achado pelo log de um usuário (BirdyByrd), que joga no modo
repórter, onde toda partida é replay. O autor reproduziu e confirmou a correção no jogo. Em replay ficam os quadrados da série do jogo: a origem vem com partida e mapa 0.

v0.24.1 (2026-12-28): log com a versão do mod, do jogo e da API na linha `init`, `mods ativos:` a cada partida e uma linha `simulacao:` por origem vista. Sem nenhuma
`simulacao:` = o jogo não chama o mod.

v0.24.0 (2026-12-28): tela "Personalizar" no seletor (ver "Partes ligadas") e lados sempre azul e vermelho, pedidos de dois usuários do Workshop.
O autor testou: "tudo funcionando certinho". O log mostra uma partida sem topo, foco, patrocinadores, avisos, Power Play e relógio.
**Falta ver**: painel e botões desligados (log: `botoes do jogo:`), e Power Play ligado sem os avisos.

v0.23.0 (2026-12-26): textos no idioma do jogador (ou no da liga), WON na LCK, Mastercard no MSI, BYD na LPL e patrocinadores nas duas Challengers e na LCP. O autor testou
no jogo com o placar da LCK: "tudo funcionando muito bem". O log confirmou o idioma lido (inglês) e o mod em 0,15 a 0,5 ms por quadro com o aviso na tela.

v0.22.0 (2026-12-26): avisos limpos (fundo liso, sem máscaras nem enfeites) e com o patrocinador principal da liga. **Falta ver** no jogo.

v0.21.1 (2026-12-26): o Worlds volta ao aviso original, e o raio de luz corre no contorno de todos. Encaixes tortos corrigidos. **Falta ver** no jogo.

v0.21.0 (2026-12-26): um aviso de Morgard e Serpen diferente para cada placar (ver "Morgard e Serpen mortos"). **Falta ver** no jogo (log: `aviso de monstro`, `lista de abates:`, `perf:`).

v0.20.1 (2026-12-26): aviso ainda mais baixo, para acabar antes da lista de abates, que fica parada. **Falta ver** no jogo (log: `lista de abates:`).

v0.20.0 (2026-12-26): aviso menor e mais rápido, menos custo por quadro, siglas próprias, idioma da liga e patrocinadores. **Falta ver** no jogo
(log: `perf:`, `recusado`).

v0.19.5 (2026-12-26): mapas vencidos também em exibição (lá só há o número do mapa, sem partida). **Falta ver** no jogo (log: `serie:`).

v0.19.4 (2026-12-26): mapa pulado conta na série, pelo placar da tela de resultado (o log do autor confirmou a leitura).

v0.19.3 (2026-12-26): a cor do time do lado direito nunca aparecia na barra (o `blue_bar` do jogo tem 4 px: não ancorar nada à direita dele), e no 2º mapa
a série não era lida do save (`serie sem os mapas do save:` no log diz por quê); agora valem também os mapas vistos acabar. **Falta ver** no jogo.

v0.19.2 (2026-12-26): mapas vencidos na cor do time. **Falta ver** no jogo, em partida oficial de melhor de 3 ou mais.

v0.19.1 (2026-12-26): regra nova de cores parecidas, e raios inteiros na cor do time. **Falta ver** no jogo.

v0.19.0 (2026-12-26): raio na linha de baixo do topo, caixas dos objetivos menores e troca lenta para "ALIVE". **Falta ver** no jogo.

v0.18.0 (2026-12-26): entrada e saída novas do Power Play, caixas dos objetivos de tamanho fixo. **Falta ver** no jogo (log: `buff do serpen:`).

v0.17.3 (2026-12-26): colunas de jogadores alinhadas com o bloco e o minimapa. **Falta ver** no jogo (log: `pilha`, `vida=`).

v0.17.2 (2026-12-26): um raio de luz na borda de cada caixa do aviso. **Falta ver** no jogo.

v0.17.1 (2026-12-26): fila de avisos para mortes quase juntas. **Falta ver** no jogo.

v0.17.0 (2026-12-26): a linha do aviso pinta a caixa inteira na cor do time, com luzes na borda. **Falta ver** no jogo.

v0.16.1 (2026-12-26): chat abaixo dos botões de tempo e Auto Camera fina, com os jogadores no meio da tela. **Falta ver** no jogo.

v0.16.0 (2026-12-26): pedidos do autor depois de um vídeo: abertura em duas etapas, vantagem de ouro numa caixa ao lado do ouro, caixas dos boss
maiores com animação nova, aviso inteiro na cor do time e buff lido da simulação. **Falta ver** no jogo (log: `buff nos minions:`).

v0.15.2 (2026-12-26): caixas do relógio lado a lado; a do Morgard só volta no fim do Power Play. **Falta ver** no jogo.

v0.15.0 (2026-12-26): cores dos times nos placares e nas animações, tela "Cores dos times" no seletor, caixa do buff e "HAS SPAWNED". **Falta ver**
no jogo (log: `logos:`, `cores dos times:` e `buff:`).

v0.14.0 (2026-12-26): relógio do Morgard e do Serpen no canto. **Falta ver** no jogo (log: `nascimentos` e `objetivos em`).

v0.13.3 (2026-12-26): lados sempre azul e vermelho em todos os placares. **Falta ver** no jogo.

v0.13.2 (2026-12-26): uma linha revela o logo do time no lugar do monstro. O autor aprovou; publicação no Workshop com ele.

v0.13.0 (2026-12-26): patch do save em cima do bloco do jogador. O log do autor mostrou `2027.3.0` = PATCH 27.3.

v0.12.0 (2026-12-26): logo do time na faixa do Morgard e do Serpen. O autor viu e pediu a montagem no lugar do voo.

v0.11.3 (2026-12-26): aviso de Morgard e Serpen mortos, Power Play com rastros de luz e logos lisos sem a 8-bit. O autor viu e aprovou.

v0.10.0 (2026-12-26): abertura do topo a partir do meio (o autor viu e gostou) e fontes lisas alinhadas (falta ver no jogo).

v0.8.0 (2026-12-26): animação de entrada (ver "Entrada"), o autor testou no jogo e aprovou. Pacote pronto; falta ele enviar ao Workshop.

v0.7.1: Power Play sem patrocínio; placares criados pelo jogador no seletor (ver "Placares do jogador"), torre e moeda redesenhadas. O autor testou a
v0.5.0 em partida de exibição: "tudo funcionando perfeitamente". A v0.6.0 (barra de 1300 px, Challengers Cup, ano 27) ele achou linda. Na v0.7.0 ele criou um placar e confirmou a barra e os dois logos. Sem teste no jogo: o Power Play novo e as copas (o save dele ainda não chegou lá). Log de cada passo:
`%APPDATA%\TFM2EsportsScoreboards\mod.log` (linhas `recusado` = propriedade que o jogo não aceitou).

Visto nos prints da v0.2.0 (Worlds, LCK, LEC): barra, câmeras seguindo o foco, troca de visual com a partida
aberta. Corrigido por causa deles: espadas do jogo por cima do símbolo (o jogo religa a visibilidade: mover para
fora da tela), chat em cima dos botões de câmera (o jogo ignora o `x`), logos sem proporção.

Confirmado no jogo (v0.1.0): `ui_set_properties` move e recolore o header; imagem própria aparece;
`ui_set_team_logo` desenha as fotos; câmeras coladas no painel de 6 itens; fundo preto; "Hide Info UI";
segunda partida sem fechar o jogo; rosto do campeão e nome centralizado.

Visto no print da v0.3.0 (LCK): símbolo no topo, chat fora dos botões, ícones de skill, Power Play de teste.

Visto na v0.4.0 (os 8 visuais): tudo aparece e o Morgard de verdade funciona (o aviso é "Morgard Buff 1:30").

Câmeras com 4 itens (sem o mod de 6): o autor confirmou que funcionam (2026-12-27).

Falta conferir: nomes em copas, quadrados da série (em treino o jogo não
informa a partida: `origem: partida=1844...` = nenhuma; testar em partida oficial), `ingame_c`, resoluções diferentes de 1920x1080.

## Visuais

- `circuitao` (pedido do autor, 2026-12-30): Circuito Desafiante, a 2ª divisão do CBLOL. Preto e laranja, letreiro branco, textos em português como a CBLOL. **Falta ver** no jogo.
  Patrocinadores: Santander no aviso (escolha do autor) e Mastercard no Power Play. Só um site de terceiros os cita, sem confirmação oficial.
- Placar novo: linha no fim do `themes.tsv` e do `sponsors.tsv`, símbolo em `referencias/simbolos`, `GLOW` (`make_bars.py`), letreiro (`make_logos.ps1`), `SHAPE` e `FRAME`
  (`make_notices.py`), `Style` no `notice.rs`, as duas prévias e a contagem no teste do `theme.rs`. Rodar os quatro scripts.

- `src/themes.tsv`: uma linha por visual, com as cores. Usada pela DLL, pelo exe e por `tools/`.
- **Lados azuis e vermelhos por padrão** (pedido do autor, 2026-12-26), mesmo que a transmissão use outras cores: nela, são as dos times do jogo
  filmado. Na partida, as cores dos times entram por cima (ver "Cores dos times").
  A identidade da liga fica no fundo, na moldura, no símbolo e na fonte. Os placares do jogador usam as cores que ele escolher.
- `scrim` é o primeiro da tabela, então é o padrão de quem não escolheu. É todo desenho nosso.
- `chwest` e `cheast`: Challengers Cup do jogo, para quem fica fora do MSI e do Worlds. Não há igual no LoL (EMEA Masters e
  Asia Masters são de times de acesso), então a arte é nossa (`OWN` no `pixel_art.py`).
- Todas as barras têm 1300 px (pedido do autor, por causa dos nomes de copa): o limite são os botões de tempo do jogo, até x=301.
- `tools/pixel_art.py` tem os ícones e o logo SCRIM, um caractere por pixel. `tools/make_bars.py` os transforma em imagem e desenha as barras; `tools/make_logos.ps1` põe o símbolo no meio delas e monta os quadros
  do evento (175x64). Rodar sempre os dois, nesta ordem.
- Símbolos oficiais: `referencias/simbolos/<id>.png`, de `static.lolesports.com/leagues/`. Letreiros: recortes das
  referências, ampliados e com a borda refeita. Sem ano no Worlds, no MSI e na LCK (o autor tirou em 2026-12-26). LCS e LEC: arquivos do autor em `referencias/logos`.
- **Estilo** (pedido do autor em 2026-12-25: identidade pixelada, como a do Champion Panel, sem parecer PNG
  colado): 1 pixel da imagem = 2 da tela, `sample_linear: false`, molduras de 2 px na cor `line` do tema, fundo
  escuro (`panel`) e a cor do time só nas pontas. O logo não tem fundo: é desenhado direto no painel.
- Fonte Fusion Pixel (OFL, do projeto oficial, só letras latinas, gregas e cirílicas; as outras caem na Noto).
  Só fica nítida em tamanhos múltiplos de 10 ou 12: usar sempre `theme::font(tamanho)` ou, no topo, `title_font`.
- **Fonte 8-bit ou da liga** (pedido do autor, 2026-12-26): caixa no seletor, `pixel=0|1` no `config.ini`; sem a chave vale a 8-bit. As lisas
  são as do EsportsDraft, nas colunas `font` (textos) e `title` (topo) do `themes.tsv`. Os tamanhos no código são sempre os da 8-bit:
  `Face::scale` os converte para os números caberem nos mesmos espaços. A escala está repetida no seletor (`FontScale`): mudar nos dois.
  Placares do jogador de antes disso têm 21 colunas e ganham as fontes padrão.
- **Altura das lisas**: a Bebas original fica 0,1 em mais alta que as outras no jogo; `tools/fix_bebas.py` corrigiu as medidas da nossa cópia. A
  prévia do seletor calcula a linha de base (centro + 0,3 do tamanho), porque o Windows centraliza por outras medidas.
- **Logos lisos** (pedido do autor): sem a 8-bit, `logos_hd` e `symbols_hd` (nos do jogador, `user_<n>_hd`, feito pelo seletor), no dobro do tamanho da
  tela. A barra já traz o símbolo pixelado: `theme::draw_symbol` o cobre com um pedaço de placa. Worlds e MSI têm que manter a letra oficial: as
  bases são os letreiros da Wikipedia em `referencias/letreiros` (fora do git); o "MSI" foi contornado à mão (`Art.Msi`).
- **Letra nítida**: o jogo centraliza 20, 24 e 36 meio pixel fora em label de altura par, e 10 e 12 em altura ímpar.
  Usar `theme::crisp(tamanho, altura)`. Na horizontal, largura par quando centralizado.
- Vantagem de ouro: caixa de 56x22 ao lado do ouro, na cor do lado (pedido do autor; embaixo do ouro não dava para ler).
- Nomes: `theme::fit` diminui a letra e, no limite, corta com "...". Em copas o jogo escreve
  "<time> <liga> #<seed>": o time vai em cima e o resto embaixo.
- `theme.rs` = topo; `series.rs` = quadrados da série; `focus.rs` = bloco do jogador em foco; `powerplay.rs` = Morgard; `stack.rs` = botões dos jogadores, câmera automática e janelas do mouse; `lib.rs` = câmeras e ciclo da tela.
- Botões (`camera_buttons.<rota>.<lado>_player`): só redecorar, nunca trocar. O `.text` vai para fora da tela, mas
  continua com o texto, lido pelo EsportsNames e pelo `focus`. A janela do jogador é `view_detail_<id>.popup`.
- A barra é filha do `ingame.header.blue_bar` (primeiro nó do header) para ficar atrás dos textos.
- O `team_name` original vai para fora da tela, mas continua visível: os sets são filhos dele e o
  EsportsNames lê o texto. A sigla do topo sai do label do jogador ("GEN Kiin" menos "Kiin").
- Quadrados da série (`series.rs`): `need_win` quadrados por lado, preenchidos com a cor do time a cada mapa vencido (pedido do autor;
  as colunas `won` do `themes.tsv` não valem mais). `sim_origin` dá a partida e o mapa (contado a partir de 1). Em exibição não há partida, só o número do mapa: vale a tela de resultado; os vencedores saem de `replays` da partida e de
  `blue_team_id`/`blue_team_win` do `MatchReplay`. O cliente às vezes atrasa a cópia
  do save: aí vale o placar da tela de resultado (`main.contents.header.<lado>_set`), que deve aparecer também quando o autor pula o mapa,
  e depois os mapas vistos acabar. Se a conta não fecha, ficam os quadrados do jogo.
- `config.ini` (`theme=<id>`) é relido a cada 0,5 s: o visual troca com a partida aberta.

## Partes ligadas (`parts.rs`, `editor/Customize.cs`)

- Pedido do autor (2026-12-28): o jogador liga e desliga cada parte, com uma prévia que muda na hora. `config.ini`: `<parte>=0` desliga; sem a chave, ligada.
- Topo, painel e botões são nós do jogo: desligados, **nenhum código pode escrever neles**. Por isso as partes são lidas só quando a tela da partida é
  montada. Código novo que mexa neles precisa do `Part::X.on()`. Exceção: com o bloco do foco ligado, a coluna de botões do jogo sobe para caber.
- Avisos, Power Play e relógio dependem do topo: no lugar deles, o placar do jogo tem o nome e o logo dos times.
- Com o topo ligado e o Power Play desligado, o aviso de buff do jogo também não aparece: ficaria em cima da nossa barra.
- Sem o aviso antes, o Power Play espera 1,1 s (`CLEAR`) para o relógio sair do lugar dele.
- `sides=1` ignora as cores dos times e muda com a partida aberta. Não vale para os placares do jogador, que têm as cores deles.
- A prévia é um desenho (`MatchPreview`), com medidas copiadas do mod e do jogo: mudou uma posição na tela, mudar lá. O aviso é sempre a caixa do Worlds.

## Custo por quadro

- Pedido do autor (2026-12-26): o FPS cai nas teamfights. O log tem uma linha `perf:` a cada 20 s, com e sem o aviso na tela: FPS, tempo médio do
  mod por quadro e o pior. A 60 FPS o quadro tem 16,7 ms. **Não dizer que melhorou sem comparar essas linhas numa partida.**
- Animações usam `theme::put`, `put_at` e `show`, que só chamam o jogo quando o valor muda. Só em nós nossos; se outro caminho escrever neles, `theme::forget`.
- Ler um campo de um registro é caro: o time de cada atleta do save dava 400 ms de tela parada no começo da partida. Filtrar pelo nome antes.

## Siglas (`tags.tsv`)

- Têm que funcionar sem o EsportsNames (pedido do autor). Ordem: a do label (EsportsNames), a da nossa lista, as 4 primeiras letras do nome.

## Idioma da liga (`lang.rs`)

- Pedido do autor: LCK em coreano, LPL em chinês, CBLOL em português; internacionais, LEC, LCS e o resto em inglês. Opcional: caixa em "Personalizar", `local=1` no
  `config.ini`, desligada por padrão. Desligada, os textos saem no idioma do jogador (pedido dele; antes, em inglês): a API não diz qual é, então
  `lang::player` compara a tradução de "Fechar" (linha `idioma do jogo:` no log). Havaiano fica em inglês. O EsportsDraft ainda não faz isso. A mesma chave e as mesmas ligas do EsportsDraft: mudou um, mudar o outro.
- Texto nosso novo: `say("...")` e uma linha em `WORDS`, nos 16 idiomas (um teste confere se cabem). Olhar com `make_notice_preview.py idiomas <s>`.
  As traduções fora de inglês, coreano, chinês e português não foram revistas por falantes. A Noto chinesa vem antes da coreana nas listas de `font/set`.

## Patrocinadores (`sponsors.tsv`)

- Pedido do autor: no bloco do foco, o logo do evento se reveza com os patrocinadores reais da liga em 2026, 8 s cada. Imagens: `tools/make_sponsors.ps1`, das
  bases em `referencias/patrocinadores` (fora do git). Também aparecem nos avisos e na entrada do Power Play.
- Ficaram fora por falta de um logo confiável: Secretlab e HyperX. Na LCP não achamos patrocinador comercial em 2026: as marcas de lá são inventadas.
- São marcas de terceiros: se alguma reclamar, apagar da tabela e rodar o script.

## Entrada (`intro.rs`)

- Pedido do autor (2026-12-26): os elementos entram na tela no começo da partida, como no EsportsDraft.
- Topo (`opening.rs`, pedido do autor): uma linha de luz por time cresce no meio, as duas se afastam com a cor do time atrás, e a linha de cima da
  barra se forma entre elas; **só 1 s depois** a de baixo desce com uma luz na borda, e um raio por time sai do meio,
  contorna a moldura dela e revela tempo, Morgards e Serpens (a descida simples ele achou "sem sal"). O jogo não corta imagens: são 65 recortes da linha de cima
  (`<id>_<n>`) e a de baixo (`<id>_low`) no índice da barra, `bar_<n>` e `bar_low` nos do jogador. Placar do jogador com índice antigo mostra a barra
  inteira até o seletor ser aberto. Mudou a posição de algo no topo: `theme::pieces`.
- O painel das rotas e as câmeras sobem; o bloco do foco vem da esquerda. As câmeras não
  vêm dos lados porque a vermelha passaria por cima do minimapa.
- Os botões dos jogadores vêm dos lados, uma rota depois da outra (`slide_buttons`). Na visão normal, as duas colunas vêm da direita.
- A parte de baixo entra na primeira vez em que a visão ampla abre. Até lá o `wide_data` fica 3000 px abaixo da tela, para o painel não piscar
  no lugar final; `place_cams` desconta isso e não mede com o painel andando.
- Relógio em 15 s ou mais = tela aberta no meio da partida: sem animação. No log: linhas `entrada:`.

## Cores dos times (`logos.rs`)

- Pedido do autor (2026-12-26): a cor do logo do time no lugar do azul e do vermelho, na barra e nas animações. Logo preto e branco = branco; um
  detalhe de 3% já conta como cor (o vermelho da paiN). Os placares do jogador ficam com as cores que ele escolheu.
- Cada jogador tem uma database diferente: nada de lista fixa de times. As cores saem dos PNGs dentro do save (só leitura, em segundo plano, ~0,8 s): o
  mais novo com o time do jogador no cabeçalho; sem ele, `custom_database.tfm2db`. O formato está nos comentários do `logos.rs`; se mudar, fica azul e vermelho.
- O jogador troca a cor de um time no seletor (`editor/TeamColors.cs`). O mod grava `teams.tsv` e `teams/<n>.png` ao abrir um save; o
  seletor grava `team_colors.tsv`, pelo **nome** do time, para valer em qualquer database. Relido a cada 0,5 s.
- Cores parecidas (distância no Oklab abaixo de `ALIKE`), mesmo escolhidas: um dos times fica com a dele e o outro com a do lado. Antes os dois voltavam
  para azul e vermelho, e pelo matiz Gen.G (dourado) x Hanwha (laranja) caía nisso: o autor estranhou o raio sem as cores dos times.
- `Theme::dye` troca as cores. A barra dos nossos visuais é sempre a da folha `bars_plain` (sem lados) com o degradê branco de `glow` pintado por cima
  (`draw_dye`), mais fraco nas cores claras, por causa do texto. As duas saem do `make_bars.py`.

## Logos brancos (`white.rs`)

- Pedido do autor (2026-12-30): logos dos times brancos no topo, como nas transmissões, em **qualquer database**. `white=1`, desligado por padrão. Os avisos seguem o topo.
- Imagem própria por time (pedido dele): `editor/WhiteTeams.cs` grava `white_logos/<chave>.png` e `white_logos.tsv` (nome do time, chave). Também passa pelo `whiten`.
- O jogo só tinge (multiplica) e só carrega imagens ao abrir. A DLL faz as folhas `user_logos_*` na pasta do mod, a partir da database e dos saves do PC: o
  seletor a chama ao ligar a opção (`tfm2_white_logos`), e o jogo, ao abrir um save. Logo novo com o jogo aberto fica colorido até reabrir. A tag é o
  conteúdo do PNG, nunca o número do time. Os do jogo original estão prontos em `team_logos_white` (teste ignorado `make_team_logos`).
- Pintar tudo de branco virava mancha (o autor reclamou da Anyone's Legend). `whiten` tira o fundo cheio e as partes escuras: WBG de olho vazado, RED de letras cheias, HLE com a faixa cinza (peça escura solta fica: `loose_dark`) e FURIA só no
  contorno, como nos prints dele. Mexeu na regra: olhar os 120 logos lado a lado (teste ignorado `white_save`), não só um, e trocar o `PREFIX`, senão valem as folhas já feitas.
- Existe no jogo o shader `asset/base/shader/flash` (`flash`, `flash_color`), mas nenhum layout o usa e ele daria só a mancha. Não testado.

## Placares do jogador

- Pedido do autor (2026-12-26). O seletor (`editor/CustomTheme.cs`) grava em `%APPDATA%\TFM2EsportsScoreboards\`: `custom.tsv` (pasta das
  imagens na 1ª linha; depois, linhas no formato do `themes.tsv`, id `user_<n>`) e os logos já sem fundo.
- A imagem que o jogo lê é `user_<n>#sheet.png` (tags `bar` e `logo`), na pasta do mod. O seletor a refaz ao abrir, se sumir.
- O jogador escolhe 5 cores; `Derive` calcula o resto. Os textos do jogo são claros: fundo claro é escurecido e a força do
  degradê diminui nas cores claras.
- A DLL lê a tabela uma vez, no `init`: não achamos na API como carregar imagem com o jogo aberto. Id desconhecido = SCRIM.
- A barra é desenhada em dois lugares: `tools/make_bars.py` (os nossos) e `BarArt` (os do jogador). Mudou um, mudar o outro e
  comparar os pixels. `editor/Art.cs` é usado pelo seletor e pelo `make_logos.ps1`.
- Os `user_*` da pasta instalada são placares pessoais do autor: nunca publicar essa pasta (ver "Publicar no Workshop").

## Publicar no Workshop

- Texto da página: `WORKSHOP.md`, com menos de 8000 bytes, o limite da Steam, contando cada quebra de linha como 2 (7995 no arquivo não coube) (conflitos incluídos; os "não testados" saíram só da descrição dos outros mods).
- `install.bat`, depois `package.bat`: monta `dist/tfm2_esports_scoreboards/`, sem os `user_*`. É essa pasta que vai no
  `TFM2ModUploader.exe` (pasta do jogo). Quem envia é o autor.
- O uploader grava `mod.workshop_id` na pasta enviada. Rodar `package.bat` de novo o traz para `mod/`: commitar. Sem ele, a
  próxima publicação cria outro item.
- Cancelar a assinatura tira o mod dos ativos do jogo (`enabled_mods` em `config/game/mods.json`): reativar na tela de mods. Sem linha `init` nova no log = mod desativado.
- Depois de publicar e assinar, tirar a cópia local de `mods\` e abrir o seletor da pasta do Workshop, que refaz os `user_*`.
- `preview.png`: cópia de `previews/workshop/capa.png` (copiar à mão quando ela mudar, antes do `package.bat`).
- `previews/`: `avisos.html` e, em `workshop/`, as montagens para a página (uma por placar, os avisos de todos e uma capa), de `tools/make_previews.py` (precisa dos logos que o mod grava ao abrir um save). Não são prints
  do jogo, e a imagem diz isso.

## Jogador em foco

- **A API não informa quem a câmera segue** (conferido no SDK 0.8.0). O Champion Panel lê isso com um gancho
  na memória do jogo; não fazer: quebra a cada atualização.
- Escolha manual (clique no botão de câmera, F1 a F10) é exata. Na automática é estimativa: rota com mais
  abates e vida perdida perto do relógio da tela (`action_at`), segurando 5 s. Sem ação, reveza a cada 8 s.
- As câmeras mostram sempre a rota do jogador em foco, nos dois times (pedido do autor).
- Dados: a simulação roda à frente da tela; `SNAPS` guarda um retrato por segundo e a tela lê pelo relógio.
  A vida é ao vivo, pela largura de `hp_bg.hp_bar` do botão de câmera.
- O bloco tem 350x256 px e passa do topo das câmeras. 350 é o que sobra nos três layouts com as câmeras
  coladas no painel e no minimapa.
- O TFM2 não tem mana: a barra azul é a carga da ultimate.
- Ícones de skill: `UI_aseprite/skill_icon`, tags `<campeão>_0` (skill 1), `_1` (skill 2) e `_2` (ultimate). Ordem
  deduzida pelas imagens: conferir no jogo. `src/skill_icons.txt` lista os campeões que têm (e a folha, se não for a comum); os outros mostram letras.
  Campeão novo do jogo entra à mão: a folha e as tags estão em `skill_icon`, na ficha `asset/base/setting/<id>` do bundle (o Harpooner, da 0.8.1, faltava).
- O chat vai para acima dos botões de câmera na visão ampla, porque o bloco cobre o lugar dele. A altura dele acaba antes da coluna: por cima dela, segurava o mouse.

## Patch do save (`patch.rs`)

- Pedido do autor: "PATCH 26.3" em cima do bloco do jogador. É o balanceamento que o jogo aplica no save, não a versão do jogo. Fora de um save: "PATCH 1.0".
- O patch atual (`Database.version_year/major/minor`) não está na API. Vale o maior `version` ("2026.3.0") entre as últimas partidas de
  `MatchReplay` e `SoloRankMatch`: logo depois de um patch, pode atrasar até a primeira partida jogada nele.
- A faixa tem 28 px e cobriria o botão da câmera automática. Ele tem 26 px (`stack::AUTO_H`; o do jogo, 50), para os jogadores continuarem no meio da
  tela, como o autor pediu; a coluna sobe só o que falta (3 px; mais no `ingame_c`), com vãos de 4 px. O chat fica logo abaixo dos botões de tempo.
- Os botões dos jogadores na visão ampla têm a largura do que está embaixo: o bloco (0 a 350) e o minimapa (1560 a 1920). Com os 300 px do jogo e a
  margem de 10, o autor achou a tabela torta. O traço do botão passa 1 px para fora do retângulo (`stack::EDGE`).

## Relógio dos objetivos (`timer.rs`)

- Pedido do autor: no canto de cima à esquerda, quanto falta para o Morgard e o Serpen nascerem. Uma caixa de 136x48 para cada, com o mesmo tamanho e o
  mesmo ícone (33x27) em todos os estados, como ele pediu: ícone à esquerda e tempo ao lado; ao nascer, o tempo se apaga, o fundo ganha a cor e "SERPEN HAS SPAWNED" acende
  por 6 s, e então só a linha de baixo muda para "ALIVE", devagar. Sem linha passando por
  cima do texto: ele achou "overriding". Morto, a caixa sai por cima e volta com o tempo. Lida a cada quadro: a cada 0,5 s o autor notou o atraso.
- Os tempos vêm de `epic_jungle` e `serpen_jungle` do `GameSetting` (4:00 e depois 3:00). Quem está vivo sai da simulação, por segundo; como ela roda à
  frente, o próximo nascimento costuma ser exato. Lado a lado (pedido do autor). Morto o Morgard, a caixa dele só volta no fim do
  Power Play (pedido do autor), e a do Serpen fica no lugar dela. Com o
  Power Play do azul (x=100 a 310) só cabe uma, estreita (90 px). o `time_control` do jogo começa em y=64.

## Morgard Power Play

- Pedido do autor: como o Baron Power Play. O quadro não tem logo, mas a entrada tem (pedido dele, 2026-12-26): "POWERED BY" e o **segundo** patrocinador da
  liga no `sponsors.tsv` por 2,2 s (`SPLASH`; no Worlds, a AWS), e então a linha revela o Power Play normal. A ordem na tabela decide quem aparece onde.
- O aviso do jogo (`<lado>_morgard_buff`) sai da tela, mas dá o tempo que falta e quando o buff acaba.
- Um número só: ouro feito pelo time desde que o buff apareceu (pedido do autor; dois confundiam). Vem do topo, em
  centenas: o `gold()` da simulação é a carteira do jogador e cai quando ele compra.
- Teste sem esperar o Morgard: criar `teste_morgard.txt` na pasta do log (o azul finge ter o buff).
  Apagar depois: o autor achou que era erro.

## Morgard e Serpen mortos (`notice.rs`)

- Pedido do autor (2026-12-26): **um aviso por placar**, cada um com arte, lugar e entrada próprios. O do MSI é o mais
  caprichado. **O Worlds fica com o aviso original** (`classic`; pedido dele), alargado de 512 para 600 px.
- **O traçado é obrigatório** (pedido do autor): uma linha fina atravessa o painel e o pinta na cor do time, e um raio de luz corre no contorno do desenho
  e muda a cor da moldura. O contorno vem de `src/notices.tsv`, feito pelo `make_notices.py`: mudou um desenho, rodar o script.
- **Nenhum passa da linha da lista de abates do jogo** (`ingame.kills`, y=141), que não pode ser movida nem coberta: todos acabam em y=138. Há um teste
  que confere todos os nós, em todos os quadros. O painel nunca passa do lugar para baixo.
- **Limpos como o do Worlds** (pedido do autor): fundo liso, sem desenho nem partículas, e sem máscara em volta do monstro (ele não gostou do oval da LPL
  e dos dentes do CBLOL). Divisória pode, "nada muito exagerado": uma linha fina. O que muda entre as ligas é o corte das pontas, o lugar e a entrada.
- **Patrocinador** (pedido do autor): o primeiro de cada liga no `sponsors.tsv`, na folha `brands`, em branco e direto no painel (sem placa: pedido dele), do lado oposto ao do monstro. Sai quando
  o buff entra; no Worlds e na LPL fica até o fim. O SCRIM não tem. As da LCP (sem patrocinador
  comercial achado) e da Challengers (copa que só existe no jogo) são inventadas, e a Mastercard no Power Play do MSI foi pedido do autor, sem confirmação. Na LCK, o WON (app do Woori Bank)
  também foi pedido dele, com o logo que ele mandou (`tools/make_won.ps1`). A Mercedes foi pedido dele: só achamos contrato até 2025. A
  estrela foi desenhada por nós.
- Onde aparecem: Worlds no meio, a caixa original; MSI (lâminas), LEC (equalizador), LCP (onda), Challengers East (pergaminho) e SCRIM (monitor
  ligando) do lado do time; LCK (cai em V) e CBLOL (acende do meio para fora) no meio, com o monstro no centro; Circuitão (diagonal, com a ponta do losango do símbolo) do lado do time; LCS (desliza) e Challengers West (portão) no meio, com o
  monstro do lado do time; LPL em duas lanternas, uma em cada ponta. Placares do jogador: o do SCRIM, com as cores dele.
- Sequência igual em todos (5,9 s): painel na cor do monstro, símbolo da liga (só com `hd`), nome e título, o monstro vira pedra, a cor do time toma o painel, o
  logo dele entra na janela, e o buff entra no lugar do título. A saída é a entrada de trás para a frente.
- Nada torto (o autor reparou): os painéis do meio acabam onde a linha de baixo da barra acaba (`EDGE`), as inclinações são todas iguais (`SLANT`), e
  logos e símbolos não encostam nas molduras. No topo, os símbolos lisos têm 30 px e a taça da Challengers 28, para não pisar na linha.
- `frame` faz a conta de um quadro sem chamar o jogo. `python tools/make_notice_preview.py [8bit] [lados] [<segundos>...]` mostra todos os avisos e Power Plays com ela, em
  `previews/avisos.html` (animado). **Mexeu em um aviso, olhar ali antes de instalar.**
- Arte: `tools/make_notices.py`, em 25 tiras por painel (o jogo não recorta nem gira). A camada `_tint` é a que recebe a cor. `ui/monsters` é a
  arte do próprio jogo: `python tools/make_monsters.py` a tira do bundle; os `_low` são os dos avisos do meio.
- Logo: campo `logo` do registro `Team`, por `ui_set_team_logo`. O aviso usa o nome completo do time, não a sigla (pedido do autor).
- Buff (`buff.rs`): os valores mudam com o patch do save: Serpen = `epic_permanent_stat` do `GameSetting`, permanente para o time; Morgard = o buff
  `epic_minion_buff` que está nos minions da simulação ou, sem ele, a regra: a base mais o `_increase` por Morgard já nascido, de qualquer time.
  Conferido no log: 40, 60 e 80 AD nos três primeiros. O do Serpen vem da regra e também bateu (linha `buff do serpen:`).
- Os números do Morgard ficam (decisão do autor): ele cogitou um texto fixo, mas os valores diferentes eram do patch do save dele.
- Depois do aviso do Morgard entra o Power Play (`draw_entry`): uma linha desce e constrói o quadro, outra o atravessa e revela tudo já no lugar, e um raio
  (`slain::draw_ray`) deixa a moldura na cor do time. No fim do buff ele sobe para fora da tela.
- Gatilhos: Morgard = o aviso de buff apareceu; Serpen = o contador do topo subiu. Nos 3 s depois de a tela abrir, não há aviso.
- Mortes quase juntas entram numa fila (`queue`), um aviso depois do outro. O do Morgard vai para a frente da fila (pedido do autor).
- Teste com a partida aberta: criar `teste_morgard.txt` ou `teste_serpen.txt` na pasta do log. Apagar depois.

## Câmeras dos jogadores (pedido do autor)

Nas transmissões, dois quadros ao lado do painel de baixo mostram o jogador de cada time. A maioria
dos placares deve ter. No mod:

- Um quadro por time, com a mesma rota dos dois lados: a do jogador em foco (ver "Jogador em foco").
- Conteúdo: a foto do jogador na database; sem foto, o ícone do campeão que ele está jogando.
- Foto: `face.custom_image` do registro `Athlete` (`custom:custom_athlete_face/0`) via `ui_set_team_logo`.
- Fundo preto sólido e nome do save, sem a tag do EsportsNames (pedidos do autor).
- Sem foto: rosto do campeão (`ui_set_champion_icon`, 14x14 px no sprite) subindo e descendo 1 pixel.
  Pedir sempre na escala 2 e ampliar o nó depois: a posição do rosto (`asset/base/style/champion_view`) está em
  pixels da escala 2, e em outra escala o recorte pega o corpo.
- Posição: medida com `ui_node_rect` de `ingame.wide_data.player_info` e `ingame.wide_bottom`, nunca fixa. A exceção é o minimapa:
  não está no layout, e a moldura dele cobre os últimos 10 px do `wide_bottom` (`MAP_OVERLAP`). O
  Riot Items (Workshop 3739568852, 6 itens) alarga o painel de x=616/l=689 para x=555/l=810; o `ingame_c`
  usa x=512/l=896. No primeiro quadro visível o retângulo vem zerado: esperar.
- Teste sem foto: com `teste_sem_foto.txt` na pasta do log, o lado vermelho finge não ter fotos.
- Boneco pixelado: não feito. O jogo o desenha num nó `canvas` (`#face:canvas`). O registro só tem os números das peças (`hair`, `hair_color`, `glasses`,
  `top_color`...), a API não tem função para desenhá-lo e o jogo recolore com shader.
- Técnicos: não feito. O autor quer; falta achar o registro deles (provável `Staff`, com o mesmo `face`).
- Só aparecem na visão ampla (`ingame.wide_data` visível): na normal não há espaço ao lado do painel.

## Referência do Mundial 2026 (print do autor)

- Topo: barra central estreita em 2 linhas. Linha 1: logo, sigla, liga e seed, torres, ouro, placar de
  kills no meio. Linha 2: rotas/objetivos, tempo de jogo no centro.
- Baixo: painel com as 5 rotas, itens, KDA, CS e diferença de ouro no meio; câmeras dos dois lados;
  minimapa à direita; bloco com o logo do evento à esquerda.
- A diferença de ouro por rota já existe no jogo: `ingame.player_info.<rota>.diff.gold_diff`. O jogo pinta o número de azul ou vermelho, o que o autor
  achou confuso com as cores dos times: `theme::draw_diffs` põe o nosso, com número e seta na cor de quem está na frente.

## O que as 8 referências têm em comum

Worlds, MSI, CBLOL, LCP, LCS, LEC e LPL usam **a mesma estrutura** (a do Mundial, acima): mudam cores,
fonte, logo do evento e detalhes (seed ou não, linha de rotas). Plano: um layout base + um tema por liga.

- Só a **LCK** é diferente: barra do topo mais larga, em degradê roxo/rosa; painel de baixo mais
  estreito, com título e a diferença de ouro entre os ícones dos campeões; retratos nas laterais.
- Cor dos lados: Worlds e MSI azul/vermelho; CBLOL e LEC pintam o fundo de cada lado com outra cor
  (CBLOL preto/laranja, LEC verde-água/laranja). O mod não segue isso: ver "Lados azuis e vermelhos por padrão".
- A vantagem de ouro (`+2.8K`) aparece embaixo do ouro do time que está na frente.

## Pastas

- `referencias/<liga>/`: prints das transmissões, trazidos pelo autor (fora do git).
- `mod/tfm2_esports_scoreboards/`: o mod (Rust). `install.bat` testa, compila e instala no jogo.
- `editor/`: o seletor (C# 5, WinForms), compilado pelo `build.bat` direto na pasta do mod.
- `original/`: layouts do jogo (fora do git). Gerar com `python tools/extract_layout.py`.

## Arquitetura

- A DLL aplica o placar com a partida aberta: `ui_set_properties` move e recolore os nós do jogo e
  `ui_spawn_source` cria os nossos. O exe só grava o `config.ini`.
- Motivo: não substitui o `ingame.ui`, então não disputa o arquivo com o `riot_items_tfm2`, que faz isso.

## Mod de referência: Champion Panel (Workshop 3851587806)

Interface estilo Dota 2, DLL nativa, sem override de layout (só da imagem `gauge`). Visto pelos
arquivos e pelos textos dentro da DLL (não há código-fonte):

- Imagem própria = par `nome#sheet.png` + `nome#data.sprite_sheet` em `aseprite_resources/ui/`. O
  `.sprite_sheet` é JSON: `{"images": {"tag": {"x","y","w","h"}}}`, com valores de 0 a 1 relativos
  ao PNG. No `.ui`: `source: "asset/<mod_id>/aseprite_resources/ui/nome"; rect_tag: "tag";`.
- Fonte própria: `font/*.ttf` + `font/set/*.font_set`, usada como `asset/<mod_id>/font/set/nome`.
- Os valores (kills, ouro, tempo, sets) parecem vir dos labels originais de `ingame.header`, com os
  nós originais escondidos.
- Também redesenha o topo: não dá para usar junto com o nosso. Avisar na página do Workshop.
- Usar só como referência técnica: não copiar arte nem código.

## Regras

- Não remover nem renomear nós originais: o jogo e o EsportsNames os acham pelo caminho
  (`ingame.header.blue_info.team_name` etc.). Para sumir com um, usar `visible: false`.
- Existem `ingame.ui` (header de 50px) e `ingame_c.ui` (60px, fontes maiores), com os mesmos ids de
  topo. Não se sabe quando o jogo usa cada um: o placar tem que funcionar nos dois.
- As barras são arte própria. Os logos oficiais dos campeonatos entram e ficam a pedido do autor, também no Workshop
  (2026-12-25; antes a regra era não usar).
- O autor liberou commits e pushes quando fizer sentido (2026-12-25). Usar o e-mail noreply do GitHub.
