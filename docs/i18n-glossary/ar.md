# Arabic (ar) glossary

AMX Mod X code: `ar`. Right to left. Readers: Arab CS 1.6 players across the Gulf, Levant,
Egypt and the Maghreb (internet-café generation, private-server hosts). One Arabic for all of
them: Modern Standard Arabic, kept simple. Started 2026-12-05 (batch 3 prep); the first
translator settles open terms.

## Notes for translators

- **Register: simple Modern Standard Arabic (فصحى مبسطة)**, friendly and short, as Arabic
  versions of games and apps write it. No dialect (عامية) in UI text; gamers' loanwords where
  players use them (بوت, هيدشوت, راش).
- **Gender without singling anyone out**: imperatives are gendered (اختر / اختاري). Prefer
  - verbal nouns for buttons, tabs and menu items: حفظ, إلغاء, حذف, إعادة التشغيل, انضمام;
  - "يمكنك …" for suggestions (the unvoweled ـك reads for anyone): "يمكنك اختيار خريطة";
  - passive or impersonal results: "تم الحفظ.", "تعذّر الاتصال باللعبة."
  Use the masculine imperative only where nothing else fits.
- Busy labels: جارٍ الحفظ…, جارٍ التحميل…
- **Digits: 0-9** (Western Arabic digits), like the rest of the app (counts, ports, addresses,
  formatted dates); don't type ٠١٢ in strings (the language check flags them).
- **Punctuation**: Arabic comma ، semicolon ؛ question mark ؟; quotes « » or ""; full stop ".".
  No tashkeel except where a word would be misread (جارٍ is fine).
- **Plurals**: six forms; write all of them, naturally: zero "لا توجد خرائط", one "خريطة واحدة",
  two "خريطتان", few (3-10) "{{count}} خرائط", many (11-99) "{{count}} خريطة", other (100, 101,
  102...) "{{count}} خريطة". In game the same: `_ZERO _ONE _TWO _FEW _MANY _OTHER`.
- **Right to left**: arrows in text point the other way (← for "next", "more"); keep
  `{{placeholders}}` where the sentence needs them; bidi keeps a Latin name or number inside
  Arabic text in order. Don't insert direction marks (RLM/LRM) by hand.
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names, CT/T, AWP.
- **In game**: the game draws Arabic backwards and unjoined (notes/I18N-SCRIPTS.md), so Arabic
  players get the game in English. `loner_ar.txt` holds only the keys the app reads (`GMS_*` and
  the mode/add-on/preset texts). No bot chat lines.

## CS gameplay

| English | العربية | Notes |
|---|---|---|
| round | جولة | |
| match | مباراة | |
| map | خريطة | players say ماب; the app writes خريطة |
| mode / game mode | وضع / وضع اللعب | |
| bot | بوت (بوتات) | |
| difficulty | الصعوبة | Easy سهل, Normal عادي, Hard صعب, Expert خبير |
| Terrorists / T | الإرهابيون / T | |
| Counter-Terrorists / CT | مكافحة الإرهاب / CT | |
| team / side | فريق / جهة | |
| bomb / C4 | القنبلة / C4 | |
| plant / defuse | زرع القنبلة / تفكيك القنبلة | |
| bomb site | موقع القنبلة / الموقع A | |
| hostage | رهينة | |
| kill / death | قتل (كيل) / موت | K/D kept |
| headshot | هيدشوت / طلقة في الرأس | |
| spawn / respawn | الظهور / الظهور مجددًا | spawn protection حماية الظهور |
| buy / buy menu | شراء / قائمة الشراء | |
| money | المال | |
| freeze time | وقت التجميد | |
| friendly fire | النيران الصديقة | |
| knife | سكين | knife round جولة السكاكين |
| AWP / Deagle | AWP / ديزرت إيغل (ديغل) | |
| HE / flashbang / smoke | قنبلة يدوية / فلاش / دخان | |
| Kevlar | درع | |
| bunnyhop / camp / rush | باني هوب / تخييم (كامب) / راش | |
| eco / clutch | إيكو / كلتش | |
| spray (logo) | رسم (سبراي) | |
| warmup / overtime | إحماء / وقت إضافي | |
| scoreboard | لوحة النتائج | |
| spectate | مشاهدة | |
| ping / AFK | البينغ / AFK | |
| cheater | غشاش / هاكر | |
| rock the vote | التصويت على الخريطة (rtv) | |
| demo | تسجيل (ديمو) | |

## The app

| English | العربية | Notes |
|---|---|---|
| Play | اللعب | |
| Settings | الإعدادات | |
| server / dedicated server | خادم / خادم مخصص | players also say سيرفر |
| host | استضافة | |
| setup | التثبيت والإعداد | Repair إصلاح |
| preset | إعداد مسبق | |
| add-on / plugin / mod | إضافة / بلجن / مود | add-on (our extras) إضافة; AMX Mod X plugin بلجن or إضافة برمجية: settle with the first namespace (check) |
| Tools / map editor | الأدوات / محرر الخرائط | |
| Game Mode Studio | استوديو أوضاع اللعب | |
| Community | المجتمع | |
| kick / ban / mute | طرد / حظر / كتم | |
| update / backup / restore | تحديث / نسخة احتياطية / استعادة | |
| AI Conversation | محادثة الذكاء الاصطناعي | feature name (feature-names.md) |
