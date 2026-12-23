# Glossary: European Portuguese (pt-PT)

AMX Mod X code `pt`. Readers are Portuguese CS 1.6 / CZ players: the LAN party and
cibercafé generation (old PT clan forums, mIRC, TeamSpeak), today's Discord and YouTube
crowd, and the pub, mix and Jailbreak/Zombie server regulars. Portuguese CS players keep a lot
of English and conjugate it: "a ronda", "o bot", "as kills", "o frag", "o respawn", "campar",
"rushar", "kickar", "dar ban", "o headshot", "o clutch", "o eco". Everything that is not CS
slang is plain standard European Portuguese, the way Steam, Discord, Windows and macOS write
it in Portugal. This is **not** pt-BR: no "você", no gerunds, no "tela/arquivo/salvar/baixar/
time/usuário/celular".

## Tone and typography

- **tu**, casual and direct, with 2nd-person verbs everywhere (app, phone panel, game,
  Studio help): "Escolhe um mapa", "Tens bots a mais", "O teu servidor". Never "você", never
  "o senhor". "vocês" only as a real plural addressing several players in game ("Baixem-se!").
- **Buttons, menu items, tabs with an action: infinitive**, as Windows, macOS and Steam in
  pt-PT do: Guardar, Cancelar, Fechar, Instalar, Eliminar, Abrir, Jogar.
  **Instructions inside sentences: tu imperative**: "Escolhe um mapa", "Clica em «Guardar»",
  "Carrega em F3" (press a key = carregar em; click = clicar em), "Abre o jogo".
- **Busy labels** (next to a spinner, ending in "…"): **"a" + infinitive**, never a gerund:
  A guardar…, A carregar…, A instalar…, A ler…, A copiar…, A importar…, A procurar…,
  A iniciar…, A ligar a {{name}}…, A verificar…, A compilar…, A eliminar…, A atualizar…,
  A enviar…, A transferir…
- **Done labels**: past participle, masculine singular when no noun is shown (Guardado,
  Copiado, Instalado, Cancelado); agree with the noun when it's shown (Cópia feita, Mapa
  copiado).
- **Gender-neutral for the user and other players**: "Tens a certeza?" (neutral), never
  "Estás pronto/sozinho/ligado", never "Bem-vindo/a", never "o/a". Use: "Tudo a postos?",
  "Só tu aqui" / "Mais ninguém aqui", "Olá!" / "Boas-vindas ao {{name}}" (noun), "Ligação
  feita". Past tense of verbs is fine ("Entraste", "Saíste do servidor", "Guardaste");
  avoid "ficaste sozinho", "estás banido" (use "Tens ban", "Levaste kick"). A generic player
  in rules text is "o jogador" (standard generic masculine, as Steam PT).
- **Quotes: «…»** (aspas angulares, no inner spaces), inner quotes "…". `common:quoted` =
  «{{text}}». UI names in sentences always quoted: Clica em «Verificar outra vez». Menu
  paths: «Definições > App» (`&gt;` in markup texts). In game the same « » (2 bytes each).
- **Numbers**: decimal comma (`0,5 s`, `1,5x`), thousands with a space (`16 000`). Money stays
  as the game prints it (`$16,000`, `$800`). Studio help that says what to TYPE into a number
  field keeps the dot as typed ("um número de 0.1 a 60").
- **Units**: B / KB / MB / GB, ms, s, min, h, d ("há 3 d"), Hz, kHz, FPS. Space between number
  and unit (`5 s`, `128 MB`).
