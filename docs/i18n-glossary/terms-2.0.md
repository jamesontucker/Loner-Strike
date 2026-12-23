# 2.0 terms every language settles once

2.0 adds Career, new studios, practice, the overlay, bot voices and memory. These words recur
across many catalogs, and 40+ languages are translated in parallel: settle each one once, write
it into your language's glossary (`docs/i18n-glossary/<lang>.md`), then use that word everywhere
(sidebar, tabs, page titles, sentences, backend messages in `server.json`, the in-game dictionary).
Inflect it like any noun. Screen-by-screen context: `docs/i18n-context/career.md` and the other
context notes.

## Owner rules

- **Loner-Strike** stays English, always.
- **Career** (the mode) is a product name like Loner-Strike: it stays **Career**, in English
  and Latin letters, in every language (owner, 2026-12-21). Where grammar needs a noun around it,
  add a native word ("режим Career", „der Career-Modus“, "Career モード") rather than inflecting or
  translating the name. "Careers" (the list) and "career" inside running sentences ("your career",
  "a new career") are the same name: "New career" -> your word for "new" + Career.
- **AI Conversation** (the bot chat model feature) is a product name: use the fixed name your
  glossary already ships for it (de „KI-Gespräche“, es „Conversación con IA“...), the same way
  everywhere; never "Chatty bots" or "Smarter chat", in any language.
- **Studios**: the shipped ones keep the name your glossary already has (Game Mode Studio,
  Creature Studio, Plugin Studio rows in `feature-names.md`). The new ones, **Weapon Studio,
  Class Studio, Skin Studio**, follow the same pattern as your shipped studio names (de:
  Waffen-Studio, Klassen-Studio, Skin-Studio like Kreaturen-Studio; es: Estudio de armas / de
  clases / de skins like Estudio de criaturas; ru: Студия оружия / классов / скинов).
- **Career's parody names stay untranslated**, in Latin letters, in every script: leagues, the
  World Cyber Gathering, clans, handles, cups, sponsors, sites, IRC channels. Full list and rules:
  `docs/i18n-context/career-names.md`.
- **Authentic CS pub slang stays** as each glossary already says (eco, rush, clutch, frag, AWP,
  ace, gg, nt...). Don't sanitize banter, trash talk or bot names.
- Brand and era names stay: HLTV, Vent/Ventrilo, IRC, Steam, LAN, MR12/MR15, lo3, Steam Deck.

Marks: **keep** = name, keep English. **glossary** = already settled, use your shipped row.
**settle** = translate, pick one word or short phrase and use only that.

## Career: the mode and its pages

| English | Mark | What it is | Where |
|---|---|---|---|
| Career | keep (name) | The mode: run a CS clan through a fictional 2000s scene | nav `section.career`, career.json everywhere |
| Careers | keep (name) + native plural or "list" word if needed | The list of your careers (plural of the above) | `rooms.careers`, `menu.careers` |
| New career | settle around the kept name (native "new" + Career) | The four-step wizard that starts a career | `rooms.newc`, `header.newCareer` |
| Home | settle | The career's start tab: next night, what needs you | `tabs.home` |
| The week / Week | settle | The week view, Monday to Sunday | `tabs.week`, `week2.title` |
| Locker room | settle (name) | The clan's IRC chat in the app, where people ask you things | `tabs.locker`, lockerroom.json, botmemory, coop |
| Team | settle | Your clan's page: the five, bench, cards | `tabs.team`, `team2` |
| League | settle | The table, fixtures, playoffs | `tabs.league`, `league2` |
| Web | settle | The in-app browser: clan site, forum, news | `tabs.browser`, `browser` |
| Career settings | settle | One career's own settings | `menu.settings`, `rooms.settings` |
| Living world | settle (name) | Optional life around the clan (forum, news, transfers, gear); presets Focused / Lively / Full | `morePeople.world`, `menu.livingWorld` |
| Custom world | settle | Sandbox career, no points cap, out of the Hall of Fame | `morePeople.nc.custom` |

## Career: concepts

