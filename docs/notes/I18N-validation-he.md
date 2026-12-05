# he validation: what was applied

Inputs: two independent reviews of all Hebrew text (A: 233 findings, B: 219), covering the app,
the Studio node catalog and the app-read keys of loner_he.txt. About 50 keys were named by both;
where they were, the better wording won or the two were merged.

- **A: 226 applied, 7 rejected.**
- **B: 213 applied, 6 rejected.**

"Applied" includes the better of A/B, merged rows, and small changes so they fit the decisions
and sweeps below (for example every Loner-Strike fix was made feminine).

## Lead decisions used

- Loner-Strike is feminine everywhere, like אפליקציה.
- GameBanana category names and Discord menu names stay English.
- Reset is never "אופס" (reads as "Oops"): "בוצע איפוס."
- Buttons follow the glossary's verbal-noun rule.
- Lines on Tools pages that would start with a Latin word or placeholder start with a Hebrew word.
- Short Studio labels shared across nodes were fixed per key. No edit was copied to other keys.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B glossary Loner-Strike (twice), A community downloadingAgreeTermsLoner / lonerStrikeTracesFile / oneLonerStrikeLists | Masculine Loner-Strike | Lead decision: feminine | These stay feminine; the masculine strings were swept |
| A navfix text2, B the same | Swap {{linkFrom}} and {{area}} | Checked on screen: with numbers the arrow from code already reads right in RTL | Kept the English order |
| A nav strip.live | "לייב" | It's the connection dot that alternates with "reconnecting" | B's "מחובר" |
| A assets placed | "נמצא ב־" | Still a label ending in a prefix before a separate control | B's "מיקום" |
| A game GM_ADDON_NAME_GORE | "Gore מקסימלי" | Starts with a Latin word (RTL) | B's "דם ואיברים (gore)" |
| B server backup.olderVersionLonerStrike | Quote the button as "לעדכן הכול" | The button itself became "עדכון הכול" (glossary noun rule), which the quote already says | Kept |
| B game GMS_BOT_ALLOW_SNIPERS | "רובי צלפים" | Players say סנייפר; A's word used for all weapon lists | "בסנייפרים" |
| B health almostDone | "כמעט סיימנו" | The app never speaks in first person | A's "כמעט מסתיים" |

## Patterns swept across all of he (app, nodes.json, loner_he.txt)

- Loner-Strike gender: about 60 masculine agreements and pronouns made feminine (servers, server,
  hostingGuide, backup, serverExtras, admins, moderation, sharing, toolsCommon, spray).
- "לא שם" for "isn't there": about 25 server messages → "לא נמצא" / "כבר לא קיים".
- Mouse drags: every "גרירה ימנית/שמאלית/אמצעית" (about 25) → "גרירה בכפתור הימני/השמאלי/האמצעי".
- Seconds: every "ש'" (about 40, including the GMS_*_V value lists) → "שנ'"; hours are "שע'"; day
  counts with no plural key → "י'".
- Buttons in the infinitive → verbal nouns (about 40: התקנה, עדכון הכול, חיפוש חוזר, השארה,
  הסרה מהרשימה, ביטול השינויים, הצגת עוד…). "לנסות שוב" and "לשחק" stay as the glossary says.
- "Stopped" → "כבוי" (5); "שוחקו לאחרונה" → "שיחקת לאחרונה" (5); "בבערך/לבערך" → "בכ־";
  bind wording; snipers/shotguns in weapon lists; Inspect → "מאפיינים" and Hollow → "ריקון"
  in the editor and the texts that quote them.
- Labels ending in a lone ב / מ / ל / כש: 12 more beyond the findings (plugins, editor, nodes).
- Right to left on Tools pages: about 190 strings that started with a Latin word or a
  name-carrying placeholder now start with a Hebrew word (key combos "קליק עם Shift", "הקובץ
  {{file}}…", "נשמר: {{name}}", node pin helps "ה־A: מספר."). Lines that start with a number
  placeholder were left, since the paragraph still takes its direction from the Hebrew. LRM
  (U+200E) was added only before ".graph/.pwf/.ewp" and ".wav" right after Hebrew.
- Studio nodes: every renamed node title was updated where help or examples quote it; event
  titles are subject-first sentences; "X is nobody / no team" calques; Alive/Viewer/Handle/
  Caller/From/With/Clear/Duck per node; ירייה spelling.
- modeSettings.json and gameText.json were regenerated from loner_he.txt.

## Glossary (docs/i18n-glossary/he.md)

Added or changed: Loner-Strike feminine; the Tools-page RTL rule and when LRM is allowed; arrow
rule between Latin tokens; time abbreviations; third-party UI names kept English; Reset toast;
Inspect = מאפיינים; Hollow command = ריקון; Look = מיקוד; Switch on X = סוויץ' לפי X; Do N =
חזרה N פעמים; and a list of terms settled this round.

## Checks

`i18n-check.py he`: no PROBLEM lines, 100% (app, nodes, app-read game keys). `i18n-langcheck.py
he --max 200`: only the expected hits (radio lines, soundtrack names, language names, numbers).
Running `i18n-game-to-app.py` also rewrote other languages' generated files; those were left
unstaged.
