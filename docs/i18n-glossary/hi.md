# Hindi (hi) glossary

AMX Mod X code: `hi`. Readers: Indian CS 1.6 players (cyber-café LAN generation, college LAN
players, private-server hosts). Started 2026-12-05 (batch 2 prep); terms settled by the first
translator the same day.

## Notes for translators

- **Script: Devanagari, not Hinglish.** Indian players chat in Hinglish (Hindi in Latin letters)
  and many use the app in English, but a Hindi translation is read in Devanagari, the way Android,
  Windows and games' Hindi versions show it. Someone who prefers Latin letters picks English.
- **Register: everyday Hindustani**, not शुद्ध (Sanskritized) Hindi. Where players say the English
  word, write it in Devanagari: सर्वर, मैप, बॉट, सेटिंग्स, प्लगइन, अपडेट, डाउनलोड (not परिसेवक,
  मानचित्र, स्वचालित खिलाड़ी). Native words where they're the everyday ones: खेल/गेम, खिलाड़ी,
  सहेजें, हटाएँ, रद्द करें.
- **Address: आप**, as Indian apps and games do; short and friendly verbs (चुनें, फिर से कोशिश
  करें). Not तुम (sounds rude in UI), not तू. One exception: the invite text the user
  sends to friends (friends:invite.*, vlan.intro, tailscale.intro) uses तुम forms, as friends write.
- **Buttons, tabs, menu items**: short imperative or noun: सहेजें, रद्द करें, हटाएँ, फिर से शुरू
  करें, जुड़ें. Busy labels: सहेजा जा रहा है…, लोड हो रहा है…
- **Typography**: sentences end with the पूर्ण विराम "।"; "?" and "!" as in English. Latin digits
  0-9 (not ०१२). Nukta for loan sounds, consistently: फ़ (f), ज़ (z) (फ़ाइल, फ़्लैश, ज़ोंबी).
  Quotes “…”. A space before and after Latin words and numbers.
- Gender: Hindi verbs agree with the subject's gender; the user's gender is unknown, so use
  forms that don't show it (आप + imperatives, passive "सहेजा गया", noun phrases), not "आप जुड़
  गए"/"गई". Things have grammatical gender: मैप (m), सेटिंग (f), फ़ाइल (f), सर्वर (m).
- **Plurals**: one/other (0 and 1 take "one"): `key_one`, `key_other`.
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names, CT/T, AWP.
- **In game**: the game can't shape Devanagari (notes/I18N-SCRIPTS.md), so Hindi players get the
  game in English. `loner_hi.txt` holds only the keys the app reads (`GMS_*` and the
  mode/add-on/preset texts). No bot chat lines.

## Tone and typography (settled by the first translator, 2026-12-05)

- **Voice**: friendly, plain, short, like Indian gaming apps (Hinglish words in Devanagari, Hindi
  grammar). आप forms, never तुम/तू. No कृपया on buttons; only in real requests ("कृपया" sparingly).
- **Statements**: "सहेजा गया।", "सर्वर शुरू हो गया।", "मैप नहीं मिला।". Help under a setting
  says what it does ("बॉट चैट का जवाब देते हैं।"), never an order. Tooltips the same.
- **Requests**: polite imperative with -एँ/-ें: "फिर से कोशिश करें।", "पहले मैप चुनें।".
- **Errors**: "X नहीं हो सका ({{reason}})" / passive "सहेजा नहीं जा सका ({{reason}})",
  "ऐप से कनेक्ट नहीं हो सका।". Not "माफ़ कीजिए" on every line.
- **Questions** (confirm dialogs): "“{{name}}” हटाएँ?", "बदलाव छोड़ दें?".
- **Full stop**: "।" (U+0964) glued to the last word, a space after it. A sentence ending in a
  Latin token or placeholder still takes "।" ("मैप de_dust2 तैयार है।"). Titles, buttons and
  labels without a full stop in English get none.
- **Spaces**: one space around Latin words, numbers and placeholders; none between a placeholder
  and punctuation/brackets ("({{reason}})"). Units "5 सेकंड", "200 MB", "60 fps", "40%".
- **Busy labels** end with "…" (U+2026): सहेजा जा रहा है…, लोड हो रहा है…, शुरू हो रहा है…,
  इंस्टॉल हो रहा है…. Where the code adds "…" itself, don't add one.
- **Quotes**: UI names, quoted labels and typed things in “…”: “सेटिंग्स > ऐप” खोलें, “सहेजें”
  दबाएँ, “{{name}}” हटाया गया. Menu paths “A > B” (in markup texts `&gt;`). Map and game names
  need no quotes (de_dust2, Condition Zero).
- **Inserted names**: Hindi postpositions are separate words, so the name itself never changes,
  but avoid verbs/adjectives agreeing with an unknown name's gender: put a noun in front ("मैप
  {{map}}", "गेम {{game}}", "मोड {{mode}}", "खिलाड़ी {{name}}") so the verb agrees with that noun,
  or use a colon form "हटाया गया: {{name}}".
- **The user's gender**: never "आप तैयार हो गए/गई", "आप अकेले/अकेली"; use आप + present/imperative,
  passive, or noun forms ("आपका सर्वर", "स्वागत है", "अकेले खेलें" as imperative is fine).
- **Colon**: ASCII ": " ("वजह: {{reason}}").
- **Lists**: `listSep` ", ", `listLastSep` " और ", `sentenceSep` " ".
- **Numbers without a plural key**: colon form or unit ("खिलाड़ी: {{n}}", "{{n}} सेकंड").
- **Plurals**: `_one` and `_other`; 0 and 1 are "one" (Hindi says "0 बॉट", "1 फ़ाइल"). Most
  loanwords don't change (बॉट, मैप, राउंड, सर्वर, खिलाड़ी, मिनट, सेकंड, दिन); native/feminine
  ones do: फ़ाइल/फ़ाइलें, चीज़/चीज़ें, घंटा/घंटे, बार (times) same, ग़लती/ग़लतियाँ, समस्या/समस्याएँ.
  Ordinals: `_ordinal_other` only, written so no gendered -वाँ/-वीं suffix is needed: "वेव
  {{count}}", "#{{count}}", "{{count}}. स्थान".
- **Dates/times**: "5 मिनट पहले", "अभी-अभी", "कल". Digits 0-9 only.
- **Nukta** always: फ़ाइल, फ़्लैश, फ़ोल्डर, ज़ोन, ज़ोंबी, फ़्री, ग़लत.
- **Chandrabindu** in -एँ imperatives and plurals: हटाएँ, चुनें, जोड़ें, फ़ाइलें, जगहें.
- **Key names** (`common:keyNames.*`): Indian keyboards print English labels: Ctrl, Shift, Alt,
  Tab, Enter, Esc, Delete, Backspace, Space, Home, End, Page Up/Down, F1… keep them; mouse
  buttons लेफ़्ट क्लिक / राइट क्लिक / मिडिल क्लिक / Mouse4 / Mouse5; wheel माउस व्हील.
- Radio lines, announcer lines and Half-Life soundtrack titles stay English; bot command
  examples (go b, rush a) stay English.

## CS gameplay

| English | हिन्दी | Notes |
|---|---|---|
| round | राउंड | |
| match | मैच | |
| map | मैप | (m) |
| mode / game mode | मोड / गेम मोड | |
| bot | बॉट | (m) |
| difficulty | कठिनाई / डिफ़िकल्टी | Easy आसान, Normal नॉर्मल, Hard मुश्किल, Expert एक्सपर्ट |
| Terrorists / T | टेररिस्ट / T | |
| Counter-Terrorists / CT | काउंटर-टेररिस्ट / CT | |
| team / side | टीम / साइड | |
| player | खिलाड़ी | |
| bomb / C4 | बम / C4 | |
| plant / defuse | बम प्लांट करना / डिफ़्यूज़ करना | |
| bomb site | बम साइट / A साइट | |
| hostage | होस्टेज (बंधक) | rescue बचाना |
| kill / death / assist | किल / डेथ / असिस्ट | K/D kept; killed by X: X ने मारा |
| headshot | हेडशॉट | |
| spawn / respawn | स्पॉन / रीस्पॉन | spawn point स्पॉन पॉइंट, spawn protection स्पॉन प्रोटेक्शन |
| revive (Last Stand, BR) | रिवाइव करना (ज़िंदा करना) | never रीस्पॉन |
| knocked down / bleed out | नॉक डाउन / खून बहकर मरना | Downed गिरा हुआ |
| buy / buy menu / buy zone / buy time | खरीदें / बाय मेन्यू / बाय ज़ोन / बाय टाइम | |
| money | पैसे | |
| freeze time / round time / time limit | फ़्रीज़ टाइम / राउंड टाइम / टाइम लिमिट | |
| friendly fire / team kill | फ़्रेंडली फ़ायर / टीम किल | |
| knife | नाइफ़ (चाकू) | knife round नाइफ़ राउंड |
| primary / pistol / rifle / SMG / shotgun | प्राइमरी / पिस्टल / राइफ़ल / SMG / शॉटगन | |
| AWP / Deagle | AWP / डीगल | |
| grenade / HE / flashbang / smoke | ग्रेनेड / HE / फ़्लैश / स्मोक | |
| armor / Kevlar + helmet | आर्मर / आर्मर + हेलमेट | |
| defuse kit | डिफ़्यूज़ किट | |
| bunnyhop / camp / rush | बनी हॉप (bhop) / कैंप करना / रश | |
| lurk / roam | लर्क / रोम | |
| eco / force buy / clutch | इको / फ़ोर्स बाय / क्लच | |
| half-time / ready / pause / draw | हाफ़-टाइम / रेडी / पॉज़ / ड्रॉ | |
| spray (logo) | स्प्रे | |
| warmup / overtime | वॉर्म-अप / ओवरटाइम | |
| scoreboard | स्कोरबोर्ड | |
| spectate / spectators | स्पेक्टेट करना / स्पेक्टेटर | |
| ping / AFK | पिंग / AFK | |
| cheater | चीटर / हैकर | closet चुपके से चीट करने वाला, rage खुलेआम चीटर |
| aimbot / wallhack / triggerbot / spinbot | aimbot / wallhack / triggerbot / spinbot | kept Latin |
| no recoil / no spread / backtrack | नो रिकॉइल / नो स्प्रेड / backtrack | |
| god mode / noclip | गॉड मोड / noclip | |
| rock the vote / nominate / rtm | मैप वोट (rtv) / मैप नॉमिनेट करना / मोड वोट (rtm) | |
| radio | रेडियो | radio lines kept English |
| zombie modes | ज़ोंबी मोड | Zombie Plague kept |
| demo / record | डेमो / डेमो रिकॉर्ड करना | HLTV demo HLTV डेमो |
| teabag | टीबैग | |
| tilt / noob | टिल्ट / नूब | |
| regular (player) | रेगुलर खिलाड़ी | |
| lobby | लॉबी | |

