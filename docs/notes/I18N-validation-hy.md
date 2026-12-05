# hy validation: what was applied

Inputs: two independent reviews of all Armenian text (A: 152 findings in three parts, B: 181).
The game file loner_hy.txt holds only the app-read keys (GMS_, GM_MODE_, GM_ADDON_, GM_PRESET_),
so game findings cover those only. Where A and B flagged the same string, the better wording won.

- **B: 174 applied, 7 rejected as written.**
- **A: 139 applied, 13 rejected as written.**
- Plus the visual QA note (phone width 390): the Settings backup buttons are now «Ամեն ինչ» /
  «Միայն խաղը» (the row title already says «Պահուստավորել ֆայլում»), and the Play button is
  «Խաղալ {{mode}}՝ {{map}}».

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B server tools.studio.graph.pickMapMarkerAdd | «մարկեր» | Glossary: marker = նշիչ; the Studio panel was swept to «Քարտեզի նշիչներ» instead | kept «նշիչ» |
| A community modeMoreOwnGame (and its risk.* siblings) | «…քան պարզապես իր խաղը վարելը» | B's «դուրս է գալիս իր խաղի սահմաններից» says it more naturally | B's wording on all four keys |
| B studio/nodes kd~revive.help | «…կամ ոչ ոքի» | Reads like ոչ-ոքի (a draw) | A's «…կամ առանց օգնողի» |
| B studio/nodes ls_supply_crate | «Պաշարների սնդուկ» | Two picker choices would collide | «Պաշարների տուփ» |
| B studio/nodes weapon_fired | «Զենքը կրակեց» | The event is the player's | «Խաղացողը կրակեց»; reloaded «Զենքը լիցքավորվեց» |
| B studio/nodes rel~to_local / to_world | «…տարածության մեջ» | Action titles are infinitives | A's «Դարձնել տեղային / աշխարհի կոորդինատներ» |
| B studio replaceThings | «տարրը՝ …» | A's form reads better | «…տարրը հետևյալով…» |
| B toolsCommon linkClickOneArea | «վայրէջք» for a nav drop | վայրէջք is a plane landing | «ցատկ ներքև» everywhere (navfix 13 keys, tools blurb) |
| B (part) studio/nodes proj~on_hit.out.hit | «Դիպավ» | That pin is an entity (what was hit) | kept «Դիպածը»; aim~point fixed |
| A studio/nodes player_spawned.more | «Սկզբնական զենքերը տալու» | Glossary term for spawn gear | «Սկզբնական հանդերձանքի» |
| A studio/nodes math~op pow | «A-ի B աստիճանը» | B's form fits the choice list | «A-ն B աստիճան» |
| A studio/nodes ls_down_finish | «վերջացնել» | Unclear | B's «վերջնականապես սպանել» |
| A studio/nodes dmg_drown | «Խեղդվում» | A verb form, not a damage type | «Խեղդում» |
| A studio/nodes fun~burn | «Վառել» | Also means switch on / light | «Հրկիզել» |
| A editor playercfg blurb, tour ending, upstream/downstream, distance title | A's wording | B's wording read better | B's wording |
| A studio/nodes is_downed | «Տապալվա՞ծ է» | kd~is already has that title | short tag «(կենդանացում)» |
| A studio/nodes turret | «տուրել» | Decision: turret = «թուրետ» | «թուրետ» everywhere |
| A studio/nodes damage kind fall | «Անկում» | As a damage type, «Ընկնում» (falling) reads right | kept «Ընկնում»; counted bot falls are «անկում» |

## Picks between A and B

- GMS_GM_HB_SHOWOFF: A's slang «Բոտերը պոնտ են գալիս» (B: «պարծենում են»).
- community yoursChangeRemix*: A's «"{{name}}" ռեմիքսը քոնն է, փոխիր ինչպես ուզում ես (բնօրինակը՝ …)».
- community GameBanana Technical tab rows: A's «Technical ներդիրում՝ Tags բաժնում».
- creatures babyCrab: B's «Փոքր headcrab»; summary.mood.close: A's «բոլոր մոտեցողների վրա».
- moderation linkHelp: A's «աջակցի VIP ստանալու…».

## Patterns swept across all of hy (app, studio/nodes, loner_hy.txt)

- trigger: «տրիգեր» → «թրիգեր», trigger volume «թրիգերի գոտի» (panels 5, server 1, editor/studio/tools ~14).
- overview picture → «ռադար» (doctor 9, server 4).
- demo recording → «գրանցում» (misc 2, tools/toolsCommon 16); voice and announcer audio stays ձայնագրություն.
- cover → «ծածկ» (panels, doctor 2, health, Studio).
- rock the vote → «քարտեզի քվեարկություն (rtv)» (GMS_GM_RTV, rules 2, misc 2).
- Toxic → «Տոքսիկ» (GMS_GM_MOOD_V, rules note, glossary).
- turret → «թուրետ» (creatures 7, tools blurb); marker → «նշիչ» (studio/editor ~23).
- Editor Components panel → «Կոմպոնենտներ» (server 9 rows); Loner-Strike's own parts stay «բաղադրիչներ».
- sharing a game → «կիսվել / կիսում» instead of «տարածել» (friends 12, plugins 1).
- «խաղարկվում» (lottery verb) → «խաղում են / միացված է» (server, servers, serverExtras 5).
- progress bar → «ընթացքի տող» (servers 2, misc 1); counted falls → «անկում(ներ)» (community 3, panels 2).
- Endings on inserted names: helper noun or ՝ form ({{key}} ստեղնը, {{host}} հոսթի, <b>{{file}}</b> ֆայլն,
  «{{label}}» ցուցակը (sharing 9), «{{q}}» որոնմանը (assets 6, play, rules), {{axis}} առանցքի (editor 15), …).
  Endings on plain numbers kept.