| English | Mark | What it is | Where |
|---|---|---|---|
| clan | settle | The team you run (era word; not club/guild) | career.json, lockerroom.json, coop |
| clan tag | settle | The short name in brackets, [aSc] | `first.tag`, `clan2.tag` |
| clan fund | settle | The clan's shared money; members chip in | `header.fund`, `money`, `rooms.fund` |
| night | settle | One evening's game: match night, scrim, cup match, rest night (not "nighttime") | everywhere in career.json |
| match night | settle | A league match, counts for the table | `night.match`, `week2.night.title` |
| scrim | glossary | Practice match against another clan, outside the table | `glossary.scrim`, practice2 |
| rest night / free day | settle | A night with nothing on | `night.rest`, `week2.rest` |
| Play it / Watch / Let bots play | settle | The three ways a night goes: you play, you spectate, bots play it on the hidden server | `week2.play`, `week2.watchLive`, `week2.skip`, `night.*` |
| hidden server | settle | The invisible server where bots play matches nobody watches | `night.playNoteCoach`, `week2.botsNote` |
| Match simulation | settle | How the league's other matches are played (Quick / Light / Balanced / Full) | `choose.sim`, `week2.simNow` |
| Tryouts | settle (page) | Where you watch and sign candidates from #findclan | `tabs.tryouts`, `tryouts` |
| Transfers | settle | Taking another clan's player, or losing yours | `recruit.transfers`, `morePeople.tx` |
| roster lock | settle | The season's last weeks: nobody new can join | `glossary.roster` |
| ringer | settle | A stand-in for one night when you're a player short | `glossary.ringer`, botfriends `career.ringer*` |
| bench | settle | The sixth player, not playing tonight | `lineup.bench`, `team2.bench` |
| Captain / Coach | settle | Your role: play as one of the five, or run it from the side | `role.kinds`, `rooms.newc.kinds` |
| caller / In-game leader (IGL) | settle | Who calls the plan each round | `role.caller`, `glossary.igl` |
| Entry, AWPer, Lurker, Support, Anchor | settle (CS roles) | The five positions; many languages keep the English role words | `lineup.pos`, `team2.posLines` |
| morale / form / nerve | settle | A player's mood, current streak (on fire / steady / a bit cold), composure | `lineup`, `team2.form`, lockerroom `fx` |
| Played together (chemistry) | settle | Seasons two players have shared; they trade better | `team2.together` |
| Scrim reputation | settle | How other clans see you as a scrim partner | `week2.repTitle` |
| rival / Rival skill | settle | A clan with history against yours / the setting for how good other clans are (Gentle / Normal / Steep) | `league.rival`, `rivals`, `rooms.newc.rivals` |
| Consequences | settle | Relaxed / Standard / Hardcore: what a loss costs | `fate`, `rooms.newc.fate` |
| Pace | settle | Your own pace / Real time: when nights happen | `clock`, `rooms.newc.pace` |
| Open, Main, Premier, Invite | keep | The four divisions (parody names; league names are built from them in English) | `ladder.divisions`, `glossary.open` |
| playoffs / semifinal / final / table | settle | Season end and standings | `league`, `league2`, `worldView` |
| Weekend cup / Regional cups | settle | One-day knockout for prize money / each region's end-of-season cup | `moreLeague.cup`, `worldView` |
| World Cyber Gathering | keep | The world LAN at the season's end | `terms.worldLan`, `worlds` |
| Hall of Fame / Legacy / finale | settle | The record of finished careers / what a career leaves behind / the story's last season | `era`, `morePeople.nc` |
| Trophy cabinet / Scoreboards | settle | Trophies and earned looks / final-scoreboard screenshots of every night | `morePeople.cab`, `gameFeel.scrap` |
| Gear | settle | Era hardware bought from the fund (CRT, optical mouse, headset) | `morePeople.gear` |
| Away | settle | People missing nights (exams, jobs, moving) | `morePeople.life` |
| Make a player | settle | Build a player card with a points budget (.lsplayer) | `make`, `morePeople.make`, botfriends |
| Co-op / officer | settle | Friends playing in your career's clan / a friend with admin rights in it | coop.json, `career.coop` |

## Practice, tactics and reviews

