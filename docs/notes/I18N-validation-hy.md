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
