# Hebrew (he) glossary

AMX Mod X code: `he`. Right to left. Readers: Israeli CS 1.6 players (the LAN and gaming-café
generation, private-server hosts). Israeli gamers keep a lot of English in Hebrew letters (בוט,
ריספאון, הדשוט, קמפר, ראש, קיק, באן, אדמין, קונפיג, קרוסהייר) next to plain Hebrew words (מפה,
קבוצה, בן ערובה, רימון, הגדרות). Write what they read in Israeli software and on Israeli gaming
forums, not a dictionary. Started 2026-12-05 (batch 3); terms settled by the first translator.

## Notes for translators

- **Register: everyday modern Hebrew**, short and friendly, the way Israeli apps and games talk.
  Not formal/legal Hebrew (הנך, אנא, הינו, במידה ו־); "אם" not "במידה ו".
  Gamers' loanwords where players use them (בוט, הדשוט, ריספאון).
- **Gender in UI**: second-person verbs, present tense and adjectives are gendered (בחר / בחרי,
  מוכן / מוכנה). Do as Israeli software does:
  - buttons, tabs, menu items: nouns (verbal nouns): שמירה, ביטול, מחיקה, סגירה, הפעלה מחדש,
    הצטרפות, התקנה, הוספה, עריכה. Short verb-like ones as infinitives only where a noun is
    clumsy (לנסות שוב);
  - instructions in sentences: the infinitive, alone or with "אפשר" / "יש" / "צריך": "אפשר
    לבחור מפה", "יש לבחור מפה קודם.", "כדי להתחיל, ללחוץ על "שמירה"." Plural imperative
    (בחרו, לחצו, נסו שוב) only in a casual tip where the infinitive reads stiff; never singular
    imperatives, never slash forms (בחר/י);
  - "you/your" in the singular forms that are written the same for both genders: לך, שלך,
    אותך, איתך, past tense (שמרת, בחרת, הוספת). Avoid present tense and adjectives about the
    user ("אתה מוכן", "את מחובר"): use impersonal or noun forms ("הכול מוכן", "מחובר: {{name}}",
    "יש חיבור");
  - results impersonal: "נשמר.", "לא ניתן להתחבר למשחק.", "ההגדרות נשמרו."