| English | Mark | What it is | Where |
|---|---|---|---|
| Practice | settle | The Practice section: drills in your own game; in Career, training your plans | nav `section.practice`, practice.json, `career.practice` |
| Drills | settle | Practice's kinds: Grenades, Prefire, Retakes, Aim & DM warmup, Executes | practice.json `modes` |
| Dry run | settle | Your five walk the plans with nobody shooting back | `career.practice.dryRun`, practice.json |
| Practice match / sparring clan | settle | A 12-round game against a clan playing a chosen style | `career.practice.spar`, `leagueEditor.sparring` |
| Lineup library / Jump throw key | settle | Saved grenade lineups / the bind for jump throws | practice.json `lineups`, `jump` |
| Tactics | settle (tool) | The tool where you draw bot plans per map | tools `registry.tactics`, tactics.json |
| plan / Playbook / Saved throws | settle | A drawn team route / which plan in which round / stored grenade throws | tactics.json `tabs`, career `calls` |
| Plan trail | settle | A trail on the ground showing your part of the plan | bots `trail.name`, `week2.night.trailOn` |
| Quick play | settle | The Play page's normal games (outside Career) | nav `quickPlay`, coach.json |
| Match reviews / the coach | settle | The coach's write-up after a Classic game; "the coach" is the reviewer | nav `section.reviews`, coach.json, coachnotes.json |
| Quick bot test | settle | Bots play your map for a few minutes to time it | insights.json `botTest` |
| test range | settle | Weapon/Class Studio's firing range preview | range.json |

## Studios and creation

| English | Mark | What it is | Where |
|---|---|---|---|
| Weapon Studio | settle (studio pattern) | Make custom weapons and items | tools `registry.weapons`, weapons.json |
| Class Studio | settle (studio pattern) | Make player classes with powers | tools `registry.classes`, classes.json |
| Skin Studio | settle (studio pattern) | Recolor, repaint and sticker weapon and player models | tools `registry.skins`, skins.json |
| Weapons & items | settle | Weapon Studio's main tab | weapons.json `tab.weaponsItems` |
| base weapon | settle | The stock weapon a custom one is built on | weapons.json |
| class | settle | A player type with its own stats and powers | classes.json |
| power / ability | settle | A power is one effect; an ability is a key that fires up to 4 powers | classes.json `ab` |
| sticker / recolor | settle | Skin Studio's decals and color tools | skins.json |
| Mode balance / Bot people / Bot chat | glossary or settle | Tools on the Create page; Bot people and Bot chat may already be in your glossary | tools `registry` |

## Bots, voice and memory

| English | Mark | What it is | Where |
|---|---|---|---|
| AI Conversation | glossary (name) | Local AI model so bots answer what you type | bots `smartChat`, career `talk.aiHint` |
| Bot voices | settle | Bots speaking on the mic | bots `botVoices` |
| voice pack / pack lines / live lines | settle | Prerecorded lines / lines from the pack / lines spoken live by the voice model | bots, server.json `voice` |
| Talk vs type | settle | How much bots say on the mic instead of typing | bots `talk` |
| Mic spammers | settle | Bots that play music or sound clips on the mic | bots `micspam`, looks.json |
| Men and women | settle | The share of women among bots / Career players | bots `women`, `career.people` |
| Memory / Bots remember you | settle | What bots remember about players, and the switch for it | botmemory.json, bots `openingMemory` |
| Bot friends | settle | Bots you keep and bring to games, tryouts, as ringers | botfriends.json |
| looks (Photo, Model, Voice) | settle | A person's picture, player model and voice | looks.json |
| AI & voice (server tab) | settle | A server's tab for AI Conversation and voices | server.json, botmemory |

## Overlay, sharing, devices

| English | Mark | What it is | Where |
|---|---|---|---|
| Overlay / overlay key | settle | Loner-Strike's window over the game, and the key that opens it | settings `overlay`, career `overlay2` |
| In-game menu | settle | The numbered menu drawn in the game for true fullscreen | `overlay2.menu` |
| Phone page / Use on your phone | glossary or settle | Controlling the app from a phone | settings `phone`, `overlay2.phone` |
| borderless window | settle | Game window without a frame, so the overlay can sit on top | `overlay2.borderless` |
| Share / share card | settle | A picture card of a result to post | share.json, `careerShare` |
| Steam Deck controls | keep "Steam Deck" | The Deck's control layout | deck.json |