## The app

| English | हिन्दी | Notes |
|---|---|---|
| Play (page / button) | खेलें | start a game गेम शुरू करें |
| Settings | सेटिंग्स | |
| Rules (page) | नियम | |
| Fun & effects | फ़न और इफ़ेक्ट्स | |
| Mods (page) | मॉड्स | |
| Get more | और पाएँ | |
| Moderation | मॉडरेशन | reports, bans, mutes |
| Players / Admins | खिलाड़ी / एडमिन | |
| server / dedicated server | सर्वर / डेडिकेटेड सर्वर | (m) |
| host (verb / person) / hosting | होस्ट करना / होस्ट / होस्टिंग | |
| machine (rented Linux) | मशीन | |
| setup / Run full setup / Repair | सेटअप / पूरा सेटअप चलाएँ / ठीक करें | |
| defaults / Restore defaults | डिफ़ॉल्ट / डिफ़ॉल्ट वापस लाएँ | |
| preset | प्रीसेट | |
| add-on / plugin / mod | ऐड-ऑन / प्लगइन / मॉड | |
| rotation / map rotation | रोटेशन / मैप रोटेशन | |
| Quick bar | क्विक बार | |
| nav file / learn a map | nav फ़ाइल / बॉट को मैप सिखाना | |
| waypoint / sprite / player model | वेपॉइंट / स्प्राइट / प्लेयर मॉडल | |
| texture pack / sound pack | टेक्सचर पैक / साउंड पैक | |
| round-end music / track | राउंड-एंड म्यूज़िक / ट्रैक | |
| kick / ban / unban / mute / gag | किक / बैन / अनबैन / म्यूट / चैट बंद (gag) | mute kinds चैट / वॉइस / चैट और वॉइस |
| slay / slap / freeze | स्ले (मार देना) / थप्पड़ (slap) / फ़्रीज़ | |
| roles: Owner, Admin, Moderator, VIP, helper | ओनर, एडमिन, मॉडरेटर, VIP, हेल्पर | role रोल |
| phone panel | फ़ोन पैनल | |
| sign in / out | साइन इन / साइन आउट | |
| update / Update available | अपडेट / अपडेट उपलब्ध है | |
| personality | पर्सनैलिटी | |
| model (AI) / AI agent | मॉडल / AI एजेंट | |
| token | टोकन | |
| port / router / firewall / relay | पोर्ट / राउटर / फ़ायरवॉल / रिले | |
| invite | इनवाइट / न्योता | |
| player slots / reserved slot | प्लेयर स्लॉट / रिज़र्व स्लॉट | |
| Save / Cancel / Close / Back / Apply / OK | सहेजें / रद्द करें / बंद करें / वापस / लागू करें / ठीक है | |
| Undo / Redo | अनडू / रीडू | |
| Try again / Refresh / Reset | फिर से कोशिश करें / रीफ़्रेश करें / रीसेट करें | Refresh reloads; Reset puts back |
| Remove / Delete | हटाएँ / डिलीट करें | हटाएँ takes off a list (files stay); डिलीट करें deletes |
| Install / Reinstall / Uninstall | इंस्टॉल करें / फिर से इंस्टॉल करें / अनइंस्टॉल करें | |
| Enable / Disable / On / Off | चालू करें / बंद करें / चालू / बंद | |
| Show / Hide / Sort / Filter | दिखाएँ / छिपाएँ / क्रम से लगाएँ (sort) / फ़िल्टर | |
| Search / Copy / Paste / Open / Rename | खोजें / कॉपी करें / पेस्ट करें / खोलें / नाम बदलें | |
| Import / Export | इम्पोर्ट करें / एक्सपोर्ट करें | |
| Loading… / Saving… / Working… | लोड हो रहा है… / सहेजा जा रहा है… / काम चल रहा है… | |
| Leave them (discard changes) | बदलाव छोड़ दें | |
| Lost track of X | X की स्थिति अब पता नहीं चल रही | |
| Join password / RCON password | जॉइन पासवर्ड / RCON पासवर्ड | |
| start options | शुरू करने के विकल्प | |
| listed / unlisted | लिस्ट में दिखता है / लिस्ट में नहीं | Listed on Steam Steam पर लिस्टेड |
| public address | पब्लिक पता | |
| activity log | गतिविधि लॉग | |
| Shared control | साझा कंट्रोल | |
| Who can join | कौन जुड़ सकता है | |
| Health (tab) | हेल्थ | |
| Overview | ओवरव्यू | (radar overview image too) |
| My library | मेरी लाइब्रेरी | |
| Find servers | सर्वर खोजें | |
| report (by a player) / report (generated) | रिपोर्ट | |
| crash | क्रैश | |
| tick rate | tickrate | |
| fast downloads / mirror | फ़ास्ट डाउनलोड / मिरर | |
| tunnel | टनल | |
| SSH key / private key / public key / fingerprint | SSH की / प्राइवेट की / पब्लिक की / फ़िंगरप्रिंट | |
| stats & ranks | आँकड़े और रैंक | stats स्टैट्स in short labels |
| donate / supporter | डोनेट / सपोर्टर | |
| claim (a server) | क्लेम करना (मालिकाना हक़ साबित करना) | claim token क्लेम टोकन |
| HLTV broadcast / delay | HLTV ब्रॉडकास्ट / डिले | |
| folder / file / path | फ़ोल्डर / फ़ाइल / पाथ | |
| download / upload / share | डाउनलोड / अपलोड / शेयर | |
| preview | प्रीव्यू | |
| warning / problem / note | चेतावनी / समस्या / नोट | |
| skin | स्किन | |
| AI Conversation | AI बातचीत | feature name (feature-names.md) |

## Mode names

क्लासिक · Deathmatch · फ़्री फ़ॉर ऑल · Gun Game (टीम / सोलो) · मैच (5v5) · नाइफ़ अरीना · सिर्फ़ पिस्टल ·
सिर्फ़ डीगल · सिर्फ़ AWP · ग्रेनेड वॉर · Surf · छुपन-छुपाई (Hide and Seek) · Kreedz · Jailbreak · फ़न ·
रेसिंग · Last Stand · Battle Royale (डुओ / स्क्वॉड). Kept in English: Scoutz & Knivez, Zombie Plague
(Advanced), Zombie Escape, Gun Game, Deathrun, Base Builder, Paintball, SoccerJam, SuperHero,
Warcraft 3, Last Stand, Battle Royale, Nemesis, Survivor. Presets and example modes are translated
(Infection संक्रमण · King of the Hill किंग ऑफ़ द हिल · One in the Chamber एक गोली · Juggernaut जगरनॉट).

## Bot styles (games:botStyle)

Original ओरिजिनल · Newbie lobby नौसिखियों की लॉबी · Pub server पब सर्वर · Mixed lobby मिक्स लॉबी ·
LAN party LAN पार्टी · Matchmaking मैचमेकिंग · Old-timers पुराने खिलाड़ी · Veterans वेटरन ·
Locked in पूरे फ़ोकस में · Gods गॉड्स · Hackers हैकर्स. Occasional hacker कभी-कभार कोई हैकर.

## Feature names (feature-names.md)

Game Mode Studio गेम मोड स्टूडियो · Studio स्टूडियो · Creature Studio क्रीचर स्टूडियो · Plugin
Studio प्लगइन स्टूडियो · Game Mode Menu गेम मोड मेन्यू · Tools टूल्स · Map viewer मैप व्यूअर · Radar
maker रडार मेकर · Spray maker स्प्रे मेकर · Nav fixer nav फ़िक्सर · Callouts कॉलआउट्स · Crosshair &
config क्रॉसहेयर और कॉन्फ़िग · Replay रीप्ले · Demo(s) डेमो · Timeline टाइमलाइन · Custom Event कस्टम
इवेंट · Community कम्युनिटी · Add-ons ऐड-ऑन · Presets प्रीसेट · Kit किट (defuse kit डिफ़्यूज़ किट,
turret kit टरेट किट) · Badges बैज. Indian players and software use these English words;
they're written in Devanagari, nothing stays Latin except nav.
Other tools: Map doctor मैप डॉक्टर · Map simulator मैप सिम्युलेटर · Bot people बॉट किरदार ·
Textures & models टेक्सचर और मॉडल. Tools groups (renamed in 1.2, the new ones not translated yet):
Studios · Test & fix · Map extras · Watch · Customize · Share शेयर करें.