- **Sentence case** for titles, buttons and tabs: «Definições do servidor».
- Ellipsis "…" (one character). No space before `: ; ! ?`.
- `common:listSep` = ", ", `listLastSep` = " e ", `sentenceSep` = ". ".
- **Spelling: AO90 as Portuguese software writes it**: ação, atual, ativo, direção, ótimo,
  objeto, projeto, seleção, coleção, receção, exceção, perceção, aspeto; but contacto and
  facto keep their c (pronounced in Portugal). Portugal forms: registo
  (not registro), equipa, ecrã, ficheiro, utilizador, telemóvel, rato, palavra-passe,
  transferir, partilhar, aceder, ligação, consola (a consola), separador (tab), predefinido.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s) never get a contracted article
  that has to agree ("no {{map}}", "da {{name}}"): put a noun in front ("o mapa {{map}}", "no
  mapa {{map}}", "o jogo {{game}}", "o modo {{mode}}", "o servidor {{name}}") or use a colon
  ("Eliminado: {{name}}").
- **Numbers without plural keys**: no noun that has to agree after them; use a colon
  ("Bots: {{count}}") or a unit abbreviation.
- **Plurals** (CLDR pt-PT): `_one` = exactly 1, `_other` everything else **including 0**
  ("0 bots", "1 bot", "2 bots"; "0 mapas", "1 mapa"). `_many` (millions) is optional and not
  written (falls back to `_other`). A `_one` text that would read "o 1 ficheiro" drops the
  number: "o único ficheiro", "este ficheiro". In game `_ONE` / `_OTHER` the same way.
- **Ordinals**: AO90 "3.º" / "3.ª" ("3.ª vaga", "3.ª ronda"). "every 3rd wave" reads best as
  "a cada {{count}} vagas" (all `_ordinal_*` the same text; only `_ordinal_other` needed).
  Race places in game: `%d.º`.
- **Key names** on Portuguese keyboards (as Microsoft and Apple pt-PT name them): Ctrl, Cmd,
  Shift, Alt, Delete, Retrocesso (Backspace), Enter, Esc, Espaço, Tab, Insert, Home, End,
  Page Up, Page Down, Caps Lock, Pause, Cima / Baixo / Esquerda / Direita (arrows), Botão
  esquerdo / direito / do meio (mouse), Botão 4 / 5 do rato, Roda para cima / baixo, Enter
  (teclado numérico), Teclado numérico {{key}}. Inside sentences: "Ctrl+Z anula", "mantém o
  Shift premido", "carrega em Delete". On a Mac the app shows ⌘ ⌥ ⇧ ⌃.
- **In game** (`loner_pt.txt`): same tu and « », lines counted in bytes (á à â ã ç é ê í ó ô
  õ ú are 2 bytes each): keep them short, drop articles in menu items. ASCII ' as apostrophe.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam (a Steam), CrossOver, AMX
Mod X, Metamod, ReHLDS, ReGameDLL, Reunion, GameBanana, Discord, GitHub, YaPB, PODBot,
playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`,
`/ready`, `nominate`, `/lr`), cvars, file names, key names inside `{{...}}`, MR12/MR15, HLTV
(o HLTV), RCON, UPnP, SteamID, FastDL, Cloudflare (a Cloudflare), Quake announcer lines (First
Blood, Headshot, Godlike), CS radio lines ("Fire in the hole!"), Half-Life soundtrack names, bot
command examples (misc `botCommands.lines.*`: "go b", "rush a"; the bot parser reads English).

## Gameplay terms

| English | pt-PT | Notes |
|---|---|---|
| round | ronda (f) | "a ronda", "as rondas" (Steam PT, PT players); knife round = ronda de facas |
| match / game (a session) | partida / jogo | "começar um jogo"; the program is "o jogo" |
| map | mapa (m) | map names never translated |
| game mode / mode | modo de jogo / modo | |
| bot / bots | bot / bots | "o bot" |
| bomb / plant / defuse | bomba (C4) / plantar / desarmar | defuse kit = kit de desarmamento |
| bomb site | bombsite / local A, B | "bomb A", "site B" fine in game |
| hostage / rescue | refém / resgatar | |
| team | equipa | never "time" |
| Terrorist / T | Terrorista / T | official names "Terroristas", "Contra-Terroristas" |
| Counter-Terrorist / CT | Contra-Terrorista / CT | |
| frag / kill | frag / kill (a kill, as kills) | "matar" as verb; scores: Kills, Mortes |
| death | morte | |
| score | pontos / pontuação | "Pontos" in tables |
| headshot | headshot (HS) (m) | |
| spawn / respawn | spawn (o spawn) / respawn | verb "fazer respawn", "dar spawn"; "renascer" only in long explanations; Revive = reanimar (never mixed with respawn) |
| freeze time | freeze time | |
| warmup | aquecimento (warmup) | "aquecimento" in UI |
| buy / buy menu / buy time | comprar / menu de compras / tempo de compra | |
| knife | faca | |
| primaries / pistols | armas principais / pistolas | |
| HE, flashbang, smoke | granada HE, flash, smoke | "a flash", "a smoke" |
| AWP, Scout, Deagle, AK, M4 | as the game shows | "a AWP", "a Deagle", "a AK" |
| friendly fire | fogo amigo | |
| bunnyhop / bhop | bunny hop / bhop | |
| spray (logo) / spray (bullets) | spray | "o spray" |
| clutch, eco, rush, camp | clutch, eco, rush (rushar), campar (camper) | |
| lurker, entry | lurker, entry | |
| tilt / teabag / trash talk | tilt (tiltar, tiltado) / teabag / trash talk | |
| AFK, ping, lag | AFK, ping, lag | "o ping" |
| scoreboard | tabela de pontuação (TAB) | |
| clan tag | tag do clã | |
| half-time / overtime / tactical pause | troca de lado / prolongamento (overtime) / pausa tática | |
| side | lado | |
| draw | empate | |
| captain | capitão | |
| ready / not ready | prontos / não prontos (of a team) | `/ready` kept |
| scrim / mix | scrim / mix | |
| pub server | servidor público / pub | |
| God mode / noclip | modo Deus / noclip | tag/command "god" stays |
| wallhack, aimbot, spinbot, triggerbot | kept | cheat names No recoil, No spread, No flash stay |
| hacker / cheats | hacker / cheats | |
| rock the vote / rtv | votação de mapa (rtv) | `rtv`, `rtm` as typed |
| nominate | nomear | |
| demo | demo (f) | "a demo", "as demos" |
| kill feed | kill feed | |
| difficulty | dificuldade | Fácil, Normal, Difícil, Perito |
| regulars | habituais | "os habituais do servidor" |
| slot | slot (m) | "os slots" |
| spectator / spectate | espectador / ver como espectador | |
| lobby | lobby (m) | |

## Admin actions

| English | pt-PT | Notes |
|---|---|---|
| kick | kickar / kick (m) | "levou kick" |
| ban / unban | banir / ban (m) / tirar o ban (desbanir) | "dar ban" in chat |
| mute / unmute | silenciar / tirar o silêncio (mutar in chat) | Discord PT: Silenciar |
| gag | gag | amx_gag kept |
| slay / slap | slay (matar) / slap (estalo) | |
| freeze / unfreeze | congelar / descongelar | |
| roles | Dono, Admin, Moderador, VIP | |

## App terms

| English | pt-PT | Notes |
|---|---|---|
| app | app (f) | "a app", "na app" |
| game (program) | jogo | |
| Play | Jogar | |
| server / dedicated server | servidor / servidor dedicado | |
| host / hosting | alojar / alojamento; "criar o servidor" | "a game you host" = um jogo alojado por ti |
| setup / set up | instalação / configurar | |
| Settings | Definições | page name |
| default(s) | predefinição / predefinido | Restore defaults = Repor predefinições |
| Presets | Presets (kept; o preset) | "predefinição" means default in pt-PT software, so it can't be presets |
| Add-ons | Complementos (o complemento) | |
| mods | mods (o mod) | |
| file / folder | ficheiro / pasta | |
| download / upload | transferir (a transferência) / enviar | "Download" button = Transferir |
| fast downloads | transferências rápidas | |
| log | registo (logs ok in tech text) | chat log = registo do chat |
| screen / screenshot | ecrã / captura de ecrã | |
| mouse | rato | |
| phone / phone panel | telemóvel / painel do telemóvel | |
| user | utilizador | |
| password | palavra-passe | join password = palavra-passe de entrada |
| share | partilhar | Shared control = Controlo partilhado |
| connect / connection | ligar / ligação | Can't reach X = Não foi possível ligar a X; status "sem resposta" |
| access | aceder / acesso | |
| console | consola (f) | |
| tab | separador | |
| link | ligação (URL); vincular (Steam to Discord) | |
| update | atualização / atualizar | |
| backup / restore | backup (o backup) / restaurar | Back up = Fazer backup |
| install / reinstall / repair | instalar / reinstalar / reparar | |
| Rules (page) | Regras | |
| Fun & effects | Diversão e efeitos; sidebar "Diversão" | |
| Get more | Obter mais | |
| Skins & models | Skins e modelos | |
| player model | modelo de jogador | |
| sound pack | pacote de sons | |
| favorite | favorito | |
| hidden | oculto | |
| Find servers | Procurar servidores | |
| port / router / firewall | porta / router / firewall | |
| QR code / token | código QR / token | |
| Lost track of X | Deixou de ser possível acompanhar X | never a calque ("perdemos o rasto") |
| No X matches | Nenhum X encontrado | |
| smooth (game) | fluido | |
| AI agent / AI Conversation | agente de IA / Conversa com IA | |
| crash | crash / crashar | |
| report (player) | denúncia / denunciar | |
| swear filter | filtro de palavrões | |
| webhook, mirror, tick rate | kept | |
| claim (server) | reivindicar | |
| machine (VPS) | máquina | |
| owner / helper / role / invite | dono / ajudante / cargo / convite | |
| bot brain | cérebro dos bots | |
| start options | opções de arranque | |

## UI verbs

| English | pt-PT |
|---|---|
| Save / Saving… / Saved | Guardar / A guardar… / Guardado |
| Cancel / Close / Back | Cancelar / Fechar / Voltar |
| Try again | Tentar novamente |
| Delete / Remove | Eliminar / Remover |
| Start / Stop / Restart | Iniciar / Parar / Reiniciar |
| Open / Add / Edit | Abrir / Adicionar / Editar |
| Copy / Copied | Copiar / Copiado |
| Undo / Redo | Anular / Refazer |
| Import / Export | Importar / Exportar |
| Rename | Mudar o nome |
| Search | Pesquisar |
| Show / Hide | Mostrar / Ocultar |
| Switch (game) | Mudar |
| Got it | Entendido |
| Reset / Refresh | Repor / Atualizar |
| Couldn't … | Não foi possível … |

## Feature names (feature-names.md row)

| English | pt-PT |
|---|---|
| Game Mode Studio / Studio | Estúdio de modos / Estúdio |
| Creature Studio / Plugin Studio | Estúdio de criaturas / Estúdio de plugins |
| Game Mode Menu (in game) | Menu de modos |
| Tools | Ferramentas |
| Map viewer / Radar maker / Spray maker / Nav fixer | Visualizador de mapas / Criador de radar / Criador de sprays / Corretor de nav |
| Callouts | **Callouts** (kept) |
| Crosshair & config | Mira e config |
| Replay | **Replay** (kept) |
| Demo / Demos | **demo / demos** (kept, feminine) |
| Timeline (Studio) | Linha temporal |
| Custom Event | Evento personalizado |
| Community | Comunidade |
| Add-ons | Complementos |
| Presets | **Presets** (kept) |
| Kit | **kit** (kept, Portuguese word) |
| Badges | Emblemas |

Kept, and why: Portuguese players say "replay", "demo", "callouts" and "preset" (and
"predefinição" is pt-PT software's word for default); "kit" is a Portuguese word.

## Mode names

Kept: Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3, Paintball, Kreedz,
Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez.
Translated: Clássico, Todos contra todos, (Equipas), (Solo), Partida (5v5), Arena de facas, Só
pistolas, Só Deagle, Só AWP, Guerra de granadas, Diversão, Corridas, Última resistência,
Escondidas (hide and seek, the Portuguese game), Duplas, Esquadrões.

## Bot styles

Original, Lobby de noobs, Servidor pub, Lobby misto, LAN party, Matchmaking, Velha guarda
(Old-timers), Veteranos, Concentrados (Locked in), Deuses, Hackers.

## Map editor (editor)

| English | pt-PT | Notes |
|---|---|---|
| pick / selection | selecionar / seleção | |
| view / pane | vista | 3D view = vista 3D; Top / Front / Side = Cima / Frente / Lado |
| grid / snap | grelha / ajustar | "Ajustar à grelha" |
| brush, face, entity, key, classname | brush, face, entidade, key, classname | |
| texture, prefab, visgroup, WAD | textura, prefab, visgroup, WAD | |
| corner / vertex / edge | vértice / aresta | |
| merge / carve / hollow / clip | unir / recortar (carve) / hollow / clip | |
| flip / mirror | espelhar | |
| frame (camera) | enquadrar | |
| dock / float / fold | ancorar / flutuar / recolher | |
| leak / pointfile | leak / pointfile | |
| compile / stage | compilar / etapa | |
| Playtest | Playtest | |
| set off (trigger) | ativar | |
| link (I/O) | ligação | |
| cordon | cordon | |
| Outline / Inspector / Checks / Budget | Estrutura / Inspetor / Verificações / Limites | |
| Hints | Dicas (do mapa) | |
| Paste special | Colar especial | |
| Roll / Pitch / Yaw | Roll / Pitch / Yaw | sound pitch = tom |

## Tools and Studio

| English | pt-PT | Notes |
|---|---|---|
| node / pin / wire / flow | node / pin / fio / fluxo | "o node", "os pins" |
| graph / Event Graph | grafo / Event Graph | |
| Function / Pure Function / Macro | Função / Função pura / Macro | |
| variable / struct / enum / array / map (collection) | variável / struct / enum / array / map | |
| snippet / reroute / breakpoint / comment | snippet / reroute / breakpoint / comentário | |
| canvas | canvas | |
| debugger | debugger / depuração | |
| data table | tabela de dados | |
| track / key (keyframe) | faixa / key | |
| Quick add: X | Adição rápida: X | X = node title from nodes.json |
| Rank | Classificação | Posição = position (X, Y, Z) |
| spot | ponto | |
| heat map / cover | mapa de calor / cobertura | |
| one-way / both ways | sentido único / dois sentidos | |
| drop (nav) | queda | |
| hiding spot | esconderijo | |
| teach bots this map | Ensinar o mapa aos bots | |
| overview (radar) | overview | tool = Criador de radar |
| crosshair | mira | |
| duck | agachar | |
| warning (compiler) | warning | "aviso" for app notices |
| native / forward / stock / include | kept | |
| creature / wave / boss / tier | criatura / vaga / boss / tier | |
| health | vida | |
| built-in | incluído / de origem | "De origem" as a label |
| layer / sticker / template | camada / autocolante / modelo | |
| units | unidades | |

## Studio nodes (studio/nodes.json)

- Titles short, sentence case. **Events**: past statement ("Ronda começou", "Jogador morto",
  "Jogador fez spawn", "Bomba plantada"). **Actions**: infinitive + object ("Definir vida",
  "Obter variável", "Criar criatura", "Dar arma"). **Getters**: a noun ("Vida do jogador").
  **Questions** end with "?" ("Está vivo?", "É bot?").
- Blueprint nodes: Branch "Ramificação", Sequence "Sequência", Delay "Esperar", For Each Player
  "Para cada jogador", Select "Selecionar", Clamp "Limitar (clamp)", Lerp.
- Pins: Then "Depois", True/False "Sim/Não", Index "Índice", Done/Completed "Concluído", Value
  "Valor", Result "Resultado".
- Stock help: "Runs this node." "Executa este node." · "Goes on when it's done." "Continua
  quando termina." · "Needs a wire." "Precisa de um fio." · "Optional." "Opcional." · node,
  pin and choice names inside help in «…».
- Animations "correm"/"são reproduzidas", Timelines "são reproduzidas"; "tocar" only for
  sounds and music.

## In game (loner_pt.txt)

| English | pt-PT | Notes |
|---|---|---|
| On / Off | Ligado / Desligado | GMS_*_V |
| T / CT | T / CT | |
| USE (key) | USAR | |
| warden / freeday / freekill / last request | warden / freeday / freekill / last request (LR) | JB slang kept |
| Simon Says / red light, green light / hide and seek | O rei manda / Macaquinho do chinês / escondidas | the Portuguese playground games |
| Russian roulette / dodgeball | roleta russa / mata (dodgeball) | |
| vent | conduta de ventilação | |
| down / out / revive | caído / fora / reanimar | |
| squad / loot / crate / zone | squad / loot / caixa / zona | |
| rarity | Comum, Incomum, Raro, Épico, Lendário | |
| compass | N, NE, E, SE, S, SO, O, NO | |
| race place | %d.º | RC_PLACE |

## Setting option labels (game file GMS_*, quoted in rules notes)

Fixed = Fixo, Fill server = Encher o servidor, Per human = Por humano, Minimal = Mínimo, Radio =
Rádio, None = Nenhum, Remove = Remover, Players vote = Votação dos jogadores, Next on the list =
Seguinte da lista, Random from the list = Aleatório da lista, Toxic = Tóxico, Friendly = Simpático,
Plain (personality) = Neutra, «Bots podem ser mal-educados», «Proteção de spawn», Mostly = Quase
sempre, Always = Sempre, «À maneira deles», Closet / Mixed / Rage = Disfarçado / Misto / Rage,
Random (spawns) = Aleatório, «Ecrã de boas-vindas», Bots answer your chat = «Os bots
respondem-te». Personality levels: Neutra, Suave, Normal, Forte, Exagerada.

## Settled while translating

| English | pt-PT | Notes |
|---|---|---|
| tool names | Editor de mapas, Estúdio de modos, Estúdio de criaturas, Estúdio de plugins, Doutor de mapas, Simulador de mapas, Corretor de nav, Callouts, Criador de radar, Mira e config, Perfis dos bots, Criador de sprays, Visualizador de mapas, Replay, Demos, Texturas e modelos, Comunidade, Pessoas dos bots | same words everywhere |
| tool groups | Studios, Test & fix, Map extras, Watch, Customize (renamed in 1.2, the new ones not translated yet), Partilhar (Share) | |
| the game's own menus | «Find Servers», «New Game», LAN tab | kept English: CS 1.6 has no pt-PT UI |
| server tabs | Visão geral, Quem pode entrar, Saúde, Rotação e extras, Espectadores e demos, Site, transferências e Discord, Controlo partilhado | |
| On the Loner-Strike server list | Na lista de servidores do Loner-Strike | |
| place (callouts) / area | sítio / área | place name = nome do sítio |
| badge (Community) | emblema | Works with bots = Funciona com bots; Checked with bots = Verificado com bots; Featured = Destaque |
| Must fix / Worth a look | Corrigir / Vale a pena ver | |
| package / pack (verb) | pacote / empacotar | unlist = tirar da lista |
| likes / downloads (counts) | gostos / transferências | |
| sticker / canvas / lettering / words | autocolante / tela / letras / texto | spray maker |
| font | tipo de letra | |
| full color / one color | cor total / uma cor | |
| host (person) | anfitrião | "you, the host" |
| fast downloads | transferências rápidas | |
| shuffle | baralhar | |
| hidden server | servidor oculto | |
| simulation / run | simulação / execução | bot-minute = bot-minuto |
| fell / dropped (replay, falls) | queda de N unidades | never "largou" (that's weapons) |
| Lost track of X | Deixou de ser possível acompanhar X | |
| mute (noun result) | silêncio | "{{name}}: silêncio durante 1 h"; unmute = tirar o silêncio |
| armor (kevlar) | colete | helmet = capacete |
| knocked down / downed | derrubado / caído | revive = reanimar |
| mystery box / interactable / supply drop | caixa mistério / objeto interativo / drop de abastecimentos | |
| role (in a mode) / role (server) | papel / cargo | |
| round table (waves) / wave | tabela de rondas / vaga | |
| pack (creatures) | bando | |
| Times (multiplier) | Multiplicador | |
| Set Setting / Get Setting | Alterar definição / Obter definição | |
| timer | temporizador | Delay = Esperar, Countdown = Contagem decrescente |
| For Loop / While Loop / Loop Body | Ciclo for / Ciclo while / Corpo do ciclo | Sound loop = Som em loop |
| Gate / Multi Gate | Portão / Portão múltiplo | |
| Dot / Cross Product | Produto escalar / Produto vetorial | Round (math) = Arredondar |
| Casting, handle | kept | |
| Studio Limits names | «Usos de comando do jogador por segundo», «Lugares em Melhores jogadores», «Trigger volumes ao mesmo tempo», «Sons em loop ao mesmo tempo» | Top Players = Melhores jogadores |
| editor menus | Ficheiro, Editar, Brush, Ver, Selecionar, Mapa, Ferramentas, Ajuda | paths «Ver > Painéis» |
| editor tool bar | Selecionar, Mover, Rodar, Escala, Vértice, Caixa, Clip, Entidade, Textura, Medir, Dica | |
| texture lock / scale lock | bloqueio de textura / bloqueio de escala | |
| merge / tie to entity / move to world | Unir / Associar a entidade / Mover para o mundo | hollow = Hollow (fazer o hollow), carve = Recortar (carve) |
| seal (cordon) / leak line / gap | vedação / linha do leak / fresta | |
| pane / layout | vista / disposição | |
| line up / spread out | alinhar / distribuir | bottoms/tops/middles = bases/topos/centros |
| Content browser / drawer / Mine | Navegador de conteúdo / Gaveta de conteúdo / Os meus | |
| Gameplay (panel) | Jogabilidade | |
| Test run / Make it mine | Testar / Tornar meu | |
| My mode / My library / Starter library | O meu modo / A minha biblioteca / Biblioteca inicial | |
| Quick check / Full check | Verificação rápida / Verificação completa | |
| hint kinds | Ponto de camp, Ponto de sniper, Ponto de defesa, Botão, Salto, Agachar, Zona a evitar, Rota preferida | |
| camera Orbit / Fly / Top-down | Órbita / Voar / De cima | |
| enraged / home range / flee point | em fúria / raio do território / ponto de fuga | |
| built in (creature types, add-ons) | de origem | |
| bot archetypes | e.g. Agarrado à AWP, Treinador de bancada, Rage quitter, Nazi da gramática | pub slang kept, not sanitized |
| kill on sight (KOS, Jailbreak) | abater à vista (HUD «Abater à vista: …») | no participle |
| Simon Says / red light, green light (calls) | O rei manda / Macaquinho do chinês (LUZ VERDE / LUZ VERMELHA) | replaces the in-game row above |
| dodgeball / gun toss / shot for shot | Mata (HE) / Atirar a pistola / Tiro a tiro | |
| control room / vent | sala de controlo / conduta de ventilação | |
| muted (chat log tag) / X is now admin | com silêncio / X agora tem o cargo de Admin | gender-neutral |
| Unbanned / Banned (toasts) | Ban retirado / Ban aplicado | |
| Wipe and rebuild / Rebuild | Apagar e refazer / Refazer | |
| join / console password | palavra-passe de entrada / palavra-passe da consola | passphrase (SSH) = frase-passe |
| listen address | endereço de escuta | |
| claim / application | reivindicar / candidatura | |
| Star it out / Don't send it | Trocar por asteriscos / Não enviar | swear filter |
| Acc. (stats) | Prec. | |
| Sprite maker | Criador de sprites | |
| mirror, delay (HLTV) | kept | |

## Settled by the validation review

| English | pt-PT | Notes |
|---|---|---|
| nav (bots) | **o nav** (masculine everywhere) | "o nav dos bots", "este nav", "um nav novo"; never "a nav" |
| CrossOver bottle | **a bottle** do CrossOver | CrossOver has no pt-PT UI; Mac users say "bottle"; never "garrafa" |
| Restart (map, round, match, app) | **Reiniciar** / A reiniciar… / "o mapa reinicia" | "Recomeçar" only for Start over |
| Start over | Recomeçar | |
| Link / Unlink (webhook, channel) | Associar / Desassociar | "ligar/desligar" is the on/off switch |
| link (URL) | ligação | never "link" in running text |
| live (status, HLTV) | em direto | drawn/updated live = em tempo real; never "ao vivo" |
| Too many X at once | Demasiados X de uma só vez | never "X a mais de uma vez" (reads "more than once") |
| 1 to 63 characters | entre 1 e 63 carateres | never "tem de 1 a 63" (reads as "has to") |
| character(s) | caráter / carateres (AO90) | |
| Esc stops (hint lines) | Esc termina | "Esc para" reads as a preposition |
| Click to pick (hint lists) | Clicar para selecionar | infinitives in · lists |
| Like … (placeholder) | Por ex. … | never "Tipo …" |
| done for you / compiled for you | automaticamente | "por ti" reads "by you" in a passive |
| what it needs | aquilo de que precisa | precisar takes "de" |
| last chance | última oportunidade | "chance" is pt-BR |
| On/Off with an inserted name | Ligado: {{name}} / Desligado: {{name}} | |
| Didn't fit / Loaded / Not loaded (map knowledge) | Incompatível / Carregado / Não carregado | |
| Old-timer (archetype) | Velha guarda | Veterano = vet |
| Average Joe / British lad / Patient holder | Zé Povinho / Puto britânico / Holder paciente | |
| Guard (creature behavior) | Vigiar | "Guardar" is Save |
| Flinch (animation) | Estremecer | |
| shear (editor) | inclinar / inclinação | |
| Team Limit (mp_limitteams) | Diferença máx. entre equipas | |
| Studio pins: To entity / To point (go to, flee to, move to) | Para a entidade / Para o ponto | "Da entidade / Do ponto" only on Nearest |
| Studio pins: Map (collection) / Pitch (rotation) / Key (bind) / Key (marker) | Map / Pitch / Tecla / Key | shared short labels are fixed per node |
| Studio: array Item / Items | Elemento / Elementos | Item stays for game items |
| Studio: Default (switch output) | Outro caso | |
| Studio: Loop (animation, path) / Loop (Multi Gate) | Em ciclo / Repetir | |
| Studio: Strength (push, avoid) / Strength (drunk) | Força / Intensidade | |
| Studio: Falloff (projectile) / Heard (sound) / Spin | Atenuação / Alcance / Rodopio | |
| Studio: Set On Fire / Screen Fade / Play Animation / Not | Incendiar jogador / Cor no ecrã / Reproduzir animação / Negar (Não) | |
| knocked down (kill feed) | derrubou | finish off (downed) = rematar |
| No gerunds | "ao escrever", "a fazer", "com /unpause" | "ir + gerúndio" (vai somando) and "incluindo" are fine |

## Studio checks, compiler diagnostics, quit guard, drafts (2026-12-06)

| English | pt-PT | Notes |
|---|---|---|
| unsaved changes | alterações por guardar | quitGuard.where.* carry the preposition ("no Estúdio de modos", "noutra página") |
| Don't save / Quit without saving | Não guardar / Sair sem guardar | "na mesma" for "anyway" |
| recovery copy / draft | cópia de recuperação / rascunho | Recover / Discard = Recuperar / Descartar; Recovering… = A recuperar… |
| autosave | gravação automática | |
| deprecated (compiler) | obsoleto | include, tag, forward, native, const stay; character = carácter |
| loop (code, Studio checks) | ciclo | For Loop / While Loop = «Ciclo for» / «Ciclo while» |
| stock maps (test run) | mapas de origem | |
| run-time error | erro de execução | crashed = crashou |
| hosts (who can change a setting) | quem aloja o servidor | |
| table cell rules (`tables.cell*`) | "aqui vai …" | lowercase, read after a colon |

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use only these words everywhere: sidebar,
tabs, titles, sentences, server.json, Studio nodes, loner_pt.txt. Inflect like any noun. Career's
parody names (leagues, World Cyber Gathering, clans, handles, cups, sponsors, sites, IRC channels)
stay untranslated (career-names.md). pt-PT, not pt-BR: equipa, ecrã, telemóvel, guardar, partilhar.

- Career → **Career** (name, never "carreira"; masculine like "o modo Career": "o teu Career", "no Career", "um Career novo"; "o modo Career" where a noun helps)
- Careers (list) → **Careers** ("Os teus Careers" where a heading needs more)
- New career → **Novo Career** (button/title); "começar um Career novo" in sentences
- Home (career tab) → **Início**
- The week / Week → **A semana / Semana**
- Locker room → **Balneário** (o; the clan's IRC chat; the football word for the team's own room in Portugal)
- Team (tab) → **Equipa**
- League → **Liga**
- Web (in-app browser) → **Web**
- Career settings → **Definições do Career**
- Living world → **Mundo vivo**; presets Focused / Lively / Full → Focado / Animado / Completo
- Custom world → **Mundo personalizado**; badge CUSTOM → PERSONALIZADO
- clan → **clã** (o clã, os clãs; never clube/guilda)
- clan tag → **tag do clã** (a tag; shipped row)
- clan fund → **fundo do clã** (o fundo); members "contribuem" / "metem dinheiro"
- night → **noite** (one evening's game, the calendar unit): noite de jogo, noite de scrim, noite de taça
- match night → **noite de jogo** (league match, counts for the table)
- scrim → **scrim** (o scrim, os scrims; glossary)
- rest night / free day → **noite de folga / dia de folga**
- Play it / Watch / Let bots play → **Jogar / Ver / Deixar os bots jogar** (button and its quotes; lead 2026-12-22)
- hidden server → **servidor oculto** (glossary)
- Match simulation → **Simulação dos jogos**: Rápida / Leve / Equilibrada / Completa
- Tryouts → **Captações** (as captações; the football word for tryouts in Portugal: "fazer captações")
- Transfers → **Transferências**
- roster lock → **fecho do plantel** (plantel = squad, football word; "plantel fechado")
- ringer → **stand-in** (o stand-in, os stand-ins; esports word; never "suplente", that is bench)
- bench → **banco** ("no banco"; the player: o suplente)
- Captain / Coach (role) → **Capitão / Coach** (PT esports says "coach"; "treinador" fine in sentences)
- caller / in-game leader (IGL) → **caller / IGL (líder in-game)** ("quem faz as calls")
- Entry, AWPer, Lurker, Support, Anchor → kept English: **Entry, AWPer, Lurker, Support, Anchor** ("o anchor do B")
- morale / form / nerve → **moral (o moral) / forma / sangue-frio**; on fire / steady / a bit cold → em brasa / estável / um pouco frio
- Played together (chemistry) → **Jogaram juntos** (concept: entrosamento / química)
- Scrim reputation → **Reputação nos scrims**
- rival / Rival skill → **rival / Nível dos rivais**: Suave / Normal / Exigente
- Consequences → **Consequências**: Descontraídas / Normais / Hardcore
- Pace → **Ritmo**: Ao teu ritmo / Tempo real
- Open, Main, Premier, Invite → **kept** (division names)
- playoffs / semifinal / final / table → **playoffs / meia-final / final (a final) / classificação** ("a tabela" alone is the TAB scoreboard)
- Weekend cup / Regional cups → **Taça de fim de semana / Taças regionais**
- World Cyber Gathering → **kept**
- Hall of Fame / Legacy / finale → **Hall of Fame (o) / Legado / temporada final** ("Galeria da Fama" only in long sentences; keep one: Hall of Fame)
- Trophy cabinet / Scoreboards → **Vitrine de troféus / Tabelas finais** (screenshots of each night's final TAB)
- Gear → **Material** (CRT, rato ótico, headset bought from the fund; never "Equipamento", too close to equipa)
- Away → **Ausentes** (people missing nights)
- Make a player → **Criar jogador**
- Co-op / officer → **Co-op / oficial** (a friend with admin rights in the clan)
- Practice → **Treino** (sidebar); verb "treinar"
- Drills → **Exercícios**: Granadas, Prefire, Retakes, Aquecimento de aim e DM, Executes
- Dry run → **Ensaio**
- Practice match / sparring clan → **Jogo de treino / clã de sparring**
- Lineup library / Jump throw key → **Biblioteca de lineups / Tecla de jump throw**
- Tactics (tool) → **Táticas**
- plan / Playbook / Saved throws → **plano / Playbook / Lançamentos guardados**
- Plan trail → **Rasto do plano**
- Quick play → **Jogo rápido**
- Match reviews / the coach → **Análises de jogos / o coach**; a review → análise
- Quick bot test → **Teste rápido com bots**
- test range → **carreira de tiro**
- Weapon Studio / Class Studio / Skin Studio → **Estúdio de armas / Estúdio de classes / Estúdio de skins**
- Weapons & items → **Armas e itens**
- base weapon → **arma base**
- class → **classe**
- power / ability → **poder / habilidade** (an ability fires up to 4 poderes)
- sticker / recolor → **autocolante / mudar a cor** (noun: recoloração); glossary already has autocolante
- Mode balance / Bot people / Bot chat → **Equilíbrio de modos / Pessoas dos bots / Chat dos bots** (first two shipped)
- AI Conversation → **Conversa com IA** (shipped name; never Chatty bots / Smarter chat)
- Bot voices → **Vozes dos bots**
- voice pack / pack lines / live lines → **pacote de vozes / falas do pacote / falas em direto**
- Talk vs type → **Falar ou escrever**
- Mic spammers → **Spammers de micro**
- Men and women → **Homens e mulheres**
- Memory / Bots remember you → **Memória / Os bots lembram-se de ti**
- Bot friends → **Bots amigos**
- looks (Photo, Model, Voice) → **Aspeto (Foto, Modelo, Voz)**
- AI & voice (server tab) → **IA e voz**
- Overlay / overlay key → **overlay (o overlay) / tecla do overlay**
- In-game menu → **Menu no jogo**
- Phone page / Use on your phone → **Página do telemóvel / Usar no telemóvel**
- borderless window → **janela sem margens**
- Share / share card → **Partilhar / cartão de partilha**
- Steam Deck controls → **Controlos do Steam Deck**
- Get maps & more (sidebar, was Get more) → **Obter mapas e mais**
- Create / Host / Library / Community (hub sections) → **Criar / Alojar / Biblioteca / Comunidade**
- Tool groups (1.2 names) → Studios = **Estúdios**, Test & fix = **Testar e corrigir**, Map extras = **Extras de mapas**, Watch = **Ver**, Customize = **Personalizar**, Share = **Partilhar**
- Your game (sidebar group) → **O teu jogo**
- sign (a player) → **contratar**; signing fee → **prémio de assinatura**; prize money → **prémios**
- forfeit / no-show → **falta de comparência** ("perder por falta de comparência")
- upset (news) → **surpresa**; derby → **dérbi**
- off-season → **defeso** (football word: "no defeso")
- starter / starting five / bench player → **titular / os cinco titulares / suplente**
- season → **temporada** (a temporada; same as "temporada final"); match week → **semana de jogo**
- roster → **plantel** (as in fecho do plantel); Get ready (night button) → **Preparar**
- lineup (tonight's five) → **alinhamento** ("Alinhamento desta noite"; grenade lineups stay "lineups"); ready check → **verificação de prontos**
- (app-06) weapon-logic event nodes, quoted in Studio text (nodes-01 please match): On Weapon Fire / On Weapon Hit / On Projectile Land → **Esta arma disparou / Esta arma acertou / Projétil desta arma caiu** (shipped "Arma disparada" and "Projétil acertou" stay apart); Set Class → **Definir classe**; weapon logic → **lógica da arma**
- (app-06) Armory (Last Stand) → **Arsenal** (loner_pt.txt); Shop prices → «Preços da loja»; Chat commands (server) → **Comandos do chat**; Color vision → **Visão das cores**; Jump to → **Ir para**; Back to game → **Voltar ao jogo**; Export for any server → **Exportar para qualquer servidor**
- (rust-01) off-night (co-op/practice session on a night without a match) → **noite de treino** (lead; ≠ noite de folga = rest night; «noite livre» reads as a free night); crest → **brasão** (app «Clã › Brasão e tag»); match goes live → **ficar live** ("antes de a partida ficar live")
- (rust-01) editor surf ramp / terrain → **rampa / terreno**; bank (ramp) → **inclinação lateral**; lip → **borda**; clip layer → **camada de clip**; sculpting → **escultura**; heightmap → **mapa de alturas** (as the app editor)
- (app-01) Scouting (career tab) / scouting report → **Observação / relatório de observação**; Locker room memory → «Memória do balneário»; Soundboard (mic spammers) → **Soundboard** (o)
- (app-01) cheating claim verdicts Cleared / Not proven / Guilty → **Inocente / Não provado / Culpa provada** (no gendered participle about the player); tags DERBY / GRUDGE → **DÉRBI / AJUSTE DE CONTAS**
- (app-01) worn out / a bit tired / fresh (tiredness) → **de rastos / algum cansaço / com energia**; form tags Hot / Steady / Cold → **Em brasa / Estável / Fria** (agree with «Forma»)
- (app-01) clan names in UI sentences: no article ("contra {{clan}}", "O clã {{clan}} lidera"); news headlines singular present ("{{w}} vence {{l}}")
- (app-06) «Os bots usam táticas» (GMS_BOT_LS_PLANS, quoted in Tactics; game-01 please match); test fire = Disparo de teste; alt fire = disparo alternativo; fuse = espoleta; Remix… = Fazer remix… (shipped creatures)
- (app-02) league tiers (league editor) → **divisão** («Divisão {{n}}», «Nome da divisão»); carry-overs (new career after the finale) → **heranças**; world seed / world code → **seed do mundo / código do mundo**
- (app-02) overrule the caller → **passar por cima da call**; suggest a plan → **sugerir um plano**; Graveyard (Hardcore) → **Cemitério**; poaching → **aliciamento** (aliciar)
- (app-02) earned looks → **visuais ganhos**; jersey patch → **emblema na camisola**; MVP trim → **friso de MVP**; engraved gun → **arma {{gun}} gravada** (arma before the name, no gendered article); clutch decal → **decal de clutch**; milestone → **marco**
- (app-02) spare parts box → **caixa de peças**; PSU → **fonte**; Game feel in matches → **Ambiente nos jogos**; vacation (Real time) → **Férias**
- custom-weapon events (Studio nodes) → **«Esta arma …»** pattern: Esta arma disparou / acertou / recarregou / matou / foi equipada; Projétil desta arma caiu / tocou / ressaltou; Disparo alternativo desta arma (shipped «Arma disparada», «Recarregou», «Projétil acertou» stay for the stock nodes)
- powers (Class Studio / Apply Power) → as weapons:bh: Abrandar, Congelar, Queimar, Envenenar, Marcar (brilho vermelho), Knockback, Curar, Velocidade, Escudo, Power-up de dano, Invisível, Gravidade, Salto duplo, Trepar paredes, Jetpack; power Strength = **Intensidade**
- ability cooldown → **recarga** (Repor recarga da habilidade); hint spot (map hints) → **ponto de dica** (Base spot = Ponto de base, as the editor label toolsCommon:baseSpot)
- Practice in game: drill = **exercício**, lineup = **lineup** (a), throw = **lançamento**, retake/prefire/execute kept; Range and room = Distância e espaço
- drill (Practice) → **exercício** ("Criar um exercício" for Build a drill); Steam Deck Edit Layout → «Editar layout» (Valve pt-PT Steam Input docs: «Layout de comando»)
- invalid solid / Triangulate (editor) → **sólido inválido / Triangular** («Editar › Triangular sólidos inválidos»)
- Terrain tool (editor) → **Terreno**: Criar / Esculpir / Pintar; Raise/Lower/Flatten/Smooth/Noise/Walkable = Subir/Baixar/Aplanar/Suavizar/Ruído/Transitável; sculpt brush = pincel; heightmap = mapa de alturas; Falloff = Atenuação
- Surf ramp (editor) → **Rampa de surf** (tool «Rampa»); Sky box → **Skybox**; Texture lights → **Luzes de textura**; decal → **decal** (o)
- compile profile / switches → **perfil de compilação / parâmetros**
- Weapon test / Time to kill / Win share (mode balance) → **Teste de arma / Tempo para matar / Taxa de vitórias**; Timings (editor panel) → **Tempos**
- Locker room / IRC chat voice → lowercase, **no diacritics** (as career:irc), "clan" in chat lines (clã in UI text), "obg" for thanks (avoids gendered obrigado/a), "ok cota" for "ok grandpa"
- Bot chat, Jailbreak: a bot warden announcing the game says «o rei manda» / «macaquinho do chinês»; a bot telling a person what to type keeps **simon says** in English (orders/pt-PT.ini does not map it)
- Bot chat, Locker room/memory slots that arrive in English ({said}, {ask}, {moment_when}): framed as «no irc: {said}», «hoje faço isso: {ask}»; {moment_when} left out; maps as «em {moment_map}» (no contracted article)
- named bot (People › Named bots) → **bot com nome** (tab «Bots com nome»); hobby → **passatempo** (tab «Passatempos», as shipped people.json)
- Zombie Plague ammo packs → **ammo packs** (kept English, as the mod prints them); jump throw / lineup / Playbook / sparring stay English
- (top-up) Add existing servers: nav Add one you already run → **Adicionar um que já tens a correr**; Remove from this computer only → **Remover só deste computador**; start option (server) = opção de arranque; plan you can call = planos que podes chamar
