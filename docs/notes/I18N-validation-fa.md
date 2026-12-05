# fa validation: what was applied

Inputs: two independent reviews of every translated Persian row (A: 227 findings, B: 154),
covering the app, the Studio node catalog and the app-read keys of loner_fa.txt. About 60 keys
were named by both. Where they were, the better wording won, and some pairs were merged.

- **Applied: A 213, B 138** (as proposed, the better of A/B, merged, or with small wording
  changes so they fit the sweeps below).
- **Rejected as written: A 14, B 16** (below). Each of those keys still got a fix unless the row
  says "kept".
- Two A findings were code, not text: `LIST_SEPARATORS` now splits at «،» and «؛» (fixed
  before this pass), so Studio choices and prefab tags typed with a Persian comma work.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A nav strip.paused | «مکث» | Reads as a pause button, not a state | B's «موقتاً متوقف» |
| B play field.retry | «دوباره امتحان کن» | A sentence on a short button | A's «تلاش دوباره» |
| A maps teach.relearnNote | «…یادگیری قبلی جایش را به این می‌دهد» | Clumsy | B's «یادگیری جدید جای قبلی را می‌گیرد» |
| A misc modeSettings.infoServer / infoGame | «…از نقشه یا راند بعد از آن‌ها» kept | Keeps the "after them" misreading | B's «از نقشه یا راند بعدی» |
| B game GMS_BR_ZONE_START | «شروع منطقه بعد از» | The zone starts closing | A's «شروع بسته شدن منطقه بعد از» |
| B game GM_PRESET_NAME_SURF | «سشن Surf» | Loanword few players use | A's «یک دست Surf» |
| B game GM_MODE_DESC_GUNGAME_TEAM | «هر تیم یک مرحلهٔ مشترک دارد» | GG/War3/SuperHero lines say «لول» | «تیم‌ها لول مشترک دارند»; GMS_GG_KNIFE_PRO and the mods catalog line also «لول» |
| A/B studio/nodes proj~spawn hit_player / hit_ent | «بازیکنی که خورد»; «بازیکنِ خورده‌شده» | A reads "the player who ate"; B "the eaten player" | «بازیکنی که به آن خورد» / «انتیتی‌ای که به آن خورد» |
| B studio/nodes player~voice_override.title | «استثنای قوانین صدا» | Voice is «ویس‌چت» now | A's «استثنای ویس‌چت بازیکن» |
| A editor commands.keysCheatSheet, B the same | «راهنمای سریع کلیدها»; «خلاصهٔ کلیدها» | The menu bar already says «برگهٔ کلیدها» | «برگهٔ کلیدها» |
| B editor panels.isolate / shortcuts | «فقط همین»; «فقط نمایش انتخاب» | Two words for one command | «نمایش تکی» in both |
| A editor budgetPanel.* | «{{map}} تا برای این نقشه» | Longer, «تا» after a bare number | B's colon form «این نقشه: {{map}}» (4 keys) |
| A server archive.couldntRunTheUnpacker | «برنامهٔ باز کردن فایل‌های فشرده» | Fine, B shorter | B's «ابزار باز کردن فایل فشرده» |
| A server playvoice.didntStart / stopped | «ویس» | This is the bot voice-command feature, not voice chat | B's «دستورهای صوتی» (swept over all voice.* / playvoice.*) |
| B server setup.core.keptChangesVersionsBeside | «فایل نسخهٔ جدید» | It is this version of the app, not a newer one | A's «فایل این نسخه از برنامه» (and yourChangesToWereReplaced) |
| A servers copyMods.alreadyHasEverythingHas | «همهٔ مادهای {{source}}» | Narrows "everything" | B's «همه‌چیزِ {{source}}» |
| A servers security.user.label | «اجرا بدون root» | Ambiguous | B's «اجرا با کاربری غیر از root» |
| A people goodTalkLikeBot | «حرف زدنشان هم به همین می‌خورد» | Looser | B's «حرف زدنشان هم همین را نشان می‌دهد» |
| B friends tailscale.openAppWindows | «از کنار ساعت ویندوز» | A says what is there | A's «از آیکون‌های کنار ساعت ویندوز (system tray)» |
| B serverExtras kickers.thenKickAfter | «سپس کیک بعد از» | Still two "after" words in a row with the value | A's «و کیک بعد از» |
| B sounds packs.about.36543 / 21823 | «خط‌های رادیویی» | «خط» is a calque of "line" | A's «صدا(های) رادیویی» |
| B bots serverChat.linuxStopped | «هر وقت سرور روشن باشد…» | A shorter, same as misc voice.onRemote | A's «همراه سرور اجرا می‌شود» |
| B community aboutMap | «جذابش می‌کند» | Same fix | A's «آن را جذاب می‌کند» |
| A navfix text2 | arrow from code | The arrow is built in code; between two numbers in RTL it already points from the first to the second | kept |

