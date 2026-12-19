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
- The chatlines.json labels for r_mygo and the six r_offer_* sections are integration's (chatlabels-120), not this
  branch's: every_shipped_section_has_a_plain_label passes once that's in feat14-120.

## Batch 2 (owner: over 100, so conversations feel real)
- **123 hobbies** (the 16 + 107; gm_people, people.rs and the page read 160 at most now). 73 more: sports (cricket,
  rugby, baseball, golf, cycling, ufc, tennis, swimming, climbing, hunting, camping, motocross, karting, surfing, f1,
  karate), games and tabletop (warhammer, mtg, dnd, finalfantasy, zelda, smash, tonyhawk, guitarhero, newgrounds,
  myspace, emulators, yugioh, neopets, habbo, sims, maplestory, retro, chess), making (modding, tuning, photography,
  drawing, writing, hamradio, modelkits, webdesign, collecting), music (drums, karaoke), jobs (farming, nightshift,
  mechanic, mcdonalds, delivery, construction, trucking), life (baby, dating, divorce, church, cat, aquarium, gardening,
  motorbike, netcafe, animecon, kids, beer, paperround, driving, grandkids) and rare oddballs at 1 (falconry,
  beekeeping, juggling, magictricks, metaldetecting, birdwatching). 10 English lines each.
- **Weights by who they are:** a `[hobbies]` line's third field, `trait=value:weight` words (`cricket|1|region=uk:10
  region=au:12`, `golf|2|age=adult:3 age=old:12 age=kid:0`; the last that fits wins; 8 at most). An older file's
  third field ("man", "woman", "-") has no `=` and is still skipped. With any such words in the list, gm_people works
  the hobbies out again once a bot's traits are settled (hobbies_for, after the leans and a named bot's traits; the
  same draws, so a host's edit still only moves draws to or from what it changed), and a never-together pair moves a
  hobby, never a trait. people.rs who_is does the same for a plain lobby. The kids-never pairs from batch 1 are gone
  (age=kid:0 does it without rolling a kid's age again). Some of the 16 have their own words too (school, work,
  girlfriend by age; footy by region), and batch 1 got region/age weights (hockey Nordics, nfl/baseball US, anime JP,
  pokemon/runescape kids...).
- The generic line is now "{hobby} stuff tomorrow, then bed" (not for sleep); "brb, {hobby} stuff" reads for all.
- Bot people > Hobbies: 13 groups, a Find box, each row's own weights in a small line ("How common for some: UK 10,
  Australia 12"). English only - translate: people.json hobbyWord.* (73 more), hobbyGroup.tabletop/outdoors/making/
  jobs/odd, hobbies.find/noMatch/modsFor/modsInfo.