- Ranges get «մինչև» (hltv, servers, panels, creatures, server, editor/studio 8); counters «X / Y» in Studio and editor.
- Singular noun after a number (callouts, backup, serverExtras, editor/toolsCommon/studio 6).
- Studio: "Used by N" passive «Օգտագործվում է N հանգույցում» (12), English node names in help text → Armenian titles (~14),
  renamed titles carried into every quoted mention (~35), Done buttons «Ավարտել» (6), «Միևնույն է» → «Այնուամենայնիվ» (9).
- misc botCommands.note: removed the added "bots understand commands in English" sentence.
- moderation supporter join-message sample stays English (the game draws no Armenian).
- Editor Go-to example stays "entity 4".

## Round 2: validator A, run 2 (repo loner-strike-test1205)

Input: findings/hy-A2.md, 211 findings over every app row (5449) plus the app-read game keys.
B's earlier decisions kept («թրիգեր», «ռադար», «գրանցում», «ծածկ», «նշիչ», «թուրետ», «Այնուամենայնիվ»).

- **A2: 206 applied (some reworded, see below), 5 rejected as written.**

### Rejected or changed, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| nav phoneSetup.useAnyway, setup noGame.continue | «Միևնույն է՝ …» | Round 1 decision: Anyway = «Այնուամենայնիվ» | «Այնուամենայնիվ օգտագործել / շարունակել» |
| serverExtras examples.rulesNoCheatingNoSpawn | Armenian rules line | It's an in-game server message sample; the game draws no Armenian | all 4 examples and the sample server name back to English (as ka, th, hi) |
| setup review.how | «կոմպիլյացիա է անում» | «կոմպիլյացնել» is the app-wide verb (about 40 rows, buttons included); one row would break it | kept «կոմպիլյացնում է» |
| serverExtras joinsVotes.afterOneVoteEndsBefore | «…մինչև հաջորդը կարող է սկսվել» | Indicative after մինչև, the very pattern flagged | «…՝ մինչև հաջորդի սկսվելը» |
| overview checkMapDoctor, callouts checkMapMapDoctor / theresNothingNameTeach | «"Քարտեզի բժշկում"» | Case inside a quoted tool name | helper noun: «"Քարտեզի բժիշկ" գործիքում» |
| match pauseLeft | «ԵՒս …» | Typo (capital Ւ) | «Եվս …» spelled right |
| playercfg gameComesGreenCrosshair | «Ինչպես խաղում է լռելյայն» | Reads "how it plays by default" | «Խաղի ստանդարտը՝ կանաչ կրոսհեյր…» |
| bots smartChat.nothingUsable | «Պիտանի բան չգրեց» | Adds a subject the English doesn't have | «Պիտանի բան չկա» |
| hltv thisServersFolderDoesntHave2, addresses.setupOpenedUdp27015To; webStatus pasteStatusAndCounter | fixes kept «բաց» / «Տեղադրիր» | Same patterns the review flags | «բացիր», «Կպցրու» |

### Patterns swept across all of hy (app, studio/nodes, loner_hy.txt)

- paste → «կպցնել» everywhere English says paste (76 rows: editor, toolsCommon, studio, server, servers, community, agents, webStatus, hostingGuide, moderation, sharing).
- Loop toggle → «Ցիկլով» (assets, studio timeline, 4 node options + 2 help texts quoting it); Redo/Repeat stay «Կրկնել».
- opaque → «անթափանց» (spray 3); collision "solid" in editor/Studio stays «պինդ».
- announcer → «դիկտոր» (sounds 5, server 1, Studio radio node 10).
- clipped imperative «Բաց» → «Բացիր» (about 30 rows: friends, hltv, demos, plugins, community, match, misc, players, settings, sharing, play, maps, nav).
- article ը → ն before a vowel (389 app rows, 9 game lines; modeSettings/gameText regenerated).
- subjunctive after մինչև/նախքան: checked all; fixed match pauseLeft and the two serverExtras vote rows, the rest were already subjunctive or nominal.
- callouts game-name pieces: «CS 1.6-ի» / «Condition Zero-ի» + «{{game}} nav-ից» (the only use).
- also: «ընթացքը կորավ» → «Չհաջողվեց հետևել…» (8), «Վերցրու» → «Ներբեռնիր/Տեղադրիր» (6), «Միևնույն է» → «Այնուամենայնիվ» (servers/server 5),
  impersonal «հարցվում է» → «Հարցում ենք…» (6), custom «սեփական» → «ոչ ստանդարտ» (11), show-off/old-timer/ninja/knifer/objective archetypes in people + rules,
  "X of Y" → X/Y (match, creatures, editor, studio), «… կողմից» passive tags → «Իմ/Քո ստեղծածը» (maps, mods, community), «աշխատող խաղ» → «միացված խաղ».
- Not swept: case endings on quoted UI names («…»-ում, about 80 rows) beyond the ones A listed; the glossary rule covers inserted placeholders only.