- **Other players**: a named player ({{name}}, %s) never gets a gendered verb or adjective:
  colon or noun forms ("הצטרף/ה" no; "הצטרפות: {{name}}", "{{name}} במשחק", "{{name}} יצא/ה"
  no → "יציאה: {{name}}"). Generic "a player / players" is the generic masculine שחקן /
  שחקנים, as Hebrew software writes it. Bots are בוט (m), a thing: masculine is fine ("הבוט
  הצטרף").
- **Busy labels**: שומר… reads as masculine; use nouns: שמירה…, טעינה…, התקנה…, התחברות…,
  קריאה…, שליחה…, הורדה…. Working… = רגע… / בעבודה… (prefer "בביצוע…"). Done. = בוצע. / הסתיים.
  OK = אישור.
- **Errors**: "לא ניתן X" / "X נכשל(ה)" with the reason at the end: "לא ניתן לשמור
  ({{reason}}).", "השמירה נכשלה ({{reason}}).", "אין גישה לאפליקציה." Couldn't reach X = "אין
  חיבור ל־X" / "X לא זמין". Lost track of X = "המעקב אחרי X אבד" (המעקב אחרי ההורדה אבד), never
  "איבדנו את X".
- **Typography**: no niqqud. Apostrophe for loan sounds as Israelis type it (צ'יטר, צ'אט,
  מאץ', קלאץ') — the plain ' , not ׳. Quotes "…" (plain double quotes, as Israeli software). For
  acronyms: plain " too (שכפ"ץ, צה"ל). Prefix before a Latin word or number with a maqaf ־ or a
  plain hyphen: ל־Steam, ב־de_dust2, ב־5 דקות; pick ־ (U+05BE). Hyphen or en dash for ranges.
  Latin digits. "…" is one character.
- **UI names inside sentences** (pages, tabs, buttons, settings, options, pins, nodes): in "…",
  as translated: ללחוץ על "שמירה", ב"הגדרות", האפשרות "כלום". Menu paths: "הגדרות > עזרה"
  (`&gt;` in markup texts). ">" mirrors by itself in RTL, write it as in English order.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s): never glue a prefix (ב, ל, ה, ש,
  מ) or suffix onto a placeholder without a maqaf, never make words agree with them: put a noun
  in front ("המפה {{map}}", "במשחק {{game}}", "במצב {{mode}}") or use a colon form ("נמחק:
  {{name}}"). A prefix before a placeholder takes ־: "ל־{{name}}" is fine.
- **Numbers**: Latin digits; counts with plural keys follow the plural forms; a number with no
  plural key gets a unit abbreviation or a colon form ("בוטים: {{n}}", "{{n}} ש'"/"{{n}} שנ'").
  Units: KB, MB, GB, ms, FPS stay Latin. Time words written out: שניות, דקות, שעות, ימים;
  compact labels "s"/"m" next to a number may stay as English writes them.
- **Plurals**: one/two/other. Keep the number in every form where English has it. `_one`:
  noun + "אחד/אחת" reads best ("בוט אחד", "מפה אחת") and is used where the English one-form
  drops the number or the tool accepts it; otherwise "{{count}} בוט" style is acceptable as a
  counter. `_two` is usually the same as other ("{{count}} בוטים"); words with a dual form
  (שעתיים, יומיים, פעמיים, שבועיים) keep "{{count}} שעות" when the placeholder must stay.
- Grammatical gender of things: מפה (f), שרת (m), בוט (m), הגדרה (f), סיבוב (m), קבוצה (f),
  תוסף (m), פלאגין (m), מוד (m), קובץ (m), תיקייה (f). Spelled-out numbers agree ("שתי מפות",
  "שני שרתים").
- **Right to left**: arrows between Hebrew words point the other way (→ becomes ←, ← becomes →;
  "Next →" = "הבא ←"); an arrow between two Latin tokens stays as English writes it
  ("target → targetname"), and so do ids passed in from code (navfix text2). Keep
  `{{placeholders}}` where the sentence needs them; bidi keeps a Latin name or number inside
  Hebrew text in order. Direction marks only where they fix a real display problem: U+200E (LRM)
  before a Latin token that starts with punctuation right after Hebrew (‎.graph, ‎.wav).
- **Tools pages** (Tools, Studio, editor, nav fixer, Community, creatures, spray, doctor, health…)
  render each paragraph with `unicode-bidi: plaintext`: a line whose first letter is Latin, or
  that starts with a placeholder filled with a Latin name ({{file}}, {{name}}, {{map}}, {{mode}},
  {{texture}}, {{game}}…), turns into a left-to-right paragraph and scrambles the Hebrew. Start
  every such line with a Hebrew word: "הקובץ {{file}} נשמר", "נשמר: {{name}}", "קליק עם Shift",
  "גרירה של משתנה עם Alt", "מערכת Windows", "האתר GameBanana", "ה־A: מספר." (pin helps). Numeric
  placeholders ({{count}}, {{n}}) at the start are fine.
- **Loner-Strike is feminine** everywhere (like אפליקציה): Loner-Strike פתוחה, מגיעה, יכולה,
  צריכה, שינתה, עצמה, "ה־Loner-Strike של הבעלים ענתה", "Loner-Strike והמודים שלה".
- **Time abbreviations**: seconds שנ', minutes דק', hours שע', days י' (never ש', which reads as
  both). A day count with no plural key: "לפני {{n}} י'".
- **Third-party UI names** stay English in quotes where the site/app has no Hebrew UI: GameBanana
  category names ("Weapon skins › Map props"), Discord menus ("Edit Channel", "Integrations",
  "Webhooks"), ZeroTier ("Members"), Cloudflare ("Path").
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, ReHLDS, Metamod, GameBanana, Discord, Cloudflare, map names, cvars, console
  commands, file names, CT/T, AWP, M4, AK, HE.
- **Game and OS menus** keep the names the user sees: CS 1.6 has no Hebrew UI ("New Game",
  "Find Servers", "Options" stay English in quotes); Windows/macOS menus by their Hebrew names
  only when sure, else the English name in quotes.
- **In game**: the game draws Hebrew backwards (notes/I18N-SCRIPTS.md), so Hebrew players get the
  game in English. `loner_he.txt` holds only the keys the app reads (`GMS_*` and the
  mode/add-on/preset texts). No bot chat lines. CS radio/announcer lines, Half-Life soundtrack
  names and bot command examples (go b, rush a...) stay English.
- Length: Hebrew is usually shorter than English; keep tabs, sidebar items and buttons to one or
  two words.

## CS gameplay

| English | עברית | Notes |
|---|---|---|
| round | סיבוב | next round הסיבוב הבא; knife round סיבוב סכינים |
| match | משחק / מאץ' | "מאץ'" for a competitive 5v5 |
| map | מפה | map names never translated |
| mode / game mode | מצב / מצב משחק | mods are "מוד" (below), never mix them |
| bot / bots | בוט / בוטים | |
| difficulty | רמת קושי | Easy קל, Normal רגיל, Hard קשה, Expert מומחה |
| Terrorists / T | טרוריסטים / T | |
| Counter-Terrorists / CT | לוחמי אנטי-טרור / CT | CT in compact labels |
| team / side | קבוצה / צד | switch sides = החלפת צדדים |
| bomb / C4 | פצצה / C4 | the C4 only, never a grenade |
| plant / defuse | הטמנה / נטרול | planted = הפצצה הוטמנה, defused = נוטרלה |
| defuse kit | ערכת נטרול (קיט) | |
| bomb site | אתר פצצה / אתר A | |
| hostage / rescue | בן ערובה / חילוץ | hostages בני ערובה |
| frag / kill | פראג / הריגה (קיל) | stats: הריגות; K/D kept |
| death | מוות / מיתות | stats column מוות |
| headshot | הדשוט (HS) | |
| aim (noun) / to aim | איים / לכוון | "skill & aim" = סקיל ואיים; crosshair is כוונת |
| health / HP | חיים / HP | |
| armor / Kevlar / helmet | שריון / וסט / קסדה | |
| spawn / respawn | ספאון / ריספאון | spawn point נקודת ספאון; Revive (a downed teammate) = החייאה, never ריספאון |
| buy / buy menu / buy time | קנייה / תפריט קנייה / זמן קנייה | |
| money | כסף | |
| freeze time | זמן הקפאה | |
| friendly fire | אש ידידותית (FF) | |
| teammate | חבר קבוצה | |
| knife | סכין | |
| weapon(s) | נשק / כלי נשק | names as the game shows (AWP, דיגל in prose) |
| grenade / HE / flashbang / smoke | רימון / רימון HE / פלאש / עשן (סמוק) | |
| bullet / ammo | כדור / תחמושת | projectile (Studio) = קליע |
| primary / secondary | נשק ראשי / אקדח (משני) | |
| bunnyhop / bhop | באני הופ / bhop | |
| camp / camper / rush | לקמפר / קמפר / ראש | |
| eco / clutch / force buy | אקו / קלאץ' / פורס באי | |
| spray (logo) | ספריי | spraying bullets = ספריי / צרורות |
| warmup / overtime / half-time | חימום / הארכה / מחצית | |
| scoreboard | טבלת תוצאות | |
| spectate / spectator | צפייה / צופה | spectators צופים |
| ping / lag / AFK | פינג / לאג / AFK | |
| clan / clan tag | קלאן / תג קלאן | |
| scrim / mix / pub | סקרים / מיקס / שרת פאבליק | |
| cheater / hacker / cheat | צ'יטר / האקר / צ'יט | wallhack, aimbot, spinbot kept in Latin |
| God mode / noclip | גוד מוד / noclip | |
| rock the vote / rtv | הצבעה על מפה (rtv) | keep `rtv`, `/nominate` |
| nominate | הצעת מפה | |
| demo (.dem) | דמו | |
| kill feed | פיד הריגות | |
| radio commands | פקודות רדיו | radio lines stay English |
| callouts | קולאאוטים | the place names players call |
| personality | אישיות | |
| regular (keeps coming back) | קבוע | the regulars הקבועים |
| ready / not ready | מוכן / לא מוכן (of a player: "מוכנים: 3/5") | `/ready` kept |
| captain | קפטן | |
| draw | תיקו | |
| tilt | טילט | |

## The app

| English | עברית | Notes |
|---|---|---|
| app | אפליקציה | |
| game | משחק | |
| Play (page/button) | משחק (page) | the start-a-match button "התחלת משחק" / "לשחק" |
| server / dedicated server | שרת / שרת ייעודי | |
| host / hosting | אירוח / לארח | "a game you host" = משחק שמתארח אצלך |
| setup / set up | התקנה והגדרה / להגדיר | "Run full setup" = הרצת התקנה מלאה |
| install / reinstall | התקנה / התקנה מחדש | |
| Repair | תיקון | |
| Mods (page) | מודים | a mod = מוד |
| add-on / Add-ons | תוסף / תוספים | feature name |
| plugin | פלאגין / פלאגינים | AMXX plugin; "תוסף" is taken by add-ons |
| Rules (page) | חוקים | match settings |
| Fun & effects | כיף ואפקטים; sidebar "כיף" | |
| Settings | הגדרות | |
| preset / Presets | פריסט / פריסטים | feature name |
| admin / owner / moderator / VIP | אדמין / בעלים / מודרטור / VIP | |
| moderation | ניהול שחקנים | page name |
| kick / ban / mute / gag | קיק / באן / השתקה (מיוט) / חסימת צ'אט | verbs: להעיף (קיק), לתת באן, להשתיק |
| slay / slap | הריגה (slay) / סטירה (slap) | |
| map rotation | סבב מפות | |
| Tools | כלים | |
| editor / map editor | עורך / עורך מפות | |
| built in | מובנה | built-in maps מפות מובנות |
| docs | תיעוד | |
| bot −/+ buttons | הורדת בוט / הוספת בוט | |
| Game Mode Menu (in game) | תפריט המצבים (F3) | |
| nav / nav file | nav / קובץ nav | |
| learn (a map) | ללמוד | Re-learn = למידה מחדש |
| waypoint | וייפוינט | |
| build / compile | קומפילציה / לקמפל | "didn't build" = הקומפילציה נכשלה |
| Get more | עוד תוכן | page name |
| Skins & models | סקינים ומודלים | |
| player model | מודל שחקן | |
| sound pack | חבילת סאונד | |
| pack (maps) | חבילה | |
| favorite | מועדפים / מועדף | |
| hidden | מוסתר | |
| Community | קהילה | feature name; shared creations |
| backup / restore | גיבוי / שחזור | "Back up now" = גיבוי עכשיו |
| defaults | ברירות מחדל | "Restore defaults" = שחזור ברירות המחדל |
| phone / phone panel | טלפון / פאנל טלפון | |
| QR code | קוד QR | |
| token | טוקן | |
| port | פורט | |
| router | ראוטר | |
| firewall | חומת אש | |
| Find servers | חיפוש שרתים | |
| player slots | סלוטים | |
| upload / download | העלאה / הורדה | |
| update | עדכון | "Update now" = עדכון עכשיו |
| next map | המפה הבאה | |
| Stats | סטטיסטיקות | |
| Welcome page | מסך פתיחה | |
| Play with friends | משחק עם חברים | |
| Servers / Maps / Sounds | שרתים / מפות / סאונדים | |
| My library | הספרייה שלי | |
| AI agent | סוכן AI | |
| AI Conversation | שיחת AI | feature name (feature-names.md) |
| AI & voice (server tab) | AI וקול | |
| console | קונסולה | |
| cvar | cvar | |
| log | לוג | chat log לוג צ'אט |
| version | גרסה | |
| file / folder | קובץ / תיקייה | |
| link | קישור | |
| crash | קריסה | crashed = קרס |
| card (UI) | כרטיס | never "מפה" |

## UI verbs

| English | עברית |
|---|---|
| Save / Saving… / Saved | שמירה / שמירה… / נשמר |
| Cancel | ביטול |
| Close | סגירה |
| Back | חזרה |
| Next / Previous | הבא / הקודם |
| Try again | לנסות שוב |
| Delete / Remove | מחיקה / הסרה |
| Install / Reinstall / Uninstall | התקנה / התקנה מחדש / הסרת התקנה |
| Start / Stop | הפעלה / עצירה (start a match: התחלה) |
| Restart (server, app) / Restart (round) | הפעלה מחדש / התחלת הסיבוב מחדש |
| Open | פתיחה |
| Add | הוספה |
| Edit | עריכה |
| Copy / Copied | העתקה / הועתק |
| Paste / Cut / Duplicate | הדבקה / גזירה / שכפול |
| Undo / Redo | ביטול פעולה / ביצוע חוזר |
| Import / Export | ייבוא / ייצוא |
| Rename | שינוי שם |
| Search | חיפוש |
| Show / Hide | הצגה / הסתרה |
| Refresh / Reset | רענון / איפוס (toast "Reset." = "בוצע איפוס."; never "אופס", which reads as "Oops") |
| Apply | החלה |
| Switch (game) | מעבר ל־ |
| Got it | הבנתי |
| Learn more | מידע נוסף |
| Enable / Disable; On / Off | הפעלה / השבתה; פועל / כבוי |
| Couldn't … | לא ניתן … / … נכשל |

## Setting option labels (quoted in rules notes)

Fixed = קבוע, Fill server = מילוי השרת, Per human = לכל שחקן אנושי, Minimal = מינימלי, Radio =
רדיו, None = כלום, Remove = הסרה, Players vote = הצבעת שחקנים, Next on the list = הבא ברשימה,
Random from the list = אקראי מהרשימה, Toxic = טוקסי, Friendly = ידידותי, Plain = פשוט,
Closet / Mixed / Rage = בסתר / משולב / רייג', Mostly = בדרך כלל, Always = תמיד, Their own way =
בדרך שלהם, Spawn protection = הגנת ספאון, Bots answer you = הבוטים עונים לך, Welcome screen = מסך
פתיחה, Random (spawns) = אקראי.

## Bot styles

מקורי (Original), לובי מתחילים, שרת פאבליק, לובי מעורב, לאן פארטי, מאצ'מייקינג, ותיקים
(Old-timers), וטרנים (Veterans), בפוקוס (Locked in), אלי המשחק (Gods; not "אלים", which reads as "violent"), האקרים (Hackers). One
old-timer = ותיק.

## Servers, sharing and moderation

| English | עברית | Notes |
|---|---|---|
| Join (server button) | הצטרפות; busy "התחברות…" | |
| Who can join (tab) | מי יכול להצטרף | options: אותה רשת, כל מי שיש לו את הכתובת, רשום ב־Steam |
| join password | סיסמת כניסה | |
| console password (RCON) | סיסמת קונסולה (RCON) | |
| Overview / Health (tabs) | סקירה / תקינות | |
| overview (map picture, overviews/*.bmp) | overview (רדאר) | kept in Latin like nav: ה־overview, יש overview; the tool "Radar maker" = יוצר רדאר; the round radar = רדאר |
| Rotation & extras | סבב ותוספות | |
| Website, downloads & Discord | אתר, הורדות ו־Discord | |
| Spectators & demos | צופים ודמואים | |
| Shared control | שליטה משותפת | "What people changed" = מה שונה ועל ידי מי |
| People who can run it | מי שיכולים לנהל אותו | |
| helper | עוזר | |
| invite | הזמנה | |
| Fast downloads | הורדות מהירות | |
| Daily restart | הפעלה מחדש יומית | |
| machine (VPS) | מכונה (VPS) | "Linux server" = שרת Linux |
| provider (hosting) | ספק | |
| bot brain | מוח הבוטים | |
| Wipe and rebuild | מחיקה ובנייה מחדש | |
| tick rate | טיקרייט | |
| public address | כתובת ציבורית | |
| SSH key / private / public key | מפתח SSH / מפתח פרטי / מפתח ציבורי | passphrase = ביטוי סיסמה |
| fingerprint | טביעת אצבע | |
| service | שירות | |
| mirror | מראה (mirror) | |
| report (player) | דיווח / לדווח | `/report` kept |
| swear filter / star it out / don't send | סינון קללות / כוכביות / לא לשלוח | |
| ban for good | באן לצמיתות | |
| claim (a server) | לקחת בעלות | official server = שרת רשמי |
| supporter | תומך | supporter VIP = VIP תומך |
| VIP & donations | VIP ותרומות | |
| spawn gear | ציוד ספאון | |
| reserved slot | סלוט שמור | |
| abilities | יכולות | double jump קפיצה כפולה, grappling hook וו (hook) |
| vote kick / vote ban | קיק בהצבעה / באן בהצבעה | |
| timed chat messages | הודעות צ'אט מתוזמנות | prefix = קידומת |
| server browser | רשימת שרתים | |
| webhook / tunnel | webhook / מנהרה (tunnel) | Cloudflare UI names kept in English |
| revoke (access) | ביטול גישה | "ביטול פעולה" is Undo only |

## Backend messages and map editor

| English | עברית | Notes |
|---|---|---|
| hidden server | שרת מוסתר | bot training / test runs |
| simulation | סימולציה | |
| map knowledge | ידע מפה | |
| area (nav) / place name | אזור / שם מקום | |
| hints (bot) | רמזים | camp/sniper spot = נקודת קמפינג / נקודת צלפים, hold point = נקודת החזקה, avoid zone = אזור הימנעות, preferred route = מסלול מועדף |
| creature / creature type | יצור / סוג יצור | |
| kinds of people (people.ini) | טיפוסים | |
| graph (Studio) | גרף | |
| data table | טבלת נתונים | |
| brush, entity, texture, prefab, visgroup, WAD, classname | בראש, אנטיטי, טקסטורה, פריפאב, visgroup, WAD, classname | |
| face (brush) / vertex | פאה / קודקוד | |
| grid / snap | גריד / הצמדה | Snap to grid = הצמדה לגריד |
| hollow / carve / shear | ריקון (command) / חיתוך (carve) / הטיה (shear) | "חלול" only as the adjective |
| component (ls_ entities) | רכיב | |
| compiler | קומפיילר | |
| remix | רמיקס | |
| screenshot | צילום מסך | |
| catalog | קטלוג | |
| checksum | checksum | |
| CrossOver bottle | בקבוק CrossOver (bottle) | |
| picker (file) | בוחר | |

## Map editor UI

| English | עברית | Notes |
|---|---|---|
| pick / what's picked | בחירה / הבחירה | "קודם צריך לבחור משהו." |
| frame (camera) / Look / Look at | מיקוד | Frame selection = מיקוד בבחירה; the Look buttons in Checks, preview and nav fixer too |
| pane / view | תצוגה | Top / Front / Side = למעלה / חזית / צד |
| dock / float (panel) | עיגון / ציפה | |
| Outline (panel) | מבנה | |
| Inspect / Inspector | מאפיינים | the panel and tab; "בדיקה" clashes with Checks "בדיקות" |
| Content browser / drawer | דפדפן תוכן / מגירת תוכן | Mine = שלי |
| Budget (panel) | תקציב | Precache kept |
| Checks (panel) | בדיקות | Problem / Warning / Note = בעיה / אזהרה / הערה |
| compile / Playtest / Publish | קומפילציה / משחק בדיקה / פרסום | |
| leak / pointfile | דליפה (leak) / pointfile | |
| cordon | תיחום (cordon) | |
| key / value (entity) | מפתח / ערך | |
| set off (trigger) | הפעלה | Sets off / Set off by = מפעיל / מופעל על ידי |
| world brush / point entity / brush entity | בראש world / אנטיטי נקודה / אנטיטי בראש | |
| Transform | טרנספורמציה | |
| texture lock / scale lock | נעילת טקסטורה / נעילת קנה מידה | |
| tool names | בחירה, הזזה, סיבוב, קנה מידה, קודקודים, קופסה, חיתוך (Clip), אנטיטי, טקסטורה, מדידה, קווי עזר | |
| shapes | גליל, טריז, שפיץ, כדור, קשת, חרוט, טבעת | |
| group / ungroup / merge | קיבוץ / פירוק קבוצה / מיזוג | |
| across / down (texture) | אופקי / אנכי | shift הזזה, fit התאמה, justify יישור |
| orbit / pan / fly | הקפה / הזזה / טיסה | |
| render modes | עם טקסטורות, פשוט, קווי מתאר (wireframe), התנגשות | |

## Game Mode Studio and Tools

| English | עברית | Notes |
|---|---|---|
| node / pin | נוד / פין | נודים, פינים |
| wire | חוט | break the wire = ניתוק החוט; link = חיבור |
| flow | זרימה | flow pins = פיני זרימה |
| event / Custom Event / Event Graph | אירוע / אירוע מותאם / גרף אירועים | default name My Event = האירוע שלי |
| Function / Pure Function / Macro | פונקציה / פונקציה טהורה (Pure) / מאקרו | |
| variable / local variable | משתנה / משתנה מקומי | Promote to Variable = הפיכה למשתנה |
| struct, enum, array, map (collection) | Struct, Enum, מערך, Map | Map (collection) stays "Map", never מפה |
| snippet / reroute point / breakpoint | קטע / נקודת ניתוב / נקודת עצירה | |
| comment (box) / bookmark / minimap | הערה / סימנייה / מיני־מפה | |
| canvas | קנבס | |
| My mode (panel) / Your modes | המצב שלי / המצבים שלך | Details = פרטים |
| Make it mine | לקחת לעצמי | |
| Quick check / Full check | בדיקה מהירה / בדיקה מלאה | |
| Test run | הרצת ניסיון | automatic run on a hidden server, not Playtest |
| debugger / debugging | דיבאגר / דיבאג | |
| Timeline / track / key / tangent | ציר זמן / רצועה / מפתח / משיק | keyframe = קיפריים |
| map marker / map advice | סמן מפה / המלצת מפה | |
| Context Sensitive | לפי הקשר | |
| crosshair | כוונת (קרוסהייר) | |
| recording (Replay) | הקלטה | |
| History & restore / version | היסטוריה ושחזור / גרסה | |
| focus mode | מצב פוקוס; button "פוקוס" | |
| frame (sprite) | פריים | |
| layers / heat map / cover / wallbang | שכבות / מפת חום / מחסה / וולבנג | |
| units (game) | יחידות | |
| click (in key combos) | קליק | "B + קליק", "Shift+קליק" |

### Studio node titles (studio/nodes.json)

Node titles are translated, short; in running text a node, pin or choice is named in "…" as
translated ("אחר כך", "בכל פעם", "כן").

- **Events**: short past-tense sentence with the subject first: Round Started "הסיבוב התחיל",
  Round Ended "הסיבוב נגמר", Player Killed "שחקן נהרג", Player Spawned "שחקן עשה ספאון", Player
  Joined / Left "שחקן הצטרף / יצא", Player Hurt "שחקן נפגע", Bomb Planted / Defused / Exploded
  "הפצצה הוטמנה / נוטרלה / התפוצצה", Point Captured "נקודה נכבשה", Wave Started "גל התחיל",
  Creature Killed "יצור נהרג", Knocked Down "הופל", Got Up "קם", Bled Out "דימם למוות", Chat
  Command "פקודת צ'אט", Map Started "המפה התחילה", New Round "סיבוב חדש".
- **Actions**: verbal noun: Set X "הגדרת X" (הגדרת חיים, הגדרת משתנה), Give X "מתן X" (מתן נשק,
  מתן כסף), Spawn/Create/Make X "יצירת X", Remove X "הסרת X", Find X "חיפוש X", Strip Weapons
  "לקיחת הנשקים", Call Function "קריאה לפונקציה", Teleport "טלפורט", Respawn "ריספאון", Kill
  "הריגה", Freeze "הקפאה", End Round "סיום הסיבוב", Restart Round "התחלת הסיבוב מחדש", Change Map
  "החלפת מפה", Break X "פירוק X".
- **Getters**: noun phrase: Health Of "חיי השחקן", Team Of "קבוצת השחקן", Name Of "שם השחקן",
  Money Of "כסף השחקן", Get Variable "קריאת משתנה". World getters = the setting name (Gravity
  "כבידה", Round Time "זמן סיבוב", Friction "חיכוך", Max Speed "מהירות מרבית").
- **Questions** end with "?": Is Alive "חי?", Is Bot "בוט?", Is Valid "תקין?", Has Perk "יש
  פרק?".
- **Blueprint nodes**: Branch "הסתעפות", Compare "השוואה", And / Or "וגם / או", Not "לא (Not)",
  Math "מתמטיקה", Random Number "מספר אקראי", Delay "השהיה", Repeat "חזרה", Countdown "ספירה
  לאחור", For Each Player "לכל שחקן", For Loop / While Loop "לולאת For / לולאת While", Sequence
  "רצף", Do Once "פעם אחת", Gate "שער" (Door is "דלת"), Menu "תפריט".
- **Pin types**: Flow זרימה, Player שחקן, Entity אנטיטי, Team קבוצה, Number מספר, Yes/No כן/לא,
  Text טקסט, Vector וקטור, Timer טיימר, Enum, Struct, Anything כל דבר, Model מודל, Sprite
  ספרייט, Sound סאונד, Decal דקאל, Color צבע, NPC, Creature יצור, Projectile קליע, Trigger
  Volume אזור טריגר, Objective Marker סמן יעד, Component רכיב, Sound Loop לופ סאונד, Variable
  משתנה.
- **Pins**: Then "אחר כך" · True / False "כן" / "לא" · Each "בכל פעם" · Break "יציאה מהלולאה"
  · Index "אינדקס" · Done "סיום" · Found "נמצא" · None "כלום" · Result "תוצאה" · Value "ערך" ·
  Condition "תנאי" · Who "מי" · Item (array) "איבר" (not "פריט" of a game item) · Count "כמות" ·
  Kind / Type "סוג" · Attacker "תוקף" · Victim "קורבן" · Killer "רוצח" · Owner "בעלים" ·
  Velocity "וקטור מהירות" (Speed "מהירות") · Direction "כיוון" · Scale "קנה מידה" · Rotation
  "סיבוב (pitch, yaw, roll)".
- **Word-sense traps**: Round (math) "עיגול" vs CS round "סיבוב"; Rotation "סיבוב" only in 3D
  context (map rotation is "סבב"); Volume (sound) "עוצמת קול" vs trigger volume "אזור"; Pitch
  (sound) "גובה צליל" vs Pitch (angle) "pitch"; Dot "מכפלה סקלרית", Cross "מכפלה וקטורית";
  Clear (weather) "בהיר", Clear (empty) "ניקוי"; Key (data table) "מפתח"; Times (multiplier)
  "פי"/"מכפיל".
- **Stock help phrases**: "Runs this node." "מריץ את הנוד הזה." · "Goes on when it's done."
  "ממשיך כשזה מסתיים." · "Runs when the answer is yes/no." "רץ כשהתשובה כן/לא." · "Leave it
  empty to use the setting." "להשאיר ריק כדי להשתמש בהגדרה." · "A wire into the pin of the same
  name is used instead." "אם מחובר חוט לפין באותו שם, הוא קובע במקום." · "Needs a wire." "צריך
  חוט." · "Optional." "לא חובה." · "On or off." "פועל או כבוי." · "Pick one: a, b." "אחד מאלה:
  a, b."
- **Mode words**: capture point "נקודת כיבוש" · safe / shrinking / damage zone "אזור בטוח /
  אזור מתכווץ / אזור נזק" · loot "שלל (לוט)" · crate "ארגז" · supply drop "הצנחת אספקה" ·
  extraction "חילוץ (extraction)" · barricade "מחסום" · knocked down "מופל" · revive "החייאה" ·
  squad "סקוואד" · pickup "פריט לאיסוף" · perk "פרק" · shop "חנות" · turret "צריח" · wave "גל" ·
  tier "דרגה" · role "תפקיד" · mystery box "קופסת הפתעה".

## Community, creatures, spray, people

| English | עברית | Notes |
|---|---|---|
| creation (Community) | יצירה / יצירות | |
| credits | קרדיטים | |
| publish / unlist / list again | פרסום / הסרה מהרשימה / החזרה לרשימה | |
| package | חבילה | |
| Try it / Get / Get everything | לנסות / הורדה / להוריד הכול | |
| maker / by X | יוצר / "מאת: X" | |
| ported | הוסב (port) | |
| type (creature) / template | סוג / תבנית | |
| wave / weight / lineup | גל / משקל / הרכב גלים | |
| behaviors | ציד, שמירה, סיור, שוטטות, עמידה במקום, התחמקות | |
| creature names | headcrab, garg, gonarch, vortigaunt kept Latin; templates זומבי, רץ, ענק, יורק, מתנקש, חייל, צריח | |
| design / layer / sticker | עיצוב / שכבה / מדבקה | |
| kind of people / trait | טיפוס / תכונה | |
| play styles | ראשר, מסייר, אורב, זהיר, קמפר, סכינאי, נינג'ה, זורק רימונים, ממוקד מטרה | |

## Feature names

Follows docs/i18n-glossary/feature-names.md, everywhere: sidebar, Tools, page titles,
sentences, Studio nodes, server.json and loner_he.txt.

| English | עברית |
|---|---|
| Game Mode Studio / Studio | סטודיו מצבי משחק / סטודיו |
| Creature Studio / Plugin Studio | סטודיו יצורים / סטודיו פלאגינים |
| Game Mode Menu | תפריט המצבים |
| Tools | כלים |
| Map viewer / Radar maker / Spray maker / Nav fixer | מציג מפות / יוצר רדאר / יוצר ספריי / מתקן nav |
| Callouts | קולאאוטים |
| Crosshair & config | כוונת וקונפיג |
| Replay | ריפליי |
| Demo / Demos | דמו / דמואים |
| Timeline / Custom Event | ציר זמן / אירוע מותאם |
| Community / Add-ons / Presets / Badges | קהילה / תוספים / פריסטים / תגים |
| Kit | ערכה (ערכת נטרול, ערכת מצב) |
| Effects, Rotation, Overview, Mods, Skins | אפקטים, סבב, סקירה, מודים, סקינים |

Written in Hebrew letters as Israeli players say them (no Latin): קולאאוטים, קונפיג, ריפליי,
דמו.

Mode names: kept Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale,
Scoutz & Knivez. Translated: קלאסי, כולם נגד כולם (Free for all), מאץ' (5v5), זירת סכינים
(Knife Arena), אקדחים בלבד (Pistols Only), דיגל בלבד, AWP בלבד, מלחמת רימונים, כיף (Fun),
מרוצים (Racing), עמידה אחרונה (Last Stand), מחבואים (Hide and Seek), זוגות (Duos), סקוואדים
(Squads), (קבוצות) / (סולו) for (Teams) / (Solo).

## More settled terms (from the full translation)

- Stock help phrases = as glossary; "Pick one: a, b." = "אחד מאלה: a, b."; "and N more" = "ועוד N"; "A number from X to Y." = "מספר בין X ל־Y."
- "X: a player/an entity (a thing in the map)/a position or direction (X, Y, Z)" = "X: שחקן / אנטיטי (משהו במפה) / מיקום או כיוון (X, Y, Z)"
- "X prints what it gives to the server console." = 'הנוד "X" מדפיס לקונסולת השרת את מה שהוא מוציא.'
- "When a round starts / a player spawns, X runs." = 'כשסיבוב מתחיל / כששחקן עושה ספאון, הנוד "X" רץ.'
- handle (entity handle) = הפניה (an Objective Marker handle = מסוג "סמן יעד")
- Casting = המרה (Cast); As Player / As Creature = כשחקן / כיצור
- Holds (array type setting) = מכיל; "the type set in Holds" = 'מהסוג שנבחר ב"מכיל"'
- For Each (array) = לכל איבר; Arrays > For Each = "מערכים > לכל איבר"
- Item (array) = איבר; Item (game item, loot, shop) = פריט
- Map (collection) nodes = Map Add הוספה ל־Map, Map Find חיפוש ב־Map, Map Keys מפתחות Map...
- Switch on Number / Text / Enum = סוויץ' לפי מספר / טקסט / Enum
- Then 0 / Out 0 (Sequence / Multi Gate pins) = אחר כך 0 / פלט 0
- Completed / Loop Body / Exit (Do N) = הושלם / גוף הלולאה / יציאה
- Is Valid / If Valid = תקין? / אם תקין (pins: תקין, לא תקין)
- Get Transform / Get Entity Transform = קריאת טרנספורמציה / קריאת טרנספורמציית אנטיטי; Transform = טרנספורמציה
- Spawn X (node titles) = יצירת X (Spawn Prop = יצירת אובייקט; prop = אובייקט)
- At entity / At position / Local offset / Rotation offset = באנטיטי / במיקום / היסט מקומי / היסט סיבוב
- Spawned / Failed / Moved / Failure reason = נוצר / נכשל / הוזז / סיבת כישלון
- If the spot is blocked = אם המקום חסום (choices: תמיד ליצור, להתעלם מהתנגשויות; לנסות מקום קרוב...)
- Velocity = וקטור מהירות; Scale = קנה מידה; Falloff = דעיכה; Normal (surface) = נורמל
- Trigger Volume = אזור טריגר; Begin / End Overlap = תחילת חפיפה / סוף חפיפה
- Volume (sound) = עוצמה; Pitch (sound) = גובה צליל; Pitch/Yaw (angle) = Pitch / Yaw
- On Tick = בכל טיק (note: studio.json limits.tick_rate keeps "On Tick" in English; align one way)
- Cooldown = קולדאון; Ability = יכולת; Is Ready = מוכן?
- Personality influence = השפעת אישיות; Bots: X = "בוטים: X"; Bot Go To = "בוט: ללכת אל"; Creature Go To = "יצור: ללכת אל"
- Creature State = סטטוס היצור (not "מצב", which is a game mode)
- Perk names: קשוח, ידיים מהירות, דאבל טאפ, החייאה מהירה, רגליים קלות
- Knocked Down On = הפעלת הפלות; Knock Down = הפלה; Get Up = הקמה; Make Downed = הפיכה למופל
- Supply drop = הצנחת אספקה; Spawner = ספאונר; Pickup = פריט לאיסוף; Interactable = אובייקט אינטראקטיבי
- Meeting (Among-Us style) = אסיפה; Ejected = מודח
- Say and Choose = אמירה ובחירה; Walked away / Timed out / Picked = התרחקות / נגמר הזמן / בחירה
- Timeline pins: Play / Play from Start / Reverse / Update / Finished = ניגון / ניגון מההתחלה / לאחור / עדכון / הסתיים
- Curves: Linear, Constant, Custom = ליניארי, קבוע, מותאם; Ease In/Out kept English
- Radio lines and soundtrack track names stay English; "Radio: X" = "רדיו: X"; "Announcer: X" = "קריין: X"
- Print String = הדפסת טקסט; Format Text = עיצוב טקסט; Append = שרשור; Lerp kept; Alpha = אלפא
- Retriggerable Delay = השהיה מתחדשת; Set Timer by Function / Event = טיימר לפי פונקציה / אירוע
- Kill Feed Line = שורה בפיד ההריגות; Match HUD = HUD של המשחק
- Tracer = נותב; Gibs = התנפצות לחלקים; Decal = דקאל; Dynamic Light = תאורה דינמית
- Fire Rate = קצב אש; Recoil = רתע; Infinite Ammo = תחמושת אינסופית
- Admin flags (has_flag choices): חסינות (a), סלוט שמור (b), קיק (c)...; Custom level A = רמה מותאמת A
- Bot people (tool) = טיפוסי בוטים
- Map doctor = רופא מפות
- Map simulator = סימולטור מפות
- Textures & models = טקסטורות ומודלים
- scope (variable, Studio) = טווח
- Get / Set (node, in running text) = "קריאה" / "הגדרה"; nodeName.get "קריאת {{name}}", set "הגדרת {{name}}"
- Make / Break (struct) = יצירה / פירוק; Set Field = הגדרת שדה; Find Marker = חיפוש סמן
- Set Timer by Event = הגדרת טיימר לפי אירוע; Call {{name}} = קריאה ל־{{name}}
- Switch on X = סוויץ' לפי X
- Get Row / Get Cell / For Each Row = קריאת שורה / קריאת תא / לכל שורה
- Do N / Print String = חזרה N פעמים / הדפסת טקסט
- stand-in (creature) = מחליף
- enraged / enrage = בזעם / זעם; tier = דרגה; mix (wave) = תמהיל
- lettering (spray) = כיתוב; font = גופן
- attachment (model) = נקודת חיבור; bone = עצם
- drop (nav, one-way) = נפילה; one way = חד־כיווני; reach check = בדיקת הגעה; hiding spot = מקום מסתור
- duck/crouch (hint) = כריעה
- examples: King of the Hill = מלך הגבעה, One in the Chamber = כדור אחד בקנה, Juggernaut = ג'אגרנוט, The Quest Giver = נותן המשימה (Infection, Gun Game Lite, Rifle Reward kept)
- Map doctor = רופא המפות
- mirror (FastDL) = מראה (mirror)
- listen address = כתובת האזנה
- start options = אפשרויות הפעלה
- install record = רשומת ההתקנה
- hidden server = שרת מוסתר (as glossary); test/sim server copy = עותק מוסתר
- (un)claim a server = לקיחת בעלות / ביטול בעלות; "Claimed" badge = בבעלותך
- application (moderator) = בקשה; applicant = מבקש
- swear-filter example word: מניאק / מניאקים (for fuck / fucking)
- Warden (Jailbreak) = הסוהר הראשי; freeday/KOS/freekill kept as Freeday / KOS / פריקילים
- "You, the host" role sentences: המארח (3rd person) or "אותך"; "You get the perks too" = ההטבות גם לך
- "Are you sure?" second confirm = "רגע לפני: … להמשיך?" (avoids gendered בטוח/ה)
- Gods (bot style, per lead) = אלי המשחק
- Wipe = מחיקה (busy: מחיקה…)
- bot-minute = דקת בוט / דקות בוט

## Settled by the validation (2026-12-05)

- Buttons are verbal nouns: התקנה (Set it up), עדכון הכול, הסרה מהרשימה (Forget), הורדת הכול, החזרה,
  שימוש ב־X, חיפוש חוזר (Look again), הצגה (Show me), השארה (Keep), ביטול השינויים (Drop/Throw away).
  "לנסות שוב", "לשחק" and "לקחת לעצמי" stay as the glossary says.
- Messages end with "אפשר לנסות שוב." (never a bare "לנסות שוב." after a sentence).
- isn't there (any more) = לא נמצא / כבר לא קיים (never "לא שם").
- right-drag / left-drag / middle-drag = גרירה בכפתור הימני / השמאלי / האמצעי ("גרירה ימנית" is a
  drag to the right).
- drop (drag and drop) = לגרור לכאן; "or drop one here" = "או גרירה של קובץ לכאן".
- bind (key) = bind ("לעשות bind למקש", "מקש עם bind ל־+hook"), never לקשור מקש.
- snipers / shotguns (weapons) = סנייפרים / שוטגאנים; "צלפים" are people (sniper spot = נקודת צלפים).
- Live (connection dot) = מחובר; Live (match state, radio) = לייב.
- Stopped (state) = כבוי (not "עצור", which reads as "stop!").
- Played (column) = זמן משחק; Recently played = שיחקת לאחרונה (not "שוחקו").
- Exported. / Imported. = הייצוא הושלם. / הייבוא הושלם.; "Exported X" = "הייצוא הושלם: X".
- Warden = הסוהר הראשי (tag "סוהר ראשי"); freeday = Freeday; knife for sides = סיבוב סכינים לבחירת צד.
- so-so (bots) = בינוניים; salty = חמוץ; AWPer = AWPer (no Hebrew suffix on a Latin acronym;
  "אוופר מאחור (AWPer)" where a line must start in Hebrew); AFK-er = תמיד AFK; objective player =
  ממוקד מטרה; Rule lawyer = שוטר החוקים; Sore loser = לא יודע להפסיד.
- Gore (add-on) = דם ואיברים (gore) ("גור" reads as "puppy").
- Health kit = ערכת עזרה ראשונה; Props = אובייקטים; Pushables = חפצים לדחיפה.
- Security (section) = אבטחה (not בטיחות); web console = קונסולת הווב.
- about N = בכ־N / בערך N (never "בבערך", "לבערך").
- Studio pins: Alive (count) = בחיים, Everyone alive / dead = כל מי שבחיים / כל מי שמת, The living =
  מי שבחיים; Viewer = רואה ("צופה" is a spectator); Handle (loop sound) = הפניה; Caller = מפעיל
  ישיר; Ran / Called = בוצע / הקריאה הצליחה; From = מנקודה / מאנטיטי; With (replace) = טקסט חדש;
  Clear (a timer, goals) = ביטול; Clear (line of sight) = פנוי; Narrator = קריין; Is In Front =
  מלפנים?; Duck = כריעה. A label never ends in a lone ב / מ / ל / כש: add the noun or a maqaf.
  Event titles are sentences with the subject first (שחקן נחת, רימון נזרק, שחקן טען מחדש).
  Short labels shared by several nodes are fixed per node, not by changing the shared text.
- "X is nobody / no team" in node help = "X ריק" / "אין קבוצה".
- Switch on X (node title) = סוויץ' לפי X.
- "{{name}} is yours to change" = "את {{name}} אפשר לשנות".
- "too big" with a placeholder = "הגודל של {{what}} גדול מדי".

## Settled in the 1.2 tools batch (2026-12-06)

- unsaved changes = שינויים שלא נשמרו; Don't save = לא לשמור; quit dialog lists places in a colon form ("יש שינויים שלא נשמרו: {{what}}.")
- recovery copy / draft = עותק שחזור / טיוטה; Recover = שחזור; Discard (draft) = מחיקה; Untitled = ללא שם
- compiler diagnostics: deprecated = מיושן; declaration = הצהרה; tag, forward, native, include, const, case, switch kept Latin; run-time error = שגיאת זמן ריצה
- orphaned (pin/setting) = יתום; stock maps = מפות מקוריות; hidden copy = עותק מוסתר
- studio.check what.* carry the article (הפונקציה, המאקרו, ה־Struct, האירוע המותאם) and start their sentences: '{{what}} "{{name}}": …'

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar,
tabs, sentences, server.json, Studio nodes, loner_he.txt. Gender rules above still apply.

- Career → **Career** (Latin, never קריירה; feminine like קריירה: "Career חדשה", "ה־Career שלך"); "מצב Career" where a noun is needed
- Careers (list) → **Careers** ("ה־Careers שלך"; "רשימת ה־Careers" where a heading needs it)
- New career → **Career חדשה**
- Home (career tab) → **בית**
- The week / Week → **השבוע / שבוע**
- Locker room → **חדר ההלבשה** (the clan's IRC chat; the team's own room)
- Team (tab) → **קבוצה**
- League → **ליגה**
- Web (in-app browser) → **ווב** (as "קונסולת הווב")
- Career settings → **הגדרות Career**
- Living world → **עולם חי**; presets Focused / Lively / Full → ממוקד / תוסס / מלא
- Custom world → **עולם מותאם** (sandbox, out of the Hall of Fame)
- clan / clan tag → **קלאן / תג קלאן** (glossary; never מועדון/גילדה)
- clan fund → **קופת הקלאן**
- night → **ערב** (one evening's game, never לילה): ערב ליגה, ערב סקרים, ערב גביע
- match night → **ערב ליגה** (league match that counts for the table)
- scrim → **סקרים / סקרימים** (glossary)
- rest night / free day → **ערב חופשי / יום חופשי**
- Play it / Watch / Let bots play → **לשחק / צפייה / לתת לבוטים לשחק**
- hidden server → **שרת מוסתר** (glossary)
- Match simulation → **סימולציית משחקים**; Quick / Light / Balanced / Full → מהירה / קלה / מאוזנת / מלאה
- Tryouts → **מבחני קבלה** (tab may be "מבחנים")
- Transfers → **העברות** (football Hebrew)
- roster lock → **נעילת סגל**
- ringer → **מחליף** (one-night stand-in; pl. מחליפים)
- bench → **ספסל** ("על הספסל"; the player: שחקן ספסל)
- Captain / Coach (role) → **קפטן / מאמן**
- caller / in-game leader (IGL) → **קולר / IGL** ("מוביל במשחק (IGL)" where it needs explaining)
- Entry, AWPer, Lurker, Support, Anchor → **kept Latin** (no Hebrew prefix glued on; "בתפקיד Entry")
- morale / form / nerve → **מורל / כושר / קור רוח**; on fire / steady / a bit cold → בפורמה / יציב / קצת קר
- Played together (chemistry) → **שיחקו יחד** (concept: כימיה)
- Scrim reputation → **מוניטין בסקרימים**
- rival / Rival skill → **יריב / רמת היריבים**; Gentle / Normal / Steep → מתונה / רגילה / קשוחה
- Consequences → **השלכות**; Relaxed / Standard / Hardcore → רגוע / רגיל / הארדקור
- Pace → **קצב**; Your own pace / Real time → בקצב שלך / זמן אמת
- Open, Main, Premier, Invite (divisions) → **kept Latin**; World Cyber Gathering kept; all career-names.md names kept
- playoffs / semifinal / final / table → **פלייאוף / חצי גמר / גמר / טבלה**
- Weekend cup / Regional cups → **גביע סוף השבוע / גביעים אזוריים**
- Hall of Fame / Legacy / finale → **היכל התהילה / מורשת / עונת הסיום**
- Trophy cabinet / Scoreboards → **ארון הגביעים / טבלאות תוצאות**
- Gear → **ציוד**
- Away → **היעדרויות** (a person away: לא זמין / נעדר)
- Make a player → **יצירת שחקן** (.lsplayer kept)
- Co-op / officer → **קו-אופ / סגן** (a friend with admin rights in the clan)
- Practice → **אימון**; Drills → **תרגילים**
- Dry run → **ריצה יבשה**
- Practice match / sparring clan → **משחק אימון / קלאן ספארינג**
- Lineup library / Jump throw key → **ספריית ליינאפים / מקש ג'אמפ-ת'רו**
- Tactics (tool) → **טקטיקות**
- plan / Playbook / Saved throws → **תוכנית / פלייבוק / זריקות שמורות**
- Plan trail → **שביל התוכנית**
- Quick play → **משחק מהיר**
- Match reviews / the coach → **ניתוחי משחק / המאמן**; a review → ניתוח
- Quick bot test → **בדיקת בוטים מהירה**
- test range → **מטווח**
- Weapon Studio / Class Studio / Skin Studio → **סטודיו נשקים / סטודיו קלאסים / סטודיו סקינים** (pattern of סטודיו יצורים)
- Weapons & items → **נשקים ופריטים**
- base weapon → **נשק בסיס**
- class (player type) → **קלאס / קלאסים** (what Israeli gamers say; not מחלקה)
- power / ability → **כוח / יכולת** (an ability fires up to 4 כוחות)
- sticker / recolor → **מדבקה / צביעה מחדש**
- Mode balance / Bot people / Bot chat → **איזון מצבים / טיפוסי בוטים / צ'אט בוטים**
- AI Conversation → **שיחת AI** (glossary; never Chatty bots / Smarter chat)
- Bot voices → **קולות בוטים**
- voice pack / pack lines / live lines → **חבילת קולות / משפטים מהחבילה / משפטים חיים**
- Talk vs type → **לדבר או להקליד**
- Mic spammers → **ספאמרים במיק**
- Men and women → **גברים ונשים**
- Memory / Bots remember you → **זיכרון / הבוטים זוכרים אותך**
- Bot friends → **חברים בוטים**
- looks (Photo, Model, Voice) → **מראה (תמונה, מודל, קול)**
- AI & voice (server tab) → **AI וקול** (glossary)
- Overlay / overlay key → **אוברליי / מקש אוברליי**
- In-game menu → **תפריט במשחק**
- Phone page / Use on your phone → **עמוד טלפון / שימוש בטלפון**
- borderless window → **חלון ללא מסגרת**
- Share / share card → **שיתוף / כרטיס שיתוף**
- Steam Deck controls → **שליטה ב־Steam Deck**
- Get maps & more (sidebar, was Get more) → **מפות ועוד**
- Create / Host / Library (hub sections) → **יצירה / אירוח / ספרייה**
- Get ready (night prep step/button) → **הכנה**; Scout them / scouting → **סקאוטינג**; sign (a player) → **להחתים**
- Downloads & features (Settings page) → **הורדות ותכונות**; threads (CPU) → **תהליכונים**
- Clans you play in / Join a friend's clan (co-op) → **קלאנים של חברים / הצטרפות לקלאן של חבר**; off-night → **ערב השלמה**
- league table heads P / W / L / D → **מש' / נ' / ה' / ת'** (Home's one-letter form chips: נ / ה / ת)
- Jailbreak games: Simon says → **שמעון אומר**; red light, green light → **דג מלוח** (the Israeli kids' game)
- invalid solid / Triangulate (editor) → **בראש לא תקין / פירוק למשולשים** (menu: "פירוק בראשים לא תקינים למשולשים")
- Terrain (editor tool) → **שטח**; sculpt / walkable → פיסול / עביר; heightmap → מפת גבהים; surf ramp → רמפת סרף
- Decal tool / Texture lights / Sky box / compile profile → **דקאל / טקסטורות מאירות / סקייבוקס / פרופיל קומפילציה**
- Quick bot test panels: Timings → **תזמונים**; Stuck spots / Hot spots → נקודות תקיעה / נקודות חמות
- Locker room context lines: a clanmate ({{name}}, {{asker}}) gets no gendered verb; use "לפי {{name}}", "ל־{{name}} יש", noun forms; each placeholder only once (the checker counts them)
- teamkill / trade (avenging a death) / drop (a gun to a teammate) → **טימקיל / טרייד / דרופ** (app-01, settled by its translator)
- Utility (player stat) → **יוטיליטי**; Scouting (tab) → **סקאוטינג**; soundboard → **סאונדבורד**
- full buy / save / force buy → **פול באי / סייב / פורס באי**; forfeit → **הפסד טכני**; no-show → **לא הופיעו**; rematch → **ריבאנץ'**; derby / grudge → **דרבי / חשבון פתוח**; wild card → **ווילד קארד**
- graphics card / processor → **כרטיס מסך / מעבד**
- likes you / doesn't like you (bot feelings) → **בקטע שלך / לא בקטע שלך** (no gendered verb on the bot's name)
- "You" used as a player name (lineup, scoreboard, Locker room) → **אני** (never "את/ה")
- Career "you" meaning the clan → plural (ניצחתם, אתם טסים); a person's memories are first person past (ניצחתי אותך, אמרת לי), which stays gender-neutral
- `header.ord` = "מקום {{n}}"; sentences around {{place}} use a colon form ("סיום: {{place}} מתוך 8")
- {{day}} is the Intl weekday ("יום ראשון"), Hebrew text, so a prefix may be glued: "ב{{day}}", "ל{{day}}"
- no-show as a counted noun ("{{count}} no-shows") → **אי־הופעה / אי־הופעות** (app-02); off-season → **פגרה**; match week → **שבוע ליגה**; League round N → **מחזור ליגה N**
- Graveyard / memorial / In memory of → **בית הקברות / דף זיכרון / לזכר**; transfer file (.lscareer) → **קובץ העברה**; carry-overs → **ירושה** ("Career חדשה עם ירושה")
- World seed / World code → **סיד העולם / קוד עולם**; tier (league editor) → **דרגה**; practice partner → **קלאן ספארינג**
- overrule / suggest (calls) → **עקיפה, לעקוף / הצעה**; poaching → **חטיפת שחקנים**; earned looks → **מראות שהורווחו**; patch / engraved / MVP trim → **פאץ' / חרוט / עיטור MVP**
- In-game previews stay English (Hebrew players see the game in English): `overlay2.menuLines.*`, `overlay2.chatPlay/chatCareer`, quoted calls ("lets do split A"); default names that reach the game stay Latin: `leagueEditor.newClan`, `newPlayer`, `sparringName`
- "+1 / −1" after Hebrew text gets an LRM before the sign (‎+1 מורל), or is rewritten ("המורל יורד ב־1")
- Studio 2.0 nodes (nodes-01): custom weapon → **נשק מותאם** (stock weapon → נשק מקורי); events as sentences: "נשק מותאם ירה / פגע / הרג / נקנה", "קליע נחת / ניתר", "קלאס נבחר", "יכולת הופעלה", "אסיר מרד", "סוהר עשה פריקיל", "מתחרה עבר צ'קפוינט", "שחקן נדבק"
- powers (Class Studio): האטה, הקפאה, שריפה, הרעלה, סימון (זוהר אדום), הדיפה, ריפוי, מהירות, מגן, בוסט נזק, אי־נראות, כבידה, קפיצה כפולה, טיפוס על קירות, ג'טפק; Apply / Clear Power → הפעלת כוח / ביטול כוחות
- Jailbreak: guard / prisoner / rebel / last request / duel → **סוהר / אסיר / מורד / בקשה אחרונה / דו־קרב**; kill on sight → KOS; orders: פתיחת התאים, עמידה במקום, ללכת אחרי הסוהר הראשי, הליכה אל, אגרוף, האחרון להגיב, מחבואים
- Race: racer / lap / checkpoint → **מתחרה / הקפה / צ'קפוינט**; ZE humans → **בני אדם**; Base spot (hint) → נקודת בסיס
- ready check / claim (appeal a loss) / approach (transfer offer) / crest → **בדיקת מוכנות / ערעור / פנייה / סמל** (rust-01)
- map veto → **וטו מפות** (one spelling, not ווטו); entry fee → **דמי השתתפות**; live lines program → התוכנה של המשפטים החיים
- surf ramp parts: lip / bank / end cap / clip layer / pieces per curve → **שפה / הטיה / מכסה קצה / שכבת ה־clip / חלקים בכל עיקול** (rust-01)
- compile switch → **מתג** (‎-fast kept); portal file (.prt) → **קובץ פורטלים**; budget counters Clipnodes / Leaves / Planes → התנגשות (Clipnodes) / נראות (Leaves) / מישורים (Planes)
- Weapon/Class Studio: behavior → **התנהגות**; hitbox, sequence kept Latin (ה־hitbox, ה־sequence); stock weapon → נשק רגיל של המשחק
- game-01 settings: Death Race (mode) → **Death Race** (kept Latin, like Deathrun); frost grenade → **רימון קרח**; HNS seekers' slash / boosting → **סלאש / בוסטים**
- game-01 values: "(the game's)" default → **(כמו במשחק)**; "(classic ZE)" → **(ZE קלאסי)**; LST "Round table" (wave schedule) → **לפי טבלת הגלים**; All talk → **כולם שומעים את כולם**
- Tactics group (some of the team moving together) → **חוליה** (team stays קבוצה); stop / spot → עצירה / נקודה; Tactics plan template names (Rush, Execute, Split, Eco rush...) stay Latin: players type them in game chat (app-06)
- Weapon Studio stats: recoil / spread / pellets / fuse → **רתע / פיזור / רסיסים / מרעום**; fire modes Semi, Auto, Burst, Pump, Bolt → חצי־אוטו, אוטומטי, צרור, פאמפ, בריח; projectile child → קליע משנה; homing → הנחיה; power-up → פאוור־אפ (app-06)
- Skin recolor modes Tint / Hue / Color → **שכבת צבע / גוון / צבע**; sticker Mirror → שיקוף (מראה = looks); default names that reach the game (weapons:blankName, mySuggested, skins:namePlaceholder) stay Latin (app-06)
- Jump to (settings/search palette) → **מעבר מהיר**; Overlay key → מקש אוברליי; macOS System Settings › Notifications → "הגדרות המערכת › עדכונים" (app-06)
- app-05: named bot → **בוט עם שם** (tab "בוטים עם שם"); hobby → **תחביב**; Bring in (BotProfile.db) → **ייבוא**; radar (overview) buttons → **רדאר** ("יצירת רדאר", "יש רדאר"; overview key stays "מקש ה־overview"); division → **דיוויזיה**
- app-05 Practice: drill / session → **תרגיל / אימון**; lineup → **ליינאפ**; prefire / retake / execute → **פריפייר / ריטייק / אקסקיוט**; rethrow → **זריקה חוזרת**; flash check → **בדיקת פלאש**; Review tab → **ניתוח**; overlay pin / unpin → **נעיצה / ביטול הנעיצה**
- app-05 Locker room: mIRC client lines stay English as mIRC showed them (`* {{name}} has left`, `sets away:`, `is now known as`), the text after them in Hebrew; topic change = `* הנושא שונה ל: "..."`; `mem.*` are the bot's first person ("גרמת לי…", "גיבית אותי…")
- game-01 option labels (quote these in rules notes): Talk vs type → לדבר או להקליד: תמיד מקלידים / בעיקר מקלידים / לפעמים מדברים / כמו בשרת פאבליק / בעיקר מדברים / תמיד מדברים; Mic spammers → ספאמרים במיק; How many bots → כמה בוטים: נדיר / חלק / הרבה; How often they play → כל כמה זמן משמיעים: מדי פעם / לעיתים קרובות / כל הזמן; Music on the mic / Sound spam → מוזיקה במיק / ספאם סאונדים; Show what voice heard → הצגת מה שהבוטים שמעו
- game-01 more labels: Men and women → רק גברים / בעיקר גברים / קצת נשים / חצי־חצי / רק נשים; Bots use tactics / Bots drive vehicles → אף פעם / לפעמים / תמיד (/ בכל הזדמנות); Bots-only games/stands → כשיש רק בוטים: מחכים לשחקן אנושי / הבוטים משחקים בכל זאת; BB unlocks Classic / Faster / Everything open → קלאסי / מהיר יותר / הכול פתוח; SH Saved / This map only → נשמר / רק במפה הזו; BR Drop in → צניחה מהשמיים; Scarce (ammo) → מועטה; HNS Removed / Kept → מוסרות / נשארות; Dead can watch → צפייה אחרי מוות; Hostage AI → התנהגות בני הערובה (AI): Condition Zero / 1.6 קלאסי
- nodes-01: Bot Say → בוט: לכתוב בצ'אט (pin Said → נשלח); hint nodes → נקודת הרמז הקרובה / נקודת רמז אקראית / כל נקודות הרמז; getters קלאס השחקן / הנשק המותאם ביד / הסוהר הראשי / המקום במרוץ; Muzzle → לוע; By (who caused a power) → גורם; All of them → כולם (powers) / כולן (abilities); Jail order Race / Boxing / Cancel the order → מרוץ / אגרוף / ביטול הפקודה
- app-01 Career/bots: Tryouts tab → **מבחני קבלה** (full form, also in sentences); Recruit → גיוס; candidate → מועמד; Position (player card) → עמדה; Spray pool → מאגר ספריים; shoutbox / hit counter → שאוטבוקס / מונה מבקרים; worn out → **בלי כוח** (colon form with names)
- app-01 moods (lineup.moods, nouns so no gender): אין מה לדבר / זעם / מרירות / עצבים / קרירות / יחס ניטרלי / בסדר / סבבה / נאמנות / באש ובמים איתך / משפחה; scouting word chips are nouns too (הרבה החטאות, טילט מוקדם, תמיד טרייד…)
- app-01 claims: Cleared / Not proven / Guilty → **זיכוי / לא הוכח / הרשעה**; reputation Shady / Unknown / Respected / Famous → מפוקפק / לא מוכר / מוערך / מפורסם; rivalry scale Friendly / Rivals / Heated / Bad blood → ידידותית / יריבות / לוהטת / דם רע
- app-01 IRC: mIRC client lines stay English (`Now talking in #…`, `Sable has joined`, `* X is now known as`); channel topics are Hebrew: `הנושא: "…"` / `הנושא שונה ל: '…'`; "the boss" (the player) → הבוס, only in noun/colon forms ("{{k}}-{{d}} לבוס"), never with a verb; forum "Powered by" → מבוסס על
- rust-01: terrain cell / piece / hole → **תא / חלק / חור**; terrain paint brush → **מברשת** (map brush stays בראש); Fill holes → "מילוי חורים"; Make it all walkable → "הפיכת הכול לעביר"; View › Background pictures → "תצוגה › תמונות רקע"; path_corner corner → פינה, Add next corner → "הוספת הפינה הבאה"
- rust-01: weapon logic (Studio graph of a weapon) → **לוגיקה של נשק**; Career notifications → **התראות**; tray: "פתיחת Loner-Strike / יציאה מ־Loner-Strike"; gamelimits fence → **גדר**; pickup game (#pickup) → **משחק פיקאפ**; scrapbook card → צילום טבלת תוצאות
- rust-01: mode list groups (common:modeGroups, until the app ships its own) → קלאסי, Deathmatch, נשק בלבד, זומבים, הישרדות, תנועה, מסיבה, RPG; "Update server files" → "עדכון קבצי השרת"; "Allow players with their own copy of the game" → "לאפשר לשחקנים עם עותק משלהם של המשחק"; Play voice toggle quoted as "לדבר עם הבוטים" (misc:playVoice.use)
- Tryout night (one evening) → **ערב מבחנים**; the Tryouts tab/feature → **מבחני קבלה** (both fine together)
- app-06 servers/setup: Last Stand armory → **נשקייה** (setting Shop prices → "מחירי החנות"); server tab Effects → **אפקטים**; players with their own copy of the game (non-Steam) → **שחקנים עם עותק משלהם של המשחק**; Export for any server → **ייצוא לכל שרת**; Color vision → **ראיית צבעים**; Studios / Test & fix / Map extras / Customize (Tools groups) → **סטודיואים / בדיקה ותיקון / תוספות למפה / התאמה אישית**
- app-06 skins/weapons: model slots First person / In hands / On the ground → **גוף ראשון / בידיים / על הרצפה**; a CS player class (GIGN, "Condition Zero class") → **דמות** (קלאס is only Class Studio's); weapon logic → **לוגיקה של נשק** (as rust-01), its graph → **גרף לוגיקה**; trigger Alt fire → **ירי משני**; split child → **קליע משנה** ("Part only" = "רק חלק")
- app-03: tonight's lineup (the five) → **הרכב** (grenade lineups stay ליינאפ); Knows it (plan knowledge) → **היכרות**; league report (results by the numbers) → **דוח ליגה**; mood → **מצב רוח** (Loyal / Happy / Fine → נאמן / שמח / בסדר)
- app-03 Bot chat page: line / section / placeholder → **שורה / סעיף / מציין מקום**; "a person" (human, vs the bot "it") → **שחקן אנושי**; condition chips use colon framing ("{{what}}: לפחות {{value}}")
- app-03 Downloads & features: speech model / order model / phrase matcher → **מודל הדיבור / מודל הפקודות / מזהה הביטויים**; size labels Light / Full / Base / Small / Big → קל / מלא / בסיסי / קטן / גדול; Talk to the bots → "לדבר עם הבוטים" (shipped misc)
- app-03: creature drops / resistances → **שלל / עמידויות**; Build a drill (Practice) → **בניית תרגיל**; Steam Deck UI names (Game Mode, Edit Layout, Radial Menu, View) stay English (Steam has no Hebrew UI); default names that reach the game stay Latin (classes:myClass, myAbility, creatures:blankName)
- app-04 editor Terrain: Create / Sculpt / Paint → **יצירה / פיסול / צביעה**; sculpt brush → **מברשת פיסול** (a paint brush is מברשת; a map brush stays בראש); Raise / Lower / Flatten / Smooth / Noise → הגבהה / הנמכה / השטחה / החלקה / רעש; Falloff → דעיכה; cell → תא; Resample → דגימה מחדש; Background pictures → תמונות רקע; portals → פורטלים
- app-04 Ramp tool → **רמפה**; Path Smooth / Arcs → מסלול חלק / קשתות; Flat top → שפה שטוחה; End caps → מכסי קצה; Path corners (path_corner tools) → **פינות מסלול**; "Make detail" → הפיכה ל־detail; compile stage labels "בראשים (CSG)" (Hebrew first on Tools pages)
- app-04 Map simulator: Weapon test → **בדיקת נשק**; Win share / Time to kill → **אחוז ניצחונות / זמן להריגה**; Test plans → **בדיקת תוכניות**; "given up" (a plan) → ננטשה
- app-04 Locker room: fx chips "{{who}}: יותר בקטע שלך"; fx.someone → מישהו מהקלאן; bots' first-person lines avoid present tense (future, past or nouns: "אאמין", "הבנתי", "בשליחה"); /me actions with {{name}} written as nouns ("* סודה וירטואלית לכולם, באדיבות {{name}}"); roles in context "התפקיד של {{name}}: Lurker"; "ok grandpa" → אוקיי דינוזאור; [{{league}}] bot lines in formal Hebrew ("נא להשיב", "ניתנה אזהרה")
- app-02 (Career): the five / lineup / starting position → **החמישה / הרכב / עמדת פתיחה**; kick from the clan → **הוצאה מהקלאן** (dialog title "להוציא את {{name}} מ־{{clan}}?"); PUG → **פאג / פאגים**; away message → **הודעת away**
- app-02: Crest & tag (menu) → **סמל ותג**; jersey patch / engraved / clutch decal → **פאץ' על החולצה / חרוט / דקאל קלאץ'**; Custom (world badge) → **מותאם**; badges Fell / Was Hardcore / Was Real time → **נפלה / הייתה הארדקור / הייתה בזמן אמת** (Career is feminine)
- app-02: Game feel in matches → **אווירה במשחקים**; highlights / milestones / coach contracts (goals) → **היילייטים / אבני דרך / חוזים של המאמן (יעדים)**; Great rounds → **סיבובים גדולים**; burnout → **שחיקה**
- app-02: Overlay ways: Window on top / In-game menu / Phone → **חלון מעל המשחק / תפריט במשחק / טלפון**; overlay panel orders are Hebrew labels (אחריי, להחזיק כאן, הולכים B, סייב, דרופ AWP אליי), `menuLines.*` stay English
- app-02: chips about a player (`team2.tie.*`, `tx.*`, memories) use noun/colon forms or 2nd-person past ("הבטחת חולצות", "תמיכה מצדך", "התשובה של {{name}}: לא"); chat speakers use future 1st person ("אני אצפה") or neutral words to stay gender-free
- app-05: Get maps (link/button) → **השגת מפות**; Create (sidebar section) → **יצירה**; Effects (rules section, was Fun & effects) → **אפקטים**; jump-throw → **ג'אמפ-ת'רו**; dry run → **ריצה יבשה**; sparring side → **צד הספארינג**; era demos → **דמואים מהתקופה**
- app-05 range: stock player → **שחקן רגיל**; units → **יחידות**; point blank → **מטווח אפס**; Hit areas / Trails / Close-up → **אזורי פגיעה / שובלים / תקריב**; Target: Auto → **מטרה: אוטומטי** (מטרה is feminine: עומדת, רצה)
- (top-up app-01/rust-01) Add existing servers: Add one you already run = "הוספת שרת שכבר רץ אצלך" (shipped button, nav uses it too); Remove from this computer only = "הסרה מהמחשב הזה בלבד"; Look for servers / Look again = חיפוש שרתים / חיפוש מחדש; IRC join line stays English `{{name}} has joined`.
- career forum (everyday threads): LF posts → **דרוש קלאן** (gender-free; no "מחפש/ת" for a poster); forum ringer (a player not on the roster) → **שחקן מושאל** (the Career one-night stand-in stays מחליף); forfeit win → **ניצחון טכני**; no-show → **לא הופיעו** / **אי הופעה**; reschedule → **דחייה**; map pool → **מאפ פול**; playoffs → **פלייאוף**; promotion → **עלייה**; trash talk → **טראש טוק**; the regulars → **הוותיקים**; posters get no first-person present or adjectives (past, future or noun forms), named players no verbs ("{{star}} באש")
