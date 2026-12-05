# ar validation: what was applied

Inputs: two independent reviews of all Arabic text (A: 297 findings, B: 209), covering every app
namespace, the 513 app-read keys of `loner_ar.txt` and the Studio node catalog. Many keys were
named by both; where they were, the better wording won.

- **Applied: A 293, B 207** (as proposed, the better of A/B, merged, or with small wording
  changes so they fit the sweeps below).
- **Rejected as written: A 4, B 2** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A people kindsPeople (+ tabKinds and the rest) | «أنواع الشخصيات» | The glossary term is «نوع من الناس», and «أنواع الناس» reads naturally | kept |
| A navfix text2 | «من {{linkFrom}} إلى {{area}}» | The hint is a plain div in the left-to-right Tools layout, so "12 → 34" shows the right way; the bug was the hand-turned ← in alreadyLinked | alreadyLinked back to → |
| A editor contentBrowser.used | «يستخدمه» | Conditional on the byEntities wording; «مستخدم» reads fine | kept |
| A studio studioPage.makeItMine | «احفظ نسختي» | Glossary term, quoted in two other strings, understood | kept |
| B studio/nodes player~gag.title | «كتم الدردشة (gag)» | «كتم» is mute (voice); «منع الدردشة» says what gag does | kept |
| B misc welcome.sampleServer, backup namePlaceholder | «سهرة فراغ ليلة الجمعة» | Decision: sample server names stay English (the game can't draw Arabic) | "Friday night frags" |

## Picks between A and B

- Start value: «القيمة الأولية» (B) over «الابتدائية» (A).
- Countdown "For": «لمن» (A) over «النطاق» (B).
- The team's people: «لاعبو الفريق» (A) over «أهل الفريق» (B).
- Callouts zero forms: A's «لا مناطق لتسميتها» over B's «0 مناطق».
- Creatures leadsWave: A's meaning fix, worded «يقود موجة واحدة من كل {{count}} موجات».
- tools botsCount/playersCount/killsPart zero/one/two: the checker needs `{{n}}` in every form,
  so they use the colon form («البوتات: {{n}}») instead of the proposed «بوت واحد / بوتان».

## Right to left (each checked against the bidi order)

- Arrows between two Latin words stay as in English: editor cordon «(target → targetname)»,
  plugins «AMX Mod X ▸ Scripting Help», navfix alreadyLinked (an LTR Tools hint).
- panels killed: «{{killer}}: قتل {{victim}}» (Latin names made «←» point at the killer).
- Signs before a Latin letter or number inside an Arabic line get one LRM before the sign:
  editor inspectParts.dir.* «(‎+Z)», dialogs.n90ShinesStraightDown30 «‎-90 / ‎-30»,
  inspectParts.stretchItByThisMuch «‎-1».
- English curly quotes replaced by « » (maps searchPlaceholder, panels findLikeSpawnDoor,
  serverExtras every20MinutesWhileOther).

## Patterns swept across the language

- In-game sample text back to English: serverExtras examples.*, messages.server, sample server
  names (5 places), moderation join-message and swear-filter examples, misc messagePlaceholder.
- frag: «فراغ/فراغات» gone everywhere (Studio frag limit = «حد القتلات»); glossary updated.
- Off as a state: «متوقف/موقوف» → «معطّل» (49 keys by English "off", plus the listed ones);
  Stopped/Paused keep «متوقف».
- Map restart: «تُعاد الخريطة / إعادة الخريطة» → «إعادة تشغيل الخريطة» (bots, match, sounds,
  plugins); reload = «إعادة تحميل».
- Kevlar = «درع» (players, game GMS_MP_FREE_ARMOR_V), grenade = «قنبلة يدوية», cheats in Arabic
  letters, Deagle = «ديزرت إيغل».
- Prefixes on inserted values (لـ/بـ/الـ + placeholder): none left; nouns put in front
  (للاعب، للخريطة، للعقدة، للعبة، للنطاق...) or colon forms.
- Numbers without a plural key: colon forms («الحد الأقصى ...: {{max}}»).
- «يتحدّث» (talks) → «يُحدَّث»; «نظرة» for "needs a look" → «مراجعة»; «اللعبة محمّل فيها» →
  «الخريطة {{map}} محمّلة في اللعبة»; place = «مكان» (callouts, doctor, navfix, panels) with
  «منطقة» kept for nav areas; Rotation & extras = «الدورة والملحقات» (4 keys).
- Studio nodes: shared short labels fixed per key (Volume, Pitch, Map, Item, Holds, Scale, Alive,
  Hit, Hue, Open, In/Out, For); action titles as verbal nouns and event titles as verb-first
  sentences, with every «quoted title» in helps/examples updated; downed = «مطروح أرضًا»;
  Mystery box = «الصندوق الغامض»; "gives up" = «حين يكفّ عن المحاولة» (all spawn nodes).
- Studio panel side: Tools pages keep a left-to-right layout, so "My mode panel on the left" is
  «على اليسار» (6 keys).
- misc botCommands.note: the added "bots only understand English" sentence removed.