## Map editor

brush ब्रश · face फ़ेस · entity एंटिटी (point / brush entity पॉइंट एंटिटी / ब्रश एंटिटी, world brush
वर्ल्ड ब्रश) · key / value की / वैल्यू · classname, WAD, pointfile kept · texture टेक्सचर · prefab
प्रीफ़ैब · visgroup विज़ग्रुप · grid ग्रिड · snap स्नैप · vertex वर्टेक्स · shear शियर (तिरछा करें) ·
extrude एक्सट्रूड · hollow खोखला करें · carve काटकर निकालें (carve) · clip क्लिप · merge मर्ज · Group /
Ungroup ग्रुप बनाएँ / ग्रुप तोड़ें · Tie to entity एंटिटी से जोड़ें · Move to world वर्ल्ड में वापस ·
Isolate सिर्फ़ यही दिखाएँ · Transform ट्रांसफ़ॉर्म · Duplicate डुप्लिकेट · Top / Front / Side ऊपर / सामने /
साइड · 2D views 2D व्यू · pane पैन · dock / float डॉक / फ़्लोट · Inspector इंस्पेक्टर · Outline आउटलाइन ·
Content browser कंटेंट ब्राउज़र · Checks जाँच · compile कंपाइल · Playtest टेस्ट खेलें · Publish पब्लिश ·
leak / leak line लीक / लीक लाइन · cordon कॉर्डन · set off (trigger) चालू करना (Sets off चालू करता है ·
Set off by इससे चालू) · texture lock टेक्सचर लॉक · pick up (texture) टेक्सचर उठाएँ · paint पेंट ·
shift / scale / turn खिसकाएँ / स्केल / घुमाएँ · justify / fit अलाइन / फ़िट · roll / pitch / yaw kept as
रोल / पिच / यॉ · tools Select चुनें · Move खिसकाएँ · Rotate घुमाएँ · Scale स्केल · Vertex वर्टेक्स · Box
बॉक्स · Clip क्लिप · Entity एंटिटी · Texture टेक्सचर · Measure नापें · render modes Textured टेक्सचर
सहित · Flat सादा रंग · Wireframe वायरफ़्रेम · Collision कोलिज़न · cylinder/cone/sphere/arch/torus
सिलेंडर/कोन/गोला/आर्च/टोरस · wedge वेज · Fit (zoom) फ़िट करें · budget बजट · precache प्रीकैश ·
Fast/Normal/Final compile फ़ास्ट/नॉर्मल/फ़ाइनल.

## Game Mode Studio

node नोड · pin पिन · wire वायर · flow (exec) फ़्लो (फ़्लो पिन) · Event Graph इवेंट ग्राफ़ · Function
फ़ंक्शन · Pure Function प्योर फ़ंक्शन · Macro मैक्रो · Custom Event कस्टम इवेंट · variable / local variable
वेरिएबल / लोकल वेरिएबल · struct स्ट्रक्ट · enum enum · array ऐरे · Map (collection) Map (Latin, never मैप:
Map में जोड़ें) · Set (collection) Set · data table डेटा टेबल · Timeline टाइमलाइन · key (Timeline) की ·
track ट्रैक · tangent टैंजेंट · Ease In/Out धीरे शुरू / धीरे खत्म · Promote to Variable वेरिएबल बनाएँ ·
Collapse to Function/Macro फ़ंक्शन / मैक्रो में समेटें · reroute रीरूट पॉइंट · comment कमेंट · snippet
स्निपेट · breakpoint ब्रेकपॉइंट · debugger डीबगर · cast कास्ट · component कंपोनेंट · scope स्कोप ·
Compile कंपाइल · Test run टेस्ट रन · Quick check / Full check जल्दी जाँच / पूरी जाँच · Make it mine
अपनी कॉपी बनाएँ.
Node titles: events say what happened (Round Started राउंड शुरू हुआ · Player Killed खिलाड़ी मारा गया ·
Bomb Planted बम प्लांट हुआ); actions a verb (Set X X सेट करें · Give X X दें · Spawn X X स्पॉन करें ·
Remove X X हटाएँ · Find X X खोजें); getters a noun (Health Of …की हेल्थ); questions end with "?"
(Is Alive ज़िंदा है? · Is Bot बॉट है? · Is Valid वैलिड है?).
Branch ब्रांच · Delay डिले · Sequence सीक्वेंस · Do Once एक बार करें · Do N N बार करें · Gate गेट ·
Flip Flop फ़्लिप फ़्लॉप · For Each हर एक के लिए (For Each Player हर खिलाड़ी के लिए) · For Loop / While
Loop For लूप / While लूप · Switch on X X के हिसाब से · Select चुनें · Compare तुलना करें · And / Or /
Not AND / OR / NOT · Random Number रैंडम नंबर · Clamp सीमा में रखें · Lerp, Alpha, Min, Max, Delta kept ·
Print String टेक्स्ट प्रिंट करें · Make / Break Vector वेक्टर बनाएँ / वेक्टर तोड़ें · Dot / Cross Product
डॉट प्रोडक्ट / क्रॉस प्रोडक्ट · Nearly Equal लगभग बराबर · Map Range रेंज बदलें · On Tick हर टिक पर.
Pins: True / False सही / ग़लत (true/false values) · Then फिर · Each हर बार · Break लूप तोड़ें · Index इंडेक्स ·
Found मिला · Not Found नहीं मिला · None कुछ नहीं · Done / Completed पूरा हुआ · Result नतीजा · Value वैल्यू ·
Success सफल · Failure reason फ़ेल होने की वजह · Who कौन · Item (array) आइटम (एलिमेंट) · Loop Body लूप बॉडी ·
Default डिफ़ॉल्ट.
Short labels by sense: Round (math) राउंड ऑफ़ vs राउंड (CS) · Round down/up नीचे/ऊपर राउंड करें ·
Truncate दशमलव हटाएँ · Volume (sound) वॉल्यूम vs ज़ोन (trigger volume ट्रिगर ज़ोन) · Pitch (sound) पिच
(सुर) vs पिच (ऊपर-नीचे का कोण) · Clear साफ़ करें · Key की · Times कितनी बार · Normal (vector) नॉर्मल
वेक्टर vs नॉर्मल (difficulty) · Dot (product) डॉट प्रोडक्ट · Cross (product) क्रॉस प्रोडक्ट.
Stock help: "Runs this node." यह नोड चलाता है। · "Goes on when it's done." पूरा होने पर आगे बढ़ता है। ·
"Leave it empty to use the setting." सेटिंग वाली वैल्यू के लिए खाली छोड़ें। · "A wire into the pin of the
same name is used instead." उसी नाम के पिन में वायर जुड़ा हो तो उसकी वैल्यू ली जाती है। · "Needs a
wire." वायर ज़रूरी है। · "Pick one: a, b." एक चुनें: a, b। · "Optional." ज़रूरी नहीं। · "A number from A
to B." A से B तक का नंबर। Node titles named in help text go in “…”.
Components: capture point कैप्चर पॉइंट · safe zone / shrinking zone सेफ़ ज़ोन / छोटा होता ज़ोन · loot
container लूट बॉक्स · wave spawner वेव स्पॉनर · extraction point एक्सट्रैक्शन पॉइंट · perk पर्क ·
modifier मॉडिफ़ायर · interactable इंटरैक्ट होने वाली चीज़ · projectile प्रोजेक्टाइल · turret टरेट.

## Community, creatures, spray, bot people

creation क्रिएशन · Browse / Installed / Publish / Yours ब्राउज़ करें / इंस्टॉल किए हुए / पब्लिश करें /
आपके · Try it आज़माएँ · package पैकेज · list / unlist लिस्ट करें / लिस्ट से हटाएँ · remix रीमिक्स ·
credits / permissions क्रेडिट / अनुमतियाँ · cover card कवर कार्ड · Works with bots बॉट के साथ चलता है ·
Checked with bots बॉट के साथ जाँचा गया · Featured फ़ीचर्ड · Made with Loner-Strike Loner-Strike से
बना · Must fix ठीक करना ज़रूरी · Worth a look देखने लायक · maker मेकर (बनाने वाला) · ported पोर्ट किया
हुआ. GameBanana's own UI words stay English.
Creatures: creature क्रीचर · type टाइप · built in बिल्ट-इन · template टेम्पलेट · wave वेव (वेव 3) · boss
बॉस · tier टियर · enrage गुस्से में आना (enrage) · aggression आक्रामकता · Hunt / Guard / Patrol / Wander /
Stand still / Keep away शिकार / पहरा / गश्त / घूमना / खड़े रहना / दूरी रखना · home range इलाका · tint
रंगत · flee भागना · Half-Life creatures headcrab हेडक्रैब · houndeye हाउंडआई · vortigaunt वॉर्टिगॉन्ट ·
gargantua गार्गेंटुआ · bullsquid बुलस्क्विड · snark स्नार्क · barnacle बार्नेकल · templates Zombie ज़ोंबी ·
Runner रनर · Brute ब्रूट · Spitter स्पिटर · Assassin हत्यारा (Assassin) · Soldier सैनिक · Turret टरेट.
Spray maker: design डिज़ाइन · layer लेयर · sticker स्टिकर · canvas कैनवस · lettering लिखावट · one color /
full color एक रंग / फ़ुल कलर · opacity अपारदर्शिता (opacity) · YOUR TAG आपका टैग.
Bot people: trait गुण · fixed / random तय / रैंडम · weight वज़न · regular रेगुलर · play styles
Rusher रशर · Roamer रोमर · Lurker लर्कर · Careful सावधान · Camper कैंपर · Knifer नाइफ़र · Nade thrower
ग्रेनेड फेंकने वाला · Ex-clan pro पूर्व क्लैन प्रो.