Smaller changes to accepted findings: the medkit help and bandage/drink amounts lost their "+"
signs («15 جان بیشتر»); the status-icon cross is «علامت جان (+)»; "Make Downed" is «بردن به حالت
افتاده»; zone_next says «منفی 1»; the WAD-texture help drops A's added "(آبی)".

## Patterns swept across all of fa (app, nodes.json, loner_fa.txt)

- **Crouch = «نشستن»** everywhere: nav fixer, waypoint hints, Studio buttons, move state and
  jump rules (25 strings). The reroute "bend in a wire" «خم» stays.
- **Terms**: cooldown «کول‌داون», knockback «ناک‌بک» (also the push node help), opacity «کدری»,
  unlimited «نامحدود» (the Infinite Ammo node too), unban «برداشتن بن», Map doctor «عیب‌یاب
  نقشه», Peaceful bots «بات‌های بی‌آزار», «چرخه و امکانات بیشتر», «تنظیمات > پشتیبان‌گیری و
  بازیابی», start options «گزینه‌های شروع», «به‌روزرسانی» for update, LAN party «گیم‌نت»,
  Community «کامیونیتی», callouts «کال‌اوت‌ها», aim «ایم».
- **Transform**: the Studio struct and its nodes are «ترنسفورم»; the map editor's
  Transform tool keeps «تبدیل».
- **Overview → «رادار»** (about 35 strings in overview, doctor, server, community, tools); the
  game's own «حالت overview» / «کلید overview» stay.
- **Voice**: bot voice commands «دستورهای صوتی» (server voice.* / playvoice.*), voice chat
  «ویس‌چت» (Voice Rules, Voice Override), push to talk «فشار برای صحبت».
- **Calques**: «توسط» passives (Made by, Added by you, Shared by, invited by, port used by,
  creatures picked/placed by), «منتظر» for waiting updates, «در هر حال» → «با این حال»,
  «پخته», «غرق کردن» for flood (4 nodes), «گوش دادن» for a listening port (4), «رد شدن» for
  passing checks, «نگاه کن به» → «… را ببین», «در شروع N» for defaults → «پیش‌فرض N» (7 nodes
  and match settings.note), «راست‌کشیدن» / «پن» → «کشیدن با کلیک راست» / «جابه‌جا کردن نما»
  (about 20), Look «دیدن» → «نگاه به» / «بردن دوربین روی».
- **RTL display**: leading-dot extensions after Persian text (about 75 strings): «فایل zip» where
  «فایل» names it, else one LRM right before the dot ((‎.sma), ‎.pub, ‎.map). Minus signs before
  numbers (about 90, mostly the Studio "A number from -X to Y" help) → «منفی X»; "+50 %" perks →
  «50 % … بیشتر»; signed axes → «(محور Z مثبت)»; "+30 days" → «30 روز بیشتر». The target →
  targetname arrow between Latin words is back to →.
- **Suffixes glued to Latin**: WADها → «فایل‌های WAD», Struct/Enum/Map/NPC headers singular,
  SteamID, NPCای, func_walls, MP3s, IP addresses, nav files, rates, trains (about 40). Left as
  they are: CTها / VIPها, and mapper/plugin jargon lists (targetها، nativeها، cvarها).
- **In-game sample text** back to English: "Friday night frags" (3 placeholders), the supporter
  join message, and the swear-filter example.
- misc botCommands.note: dropped the added sentence about bots only understanding English.
