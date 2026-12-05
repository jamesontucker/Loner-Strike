# hi validation: what was applied

Inputs: two independent reviews of all Hindi text. Validator A filed 180 findings (48 of them in the
Studio node catalog) and validator B filed 181 (30 in the node catalog). The game file holds only the
keys the app reads. Where both flagged the same key, the better wording won, and several pairs were
merged.

- **Applied: 352.** A: 179, B: 173. These are as proposed, the better of A/B, merged, or with small
  wording changes so they fit the sweeps below.
- **Rejected as written: 9.** A: 1, B: 8, all listed below. Each of those keys still got a fix
  unless the row says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A studio/nodes table~* (~25 rows), B the same (41 uses) | row = पंक्ति | Node titles and pins already say रो ~280 times, and B's own fixes use “रो पढ़ें” | रो everywhere; studio.json's 24 पंक्ति switched to रो, glossary updated |
| B studio/nodes var~get.title | वेरिएबल पाएँ | “Get X” = X पढ़ें is the node rule; studio nodeName.get now says पढ़ें too | kept वेरिएबल पढ़ें |
| B game GM_ADDON_DESC_QUAKESOUNDS | “फ़र्स्ट ब्लड, मल्टी किल…” | The glossary keeps announcer calls in English | A's “First blood, multi kill…” |
| B misc welcome.messagePlaceholder | “फ़ेयर खेलें, मज़े करें। gl hf” | The game shows this text and can't draw Devanagari | English “Play fair, have fun. gl hf”, plus the welcome starter lines |
| B toolsCommon copyLinkSpotYoure, linkToolMapSpot, editor faceSheet…, tools registry.callouts.blurb, creatures npcHint | neutral rewrites of “आप … देख रहे हैं” | The glossary keeps आप + progressive/habitual, which is the generic honorific. Only perfective and adjectival forms show the user's gender | kept (the adjectival “नए हैं?”, “कितने सटीक हैं”, “समझ गया” and subjectless “जा रहे हैं” were fixed) |
| B mapCopy cats.favorites, misc quick.fav* | फ़ेवरिट | फ़ेवरेट is the majority spelling (31 vs 11) | फ़ेवरेट everywhere |
| B panels botsNav + nav sweep | nav masculine | Most strings and the glossary's “nav फ़ाइल” make it feminine (≈16 vs 10) | nav feminine everywhere (navfix, callouts, tools, panels) |
| B editor compilePanel.joining | “जुड़ा जा रहा है…” | B itself calls this form broken in serverBrowser | “कनेक्ट हो रहा है…”, as in the server browser |

## Picks between A and B (and small changes)

- bots sections.habits: A's “आदतें और अजीब हरकतें” (B: सनक). Personality “Strong”: A's ज़्यादा, in
  the app slider and in GMS_GM_PERSONALITY_V (B kept तेज़).
- toolsCommon got: A's “ठीक है” (B: समझ आ गया). This is the same word misc whatsNew.gotIt uses.
- studio typePicker: A's “Map, की: … → वैल्यू: …” (B: “Map: … → …”).
- “and N more”: “और {{count}} दूसरे” / “दूसरा” / “दूसरी” (B: अन्य, बाकी).
- game GMS_GM_ATMO_ADVERTS: A's “सर्वर के टिप्स मैसेज”.
- community remixCreditLine: B's “{{author}} के बनाए <b>{{name}}</b> का रीमिक्स”.
- rules changing/changingFor and misc quick.changing: the colon form “बदला जा रहा है: {{name}}…”
  works for any gender. B suggested the helper noun सेटिंग.
- editor putBackPresetKeys, keysOfEntities, thePickedEntitysKeys: A wanted कीज़ and B wanted की.
  Keyboard shortcut keys became शॉर्टकट (“{{preset}} वाले शॉर्टकट”). Entity keys became की-वैल्यू.
- doctor resNamesNotComputer: the colon form “{{name}}.res में लिखी ये चीज़ें इस कंप्यूटर पर नहीं हैं:
  {{brokenCount}}” fits one and many files alike.