## Map tools, crosshair, demos

Nav fixer: link लिंक (one way / both ways एक तरफ़ / दोनों तरफ़) · drop ड्रॉप (गिरने की ऊँचाई) · area एरिया ·
island अलग-थलग एरिया · Crouch क्राउच · Jump जंप · Precise सटीक · No jump जंप नहीं · hiding spot छिपने
की जगह · camp spot कैंप स्पॉट · sniper spot स्नाइपर स्पॉट · hold point होल्ड पॉइंट · sightlines नज़र की
लाइनें · wallbangs वॉलबैंग · cover कवर.
Callouts: Paint / Erase पेंट / मिटाएँ · floor (story) मंज़िल. Map doctor: Fix all safe सब सुरक्षित ठीक करें ·
download list (.res) डाउनलोड लिस्ट. Simulator: fights फ़ाइट · fall गिरना · stuck फँसना · choke point चोक
पॉइंट · median मीडियन. Radar maker: overview ओवरव्यू (रडार इमेज). Crosshair & config: crosshair
क्रॉसहेयर · sensitivity / zoomed सेंसिटिविटी / ज़ूम पर · raw input raw input · fast weapon switch फ़ास्ट
वेपन स्विच · walk quietly धीरे चलना. Demos: Watch देखें · Cut short बीच में खत्म करें. Replay: recording
रिकॉर्डिंग · bot thoughts बॉट के विचार · heat map हीट मैप · layers लेयर · camera Orbit / Fly / Top-down
ऑर्बिट / फ़्लाई / ऊपर से.

## In game (loner_hi.txt)

Only the keys the app reads (GMS_*, GM_MODE_*, GM_ADDON_*, GM_PRESET_*); the rest stays English in
game. On / Off चालू / बंद. Setting values "5 सेकंड", multipliers "1.5x".

## More terms (settled by the helpers, 2026-12-05)

- **आप + habitual/progressive** (आप ... करते हैं, कर सकते हैं, कर रहे हैं) is the generic honorific Indian apps use and stays; perfective or adjectival forms that show the user's gender (आप जुड़ गए/गई, अकेले/अकेली, तैयार) are avoided: passive, imperative or noun forms instead.
- "Get X" node titles: X पढ़ें; getter titles keep a noun in front (खिलाड़ी की हेल्थ).

| English | हिन्दी | Notes |
|---|---|---|
| Leave it empty to use the setting. | सेटिंग वाली वैल्यू के लिए खाली छोड़ें। | stock pin help |
| X prints what it gives to the server console. | “X” जो देता है, वह सर्वर कंसोल पर प्रिंट होता है। | event example |
| When a round starts, X is read and printed… | राउंड शुरू होने पर “X” पढ़ा जाता है और सर्वर कंसोल पर प्रिंट होता है। | getter example |
| X: an entity (a thing in the map). | X: एक एंटिटी (मैप में कोई चीज़)। | type help |
| a position or direction (X, Y, Z) | एक पोज़िशन या दिशा (X, Y, Z) |
| angles in degrees | डिग्री में कोण |
| Getter titles "X Of" | खिलाड़ी की हेल्थ, खिलाड़ी की टीम, खिलाड़ी का नाम… | noun in front, not bare "की हेल्थ" |
| Get Transform / Get Entity Transform | ट्रांसफ़ॉर्म पढ़ें / एंटिटी का ट्रांसफ़ॉर्म पढ़ें | "Get X" = X पढ़ें |
| Trigger Volume / Volume (trigger) | ट्रिगर ज़ोन / ज़ोन | sound Volume = वॉल्यूम |
| Begin / End Overlap | ओवरलैप शुरू / ओवरलैप खत्म |
| Normal (vector, hit normal) | नॉर्मल वेक्टर / हिट नॉर्मल |
| Spawn collision choices | हमेशा स्पॉन करें, टकराव अनदेखा करें · पास की जगह आज़माएँ, पर स्पॉन ज़रूर करें · पास की जगह आज़माएँ, फिर भी रुकावट हो तो स्पॉन न करें · रुकावट हो तो स्पॉन न करें · हर N सेकंड में दोबारा कोशिश, ज़्यादा से ज़्यादा M बार | Unreal names kept in brackets |
| At entity / At position / Local offset / Rotation offset | एंटिटी पर / पोज़िशन पर / लोकल ऑफ़सेट / रोटेशन ऑफ़सेट |
| Spawned / Failed / Success / Moved / Failure reason | स्पॉन हुआ / फ़ेल हुआ / सफल / खिसकाया गया / फ़ेल होने की वजह |
| Key (data table, Map collection) / Keys | की / कीज़ | key=value settings lists = सेटिंग्स (key=value); never write “X की की” |
| entity keys (map editor) | की-वैल्यू (a single key: की) | “एंटिटी के की-वैल्यू” |
| keyboard key | बटन (never की) | key set / keys sheet / shortcuts = शॉर्टकट सेट / शॉर्टकट शीट / शॉर्टकट; “(~ बटन)” |
| key (timeline) | कीफ़्रेम | |
| Holds (array/map element type) | रखता है |
| Casting "As X" | X के रूप में |
| Who (enum/param) / Only these | कौन / सिर्फ़ ये |
| Personality influence | पर्सनैलिटी का असर |
| Bots: X | बॉट: X | Bots node family titles |
| Knocked down / Downed | नॉक डाउन / गिरा हुआ | revive = रिवाइव |
| Cooldown / ability | कूलडाउन / एबिलिटी |
| Radio lines, announcer lines, HL soundtrack titles | kept English; prefix रेडियो: / अनाउंसर: |
| Player Used (func_button) vs Player Pressed Button | खिलाड़ी ने इस्तेमाल किया / खिलाड़ी ने बटन दबाया |
| Stop Timer / Stop Timers / Clear Timer | टाइमर रोकें / सारे टाइमर रोकें / टाइमर साफ़ करें |
| Limits setting "Player Command uses a second" | खिलाड़ी कमांड प्रति सेकंड | studio.json limits.command_rate has "Player Command प्रति सेकंड": align to node title खिलाड़ी कमांड |
| Playtest (button) | टेस्ट खेलें | as editor glossary; in sentences the noun प्लेटेस्ट |
| Get {{name}} (Get Variable node) | {{name}} पढ़ें | Get Variable = वेरिएबल पढ़ें; in prose the node names are quoted: “पढ़ें” नोड, “सेट करें” नोड |
| Then {{n}} / Out {{n}} (Sequence / Multi Gate pins) | फिर {{n}} / आउट {{n}} |
| Call {{name}} / Set Timer by {{name}} | {{name}} कॉल करें / {{name}} से टाइमर सेट करें |
| Details (Studio panel) | डिटेल्स | My mode मेरा मोड |
| row (data table) | रो (f, no plural change) | column कॉलम; node titles “रो पढ़ें”, “हर रो के लिए” |
| Quick add | क्विक ऐड |
| Frame (camera, verb) | फ़्रेम करें | sprite frame (noun) फ़्रेम |
| pick / picked (= select) | चुनें / चुना हुआ |
| reach check | पहुँच की जाँच | navfix |
| one way / both ways (link) | एक तरफ़ / दोनों तरफ़ | as glossary |
| bot knowledge (map knowledge) | बॉट की जानकारी / मैप की जानकारी |
| Focus mode | फ़ोकस मोड |
| History & restore | हिस्ट्री और रीस्टोर | Restore button वापस लाएँ |
| seal (cordon) | सील | sky/black आसमान वाली/काली सील |
| hint kinds | कैंप स्पॉट · स्नाइपर स्पॉट · होल्ड पॉइंट · बटन · जंप · क्राउच · बचने वाला ज़ोन · पसंदीदा रास्ता |
| Infection / One in the Chamber / The Quest Giver (example modes) | संक्रमण / एक गोली / काम देने वाला | Gun Game Lite and Rifle Reward kept |
| hidden server (bot training/test) | छिपा सर्वर | server, health, navfix |
| Couldn't reach X | X से कनेक्ट नहीं हो सका | errors; lost connection X से कनेक्शन टूट गया; never संपर्क |
| X isn't there any more | X अब वहाँ नहीं है |
| damaged (file) | खराब |
| unknown X | अनजान X |
| Wipe and rebuild / Rebuild from scratch | मिटाकर दोबारा बनाएँ / शुरू से दोबारा बनाएँ | servers |
| Start fresh / My game (new server "Set it up like") | नए सिरे से शुरू करें / मेरा गेम | servers |
| This network (visibility) | यह नेटवर्क | servers |
| Keep running after I close Loner-Strike | Loner-Strike बंद करने के बाद भी चलता रहे | servers |
| Copy to my game (demos) | मेरे गेम में कॉपी करें | hltv, server |
| History (versions) | हिस्ट्री | backup, editor |
| Daily restart | रोज़ का रीस्टार्ट | serverExtras, servers |
| Rotation & extras | रोटेशन और एक्स्ट्रा | tab |
| Spectators & demos | स्पेक्टेटर और डेमो | tab |
| Website, downloads & Discord | वेबसाइट, डाउनलोड और Discord | tab |
| Security and health (panel) | सिक्योरिटी और हेल्थ | servers |
| People (bot people tab) | किरदार | servers tabs |
| away (AFK) player | AFK खिलाड़ी |
| swear filter / Star it out / Don't send it | गाली फ़िल्टर / स्टार से छिपाएँ / न भेजें | moderation |
| handled (report) | निपटाई गई | moderation |
| application / approved / denied | आवेदन / मंज़ूर / नामंज़ूर | moderation roles |
| Light / Everything included (backup) | हल्का / सब कुछ शामिल | backup |
| Teach bots this map | बॉट को यह मैप सिखाएँ | doctor |
| Lost track (gender-safe) | … की स्थिति अब पता नहीं चल रही | |
| "You can …" | आप … सकते हैं, or passive "… किया जा सकता है" where it reads better | style |
| "Are you sure?" | पक्का? | style |
| fall height ("dropped {{drop}}") | गिरने की ऊँचाई | panels |

