# Orders the bots understand

Every order and question `gm_botchat` reads from chat and voice (`parse_intents` in
`plugins/scripting/gm_botchat.sma`). The matcher reads a line as said, then without fillers,
politeness and articles, then by verb and object; wording, plurals and word order shouldn't matter.

- **Who**: a name ("Nap, ..."), "guys" / "everyone" (the team), "someone" (one), or nobody named (the
  nearest; on Always everyone near for a follow or a come). Names carry over: "Ethan, follow me. Get a flash."
- **Where**: a, b, mid, "the bomb site" (the nearest), any place on the radar, "there" (where they aim), "here".
- **Several**: up to three parts, split at commas, stops, "and", "then".
- **When**: "when we get to <place>", "when i say" (then "now" / "go"), "next round", "for 2 minutes", "till the plant".
- **Again**: "come on", "again" within 20 seconds repeats the last order.
- Not orders: "ill go b", "i got flashed", "nice flash", "who threw that", "dont ...".

To see how a line is read: `gm_botchat_parse "<line>"` in the server console.

| Order | What happens | Examples |
|---|---|---|
| follow | goes with the person (Always: till the round ends) | follow me / come with me guys / cover me |
| come | comes to the person | come here / get back here / help me |
| hold | stays put (Always: till told otherwise) | wait here / hold this spot / dont move |
| goto | goes there and holds; Ts told a site push it | go b / everyone rush the bomb site / one of you go long |
| goto back | falls back to spawn | fall back / retreat / back off guys |
| goto flank | watches behind | watch flank / cover our back / someone flank |
| fake | makes noise at one site, then the other | fake b / fake a then go b / lets fake a |
| defuse | to the bomb (CT, bomb down) | go defuse / tap it / stick it |
| release | ends their order | nvm / do your thing / stop |
| plant | the carrier plants | plant b / you better plant / plant near me |
| givebomb | the carrier hands over the bomb | give me the bomb / pass the c4 / ethan give me the c4 |
| util | throws a flash, smoke or HE at a place | flash b / can you guys flash the bomb site / smoke mid for me |
| buynade | buys grenades, now or next round | buy flashes / get a flash / everybody buy a grenade and throw it |
| nades | says which grenades it has | got any grenades? / do you have a flash / how many nades you got |
| drop | gives its gun | drop me an ak / can someone drop / drop pls |
| buyfor | buys the person a gun | someone buy me an awp / buy me a gun / buy me this |
| buycall | how the team buys | eco / lets force / full buy |
| info | a callout | two long / they are b / awp mid |
| crazy | a stunt | do something crazy / go nuts / surprise me |
| crazy (knife) | runs in with the knife | rush in with your knife / knife rush / run in there with your knife |
| conga | a line behind a leader | conga line / single file / leek, you take the lead |
| lineup | stands in a row | line up / form a line / get in line |
| circle | runs round the person | circle around me / run circles / orbit me |
| dance, bow | does it | do a dance / show me your moves / bow to the mvp |
| jump, crouch, look, sayhi | does it | jump up and down / crouch / look at me / say hi |
| doit | shoots the sky, looks up or down, throws its gun, spins, knife out, stops firing, reloads | shoot at the sky / throw your gun in the air / spin around |
| shoot | shoots what they aim at | shoot that / shoot the box / shoot the wall |
| shooteach | shoot each other (asks first with friendly fire) | shoot each other / kill each other / everyone shoot each other |
| spray | sprays its logo | spray that wall / go spray something / spray here |
| pair | two stick together | raj and lamb stick together / pair up / you two go together |
| trade, boost, guard | teamwork | trade me / boost me / cover me while i plant |
| duel, race, hideseek | games | knife fight me / race me to b / lets play hide and seek |
| rule | a rule for next round | pistols only next round / knives only / awp only |
| gunpile | guns in a pile | throw your guns on the floor / gun pile / drop all your guns |
| teach | shows a spot | teach me a spot / show me a smoke / any good spots |
| roast, praise | says something about someone | roast lamb / make fun of raj / say something nice about me |
| kys | answered as banter | kys / go die / kill yourself |
| money, gun, hp, armor, kills | about itself | money? / what gun do you have / how much hp |
| left, seen, whereyou, bomb, whohas, theirs, sure | about the game | how many left / where are they / who has an awp |

# Jailbreak

In Jailbreak the warden's own lines (`jail_parse` in `gm_botchat`, done by `jb_spoken` in `gm_jail`) are read
first: typed in either chat or said out loud, both sides hear them. `gm_botchat_jail "<line>"` shows how one is
read. Not orders: questions, "i'll ...", "if / when ...", "he said ...", "don't ..." (but "don't move"), and
anything a prisoner says. `gm_botchat_selftest` has the wordings and the ones that mustn't count.

- **Who**: everyone; a name; "you two", "you three", "hey you" (who he's looking at); "everybody except X".
- **When**: "on three", "when i say go" (then "go" or "three"), "in five seconds".
- **Two in a line**: "go to the yard and line up": the second once they've done the first.

| The warden says | What happens | Examples |
|---|---|---|
| open | opens the cells | open the cells / let them out |
| out | opens them, and they come out | everyone out / get out of your cells |
| cells | back in their cells | go back to your cells |
| follow, come | after him; to him | follow me / come here / gather around me |
| stay | they freeze | freeze / don't move / stop right there |
| go to | where he's looking; the pool, the yard by name | go over there / everyone go to the pool |
| line up | in a row before him, or along the wall he's looking at | line up / get up against that wall |
| crouch, stand, jump | where they stand | get down / on your knees / stand up / jump up and down |
| face away, look | away from him, at him, up, down | face the wall / turn around / look at me / hands up |
| drop | knife out, eyes down | drop your weapons / knives away |
| spin, dance | for a few seconds | spin around / everybody dance |
| freeday | a freeday (for the ones named) | it's a freeday / do whatever you want |
| games | race, boxing, Simon Says, red light green light, hide and seek, last to react | let's play Simon says / race to the pool / you two box |
| last one, first one | a race, or last to react; the first one wins | last one there dies / first one to jump wins |
| Simon says | a call (starts the game); without it, a trick | Simon says crouch / jump |
| red light, green light | calls it himself, in the game | green light! |
| stop, cancel | ends the game; no orders | stop / game over / cancel / never mind |
| X is a rebel | kill on sight | Bob is a rebel |

Any person who's a guard, to the guard bots ("guards, ...", a guard's name; just said, when he isn't the warden):
cover the cells, watch that door, follow me, come here, hold your position, hold your fire (30 s: not at armed
rebels), kill the rebel (X), as you were.

A bot is the warden: "warden" (boss, chief; by voice "warren", "Gordon" too) at the start or end of a line is said
to it, from either side: what do we do, repeat, how many rebels / left, can we have a freeday, last request, open
the cells, let's play ..., stop. It decides by who it is (a guard's word counts more); other talk it answers as
itself. No warden: one line says so.
