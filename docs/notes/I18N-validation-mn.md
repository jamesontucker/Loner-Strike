# mn validation: what was applied

Inputs: two independent reviews of all of mn (app, Studio node catalog, loner_mn.txt):
A 270 findings, B 154 (several B blocks are sweeps over many keys). About 60 keys were named by
both; where they were, the better wording won, and some pairs were merged. About 655 strings
changed in all (findings plus the sweeps below). «чи» and «мап» stay, as both reviewers agreed.

- **A: 269 applied, 1 rejected.**
- **B: 148 applied, 6 rejected as written.**

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A misc addons.builtIn (+ spray, creatures, welcome.style.builtin.name), B the same rows | built-in = «Суулгагдсан» | «Суулгагдсан» reads "Installed", right next to installed mods; «суурилуулсан» is the usual "built-in" (суурилуулсан камер). A's own glossary row asked for «Суурилуулсан» | «Суурилуулсан» everywhere (common, community, mods, studio, studio/nodes «суурин» too) |
| B studio/nodes flow~do_n.out.then.label | "Exit" = «Гарц» | «Гарц» is now the extraction term in the same catalog; the node has one output | kept «Гаралт» |
| B game JB_HNSDAY | shorten for the chat limit | say_all_n splits long lines (ls_chat_split); the wording is fine | kept |
| B game LST_LAST_STAND_HOLD_THE_2 | drop «баазаа барь.» for length | ls_tell splits long lines | kept the sentence; revive fixed to «босго» |
| B game SC_OVER_DRAW | «тэнцээ» → «тэнцлээ» | «тэнцээ» is the noun "draw" (sports news: «тэнцээгээр өндөрлөв»), and it follows a colon | kept |

## Picks between A and B (and small changes)

- God mode: B's «Годмод» everywhere (players, admins, misc, game VP_*/GM_PACT_GOD, Studio already had
  it) over A's «Үхэшгүй горим».
- Attacker on hurt/damage/barricade pins: A's «Довтлогч» (B: «Халдагч»); «Алагч» stays on kill events
  and the killfeed.
- Viewer pin: A's «Харах тоглогч» (B: «Харагч тоглогч»).
- Sort A to Z: B's «A–Z / Z–A»; ranges «27015-27019», «20-32».
- How often: B's «Хэр байнга»; Middle: B's «медиан».
- Recommended badges: B's «тохиромжтой» on the smart-chat cards, A's «санал болгосон» on «300 (…)», the
  maps limit and misc modeSettings.suggests; sharing «(зөвлөмж)».
- newServer.setItUpLike: «Хэрхэн тохируулах» (A: «Юун шиг»), and the hosting guide's quote of it.
- Rarity pin: «Ховорын зэрэг», title «Ховорын зэргийн гэрэл» (mix of A and B).
- «Өөрийнхөө нэмэх» (assets:addOwn and the two paths quoting it): «Өөрийн файл нэмэх».
- JB_RULES_2: kept «Харсан даруй ал» (glossary KOS), fixed the dangling place names
  («…зэвсгийн агуулах эсвэл удирдлагын өрөөнд орох») and «Бусдыг алвал фрикилл». No new keys: the
  plugin splits it.
- CP_SQUADS_OF_SAY_SQUAD (client_print_color, not split): 173 bytes, «найзаа урь эсвэл кодоор
  нэгд. Эхлэхэд дутуу багуудыг нөхнө.»; LST_WAVE_HELD_NEXT_WAVE (toast) cut to 120 bytes.

## Patterns swept across all of mn (app, nodes.json, loner_mn.txt)

- «Ямар нэг юм буруу боллоо» → «Алдаа гарлаа» (10 strings).
- Bare «өөрийг» for "another" → «өөр порт / товч / станц / зураг / төсөл / граф / класс / нэгийг».
- «гуй» (beg) → «хүс» (6).
- Loanword endings: компьютерийн/-ээр/-ээс (10), баныг/баны (7), CT-үүд / VIP-үүд (5),
  Loner-Strike-аас/-аар (9), хөтчийн, сумны, тэмдгүүд, хүсэж, моделиуд/моделийг,
  импортлох/экспортлох (14), гарагийнхан, тууз.
- Refresh = «Шинэчлэх» (moderation, demos, editor, toolsCommon); «Сэргээх» stays for Restore.
- Hidden server «далд» → «нууц» (health, doctor).
- Revive = «босгох» in Last Stand (GMS_LST_REVIVE and three lines).
- «%d сек дараа» → «%d секундын дараа» (game toasts, HUD, menu choices, editor) and the missing
  «дараа» on «Эхний долгион», «Дараагийнх».
- Roles = «үүрэг» on players/sharing (was «эрх»); claim = «бүртгүүлэх», tab «Loner-Strike үүргүүд»;
  moderator applications «өргөдөл».
- Mute: «Мут цуцлах / Мут хийгдсэн» (moderation, sharing, misc) instead of the two-way «мут авах».
- Player slots «суудал» → «слот» (play, bots, servers, friends, serverBrowser, serverExtras).
- Double-click «хоёр дар» → «давхар товш(их)» (studio, serverBrowser).
- Nav drop «үсрэлт» → «уналт» (navfix, toolsCommon, tools), so it no longer collides with Jump.
- WC3 race «уралдаан» → «арьс угсаа»; Hide and Seek in sentences → «Нуугдаж тоглох»; vote
  «санал асуулга» → «санал хураалт»; bot style names in GMS_GM_BOTSTYLE_V match games.json.
- Studio nodes (per key, not by shared English): Attacker, Viewer, From (radio), On (trail), Dot,
  Pieces, None (entity), Spawned «Гарч ирсэн», magazine «магазин», third/first person «араас /
  нүднээс харах», extraction «гарц», loot container «хайрцаг», trail «ул мөр», Break «Зогсоох»,
  enum «Жагсаалт (enum)», decal «Декал», nested quotes „…“, double accusatives with causatives,
  «…-хад хүргэнэ» calques, keyframes «түлхүүр кадр» in the timeline editor.

`python3 scripts/i18n-check.py mn`: no PROBLEM lines. `i18n-langcheck.py mn`: only names kept in
English on purpose (radio lines, soundtrack titles, key combos). modeSettings/gameText regenerated.
