# fil validation: what was applied

Inputs: two independent reviews of all Filipino text, app, Studio node catalog and loner_tl.txt
(A: 280 findings, B: 230 blocks, some grouped over several keys). About 70 keys were named by
both; where they were, the better wording won, and some pairs were merged.

- **A: 279 applied, 1 rejected.** On about 20 keys B's or a merged wording was used instead of
  A's (listed below).
- **B: 228 applied, 2 rejected.** On about 15 more keys A's or a merged wording was used.
- About 820 keys changed in all, counting the sweeps (app incl. modeSettings/gameText 762,
  game file 60).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A studio/nodes "puwesto" vs "pwesto" | unify on "puwesto" (A's FIX for GM_SPOT_SAVED) | The user settled "pwede", and "pwesto" matches it and is 1 byte shorter in game | unified the other way: every "puwesto" (app, Studio, glossary) to "pwesto" |
| B community description | "Paglalarawan" | Textbook word in a Taglish UI; A flagged the same word in plugins | kept "Description"; plugins noDescription = "(walang description)" |
| B studio/nodes timer~countdown Done | "Tapos" | Clashes with Then = "Tapos" on the same nodes | Done = "Tapos na" (glossary fixed) |

## Picks between A and B (and small changes)

- Checking…: B's glossary busy label "Tinitingnan…" (A: "Chine-check…") in settings, webStatus,
  toolsCommon, creatures; A's spelling "Chine-check" for the non-busy verb everywhere.
- play jump.title: B's "Diretso na sa laro"; nav section.friends / settings friendsFix: "Maglaro
  kasama ang barkada" (the page title; A had "Laro kasama ang barkada").
- banAsk.*: B's "Iki-kick siya agad."; EX_PICK_A_TEAM_OR: B's "iki-kick ka".
- Example server name: A's "Hal. Friday night frags" (B: "Frags tuwing Biyernes ng gabi") in
  friends, backup, servers; misc sampleServer "Friday night frags".
- mods desc.jail: merged, "utos ni Simon" (B) and "kaya ng mga bot ang bawat role" (A).
- plugins insert: B's "I-insert…" (button form); theresAlreadyFileCalled: "May file nang {{n}}
  ang pangalan." like server's.
- server caps.*: B's "{{max}} ang pinakamalaki" (matches thatPictureIsTooBig).
- moderatorsKickSlapAndSlay: B's "nagsi-slap / nagsi-slay"; aFaceCollapsed and shear: B's.
- servers firstTimeFingerprint: B's; upMin / upHMin and nav uptime.*: merged, "tumatakbo nang …".
- community gameModesMade / mapsMade: A's "Ginawa para sa …"; name clash lines: B's
  "magkakapareho ng pangalan"; placesNamedBotsCall: B's "nagko-callout".
- moderation keepAChatLog: B's "Mag-record ng chat log"; admins noEndDate: A's "Walang end
  date."; flyThroughWalls: A's "Lumipad at tumagos sa pader."
- navfix hiddenServerComputerLoads: B's future "Ilo-load" (A: "Nilo-load").
- spray tagCutYellowPlate: A's "naka-stencil"; tickGameInstall: B's; tall: both ("Patayo").
- assets pictureBecomesTextureWad and toolsCommon clearPartsSeeThrough: merged, "see-through
  ang mga bakanteng parte".
- toolsCommon verdict.stock: B's "Sariling file ng game"; keptFirstHistoryAtThe: placeholders
  first (both), with A's shorter fileNow/filesNow ("Ang kasalukuyang file ay").
- callouts lookLikeOnePlace*: A's "magkaiba lang ang spelling".
- tools testRoomNoKnowledge: B's "knowledge file"; viewer unitsAverage: A's.
- playercfg numberKeysWheelSwitch: B's; players busy.god/noclip: own "Ino-on/off …".
- game GMS_KZ_HOOK_PRIZE: B's "Hook kapag tapos na"; GMS_GM_BF_FLASHLIGHT: own "Ino-on/off".
- rules gm_mood / gm_bf_cheeky now quote the real setting name “Pwedeng bastos ang bot”.
- Studio (helper pass): Timer fires A's "nagti-trigger"; player_joined.more A's "nire-reset";
  inspector.kept A's "Tagal ng value"; Release A's "Pakawalan"; Stop Avoiding, select-what-it-feeds,
  drawing the model and back-to-ours-only B's; own titles for On Custom Event, View From,
  Look At, Bounces, Marks, Square, Move/Stretch tabs.

## Patterns swept across all of fil (app, nodes.json, loner_tl.txt)

- Plurals: every `_one` / `_ONE` key checked (334 app/game groups plus the Studio and editor
  ones); all are now the same text as `_other`, worded for any count ("ang mga ito", "I-click
  ang isa", "lahat … ({{count}})"); "sila" for things in plural lines to "ang mga ito".
- puwede → pwede (62 in nodes), puwesto → pwesto (about 150 in app, Studio, glossary).
- version → bersyon (studio, editor, community brain lines, setup "Windows na bersyon ng").
- Kalusugan → Health (tab, TabLinks, quotes); "Seguridad at kalusugan" → "Security at health".
- Game Mode Menu → Menu ng mode (server, admins, servers, backup).
- "mga tao ng bot" → Bot people (backup, people).
- Tsine-check → Chine-check / Tinitingnan….
- Game chat: every "i-say / I-say" (31 lines) → "i-type / I-type".
- Updates "going in" (ipinapasok / pumasok / inilalagay) → ini-install / ina-update (server,
  servers, misc, community).
- "Beses ng …" multipliers → "Multiplier ng …"; "Sariling sa …" → "Sarili ng …".
- Studio: itago for keep (about 22) → itabi / i-save / mananatili; pinaparami → mina-multiply (9);
  pinapakain / nagpapakain (5); malinaw for see-through; node titles cut mid-phrase (5);
  quoted UI names and menu paths matched to the real labels (about 12); short shared labels
  fixed per key (Rotation, By, With, In, Map, Weapon, Nang, zone names).
- “My plugins” → “Mga plugin ko”; My mode section names quoted as the panel shows them.

Glossary updated with all of the above (new section "Settled by the validation").
