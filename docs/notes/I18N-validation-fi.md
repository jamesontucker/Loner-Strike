# fi validation: what was applied

Inputs: two independent reviews of all Finnish text, app, Studio node catalog and loner_fi.txt
(A: 284 findings, B: 282). About 90 keys were named by both; where they were, the better
wording won, and some pairs were merged.

- **A: 284 applied, 0 rejected.** On about 15 keys B's or a merged wording was used instead of
  A's (listed below).
- **B: 280 applied, 2 rejected.** On about 20 more keys A's or a merged wording was used.
- About 780 keys changed in all, counting the sweeps.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B game PB_TOO_LATE_TO_NOMINATE (+ _2) | "Liian myöhä nominoida…" | "Liian myöhäistä" is standard Finnish; "myöhä" is dialect | kept |
| B misc playVoice.key / keyButton | "Puhepainike" (follow the old glossary) | It's a key bind; A was right that players say "näppäin" | glossary changed to puhenäppäin; server playvoice.* swept to it |

## Picks between A and B (and small changes)

- Cooldown: A wanted the glossary's "jäähdytys" for the palette; B was right that it means
  cooling something. Now "jäähtymisaika" on every cd~ node and "Jäähtymisajat" in the palette.
- Vote kick / ban: A's "Votekick" / "Voteban" (the commands) won over B's "Äänestyspotku"; the
  game's EX_VOTE_* lines were swept to the same names.
- Warden (Jailbreak): B's "warden" over "vanginvartija" (which only means a guard); all 22 game
  lines, players tag.warden and mods desc.jail.
- player~down "Out after": B's "Menehtyy" (A: "Pois pelistä"); spawn_weapon "Back after": B's
  "Palautuu" (A: "Palaa takaisin").
- studio inspector.one: A's "Laajuus" (B: "Yksi arvo:"); results.neverRan: A's "jäi
  suorittamatta" in both forms; everyKillEarnsTheKiller: A's "frägistä"; palette.switch: A's
  "Haaraudu: {{name}}".
- people temper: A's "Pinna" (B: "Temperamentti"); anti_camper: A's "Kempparivihaaja"; letterDesc.K:
  B's "Haluaa adminiksi" (matches adminWannabe).
- creatures special / machine / alien: plural like their siblings, "Erikoisolennot", "Koneet",
  "Alienit"; misses: A's "Menee ohi"; summary.who.boss: A's "Bossitason kestävä".
- assets special: B's "Erikoistekstuuri" (texture kind next to Taivas, Vesi).
- panels laddersAlt: A's colon form ", tikkaat: {{count}}".
- match lengthNote / overtimeNote: merged, "ensimmäisenä … kierrosvoittoon yltänyt voittaa",
  money as "10 000 $:n".
- moderation theirDiscordDms: A's "ovat kiinni"; backup restoringArea.sprays: A's busy form.
- toolsCommon playPause: B's "Toista tai keskeytä"; turnsStaysUpright and siblings: A's "sinua
  kohti" forms.
- start.intro / setup done.text: "muodostaa yhteyden siihen itse" (both said "yhdistää itse"
  lacks an object; A's "liittyy" would make the app join the game).
- overview spectateOnAndPressThe, sounds friendsDownload, GMS_BR_ZONE_START ("Alue alkaa
  kutistua"), GMS_GM_BF_BREAKABLES ("rikottavia esineitä"): own wording.
- Studio "By" pins (shared first-pass label "Tekijä"): kd~on_down "Kaataja", kd~on_up /
  kd~revive "Nostaja", ent~find_all "Hakuperuste"; rel~position_of Right = "Oikealla".

## Patterns swept across all of fi (app, nodes.json, loner_fi.txt)

- Loner-Strike case endings: every -ä/-stä/-llä/-ssä/-ssään form to back vowels (26 strings in
  nav, settings, setup, players, mods, maps, hostingGuide, sounds, tools, viewer, studio, game).
- Kick: every "kickata/Kickaus/kickit" (about 45 strings in sharing, serverExtras, admins,
  moderation, community, server) to potkaista / potkiminen / potkut.
- Bot people: "Bottien ihmiset" to "Bottihahmot" in tools, toolsCommon, backup, people, server.
- Teach-the-bots buttons: "Opeta botit tälle kartalle", "Opeta uudelleen", game GM_NAV_LEARN.
- Studio shared short labels fixed per key: Volume on all snd~ nodes, Pitch on vec~rotate (help
  too), Map on map~* (Sanakirja), Item/Items on array, for_each_array and random~weighted (Alkio),
  Key on in~tell_bind, Order on array~sort / save~top, Who on vol~on_begin/on_end, Voice channel
  on snd~play_on / snd~stop, Clear Timer, the By pins above.
- "ottaa vahinkoa" to "saada vahinkoa"; "kulku" for flow to "suoritusvirta"; "tulosteet" for
  Function outputs to "lähdöt"; "Osuttu …" pins to "Osuman saanut …"; "Kuolemattomuus" to
  "God mode"; "eri suuri" to "erisuuri"; logic~equal (any type) to "Sama / eri".
- "Pidä hiiren oikeaa …" hints (navfix, editor) to "… pohjassa"; "Sido näppäin" to "Bindaa";
  "tarkkuuskivääri-" hint marks to "tarkka-ampuja-"; "Liitä erityisesti" to "Liitä määräten";
  editor and Studio "kierros" tours to "opastus".
- Intransitive "yhdistää" (friends, servers, sharing, webStatus, agents) to "liittyä" /
  "muodostaa yhteyden".
- "Mikään X ei vastaa." with no object to "Hakua vastaavia X ei löytynyt." / "Ei osumia."
  (toolsCommon, spray, creatures, mapCopy, editor, studio); lines that name the search stay.
- Passive with a plural subject ("eivät lasketa", "ei suoritettu"): server, studio, nodes,
  health.
- "Varmuuskopiointi ja palautus" to the real section name "Varmuuskopio ja palautus".
- "out until the next wave" lines: "ulkona" to "poissa (pelistä)".

Glossary updated with all of the above (new section "Settled by the validation").
