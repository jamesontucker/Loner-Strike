# uz validation: what was applied

Inputs: two independent reviews of all Uzbek text (app, Studio node catalog, game file).
A: 165 finding blocks (54 in studio/studio-nodes, 19 in game, 4 glossary), B: 250 (44 in
studio/studio-nodes, 20 in game, plus one PATTERN block for split case endings). Many blocks name
groups of keys. Where both named a key, the better wording won, and some pairs were merged.

- **Applied: 412** (A 163, B 249). These went in as proposed, as the better of A and B, merged, or
  with small wording changes so they fit the sweeps below.
- **Rejected: 3** (below). Every key still got a fix unless the row says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A studio/nodes struct~make.title (and Make Vector/Array/Color/Transform) | «Struktura yaratish» | Make = yasash was settled (every Make node and the inspector already say yasash; yaratish is Spawn/Create) | Kept «… yasash»; nodeName.make and drop.what.struct aligned to «Yasash» |
| A game GM_NOTE_BACK_TO | "Yana: %s" | "Yana Classic" reads as "Classic again"; the passive colon form is the glossary busy/notice form | Kept "Qaytildi: %s" |
| B game LST_WAVE_A_BOSS_IS, LST_BROUGHT_THE_BOSS_DOWN | "bos" | "bos-" is the verb stem "press"; players write boss, and nodes already say Boss | The other way: every "Bos" in creatures/tools became "Boss" |

## Picks between A and B (and small changes)

- AI: both raised SI vs AI; gamers read "AI", so every SI became AI («AI bilan suhbat», «AI va ovoz»,
  "AI agentlari"). B's grammar (izofa "agentlari") kept with AI.
- Test run: A's "sinov o‘yini" (toolbar stays «Sinov») over B's bare "Sinov".
- callouts from/to: B's «Pastki chegara» / «Yuqori chegara» (they label a height range, not floors).
- setup games.steam: B's «Steam nusxasi» (A: «Qaysi Steam»). spray niceTry: neither "Yaxshi urinish"
  nor "Nays tray"; it stays "Nice try" as players say it.
- bots smartChat.use: B's «…»dan glued the ending to »; now «AI bilan suhbat» funksiyasidan foydalanish.
- webStatus setAPublicAddressFor: «Ommaviy manzil» maydonini (B glued «…»ni).
- GC_REPORT_ADMIN: A's "%s ^3%s^1 ustidan shikoyat qildi: %s". PB_VOTE_KEEP_PLAYING: B's "%s kartasida
  davom etish" (it is always the map). BC_KICKVOTE_*: B's "%s o‘yinchisini…".
- rules gm_bf_weapons: B's "optikaga kirib-chiqish" with A's "zum".
- people archetypes: A's «Maqsad uchun o‘ynaydigan», «Klubdan chiqmaydigan»; showOffBragsAbout: B's
  "katta qilib gapirmaydi"; goofy = "bema’ni" (A's "tentakcha" is not a word).
- Set Glow: A's «Glow berish»; Upstream/downstream: A's "Undan oldin/keyin ulangan".
- sharing describe.setFor: B's "{{cvar}} qiymatini"; noLongerHasAccess*: "{{helper}} endi kira olmaydi".
- community risk.* / modeMoreOwnGame / trust.settingsRisky.note: A's "faqat o‘z o‘yini bilan
  cheklanmaydi" in all four.

## Patterns swept across all of uz (app, nodes.json, loner_uz.txt)

- **Split and glued case endings**: about 600 strings in all (≈95 studio/nodes, ≈250 server-side
  namespaces, ≈170 other app namespaces, ≈60 game lines). Helper nouns (faylini, mashinasidagi,
  serveriga, o‘yinida, kartasida, jildiga, tugmasini, bo‘limida, panelida, variantini, tugunini),
  colon forms ("O‘qib bo‘lmadi: {{key}}", "Ulanmoqda: {{host}}…"), ’ on Latin names (SteamID’ni,
  VIP’lar, CT’lar, playit.gg’ga, CS 1.6’da), "{{n}} soniyadan keyin", placeholder ranges as
  "{{min}}–{{max}}", progress "{{pct}}% (jami {{size}})", in-game "USE tugmasini bosib turing".
  Plain digit ranges and "N MB dan" after a literal number were left.
- **Quotes**: “…” to «…» in about 110 strings (68 studio, editor, spray, creatures, misc, toolsCommon).
- **Terms**: SI → AI (≈30); Fun & effects → «Ko‘ngilochar effektlar»; LAN party → LAN pati; o‘lik →
  o‘lgan; Kartani/Raundni qayta boshlash → restart qilish; Hide and Seek → Berkinmachoq; Bos → Boss;
  Rotation & extras → «Rotatsiya va boshqalar»; Fast downloads → «Tezkor yuklab olish»; All servers
  → «Barcha serverlar»; ochiq → ommaviy (public address); up to date → "eng so‘nggi versiyada" /
  «Dolzarb»; overview picture → radar; Duplicate → Dublikat qilish; welcome page/screen → «Xush
  kelibsiz sahifasi/ekrani»; tour → qo‘llanma; Player Spawned → «O‘yinchi spawn bo‘ldi» (146
  strings); At entity → «Entity joyida» (40); Timeline key → kalit kadr; Make → yasash.
- **Shared Studio labels split per sense**: sound Volume → «Ovoz balandligi», collection map pins →
  «Lug‘at», array item → «Element», rotation pitch → «Pitch», keyboard key → «Tugma», Pick Entity
  None → «Hech narsa», Aim Point Hit → «Tegdimi».
- Polite "siz" kept everywhere (Barney's lines moved from sen to siz; "boshlaymizmi" → "boshlaysizmi").
