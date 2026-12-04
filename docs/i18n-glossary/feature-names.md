# Feature names in every language

Loner-Strike's own feature, tool, page and tab names are translated like any other text.
Only brand and product names stay English: Loner-Strike, Counter-Strike, Condition Zero,
Tour of Duty, Steam, AMX Mod X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, map file
names, cvars and commands. A feature name stays English in a language only where that
language's players really say the English word; those exceptions are marked **kept** below,
with the reason, and repeated in the language's glossary.

Use the same word everywhere the feature is named: the sidebar, the Tools page, page titles,
sentences, the Studio node catalog, backend messages (server.json) and the in-game
dictionary. Inflect it like any noun (Polish, Russian, Ukrainian and Latvian cases; German
articles).

Settled 2026-12-03 (branch i18n-names).

| English | de | es | lv | pl | pt-BR | ru | tr | uk | zh-CN |
|---|---|---|---|---|---|---|---|---|---|
| Game Mode Studio | Spielmodus-Studio | Estudio de modos | Spēles režīmu studija | Studio trybów gry | Estúdio de modos | Студия режимов | Oyun Modu Stüdyosu | Студія режимів | 游戏模式工作室 |
| Studio (short) | Studio | Estudio | Studija | Studio | Estúdio | Студия | Stüdyo | Студія | 工作室 |
| Creature Studio | Kreaturen-Studio | Estudio de criaturas | Radību studija | Studio stworów | Estúdio de criaturas | Студия существ | Yaratık Stüdyosu | Студія істот | 生物工作室 |
| Plugin Studio | Plugin-Studio | Estudio de plugins | Spraudņu studija | Studio pluginów | Estúdio de plugins | Студия плагинов | Plugin Stüdyosu | Студія плагінів | 插件工作室 |
| Game Mode Menu (in game) | Spielmodus-Menü | Menú de modos | Režīmu izvēlne | Menu trybów | Menu de modos | меню режимов | Mod Menüsü | меню режимів | 模式菜单 |
| Tools | Werkzeuge | Herramientas | Rīki | Narzędzia | Ferramentas | Инструменты | Araçlar | Інструменти | 工具 |
| Map viewer | Map-Betrachter | Visor de mapas | Karšu skatītājs | Podgląd map | Visualizador de mapas | Просмотр карт | Harita görüntüleyici | Переглядач мап | 地图查看器 |
| Radar maker | Radar-Ersteller | Creador de radar | Radaru veidotājs | Kreator radaru | Criador de radar | Создание радара | Radar yapıcı | Конструктор радара | 雷达图制作 |
| Spray maker | Spray-Ersteller | Creador de sprays | Spreju veidotājs | Kreator sprayów | Criador de spray | Создание спреев | Spray yapıcı | Конструктор спреїв | 喷漆制作 |
| Nav fixer | Nav-Reparatur | Reparador de nav | Nav failu labotājs | Naprawiacz nava | Corretor de nav | Правка nav | Nav düzeltici | Виправлення nav | 导航修复器 |
| Callouts | **Callouts** (kept) | **Calls** (kept) | Kolauti | Callouty | **Callouts** (kept) | Коллауты | **Callout'lar** (kept) | Колаути | 报点 |
| Crosshair & config | **Crosshair & Config** (kept) | Mira y config | Tēmēklis un konfigs | Celownik i config | Mira e config | Прицел и конфиг | Nişangâh ve config | Приціл і конфіг | 准星和配置 |
| Replay (tool) | **Replay** (kept) | Repetición | Atkārtojums | Powtórka | **Replay** (kept) | Реплей | Tekrar izleme | Реплей | 回放 |
| Demo / Demos | **Demo / Demos** (kept) | **demo / demos** (kept) | **demo** (kept); tool: Demo ieraksti | demo / dema | **demo / demos** (kept) | демка / демки (tool: Демки) | **Demo / Demolar** (kept) | демо | 录像 |
| Timeline (Studio) | Zeitleiste | Línea de tiempo | Laika līnija | Oś czasu | Linha do tempo | Таймлайн | Zaman çizelgesi | Таймлайн | 时间轴 |
| Custom Event (Studio) | Eigenes Event | Evento personalizado | Pielāgotais notikums | Własne zdarzenie | Evento personalizado | Своё событие | Özel olay | Власна подія | 自定义事件 |
| Community (tool) | **Community** (kept) | Comunidad | Kopiena | Społeczność | Comunidade | Сообщество | Topluluk | Спільнота | 社区 |
| Add-ons | **Add-ons** (kept) | Complementos | Papildinājumi | Dodatki | Complementos | Дополнения | Eklentiler | Доповнення | 扩展 |
| Presets | **Presets** (kept) | Preajustes | Sagataves | presety | Predefinições | Пресеты | Hazır ayarlar | Пресети | 预设 |
| Kit (defuse kit, mode kit, turret kit) | **Kit** (kept) | **kit** (kept) | komplekts | zestaw | **kit** (kept) | набор | kit / set | набір | 套件 / 拆弹器 |
| Badges | Abzeichen | Insignias | Nozīmītes | Odznaki | Selos | Значки | Rozetler | Значки | 徽章 |
| Beta | **Beta** (kept) | **Beta** (kept) | **Beta** (kept) | **Beta** (kept) | **Beta** (kept) | Бета | **Beta** (kept) | Бета | 测试版 |
| Effects, Rotation, Overview, Mods, Skins | native in every language (Effekte, Rotation, Übersicht...) | | | | | | | | |

Why the kept ones are kept:

- **de**: German players and German software use Replay, Demo, Callouts, Crosshair, Config,
  Community, Add-on, Preset, Kit and Beta as German nouns (Duden has them); the German
  alternatives (Wiederholung, Fadenkreuz, Gemeinschaft, Voreinstellung) read like a manual.
  „Tools“ is not one of them: the editor's menu already says „Werkzeuge“, so the sidebar
  does too.
- **es**: "demo", "kit" and "beta" are Spanish words (RAE); Spanish CS players say "calls".
- **lv**: Latvian CS players say "demo"; the glossary already wrote it so. The tool's name
  says what it holds: "Demo ieraksti".
- **pt-BR**: Brazilian players say "replay", "demo", "kit" and "callouts" (guides: "callouts
  da Mirage"); "Rever" read like a verb.
- **tr**: "demo", "callout" and "beta" are what Turkish players and Steam's Turkish use, with
  Turkish suffixes (Demolar, Callout'lar).
- **ru / uk**: nothing kept in Latin letters; the players' own words are written in Cyrillic
  (демка, реплей, таймлайн, коллауты, бета).
- **zh-CN**: nothing kept; 录像 is what Chinese CS players and platforms call demos.

Mode names: names players know worldwide stay (Deathmatch, Gun Game, Zombie Plague, Zombie
Escape, Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam,
SuperHero, Battle Royale, Scoutz & Knivez), unless the language's community has its own name
for it (ru „Прятки“ for Hide and Seek). Descriptive names are translated: Classic, Free for
all, (Teams), (Solo), Match (5v5), Knife Arena, Pistols Only, Deagle Only, AWP Only, Grenade
War, Fun, Racing, Last Stand, Hide and Seek, Duos, Squads.
