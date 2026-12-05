# ka validation: what was applied

Inputs: two independent reviews of all Georgian text, the app, the Studio node catalog, and the
app-read keys of loner_ka.txt (the game itself can't draw Georgian, so its file only has the
`GMS_*`, `GM_MODE_*`, `GM_ADDON_*` and `GM_PRESET_*` lines). A had 268 findings and B had 210, and
many findings covered several keys. Where both named the same key, the better wording won, and some
pairs were merged.

- **A: 266 applied, 2 rejected.**
- **B: 206 applied, 4 rejected.** Each rejected key was still fixed, as the table shows.
- "Applied" includes findings taken as proposed, the better of A/B, or reworded to fit the sweeps
  below.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A agents setup.movingPort | different busy label | Taste only. The masdar „ახალ პორტზე გადასვლა…“ is an allowed busy form; only future passives were the problem | kept |
| A tools dragTurnRightDrag | reword „მარჯვენათი —“ | The same form is used in about 6 other editor and tools hints | kept |
| B game GM_PRESET_NAME_COMPETITIVE | „შეჯიბრებითი 5v5“ | Reads like an official sports term; players say კომპეტიტივი | A's „კომპეტიტივი 5v5“ |
| B game GMS_HNS_HIDERS_FLASHBANGS | „დამმალველების“ | Means people who hide something, not those hiding | A's „დამალულების ფლეშები“ |
| B rules moodOff | quote „უფერულზეა“ | The option itself was renamed to უბრალო (A, to match the Bots page) | moodOff keeps „უბრალოზეა“ |
| B community picked | „გუნდის არჩევანი“ | გუნდი reads as an in-game team | A's „გამორჩეული ·“ (same as Featured) |

## Picks between A and B (and small changes)

- server aiAgentWantsWritePlace: B's word order and „სურს“, but the we-form „დავუშვათ?“ (one
  confirm form app-wide) instead of B's „დაუშვებ?“.
- Passive reports: A's „X: წაკითხვა ვერ მოხერხდა“, „არ შენახულა“, „არ გამოყენებულა“ won over B's
  officialese „ვერ იქნა წაკითხული / არ იქნა გამოყენებული“.
- settings game.forgetting: „სიიდან იღება…“. Both proposed „სიიდან იშლება…“, but the info text says
  Forget deletes nothing.
- mods desc.br / game GM_MODE_DESC_BR: neither „ვიწროვდებად“ (A) nor „ვიწროვებად“ (B) is a word, so
  both now read „ზონაში/ზონას, რომელიც ვიწროვდება“.
- mods repairing*: A's „სწორდება“. basics: „ძირითადი ნაკრები“ (mods, server, servers, sounds) and
  „ძირითადი რეჟიმები“ (setup), one term.
- play field.none: A's „ულიმიტო“, quoted the same in timeLimitInfo. setup brain.use: A's
  „Loner-Strike-ის ვერსიის“.
- game GMS_GM_BOTLANG_MIX_V: B's order „ცოტა|რამდენიმე“. GM_MODE_DESC_ZE: B's „გასასვლელისკენ … კი
  მათზე“. GMS_GM_BOTCHAT_V: „ხშირად“ for Chatty (neither proposal).
- misc welcome.starter.*, messagePlaceholder, sampleServer: in-game text (the welcome page the game
  draws), so English like the rest of the in-game text (decided after the review).
- serverExtras kickers.youTheHostNeverAre: the sentence before it was rebuilt (bots and immune
  players „არასოდეს გადაიყვანენ და არ გააგდებენ“), so the appended part reads „შენ, როგორც
  ჰოსტს, არასოდეს გაგაგდებენ.“
- Studio: Drop In „ჩამოშვება“ (B), Start closed „დახურულად დაწყება“ (B), Thrower „ვინც ისროლა“
  (A), list iteration „ჩამოუვლის“ (neither).

## Patterns swept across all of ka (app, nodes.json, loner_ka.txt)

- Hacks ჩიტები → ჰაკები / ჩიტერობა; cover ფარი → საფარი; opaque მყარი → გაუმჭვირვალე (collision
  solid stays მყარი); crosshair სამიზნე → კროსჰეირი, including the feature name and rules notes.
- backup: every სარეზერვო ასლი → ბექაპი, and the Settings path now matches the section title.
- Confirm questions: every I-form (წავშალო?, დავადო?, გადავტვირთო?, აღვადგინო?, about 75 strings) →
  we-form (წავშალოთ?, …).
- Keyboard keys ღილაკი → კლავიში (about 40 strings, plus game GM_ADDON_DESC_HOOK / PARACHUTE,
  GMS_SH_MAXBINDS); mouse and on-screen buttons stay ღილაკი.
- Busy labels: future passives (ამოიღება, გადაიტანება, აირჩევა, ერქმევა, ავიწყდება, კეთდება) →
  present or masdar.
- Undone დაბრუნდა → გაუქმდა; Passed გავიდა → წარმატებული; Live ცოცხალი → ლაივ; Advanced → გაფართოებული;
  None არა → არცერთი/ულიმიტო; ჩართ./გამორთ. → ჩართული/გამორთული; game menus დიახ → კი (16 lines).
- Subjectless active verbs: „გააგდებს/გააგდოს“ → „სერვერიდან გავარდება“; „ვერ წაიკითხა / არ შეინახა /
  არ გამოიყენა“ → passive reports.
- Lost track of: „…პროცესს კავშირი დაეკარგა“ → „…პროცესთან კავშირი დაიკარგა“.
- missing დაკლებული/დაკარგული → ნაკლული / „რომლებიც აკლიათ“; died დაიღუპა → მოკვდა;
  საკონკურსო → კომპეტიტივი / ტურნირის; objective მიზანი → დავალება.
- Volume ხმის სიმაღლე → ხმის სიძლიერე (20 strings, mostly Studio sound nodes).
- Ordinals N-ე → მე-N; double genitive -ისის/-ისით removed; placeholder helper nouns after the
  placeholder („{{team}} გუნდის“, „{{map}} რუკის“, „{{game}}-ისთვის“).
- In-game sample text set back to English: serverExtras chat examples, „[Server]“, the swear-filter
  example (fuck / fucking), the join and supporter lines, the sample server name.
- Studio and editor: შესავალი → შესასვლელი, გადატენა → გადატენვა, playing timelines and animations
  უკრავს → უშვებს, health სიცოცხლე → ჯანმრთელობა (creatures), clicks → დააწკაპე … -ზე.
- misc botCommands.note says only what the English says (nothing was added there).

Glossary: docs/i18n-glossary/ka.md, section "Settled by the validation".