## Settled by the validation (2026-12-05)

- **One spelling per word**: वर्ज़न (never वर्शन) · ग़लत / ग़लती (nukta) · ग्रैविटी · वार्डन ·
  सिलेक्ट · फ़ेवरेट · सिम्युलेशन / सिम्युलेटर · घंटे (never the short “घं”) · पूरब (east).
- **Plural loanwords don't change**: बॉट, मैप (never बॉट्स, मैप्स). The Maps page is “मैप”; the game
  folder is “maps फ़ोल्डर”.
- **Gender of tech words**: nav (= nav फ़ाइल) feminine (“nav पढ़ी जा रही है”, “दूसरी nav”); SteamID
  feminine (“उनकी SteamID”); सर्विस feminine (“सेट अप हो रही है”).
- **No helper noun before के/की/का when the code may insert a phrase**: nav mine.* gets the fallback
  “सर्वर”, rules {{mode}} gets “इस मोड”, so “{{server}} के नहीं”, “{{mode}} के लिए”. A helper noun is
  still needed where a verb agrees with a bare name: “मशीन {{host}} रीस्टार्ट हो रही है”,
  “मॉडल {{name}} डाउनलोड हो रहा है…”, “फ़ाइल {{name}} को … वापस लाएँ?”, or the colon form
  “बदला जा रहा है: {{name}}…”.
