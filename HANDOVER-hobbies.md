# hobbies-120: more bot hobbies (2.0)

Branch hobbies-120, off feat14-120 (644fcd01a), in ~/loner-strike-hobbies. Local commits only: not merged,
installed or pushed.

## What changed
- **34 new hobbies** after Loner-Strike's 16 in people.ini `[hobbies]` (50 in all, the game reads 64), each a
  different kind of 2003-2008 pub player. Weights 2-7 (the 16 stay at 10; the new ones add up to 160, what
  the 16 do, so a bot's hobby draw keeps its pre-2.0 hobby about half the time):
  games starcraft 6, diablo 6, runescape 6, gta 7, pokemon 4; CS mapping 4, surf 5, hltv 5, skins 4;
  sports skatepark 6, snowboarding 3, basketball 6, nfl 5, hockey 4, paintball 3, gym 6; music guitar 6,
  rap 6, djing 3, punk 5; computers overclocking 5, linux 3, irc 5, limewire 5; TV anime 5, simpsons 6,
  wrestling 4; life fishing 3, poker 4, cooking 3, mall 4, college 6, army 2, dog 5.
  Ids are what bots type in English chat ({hobby}); no new kinds of people (that would move who every bot is).
- `[conflicts]`: age=kid never with college, army, mall, poker, djing.
- **Chat lines (English only):** 365 lines, 10-12 per hobby, in botchat-social ([greet], [leave], [afk_back],
  [idle], [late_night]), -replies ([r_idle]), -context ([smalltalk]), -lobby ([r_irl_upto], [r_irl_plans]) and
  -play ([tilt]), each block after that section's existing hobby lines. The one generic line "{hobby} later,
  then bed" now has `hobby!=army hobby!=dog` in English and all 37 languages (those two don't fit it).
- **Setup:** a people.ini the person changed is still kept (new version beside it), and Loner-Strike's hobbies it
  was never offered are added to its list once (people::add_new_hobbies; a file without `[hobbies]` gets the 16
  then the new ones after `[weights]`). The install record's `hobbies_offered` keeps what was offered, so one they
  take out stays out. A backup is kept first (Settings, Backups & defaults); setup says "Added Loner-Strike's new
  hobbies to your people.ini..." (server.json setup.core.addedNewHobbies).
- **Bot people > Hobbies:** grouped by kind (Other games, Counter-Strike, Sports, Music, Computers and the net,
  TV, Life, Your own), one heading row each with "How common" over the sliders, rows share the list's columns
  (subgrid) and are one line at 1024 and 820 wide. Rename keeps the id for every shipped hobby
  (catalog.shippedHobbies). English labels in people.json hobbyWord.* and hobbyGroup.*.
- **Career:** nine written players in other clans got one of the new hobbies (clamp wrestling, soggy skatepark,
  kiuas hockey, tonttu snowboarding, m0d3m runescape, aOl_kw pokemon, baudr8 linux, d1altone nfl, blu3screen
  overclocking; new careers only). Made players and tryout candidates roll theirs from the list, so they get them.
- gm_people and gm_botchat are unchanged. The new hobbies aren't among the 16 the game keeps knowing when a list
  leaves them out (Bot people's remove sheet says so: "They get another hobby instead").

## Translation pass (English only - translate)
- people.json `hobbyWord.<id>` (34) and `hobbyGroup.*` (8); server.json `setup.core.addedNewHobbies`.
- Every language's style.ini `[_hobby]` needs a word for the 34 (without one, bots type the English id in
  {hobby} lines), and botchat-<file>.ini lines for them (until then bots of that language don't bring them up;
  the hobbies still roll).

## Tests
- tools::people (shipped_hobbies_are_the_files_and_each_has_lines, new_hobbies_join_a_changed_file_once, the
  older hobby tests on the list before 2.0), setup::tests::edited_configs_are_kept (the merge, once), the UI
  fixtures (fixtures/botchat) written again; botchat.spec.ts counts 51/52 rows, bot-unsaved.spec.ts adds
  "knitting" (fishing is a shipped hobby now).
- scripts/botchat-sim.py still rolls only the 16 (its sim never picks the new lines).

## Follow-ups (done)
- **A host's edit moves few bots again.** The extra draw (hobby_from in gm_people, HobbyTable::from in people.rs)
  is a ticket draw now: each extra hobby holds as many tickets as its extra weight, each a number from the name and
  the hobby's id (hobby_ticket, the same in both, pinned by a check in each), the lowest wins. An edit only moves
  draws to or from the hobby it changed. own_hobbies_change_as_few_bots_as_they_can runs on the full 50 again
  (70%+ kept); the shipped test checks gym 6 -> 12 moves only to gym; gm_people_selftest checks skate 20 -> 40 the
  same way. Bots' 2.0 hobbies differ from the first cut of this branch (none shipped yet); the 16-only behavior is
  the same as before.
- chatlines.json section labels for r_mygo and the six r_offer_* sections (English only - translate).