- creatures placed.*How: the panel names that the Hindi editor shows were translated (गेमप्ले >
  कंपोनेंट). The component items stay as the editor lists them (Creatures > Creature/Barnacle, Type).
- people trait: B offered sweeping गुण to खूबी or updating the glossary. The glossary now says गुण.
- Studio nodes: Victim on Player Hurt is घायल खिलाड़ी, and on About To Be Hurt it is जिसे डैमेज
  लगेगा. Times = कितने गुना, Multiplier = मल्टीप्लायर. Compare presets: ज़्यादा है / कम है.

## Patterns swept across all of hi (app, nodes.json, loner_hi.txt)

- **Doubled helper nouns from code fallbacks.** App.tsx inserts mine.theServer, so it is now “सर्वर”
  and mine.* no longer has a helper noun. Settings.tsx inserts rules:thisMode, so it is now “इस मोड”,
  and the 9 {{mode}} strings lost their “मोड” prefix. Helper nouns were added where a verb agrees
  with a bare name: मशीन {{host}}, मॉडल {{name}}, फ़ाइल {{name}}.
- **Keyboard key = बटन, never की.** About 60 strings changed across misc playVoice, playercfg, mods,
  admins, rules, overview, health, serverExtras, server playvoice, studio, tools, the game file and
  the node catalog. Shortcut sets, sheets and lists became शॉर्टकट (editor command palette, toolsCommon
  keys sheet), console “(~ बटन)”. Timeline keys became कीफ़्रेम. No “X की की” stutter is left.
  SSH keys and data-table keys stay की.
- **In-game sample text in English:** the four serverExtras chat examples, “[Server]”, the
  join-line example, the supporter join message, and the welcome placeholder and starter text.
- **One spelling per word:** वर्शन → वर्ज़न (40), गलत → ग़लत (17), सिमुलेशन → सिम्युलेशन (9),
  ग्रेविटी → ग्रैविटी, वॉर्डन → वार्डन, सेलेक्ट → सिलेक्ट, फ़ेवरिट → फ़ेवरेट, “घं” → घंटे.
- **Loanword plurals:** बॉट्स → बॉट (16), मैप्स → मैप (the page name and tab). The game folder is
  “maps फ़ोल्डर”.
- **संपर्क → कनेक्ट** (34): “… से कनेक्ट नहीं हो सका / हो पा रहा”, “… से कनेक्शन टूट गया”.
- **Bookish and misleading words:** नॉलेज → मैप/बॉट की जानकारी (13), अनपेक्षित → अनजान/गड़बड़ (6),
  अतिरिक्त → एक्स्ट्रा, सम्मान देना → VIP मानें/चालू करें, असली → ओरिजिनल / सही कलर कोड, फ़ालतू,
  वैकल्पिक, विज्ञापन.
- **Errors are एरर**, never ग़लती: health plugin errors, compile errors, run-time errors.
- **“One” (a thing) is never bare किसी को:** about 15 strings in getMore, community, spray, sounds,
  misc, creatures, editor and plugins now name the thing.
- **Gender:** SteamID is feminine everywhere (players, sharing). सर्विस states are feminine. The
  user-gender forms “नए हैं?”, “कितने सटीक हैं”, “समझ गया”, “मरा हुआ” and the subjectless “जा रहे
  हैं / खेल रहे हैं” were fixed.
- **Mode blurbs:** mods desc.* now matches the game file (फ़्री AWP, गन). “XP सहेजा जाता है” is used in
  both.
- **Node catalog** (helper): “और N और” 16, “हाँ, जब” 6, गुणा → कितने गुना 23, आम तौर जैसा → हमेशा की
  तरह 12, सेव → सहेज 13, and bare-postposition titles 7.
- **Rules search examples:** “ग्रैविटी” या “एम्मो” now match the setting names. The other examples
  (डिफ़िकल्टी, हथियार, राउंड, रीस्पॉन, समय) already did.
