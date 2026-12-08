# Orders the bots understand

Every order and question `gm_botchat` reads from chat and voice (`parse_intents` in
`plugins/scripting/gm_botchat.sma`). The matcher reads a line as said, then without fillers,
politeness and articles, then by verb and object; wording, plurals and word order shouldn't matter.

- **Who**: a name ("Nap, ..."), "guys" / "everyone" (the team), "someone" (one), or nobody named (the
  nearest; on Always everyone near for a follow or a come). Names carry over: "Ethan, follow me. Get a flash."
- **Where**: a, b, mid, "the bomb site" (the nearest), any place on the radar, "there" (where they aim), "here".
- **Several**: up to three parts, split at commas, stops, "and", "then".
- **When**: "when we get to <place>", "when i say" (then "now" / "go"), "next round", "for 2 minutes", "till the plant".
- **Several people**: a named bot does as whoever asked last says, "everyone" is the newest order, and otherwise bots are shared out evenly; "stop" ends only your own.
- **Fixing it**: "i meant b", "the other site", "not you, ethan" within 20 seconds. A bot that asks "where?" or "who?" takes the answer for 10.
- **The radio menu** is read as the same orders (cover me, hold this position, wait for my go, go go go...).
- **Again**: "come on", "again" within 20 seconds repeats the last order.
- Not orders: "ill go b", "i got flashed", "nice flash", "who threw that", "dont ...".

**The order model** (`orders.rs`; comes with voice commands or AI Conversation, no switch of its own): a line the matcher reads nothing in, or only
part of, is asked of `ls-intent` (`app/intent-agent`; the cvar `gm_orders_model` says where, `gm_orders_wait` how long).
It answers in the matcher's own words, or nothing; below its gate (`orders.rs` GATE), or when its answer leaves out an
order the matcher did read, the line goes on as said. "kys" and Jailbreak's "X is a rebel" / "kill the rebel" are never
its to give. A new order here: add it to `app/intent-agent/src/orders.rs` too, and to the training data
(`~/loner-strike-sim/intent2`: `ls2.py`, `gen.py`), else the model can't pick it. `LONER_STRIKE_ORDERS_MODEL` names a
local model file for testing.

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
| play: pace | walks silently / runs again | be quiet / no running / hurry up |
| play: place | moves aside, spreads out, stays behind, leads | get out of my way / spread out / you go first |
| play: watch | holds, aiming where the person aims | watch that door / hold that angle / watch left |
| play: wait for | holds, then goes where the person aims | wait for my go / wait for my flash / get in position |
| play: guns | switches gun, silencer, picks one up, buys one | switch to your pistol / silencer on / buy an awp |
| play: fire | holds fire / fires again | hold your fire / dont shoot / weapons free |
| play: round | hides and lives, holds off planting, guards or fetches the bomb | save your gun / dont plant yet / guard the bomb |
| play: who | goes for, leaves or knifes an enemy; protects a teammate | kill him / he's mine / protect nap |
| play: callouts | acts on it | he's low / he's defusing / behind you |
| play: attend | stops and looks at the person | leek stop, look at me / listen up / eyes on me |
| play: copy | does what the person (or a bot) does | copy me / do what i do / everyone copy leek |
| play: games | red light green light, statues, chase, simon says | lets play red light green light / simon says jump / chase me |
| play: strat | a silly plan for the round, really played | strat roulette / give us a dumb strat / whats the strat |
| play: silly | bodyguards, tower, wall, disco, flashlights, moonwalk, nade party, statue | be my bodyguards / make a tower / disco |
| play: say | types it in chat | say gl hf in all chat / say hi to them / say gg to everyone |
| talk | about orders | who's following me / what are you doing / say that again / shut up / you can talk |

Team talk is read as the nearest order: anchor (hold), lurk (flank), execute (rush the site), retake, default and contact (walk),
push up (follow), bait (lead), exit frags (save), play for time (guard the bomb).
