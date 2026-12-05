# Hebrew (he) glossary

AMX Mod X code: `he`. Right to left. Readers: Israeli CS 1.6 players (the LAN and gaming-café
generation, private-server hosts). Started 2026-12-05 (batch 3 prep); the first translator
settles open terms.

## Notes for translators

- **Register: everyday modern Hebrew**, short and friendly, the way Israeli apps and games talk.
  Gamers' loanwords where players use them (בוט, הדשוט, ריספאון).
- **Gender in UI**: second-person verbs are gendered (בחר / בחרי). Do as Israeli software does:
  - buttons, tabs, menu items as nouns or infinitives: שמירה, ביטול, מחיקה, הפעלה מחדש,
    הצטרפות (or לשמור, לבטל, consistently: pick nouns and keep them);
  - instructions with "אפשר" / "יש" + infinitive or the infinitive alone: "אפשר לבחור מפה",
    "יש לבחור מפה", "לנסות שוב";
  - results impersonal: "נשמר.", "לא ניתן להתחבר למשחק."
  No slash forms (בחר/י) and no masculine-only imperatives in the UI.
- Busy labels: שומר… reads as masculine; use nouns: שמירה…, טעינה…
- **Typography**: no niqqud. Apostrophe for loan sounds as Israelis type it (צ'יטר, ג'וין); the
  real geresh ׳ is fine too, pick one. Quotes "…"; for acronyms gershayim (״) if any. Maqaf or
  a plain hyphen. Latin digits.
- **Plurals**: one/two/other. "two" is usually the same as other ("2 בוטים"), except words with
  a dual form (שעתיים, יומיים, פעמיים); write `_two` anyway.
- Grammatical gender of things: מפה (f), שרת (m), בוט (m), הגדרה (f), סיבוב (m). Numbers agree
  in gender when spelled out ("שתי מפות", "שני שרתים").
- **Right to left**: arrows in text point the other way (← for "next", "more"); keep
  `{{placeholders}}` where the sentence needs them; bidi keeps a Latin name or number inside
  Hebrew text in order. Don't insert direction marks (RLM/LRM) by hand.
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names, CT/T, AWP.
- **In game**: the game draws Hebrew backwards (notes/I18N-SCRIPTS.md), so Hebrew players get the
  game in English. `loner_he.txt` holds only the keys the app reads (`GMS_*` and the
  mode/add-on/preset texts). No bot chat lines.

## CS gameplay

| English | עברית | Notes |
|---|---|---|
| round | סיבוב | |
| match | משחק / מאץ' | |
| map | מפה | |
| mode / game mode | מוד / מצב משחק | |
| bot | בוט | |
| difficulty | רמת קושי | Easy קל, Normal רגיל, Hard קשה, Expert מומחה |
| Terrorists / T | טרוריסטים / T | |
| Counter-Terrorists / CT | לוחמי אנטי-טרור / CT | |
| team / side | קבוצה / צד | |
| bomb / C4 | פצצה / C4 | |
| plant / defuse | הטמנת פצצה / נטרול | players: לשתול |
| bomb site | אתר פצצה / אתר A | |
| hostage | בן ערובה | |
| kill / death | הריגה (קיל) / מוות | K/D kept |
| headshot | הדשוט / ראש | |
| spawn / respawn | הופעה / ריספאון | |
| buy / buy menu | קנייה / תפריט קנייה | |
| money | כסף | |
| freeze time | זמן הקפאה | |
| friendly fire | אש ידידותית | |
| knife | סכין | knife round סיבוב סכינים |
| AWP / Deagle | AWP / דיגל | |
| HE / flashbang / smoke | רימון / פלאש / עשן | |
| Kevlar | שכפ"ץ / שריון | |
| bunnyhop / camp / rush | באני הופ / לקמפר / ראש | |
| eco / clutch | אקו / קלאץ' | |
| spray (logo) | ספריי | |
| warmup / overtime | חימום / הארכה | |
| scoreboard | טבלת תוצאות | |
| spectate | צפייה | |
| ping / AFK | פינג / AFK | |
| cheater | צ'יטר | |
| rock the vote | הצבעה על מפה (rtv) | |
| demo | דמו | |

## The app

| English | עברית | Notes |
|---|---|---|
| Play | משחק | |
| Settings | הגדרות | |
| server / dedicated server | שרת / שרת ייעודי | |
| host | אירוח | |
| setup | התקנה | Repair תיקון |
| preset | הגדרה שמורה / פריסט | |
| add-on / plugin / mod | תוסף / פלאגין / מוד | |
| Tools / map editor | כלים / עורך מפות | |
| Game Mode Studio | סטודיו מצבי משחק | |
| Community | קהילה | |
| kick / ban / mute | הרחקה (קיק) / חסימה (באן) / השתקה | |
| update / backup / restore | עדכון / גיבוי / שחזור | |
| AI Conversation | שיחת AI | feature name (feature-names.md) |