- **In-game sample text stays English** (the game can't draw Devanagari): server message examples,
  the “[Server]” prefix, join/leave line examples, welcome page starter text and placeholder,
  supporter join message.

| English | हिन्दी | Notes |
|---|---|---|
| error (plugin, compile, run-time) | एरर | ग़लती is a person's mistake |
| map knowledge / bot knowledge | मैप की जानकारी / बॉट की जानकारी | never नॉलेज |
| and {{count}} more | और {{count}} दूसरे | never “और N और” |
| one (a thing, “removing one”) | कोई स्प्रे / कोई चीज़ / किसी ऐड-ऑन को | never bare किसी को (= someone) |
| Dismiss (toast) | बंद करें | |
| Leave (without saving) | निकलें | |
| Got it | ठीक है | |
| Details | डिटेल्स | |
| Strong (personality) | ज़्यादा | Mild हल्का |
| Habits & quirks | आदतें और अजीब हरकतें | |
| Sideways (picture) | आड़ा | |
| honor supporters | सपोर्टर्स का VIP मानें / चालू करें | never सम्मान देना |
| spare PC / extra | एक्स्ट्रा | never फ़ालतू, अतिरिक्त |
| unexpected | अनजान / गड़बड़ (जवाब) | never अनपेक्षित |
| originals (replaced files) | ओरिजिनल फ़ाइलें | असली = genuine |
| Optional | ज़रूरी नहीं | never वैकल्पिक |
| inappropriate (report) | अनुचित | |
| server adverts (chat tips) | सर्वर के टिप्स मैसेज | never विज्ञापन |
| Joining… | कनेक्ट हो रहा है… | |
| orphaned (wire / setting) | लटकता वायर / बची हुई बेकार सेटिंग | |
| dead (player state) | डेड | gender-free |
| Adult (age) / Night owl / Whiner | बड़ा / रात भर जागने वाला / रोंदू | |
| duck / crouch | क्राउच | |
| Moves (navfix) | मूवमेंट | |
| Split (camera layout) | स्प्लिट | |
| Spiral | स्पाइरल | |
| Times (multiplier) / Multiplier | कितने गुना / मल्टीप्लायर | studio nodes |
| "Yes when X" | X हो तो हाँ। | studio nodes |
| Victim (Player Hurt) | घायल खिलाड़ी | Player Killed keeps मरने वाला |
| as usual | हमेशा की तरह | |
| Separator / Pulse / Distort | सेपरेटर / पल्स / डिस्टॉर्ट | studio nodes |
| (wins over the setting) / (separate pins win) | (सेटिंग की जगह) / (अलग पिन को प्राथमिकता) | studio nodes |
| Follow (sticks to) / Follow (NPC escort) | किसके साथ / किसके पीछे | studio nodes |
| Thickness (fog) | कितना घना | studio nodes |

## Settled in the 1.2 tools batch (2026-12-06)

| English | हिन्दी | Notes |
|---|---|---|
| unsaved changes / Don't save | बिना सहेजे बदलाव / न सहेजें | quit dialog lists places after a colon: “इनमें बिना सहेजे बदलाव हैं: {{what}}।” |
| recovery copy / draft | रिकवरी कॉपी / ड्राफ़्ट | Recover वापस लाएँ · Discard छोड़ दें · Untitled बिना नाम |
| compiler words | डिक्लेरेशन, डिफ़ाइन, एलिमेंट, कोट्स, नेस्टिंग, रिकर्शन, असाइनमेंट, डाइमेंशन, स्टेटमेंट, प्रीप्रोसेसर, सिंटैक्स एरर, डिफ़ॉल्ट वैल्यू; deprecated, tag, forward, native, include, const, case, switch, expression, indentation, prototype stay Latin | plugins.diag |
| run-time error | रन-टाइम एरर | |
| stock maps / hidden copy | ओरिजिनल मैप / छिपी कॉपी | test run |
| what.* (studio.check) | फ़ंक्शन, मैक्रो, स्ट्रक्ट, कस्टम इवेंट | start the sentence: {{what}} “{{name}}” में … |

## 2.0 terms

| English | हिन्दी | Notes |
|---|---|---|
| Career | Career | name, never inflected; helper noun if needed (Career मोड, Career पेज) | app-03
| clan / clan tag / clan fund | क्लैन / क्लैन टैग / क्लैन फ़ंड | Fund button फ़ंड | app-03
| night / match night / tonight | रात / मैच की रात / आज रात | rest night आराम की रात; off-night प्रैक्टिस की रात (never rest) | app-03
| Locker room | लॉकर रूम | page/tab name | app-03
| Locker room memory (setting label) | लॉकर रूम की यादें | one fixed label | app-03
| Tryouts / Transfers / roster / roster lock | ट्रायआउट / ट्रांसफ़र / रोस्टर / रोस्टर लॉक | | app-03
| Play it / Watch / Let bots play | खेलें / देखें / बॉट को खेलने दें | one exact label each; shipped Play it = खेलें | app-03
| Get ready (button) | तैयारी करें | | app-03
| Lineup / the five / Tonight's five / bench | लाइनअप / पाँच खिलाड़ी (पाँचों) / आज रात के पाँच / बेंच | | app-03
| scrim / scrim reputation | स्क्रिम (m) / स्क्रिम की साख | | app-03
| form (hot/steady/cold) / morale / mood | फ़ॉर्म (गरम / स्थिर / ठंडा) / मनोबल / मूड | | app-03
| rival / derby nights | राइवल / डर्बी वाली रातें | | app-03
| table (league) / playoffs | टेबल / प्लेऑफ़ | | app-03
| Away (missing nights) / Who's away | गैरहाज़िर / कौन नहीं है | | app-03
| Living world | जीती-जागती दुनिया (lead 16:28) | | app-03
| Match simulation | मैच सिम्युलेशन | Quick तेज़ (lead 16:28) | app-03
| first-week guide / Help | पहले हफ़्ते की गाइड (f) / मदद | Next › आगे › | app-03
| league report | लीग रिपोर्ट | | app-03
| crest | लोगो | | app-03
| Weapon Studio / Class Studio / Skin Studio | वेपन स्टूडियो / क्लास स्टूडियो / स्किन स्टूडियो | pattern of क्रीचर स्टूडियो | app-03
| class / ability / power | क्लास (f) / एबिलिटी / पावर | | app-03
| Match reviews / Quick play / Coach | मैच रिव्यू / क्विक प्ले / कोच | | app-03
| Bot chat (page) / line / section / your lines / Loner-Strike's lines | बॉट चैट (f) / लाइन / सेक्शन / आपकी लाइनें / Loner-Strike की लाइनें | | app-03
| Overlay / overlay key / In-game menu | ओवरले / ओवरले बटन / इन-गेम मेन्यू | keyboard key = बटन | app-06
| Living world presets Focused / Lively / Full (SUPERSEDED: use the correction row फ़ोकस / चहल-पहल / पूरी) | फ़ोकस्ड / चहल-पहल / फ़ुल | settings careerNotify.presets | app-06
| Host (nav hub) › New server | होस्ट › नया सर्वर | quoted paths | app-06
| Get maps & more (nav) | मैप और बहुत कुछ पाएँ | servers:tabs.getMore; app-05 may settle, align | app-06
| Weapon logic node titles On Weapon Fire / On Weapon Hit / On Projectile Land | हथियार से फ़ायर होने पर / हथियार का वार लगने पर / प्रोजेक्टाइल के फटने पर (lead 16:24) | "…पर" form keeps them apart from shipped Weapon Fired / Projectile Hit; nodes-01 please match | app-06
| Set Class (node) / class (f) | क्लास सेट करें | | app-06
| Tactics / plan / Playbook / Saved throws | टैक्टिक्स / प्लान (m) / प्लेबुक / सहेजे गए थ्रो | | app-06
| Game option values (GMS_*_V, game-01; app-05 rules:notes quote them) | On/Off चालू/बंद · Yes/No हाँ/नहीं · None कोई नहीं · Allowed इजाज़त है · Blocked रोक है · No limit कोई लिमिट नहीं · Never कभी नहीं · seconds “30 सेकंड” · (classic ZE) (क्लासिक ZE) · (the game's) (गेम जैसा) · Auto ऑटो · Removed/Kept हटाएँ/रहने दें | game-01
| GMS bots/voice (game-01) | Men and women पुरुष और महिलाएँ: सब पुरुष\|ज़्यादातर पुरुष\|कुछ महिलाएँ\|आधे-आधे\|सब महिलाएँ · Bots remember you बॉट आपको याद रखते हैं · Plan trail प्लान ट्रेल · Talk vs type बोलना या टाइप करना: हमेशा टाइप\|अक्सर टाइप\|थोड़ा बोलना\|पब जैसा\|अक्सर बोलना\|हमेशा बोलना · Mic spammers माइक स्पैमर · How many bots कितने बॉट: बहुत कम\|कुछ\|बहुत सारे · How often they play कितनी बार बजाते हैं: कभी-कभी\|अक्सर\|हर समय · Music on the mic माइक पर म्यूज़िक · Sound spam साउंड स्पैम · Show what voice heard बॉट ने क्या सुना, दिखाएँ · Bots use tactics बॉट टैक्टिक्स इस्तेमाल करें: कभी नहीं\|कभी-कभी\|हमेशा · Bots drive vehicles बॉट गाड़ी चलाएँ: कभी नहीं\|कभी-कभी\|जब भी मौका मिले | game-01
| GMS modes A (game-01) | WC3: Ultimates locked for अल्टीमेट इतनी देर बंद · Shop while dead डेड होने पर भी खरीदें · Shop items where शॉप आइटम कहाँ खरीदें: कहीं भी\|सिर्फ़ बाय ज़ोन में · Limit HE grenades HE ग्रेनेड की लिमिट: बंद\|हर राउंड में एक HE. HNS: Hider HE/smoke छिपने वालों के HE ग्रेनेड / स्मोक · Silent footsteps बिना आवाज़ के कदम: किसी के नहीं\|छिपने वाले\|ढूँढने वाले\|सबके · No landing slowdown लैंडिंग पर स्लोडाउन नहीं · Boosting बूस्टिंग: इजाज़त है\|टीम वालों पर नहीं\|किसी पर नहीं · Seekers' slash ढूँढने वालों का स्लैश · Teams swap टीमें बदलें · Map doors मैप के दरवाज़े · Glass and vents काँच और वेंट · Map lighting मैप की रोशनी: नॉर्मल\|हल्का अँधेरा\|अँधेरा. Paintball: Main gun मेन गन: मेन्यू से चुनें\|किल से मिले\|रैंडम · Paint grenade पेंट ग्रेनेड · Vendetta (बदला) · Super Launcher (kept) · Sprint stamina स्प्रिंट स्टैमिना: कम\|नॉर्मल\|ज़्यादा. KZ: Checkpoints चेकपॉइंट: इजाज़त है\|बंद (सिर्फ़ प्रो रन) · Pause during a run रन के दौरान पॉज़ · Hook speed हुक की स्पीड: धीमी (क्लासिक)\|नॉर्मल\|तेज़ · Walk through climbers क्लाइंबर के आर-पार चलें · Timer display टाइमर कहाँ दिखे: राउंड टाइमर\|HUD\|बंद. Deathrun: extra life values बंद\|किल से मिले\|किल और T की जीत · No fall damage for T T को गिरने का डैमेज नहीं · Kill command kill कमांड: रोक है\|इजाज़त है · Walk through runners रनर के आर-पार चलें | game-01
| GMS modes B (game-01) | Last Stand: Flying creatures उड़ने वाले क्रीचर: बंद\|वेव टेबल के हिसाब से\|पहले से · Setup time तैयारी का समय · Break between waves वेव के बीच ब्रेक · Money per wave हर वेव पर पैसे · Supply drops सप्लाई ड्रॉप · Shop prices शॉप के दाम: आधे\|नॉर्मल\|1.5x\|दोगुने · Enemies at once एक साथ कितने दुश्मन · Bots-only stands सिर्फ़ बॉट वाला बचाव / BR Bots-only games सिर्फ़ बॉट वाले गेम: किसी इंसान का इंतज़ार\|बॉट फिर भी खेलें · HE/flash/smoke carried कितने HE ग्रेनेड / फ़्लैशबैंग / स्मोक ग्रेनेड रख सकते हैं. BR: First zone shrink ज़ोन पहली बार कब छोटा हो · Start शुरुआत कैसे हो: आसमान से उतरें\|ज़मीन पर · Ammo एम्मो: कम\|नॉर्मल · Death crates (loot of the dead) मरने पर सामान का क्रेट (Death Race's own death crates = डेथ क्रेट) · Squad lobby स्क्वॉड लॉबी · Bleed-out time खून बहकर मरने का समय: नॉक डाउन नहीं\|… · Squad friendly fire स्क्वॉड में फ़्रेंडली फ़ायर · Healing items in slot 5 स्लॉट 5 में हीलिंग आइटम: चालू\|बंद (सिर्फ़ F और मेन्यू). BB: Prep time तैयारी का समय · Blocks per builder हर बिल्डर के ब्लॉक · Bot builder damage बॉट बिल्डर का डैमेज · Bots per base हर बेस पर बॉट · Bots build bases बॉट बेस बनाएँ · Bots split at बॉट कितने होने पर बँटें · Bots use saved bases बॉट सेव किए गए बेस इस्तेमाल करें · Guns & classes unlock गन और क्लास अनलॉक: क्लासिक\|तेज़\|सब कुछ खुला | game-01
| GMS modes C (game-01) | SJ: Kick power किक की ताकत: हल्की\|नॉर्मल\|ज़ोरदार\|बहुत ज़ोरदार · Loose ball resets after छूटी बॉल रीसेट होने में · Goal guard radius गोल गार्ड का दायरा. SH: Save XP XP सहेजें: सहेजा जाता है\|सिर्फ़ इस मैप पर · Top-level hero limit टॉप लेवल हीरो की लिमिट: बंद\|आपके टॉप लेवल पर 1\|…2 · Drop heroes alive ज़िंदा रहते हीरो छोड़ें: इजाज़त है\|सिर्फ़ डेड होने पर · Catch-up XP कैच-अप XP · Objective XP ऑब्जेक्टिव XP · Headshot XP bonus हेडशॉट XP बोनस · Bots' power key delay बॉट के पावर बटन का डिले. Death Race: Crates break on क्रेट कब टूटें: छूने पर (क्रेट)\|छूने पर (टूटने वाली सारी चीज़ें)\|सिर्फ़ गोली से · Respawn where you died मरने की जगह पर रीस्पॉन · Slipstream स्लिपस्ट्रीम · Frost फ़्रॉस्ट. ZE: Zombie speed ज़ोंबी की स्पीड (250 (नाइफ़ जितनी)) · Human speed bonus इंसानों का स्पीड बोनस · First zombies' health पहले ज़ोंबियों की हेल्थ (बाकी ज़ोंबियों से दोगुनी) · First zombies held पहले ज़ोंबी इतनी देर रुके रहें · Late joiners as zombies देर से आने वाले ज़ोंबी बनें · Crouch knockback क्राउच पर नॉकबैक: पूरा\|0.5x\|0.25x · Humans can buy armor इंसान आर्मर खरीद सकें | game-01
| GMS standard/GG/ZP (game-01) | Punish team kills टीम किल की सज़ा · Kick idlers & TKers AFK और टीम किलर को किक · Dead can watch डेड खिलाड़ी किसे देखें: किसी को भी\|अपनी टीम\|अपनी टीम, फ़र्स्ट पर्सन · All talk ऑल टॉक · Flashlights फ़्लैशलाइट · Win limit जीत की लिमिट (8 जीत) · Vehicle fights गाड़ियों की लड़ाई · Hostage AI होस्टेज AI: Condition Zero\|क्लासिक 1.6 · Armor: कोई नहीं\|आर्मर\|आर्मर + हेलमेट · Free flashbang फ़्री फ़्लैशबैंग · GG Late joiners start देर से आने वाले कहाँ से शुरू करें: लेवल 1\|औसत लेवल\|सबसे कम लेवल · Suicide loses a level सुसाइड पर एक लेवल कम · knife/grenade level kills: एक तिहाई\|आधे\|सभी · ZP Zombie leap ज़ोंबी की लंबी छलांग · Infection starts after संक्रमण इतनी देर बाद · Damage zombies take ज़ोंबी को कितना डैमेज लगे: आधा\|75% (नॉर्मल)\|पूरा · Human unlimited ammo इंसानों का अनलिमिटेड एम्मो: बंद\|रिज़र्व एम्मो\|रीलोड नहीं · Remove doors दरवाज़े हटाएँ: रहने दें\|घूमने वाले\|सभी · Top speed टॉप स्पीड | game-01
| knockback / recoil | नॉकबैक / रिकॉइल | two different words (shipped) | game-01
| grenade lineup (Practice throw) / team lineup | थ्रो (ग्रेनेड थ्रो) / लाइनअप | a grenade lineup is a throw, never लाइनअप | game-01
| Practice / drill / Grenades, Aim, Prefire, Retakes, Executes | प्रैक्टिस / ड्रिल / ग्रेनेड, निशाना, प्रीफ़ायर, रीटेक, एक्ज़ीक्यूट | GM_MODE_DESC_PRACTICE | game-01
| Death Race / Tour of Duty | Death Race / Tour of Duty | kept (mod name / official CZ name) | game-01
| Studio 2.0 event titles (all "On X" nodes use the "…पर" form) | wpn: हथियार से फ़ायर होने पर · ऑल्ट फ़ायर होने पर · हथियार का वार लगने पर · प्रोजेक्टाइल के फटने पर · प्रोजेक्टाइल के खिलाड़ी को छूने पर · प्रोजेक्टाइल के उछलने पर · हथियार रीलोड होने पर · हथियार निकालने पर · हथियार से किल होने पर · आइटम इस्तेमाल होने पर · कस्टम हथियार खरीदे जाने पर · cls: क्लास चुने जाने पर · एबिलिटी इस्तेमाल होने पर · jail: वार्डन तय होने पर · ऑर्डर दिए जाने पर · बागी घोषित होने पर · फ़्रीकिल होने पर · लास्ट रिक्वेस्ट शुरू/खत्म होने पर · सेल खुलने पर · race: रेस शुरू होने पर · चेकपॉइंट पार होने पर · लैप पूरा होने पर · फ़िनिश लाइन पार होने पर · रेस खत्म होने पर · ze: पहला ज़ोंबी चुने जाने पर · खिलाड़ी संक्रमित होने पर · इंसान के बटन दबाने पर · एस्केप खुलने पर · एस्केप सफल होने पर · एस्केप राउंड खत्म होने पर | nodes-01
| Studio 2.0 action/getter titles | Bot Say बॉट से कहलवाएँ · Get Held Custom Weapon हाथ का कस्टम हथियार पढ़ें · Is Holding / Has Custom Weapon कस्टम हथियार हाथ में है? / कस्टम हथियार पास है? · Take Custom Weapon कस्टम हथियार वापस लें · Open Weapons Menu कस्टम हथियार मेन्यू खोलें · Set Class क्लास सेट करें · Get Class क्लास पढ़ें · Class Is क्लास यही है? · Use Ability एबिलिटी इस्तेमाल करें · Reset Ability Cooldown एबिलिटी का कूलडाउन रीसेट करें · Open Class Menu क्लास मेन्यू खोलें · Apply Power पावर लगाएँ · Clear Powers पावर हटाएँ · Has Power पावर लगी है? · Nearest / Random / All Hint Spots सबसे पास की हिंट जगह / रैंडम हिंट जगह / सारी हिंट जगहें · Get Warden वार्डन पढ़ें · Is Rebel बागी है? · Give Order ऑर्डर दें · Get Race Place रेस में स्थान पढ़ें · Is Zombie ज़ोंबी है? | nodes-01
| alt fire / custom weapon / stock weapon | ऑल्ट फ़ायर / कस्टम हथियार / गेम का अपना हथियार | nodes-01
| Power names (power~ nodes; weapons:bh and classes:preset should match) | Slow धीमा · Freeze फ़्रीज़ · Burn आग · Poison ज़हर · Mark (red glow) मार्क (लाल चमक) · Knockback नॉकबैक · Heal हील · Speed स्पीड · Shield शील्ड · Damage boost डैमेज बूस्ट · Invisible अदृश्य · Gravity ग्रैविटी · Double jump डबल जंप · Wall climb दीवार पर चढ़ना · Jetpack जेटपैक · Strength ताकत · By किसकी ओर से | nodes-01
| Base spot (hint kind, toolsCommon:baseSpot) | बेस की जगह | nodes-01
| Jailbreak node orders (labels, not typed) | सेल खोलें · फ़्रीडे · वहीं रुकें · वार्डन के पीछे चलें · यहाँ जाएँ · रेस · बॉक्सिंग · Simon Says · रेड लाइट, ग्रीन लाइट · सबसे देर से रिएक्ट करने वाला · छुपन-छुपाई · ऑर्डर रद्द करें; KOS = KOS (देखते ही मार दो); rebel बागी | nodes-01
| On Projectile Land (node) | प्रोजेक्टाइल के फटने पर | lead 16:24: it fires when the projectile goes off, not when it lands |
| On Projectile Land (node, lead 16:24) | प्रोजेक्टाइल के फटने पर | replaces my earlier ज़मीन पर गिरने पर line | app-06
| Career league words (rust) | वीटो (map veto मैप वीटो) · फ़ॉरफ़िट · टियर · डिवीज़न · रीजनल कप / वीकेंड कप · दौर (era) · फ़िनाले · मेमोरियल / कब्रिस्तान · छुट्टी (vacation) · ट्रांसफ़र फ़ाइल · रिंगर · कॉलर · vs = बनाम (tray) | rust-01
| Co-op words | को-ऑप · होस्ट · इनवाइट · रेडी चेक · ऑफ़िसर · सुझाव · वोट | rust-01
| voice pack / live lines / voice model / soundboard / clip | वॉइस पैक / लाइव लाइनें / वॉइस मॉडल / साउंडबोर्ड / क्लिप (f) | rust-01
| jump throw key / push-to-talk key | जंप थ्रो बटन / पुश-टू-टॉक बटन | keyboard key = बटन | rust-01
| weapon/class checks | बिहेवियर · इफ़ेक्ट · ट्रिगर (passive trigger पैसिव ट्रिगर) · सीक्वेंस · हिटबॉक्स · बेस हथियार · कस्टम हथियार · गेम का अपना हथियार | rust-01
| invalid solid / valid brush / Triangulate | इनवैलिड सॉलिड / वैलिड ब्रश / ट्राइएंगुलेट करें | as app-04 editor | rust-01
| terrain (rust) | टेरेन · तराशना (sculpt) · टुकड़ा (piece) · सेल · तला (bottom) · छेद · ताक़त / फ़ॉलऑफ़ · हाइटमैप · ढलान · “चलने लायक” ब्रश · “सब चलने लायक बनाएँ” | as app-04 editor | rust-01
| surf ramp (rust) | सर्फ़ रैंप · झुकाव (bank) · सपाट ऊपरी हिस्सा (lip) · सिरों के कैप · क्लिप लेयर · कर्व · जोड़ (joint) · पॉइंट | as app-04 rampTool | rust-01
| path corner (editor) | कॉर्नर (Add next corner “अगला कॉर्नर जोड़ें”) | brush corner (vertex) stays कोना | rust-01
| compile profile / switch / stage / texture light / decal / portal file | कंपाइल प्रोफ़ाइल / स्विच / स्टेज / टेक्सचर लाइट / डेकल / पोर्टल फ़ाइल | info_compile_parameters fields (Map (BSP), Brushes (CSG), Normal) stay English like other entity-form fields | rust-01
| fence (gamelimits sandbox) | फ़ेंस (गेम का फ़ेंस) | rust-01
| IRC system lines (one format each, all files) | topic: `* टॉपिक बदला गया: “…”` · someone sets it: `* {{name}} ने टॉपिक सेट किया: “…”` · nick: `* {{name}} का नया नाम: {{name}}|x` · away: `* {{name}} अब away है: …` · quit: `* {{name}} ने quit किया (…)` (netsplit too: `ने quit किया`) · part: `* {{name}} ने #chan छोड़ दिया (…)` | recorded from app-04/app-05 outputs | app-03
| Living world (correction of the app-03 row above) | जीती-जागती दुनिया | as app-02 settled; never लिविंग वर्ल्ड | app-03
| Match simulation Quick (correction) | तेज़ | as app-02 league.levels.quick | app-03
| Captain (role) | कप्तान | as app-02 | app-03
| Get maps & more / Create (nav) | मैप और बहुत कुछ पाएँ / बनाएँ | quoted paths “बनाएँ > गेम मोड स्टूडियो” | app-03
| Downloads & features (page) / Talk to the bots / AI & voice | डाउनलोड और फ़ीचर / बॉट से बात करें / AI और वॉइस | sizes Light/Full लाइट/फ़ुल; Base/Small/Big stay English | app-03
| Build a drill (Practice) | ड्रिल बनाएँ | guessed in app-03; app-05 practice settles | app-03
| knockback in Class Studio | नॉकबैक (key.knockback “हिट लगने पर नॉकबैक”) | recoil रिकॉइल | app-03
| CORRECTION (lead 16:28) | Living world जीती-जागती दुनिया · Quick तेज़ · Captain कप्तान | the earlier लिविंग वर्ल्ड / क्विक rows are superseded |
| Living world / Match simulation Quick (lead ruling 16:28 replaces 16:26 and the row above) | जीती-जागती दुनिया / तेज़ | as app-02 | app-03
| Living world presets (correction of my app-06 row) | फ़ोकस / चहल-पहल / पूरी | as app-02 career morePeople.world.presets | app-06
| Locker room / Living world quoted in settings | लॉकर रूम / जीती-जागती दुनिया | app-06 careerNotify follows lead 16:28 | app-06
| Quick bot test / Timings (insights) / Hot spots | क्विक बॉट टेस्ट / टाइमिंग / हॉट स्पॉट | editor insights panel | app-04
| Weapon test (Map simulator) / Time to kill / Win share | हथियार टेस्ट / मारने का समय / जीत का हिस्सा | stock weapons = गेम के अपने हथियार | app-04
| sky box / texture lights / decal / Background pictures | स्काई बॉक्स / टेक्सचर लाइटें / डेकल / बैकग्राउंड तस्वीरें | editorParity, editor extras | app-04
| Locker room effect chips | “{{who}} का आपसे लगाव बढ़ता/घटता है” · “{{who}} का मनोबल बढ़ता/गिरता है” · reputation साख (बढ़ती/गिरती है) · rivalry राइवलरी (भड़कती है / ठंडी पड़ती है) · fx.someone = साथी (works before का/को) | app-04
| dispute (league) / [league] admin lines | शिकायत / formal, full letters, “।”: “[{{league}}] … दर्ज की है।”, “प्राप्त हुआ।”, “चेतावनी जारी की गई।” | app-04
| Locker room chat voice | Devanagari, CS words often Latin (gg, ok, awp, mic), “.” between chat sentences; bots' first person kept gender-free (ने-perfective, infinitive + है, noun phrases, “हूँ” alone), never बोला/गया/करूँगा | app-04
| Home / Week (Career tabs, quoted) | होम / हफ़्ता | quoted “होम”, “हफ़्ता” | app-01
| Seasons spring/summer/fall/winter | वसंत / गर्मी / पतझड़ / सर्दी | career:seasons.*, as app-02 वसंत {{year}} | app-01
| Grudge (tag, label, HLTV reason) / Derby | खुन्नस / डर्बी | one word for Grudge everywhere | app-01
| rivalry scale Friendly / Rivals / Heated / Bad blood | दोस्ताना / राइवल / गरमा-गरमी / दुश्मनी | | app-01
| reputation (Career) / Shady·Unknown·Respected·Famous | साख / संदिग्ध · अनजान · इज़्ज़तदार · मशहूर | scrim reputation स्क्रिम की साख | app-01
| cheating claim / Cleared·Not proven·Guilty | चीटिंग का आरोप / बेदाग़ · साबित नहीं · दोषी | | app-01
| Match simulation levels Quick / Light / Balanced / Every match | तेज़ / हल्का / संतुलित / हर मैच | | app-01
| Weekend cups / Regional cups / quarterfinal | वीकेंड कप / रीजनल कप / क्वार्टर फ़ाइनल | | app-01
| Rest night / worn out / fresh | आराम की रात / बहुत थका हुआ (थकान) / तरोताज़ा | Rest button आराम | app-01
| positions / stats | एंट्री · AWPer · लर्कर · सपोर्ट · एंकर / निशाना · रिफ़्लेक्स · हिम्मत · टीमवर्क · यूटिलिटी · आक्रामकता | | app-01
| Divisions Open / Main / Premier / Invite | stay English | parody names | app-01
| Clan fund / Vent / sponsor | क्लैन फ़ंड / Vent / स्पॉन्सर | | app-01
| header.ord (ordinal place) | #{{n}} | all ordinal forms | app-01
| Make a player / Bio | खिलाड़ी बनाएँ / बायो | | app-01
| IRC join / now talking (app-01 lines) | `{{name}} ने चैनल जॉइन किया` / `अब आप #{{chan}} में बात कर रहे हैं` / `टॉपिक: “…”` | other system lines as the IRC row above | app-01
| Consequences Relaxed / Standard / Hardcore | अंजाम: रिलैक्स्ड / स्टैंडर्ड / हार्डकोर | career:fate.levels | app-02
| Pace: Your own pace / Real time | रफ़्तार: अपनी रफ़्तार / रियल टाइम | career:clock.paces | app-02
| Rival skill Gentle / Normal / Steep | राइवल स्किल: नरम / नॉर्मल / कड़ा | | app-02
| forfeit / no-show | फ़ॉरफ़िट / नो-शो | as rust-01; never वॉकओवर | app-02
| Custom world (badge Custom) | कस्टम दुनिया (निशान “कस्टम”) | out of Hall of Fame and ratings | app-02
| Hall of Fame / legacy / carry-overs | हॉल ऑफ़ फ़ेम / विरासत / कैरी-ओवर | | app-02
| Trophy cabinet / Scoreboards (scrapbook) / Gear shop | ट्रॉफ़ी कैबिनेट / स्कोरबोर्ड / गियर शॉप | | app-02
| Crest & tag (Clan menu) | लोगो और टैग | quoted “क्लैन › लोगो और टैग” | app-02
| Practice partner / sparring clan / Dry run | प्रैक्टिस पार्टनर / स्पैरिंग क्लैन / ड्राई रन | default name “Practice Partners” stays English (reaches the game) | app-02
| Careers (list) / Career settings / Career menu | Career लिस्ट / Career सेटिंग्स / Career मेन्यू | | app-02
| hidden server (bot nights) | छिपा सर्वर | | app-02
| Game feel / Milestone toasts / Highlights / Share card | गेम का फ़ील / माइलस्टोन टोस्ट / हाइलाइट्स / शेयर कार्ड | | app-02
| engraved gun / clutch decal / MVP gold trim | नाम खुदी गन / क्लच डेकल / MVP सुनहरी पट्टी | | app-02
| tier (league editor) / Strength | टियर / ताकत | newTier “टियर {{n}}”; New Clan {{n}} / player{{n}} stay English | app-02
| vs (tray next line, correction of the rust-01 "vs = बनाम" note) | “{{when}}, {{vs}} के ख़िलाफ़” | बनाम between a time and a clan reads wrong; use के ख़िलाफ़ as the rest of Career does | rust-01 v1
| Named bots (People tab) / kind of person / hobby | नाम वाले बॉट / किस तरह का इंसान / हॉबी | level Newbie/Average/Good/Pro = नौसिखिया/औसत/अच्छा/प्रो; BotProfile.db field names (Skill, ReactionTime, Aggression, Teamwork) stay English | app-05
| Lineup library / jump throw / rethrow / path preview / flash check | थ्रो लाइब्रेरी / जंप थ्रो / रीथ्रो / रास्ते का प्रीव्यू / फ़्लैश चेक | practice “landed” = सही गिरे; Era demos = उस दौर के डेमो | app-05
| Test range (Studios) / stock player | टेस्ट रेंज / गेम का आम खिलाड़ी | range note.did.* fragments are full short Hindi clauses ending in “।” | app-05
| Bots › Memory (path) / nav page | “बॉट › यादें” / बॉट की यादें | matches botmemory:tab यादें | app-05
| mic spam / Mic spammer option values | माइक स्पैम / पर्सनैलिटी के हिसाब से · कभी नहीं · म्यूज़िक · साउंड क्लिप | | app-05
| decal (correction of the डेकल rows above, lead 16:40) | डेकल | shipped spelling; never डेकल/डिकल (editorParity decals, compile profile fields) | app-04 v1
| worn out (correction of the app-01 row, validator 2) | थकान nouns: “{{names}} पर थकान हावी है”, “बहुत थकान” | never थका हुआ/थकी हुई for a named player (shows gender) | app-01 v2
| HNS Silent footsteps values (correction of the game-01 modes A row) | किसी के नहीं\|छिपने वालों के\|ढूँढने वालों के\|सबके | whose footsteps: one genitive form for every value | game-01 v2
| GMS corrections (game-01 v1) | Silent footsteps values किसी के नहीं\|छिपने वालों के\|ढूँढने वालों के\|सबके · Flying creatures Earlier = जल्दी (not पहले से) · Bots use saved bases बॉट सहेजे गए बेस इस्तेमाल करें | replaces those parts of the GMS rows above | game-01 v1
| Winner (node pin) | विजेता | as the shipped catalog (event~round_ended, score~end_round); never विनर | nodes-01 v1
| decal (correction of the rust-01 and app-04 डेकल rows, lead 16:40) | डेकल | shipped spelling; never डेकल/डिकल | app-03 v2

| Add existing / adopt servers (top-up t7) | Remove from this computer only “सिर्फ़ इस कंप्यूटर से हटाएँ” · Look for servers सर्वर खोजें · Look again फिर से खोजें · attempt (career stop.try*) कोशिश {{try}} | | app-01 |
| career forum everyday threads | chat posts like the Locker room voice (Devanagari grammar, CS words Latin, "." between sentences, gender-free first person); admin posts formal Devanagari with "।"; LF clan “LF क्लैन”; forum ringer “ringer” (UI रिंगर); forfeit win “फ़ॉरफ़िट जीत”; mix / PUG night “मिक्स या PUG की रात”; map pool “मैप पूल”; trash talk “ट्रैश टॉक”; the regulars “पुराने लोग” | app-careerforum |
