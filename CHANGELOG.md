# Changelog

What changed in each version. The downloads are on the [Releases](https://github.com/jamesontucker/Loner-Strike/releases) page.

## 2.0.1

Radio fixed on Windows, AI Conversation on Linux and in 10 more languages, bots that play by the same rules as you, a new Hide and Seek: Chase mode, and far fewer stuck bots.

### Radio
- The radio works on Windows again: stations start in a second or two instead of giving up with "isn't answering" (the website radio too)

### AI Conversation and bot voices
- AI Conversation on Linux, with the mic
- More languages: Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh, Uzbek, Hungarian and Thai
- Full keeps running on the model you have until you download the update, offered right on the AI Conversation block; the old model's file is removed once the new one is in
- 180 new bot voices for the new languages (802 in all), speaking the common lines out loud
- Every bot chat language gets its own bot nationality: names, cities and chat language

### Smarter bots, every mode
- Bots play by the same rules as you: every move is a real key press, no hidden speed or gravity help
- Trick jumps: gap jumps, crouch jumps, long jumps and prestrafe, only where a real player could make them and only when it helps
- Jump routes for almost every map in the nav download
- Better on ladders, edges and drops; far fewer bots stuck

### Stuck bots fixed
- de_mirage (mid fence, the crate on cat, A site), de_cpl_mill sewer (they shoot the grate now), cs_militia yard fence, cs_assault, cs_siege, cs_estate, as_oilrig, de_survivor, de_torn and more
- Random spawns no longer put players out of bounds (cs_assault)
- Bots no longer flip-flop over a bomb they can't reach

### Hide and Seek
- New mode: Hide and Seek: Chase. Runners flee, seekers chase with knives
- Seekers search properly and handle pits, ledges and ladders; runners don't hide where nobody can reach

### Zombie modes
- Zombies chase smarter: cut-offs, following jumps, sweeping camp spots, stacking on heads to reach campers
- Zombies left standing still go after the nearest human
- Human bots climb up to camp spots properly

### Base Builder
- Bots play by normal Base Builder rules: no more floating or teleporting into bases
- Zombie bots get in through doors, crawl spaces and up towers; builders hold their fort and escape while shooting when it's overrun
- Builders no longer get shut out of their own base or stall at the door
- Bot damage bonus is now a host setting, off by default

### Racing
- Bots drive real racing lines, brake for corners and learn each track
- They throw grenades and shoot while racing (Death Race too)
- Far fewer crashes, lava deaths and pile-ups; getting into karts is reliable

### Scoutz and Knivez
- Bots use the low gravity: perches, high jumps and steering in the air

### Weapons
- Up to 128 custom weapons on a server (was 32), and bots buy and use all of them

### The app
- Game resolution is never overridden; new Resolution setting with clear info
- Your game is named after you by default instead of "Half-Life", and you can rename it in Play or Friends
- Every slider has a number box you can type in
- Map Viewer: new Jumps layer. Nav Fixer: view, add, delete and test jump routes
- Weapon Studio: fixed imported models not being recognized
- Round-end music: tracks you turn off stay off
- Fewer freezes with AI on: AI helpers restart only at a quiet moment
- Crash and freeze records in Copy diagnostics

### Hosting
- Server language files always get sent (fixes blank menu text)
- Discord links are kept when a server updates
- Server-list fix for servers with long rule lists

## 2.0.0

Career, bots you can talk to out loud, a much smarter bot brain, Practice, three new studios, eight new modes and 45 languages. How-tos for all of it: lonerstrike.com/docs

### Bots: how they play
- Bots trade and pair up like a team: an entry with a partner close behind
- Three times the grenades at contact, thrown like real teams
- Force-buys, saves and retakes the way 1.6 teams played them
- Bots hear and notice like people, and dark corners hide you
- Snipers wait for the shot, and an enemy AWP gets called out
- Tactics: plans for your bots, plus era playbooks from real matches on 18 classic maps to copy and make your own
- Callers read the round, and CTs rotate and retake together
- Bots swim and ride trains and lifts, and no longer climb walls or take deadly falls

### Bots in every mode
- Zombie Plague: zombies climb to reach you and hunt the lone human
- Zombie Escape: bots press the buttons, hold the doors and ride out
- Deathrun, Death Race and Racing: bots run the course, dodge the traps and drive
- Base Builder: bots build and hold real bases, and zombies crawl into tunnels
- Jailbreak and Hide and Seek: bots play every role
- Bots buy custom weapons and pick classes that suit them

### Talk to your bots
- Say orders out loud in Play (Windows and Mac), in plain words
- Orders with a time, teamwork and games: "hold B for 2 minutes", "race me" (what you can say)
- AI Conversation: bots write their own replies, on your computer (Windows and Mac apps, and Linux servers)
- Bot voices: 622 voices of every age, kids to grandpas, in 14 languages
- Spoken answers in about 2 seconds, and live lines so a bot can say anything
- Bots remember you, and bot friends come along to any game
- Talk back to a bot and it keeps the conversation going, and bots talk about the mode you're playing
- Mic spammers, if you want them: music and sound clips, like old pubs

### Career
- Run a clan through the 2000s scene: seven leagues, weekend cups and the World Cyber Gathering
- Quick start, or take over a clan, build one from tryouts, or bring a roster
- Three ways to play a night: call it, play under a bot caller, or coach
- The Locker room and a living world: players who talk, argue, get poached and remember
- The Locker room is real IRC: @nick, private messages and Tab completion, and the league forum is busy every week
- How to play: the full Career guide, from Career's Help
- Your five on a 3D stage, a plan trail on the floor, and Ask the coach about any round
- Co-op: up to four friends join your clan

### Practice
- Practice: grenade lineups from real matches, prefires, retakes, aim and executes
- Build your own drills and share them in Community
- Match reviews: the coach explains your Classic games

### Modes
- Eight new: Jailbreak, Racing, Death Race, Zombie Escape, Fun, Grenade War, Gun Game (Solo) and Practice
- Every list of modes in groups: Classic, Deathmatch, Zombies, Movement and more
- About 130 new mode settings, with tables for guns, shops and classes
- Two new surf maps

### Studios and the editor
- Weapon Studio: guns, launchers, gadgets and power-ups, tried on a 3D range
- Class Studio: kinds of player with up to 16 abilities
- Skin Studio: your own look for weapons, player models and hands
- Export a mode, weapon, class or creature for any AMX Mod X server
- Map editor: terrain, surf ramps, run timings, a quick test with bots, and more common map-editing tools
- Map hints show bots where to camp, snipe, jump and build
- The map editor and Game Mode, Creature and Plugin Studio are out of beta

### Hosting and servers
- Linux servers: fixes for servers that wouldn't start or kept restarting (details)
- Server updates go in whole, and a failed Linux update is put back
- Bot voices and AI Conversation on your servers, when you turn them on
- Backups take your weapons, classes, creatures, modes and map hints

### The app and the overlay
- The overlay (F9): modes, maps, bots and orders over your game, on Windows, Mac and Linux
- A new sidebar with six hubs, and Jump to (Ctrl+K) finds anything
- Color vision modes (Settings › Accessibility)
- Steam Deck: the window fits, with a controller layout and Steam's keyboard
- Removing Loner-Strike takes out only what it put in your game

### Languages
- The app in 45 languages, and the game's menus follow
- Bots chat and take orders in 38 languages, and some come from other countries
- Voice commands in 14 languages

### Fixes and security
- Servers no longer crash after a map change, at a Zombie Escape start, or on a broken map navigation file
- Base Builder stores passwords hashed (see below)
- A safer app: a private key for its local connection, and no unsafe download redirects


### Important
- Linux app: AI Conversation and talking to the bots on your mic in your own game aren't in the Linux app yet; an update is bringing them. Linux dedicated servers have both now.
- Updating from 1.1? The update refreshes everything you had. Death Race and the Parachute add-on are new optional mods: add them in Library › Mods.
- Ran Base Builder before 2.0.0? It kept account and admin passwords in plain text and in its logs. Delete the server's addons/amxmodx/bbLogs folder and change your admin passwords. Once players can log in again, also delete addons/amxmodx/data/sqlite3/basebuilder.sq3.before-hashing.bak (the copy made while switching to hashed passwords).
- Servers could crash right after a map change, when a plugin ran the server's command queue itself. Plugins never do that now.
- Earlier bot brains could crash a server on a crafted map navigation file (.nav). The 2.0 brain refuses broken ones.
- Linux servers: unlisted or LAN servers were restarted about every 3.5 minutes since 1.0.0, and servers on Ubuntu 22.04 or Debian 12 didn't start from 1.0.0 to 1.1.0. Both are fixed; each server's system service is rewritten before its next start.
- Removing Loner-Strike takes out only what it put in your game. If you used 1.1.0 with Condition Zero, the uninstaller may ask you to run Steam's Verify integrity of game files.

---

The full list:

### Career
- Run a clan through the 2000s scene in a made-up world: seven regional leagues (the CXL, ClanHub EuroLeague, Eastern Cyber League, Liga Latina de Clanes, PC Bang Pro League, NetWeb Gaming League and CyberFragger League), each with four divisions and a regional cup, weekend cups for prize money, and the World Cyber Gathering at the top. The top teams are affectionate parodies of the scene.
- New career: Quick start, or set it up yourself in four steps. Take over a clan, build your own from tryouts, or bring a roster. Play as Captain or Coach, from Entry to Anchor.
- Seasons from 2003 to 2007, with the rules of each year (MR12 to MR15, new maps), Normal or Short seasons, Relaxed, Standard or Hardcore consequences, your own pace or real time, and a Hall of Fame.
- Match nights: Lineup, Scout them, Plan & practice, then Play it, Watch it from spectator, or Let bots play it on a hidden server.
- Three ways to play: call the shots yourself, play under a bot caller (suggest a plan with "how about...", overrule him with "lets do..."), or coach from the side. Calls work typed, spoken or from the overlay, even with the bots' chat replies off.
- Callers: how well a caller reads the round comes from his skill, his calling experience and teamwork, and his style from his personality. Calling experience grows with every round called.
- Team chemistry: players who have played together trade and cover each other a little better; a new player starts with none. Veterans gain game sense slowly and lose reflexes as they age.
- The Locker room: your clan's channel, IRC style, with about 150 questions from your players, their promises, plans and arguments remembered into matches, and typing to any of them (with AI Conversation, they answer what you write).
- Half-time notes from the coach, a live match page with the map, a kill feed and your K/D, Watch live for other clans' matches, and Why you lost or How you won with Ask the coach about any round.
- Recruit through Tryouts, Transfers or Make a player; bot friends can try out, or stand in for a night as a ringer.
- Past seasons, scoreboards, trophies and share cards; stats for a spreadsheet (CSV) or JSON; leagues of your own in the league editor (.lsleague); careers and rosters as files (.lscareer, .lsroster).
- The Locker room works like the IRC client it looks like: say who a line is to with @nick, nick: or just a name, and those players answer; Tab completes nicks, lines to you are highlighted, and private messages open in their own windows (double-click a nick, /msg or /query, /close). /me, /whois and /help work, and someone away says so.
- A Locker room question from the story holds the next night until you answer it, and Home says whose it is. The smaller ones still take a default.
- The league forum lives every week: LF clan, recruiting, scrim calls, polls, configs, newbie questions, server ads, PUG nights, map gripes and LAN parties, plus a thread for each of your matches and your roster news. Open is the busiest; trash talk and ringer jabs only come with Drama on.
- Your clan site's customizer shows every change live on the site itself before you save. fragwire.net's headlines and the HLTV page are easier to read.
- The division's sponsor wants results: its pay follows your last four league matches and your reputation, and a long losing run makes it pull out for the season (later with a better name, never on Relaxed). Three league wins in a row then bring a local sponsor at half the pay. Local sponsors are small businesses from your clan's own country.
- A league entry fee the fund can't pay starts the season a division lower, and the League page and the Fund say so before the turn. The fund never goes below $0.
- A player found guilty of cheating is banned from every night until the season's turn, and a good reputation and a sponsor weigh in the verdict. League and cup finals draw a final's crowd, not only LAN nights.
- One bench rule: a player who sits out without asking loses 1 morale every second match in a row on the bench.
- How to play: the full Career guide on the docs site, a first season step by step, opened from Career's Help, the careers list and New career.
- Co-op: up to four friends join your clan from their own Loner-Strike, connecting straight to your app (the same network, your router, a playit.gg tunnel or a virtual LAN). Nights run on your computer, with a ready check.
- Career notifications: match nights, Locker room messages, scrim requests, offers, results, trash talk and invites.
- The plan trail: in Career nights and Practice, the way to your part of the plan is drawn on the floor.
- Players learn plans through dry runs, scrims and matches: a less-practiced plan gets sloppier throws and timings, and each player's Utility rating decides how well he throws.
- Looks: a photo for each person, with a crop, and your players' own models in the game. The Team page shows your five on a 3D stage.
- A living world: late players, cheating claims, dues, tiredness, gear, real life and poaching, as much as the career's Living world setting asks for.
- Rival skill (Gentle, Normal or Steep), and how many women the world a career makes has.
- Kick a clan member, with or without telling him; he may come back for revenge.
- Career plays on Condition Zero's own maps too, with Condition Zero's chatter.

### Talking with your bots
- A voice conversation with a bot goes on as long as you keep talking to it; typed ones run 10 to 15 lines.
- Bots know when you're answering them, without their name, and several can talk together in a group.
- Bots complain less and talk more like people: a nice play, the score, the map. Plan names are only said in Career and matches.
- Orders with a time: "hold B for 2 minutes", "till the plant", "rest of the round", "till I say stop".
- Teamwork: trade me, boost me, cover me while I plant, don't peek, you two stick together.
- Games: knife fight me, race me, hide and seek, pistols only next round, teach me a spot.
- Fun: do something crazy, conga line, dance, line up, bow to the MVP, a gun pile party, roast me.
- Say the name of one of your Tactics plans and your team runs it.
- Bots remember: a grudge after a rude line (sorry clears it), and favors they ask back.
- A busy bot passes an order on or does it after the fight, and one that can't says why. Bots follow orders starts at Mostly.
- On Always, bots don't ignore or turn down a teammate's order.
- A new order ends the one before it, so a bot that was following you goes where you send it.
- Bots tell where enemies are in team chat only, and only in modes where places matter.
- Round and team talk fits the mode: "eco", "save" and drop requests only with buy rounds, "b rush", "who has the bomb" and "rotate" only where a mode plays for the bomb sites or hostages, and no round-start radio calls in deathmatch, Gun Game, the zombie or party modes.
- Every mode has talk of its own: War3 ults and races, the infection, the warden and last requests, the build phase, run times, Gun Game levels, the zone and loot, the traps, hiding, the ball, in every bot chat language. AI Conversation is told what the mode is played for.
- Talk to the bot you just heard and it answers and keeps the conversation going, typed or on the mic, with several bots talking too. "What did you say" or "huh" gets its line again.
- Bots have real back-and-forths of their own now and then, two or three of them, each line answering the last; jump in and they talk to you.
- The same line doesn't keep coming back ("stormtrooper aim"), and missed-spray talk is rarer in deathmatch.
- Bots understand what you ask however you word it, typed or spoken, with an order model on your computer, in English, German, Spanish, French, Italian, Portuguese, Russian, Ukrainian, Polish, Latvian, Turkish, Chinese, Japanese and Korean (small; the big one understands more, in English). An order it can't place in 1.5 seconds goes to the phrase matcher, so "hold B" always works.
- Bots glance at whoever talks to them.
- Bots answer much faster: a question you say out loud gets a spoken answer in about 2 seconds (was about 10), and a spoken order is acted on in about half a second with a graphics card.
- Ask "where's Pickle", "is Pickle alive" or "what is Pickle doing" and a teammate says, from the game.
- Orders can name custom weapons ("drop me a plasma"), and asking for the bomb in freeze time gets it dropped at once.
- A busier pub: at Chatty, the new default, several bots answer lines to everyone and banter with each other.
- Whoever talks sees what voice heard, or that it wasn't caught.

### AI Conversation
- Bots can write their own replies with Loner-Strike's own model, in your game and on your servers. It runs on your computer or server, and nothing you say leaves it.
- Two models: Light (550 MB, English) is fast and fine on most PCs. Full (1.3 GB, eight languages) is better company and needs a strong PC. A tag shows which fits yours.
- Windows: the model runs on the graphics card when it fits there beside the game. Mac: on the Apple chip. Linux servers can run it; the Linux app doesn't have it yet.
- When the model is slow, stops or writes something odd (off topic, rude when bots can't be, or claiming things from after the 1.6 days), bots say a written line. A model that stops starts again by itself.
- Bots live in the 1.6 days: ask about CS2 or Discord and they've never heard of it, each in their own way.
- Someone who shares bad news gets an answer in that bot's own way, kind or rough, but never a joke at their expense. Someone who sounds really down always gets a plain, kind line.
- In small talk, bots remember what you told them a while ago in the same conversation.
- AI Conversation and voice warm up before you spawn, so a game isn't restarted for them.
- Bots never ask for pictures, where you live, contact details, or to meet.

### Bot voices
- Bots say some of their chat on the voice chat, each in a voice of its own: 622 invented voices of every age (124 of them kids and very old people), kids, teens, adults and the odd grandpa or grandma gamer, with native casts for German, Spanish, French, Italian, Japanese, Korean, Portuguese, Russian, Chinese, Latvian, Polish, Turkish and Ukrainian. Bots that chat in Latvian, Polish, Turkish or Ukrainian say their most common lines aloud and type the rest. The pack comes by itself the first time you host.
- Every voice is invented from a written description, never copied from a real person. Each bot keeps its voice, picked by its name, man or woman, the age it says in chat, and where it's from.
- Live lines: with a graphics card, the rest of a bot's lines are made on your computer while you play, in its own voice (Qwen3-TTS 1.7B, a 2.3 GB download). The app tests the speed first and keeps them off where they'd be too slow.
- Talk vs type: how much bots say instead of typing (60% is like a 1.6 pub), and Men and women.
- Mic spammers (off unless you turn them on): now and then a bot plays music or spams a sound clip on the voice chat, like HLDJ and HLSS users on old pubs. They stop when you turn them off, and the scoreboard mute works on them. Bots > Mic spammers: how many bots and how often they play, music or sounds, and the soundboard: add your own MP3, WAV, Ogg or FLAC files or a whole sound pack (zip, rar, 7z or a folder), or the Sounds page's packs in one click. Bot people: set a named bot to Never, Music or Sound clips.
- Callers say their calls out loud, and the core callouts are voiced in every voice (still typed too). About half the bots say "gl hf" when a Career match starts.
- Pick a voice for named bots, bot friends and Career players, and man or woman for every person you make.

### Voice
- Talk to your bots with your microphone in Play (Windows and Mac), always on or push to talk. Your voice stays on your computer.
- Fourteen languages, and a choice of speech model: Base is fast, Small hears better over noise.
- Voice no longer turns small talk into orders. "Guys", "everyone" and "you two" reach the whole group.
- Push to talk hears you over game sound and on a quiet microphone.
- A line is heard as soon as you let go of the talk key, and much faster on Windows.
- On Windows, and on Linux servers, speech to text runs on the graphics card when there's room on it.

### The bot brain
- Bots out of bullets act like people: they find a gun, take cover when shot at, or sneak up for the knife.
- Creatures leave downed players alone, walk and run smoothly, swing at gates, and small biters lunge.
- Bots no longer hop and crouch out of spawn together, and de_cpl_mill's bots no longer get stuck at a fence.
- The 2.0 brain is ReGameDLL ls32, for Windows and Linux.
- Zombie Escape: zombies get past each other on a ladder and at its foot.
- Snipers play like snipers: spots of their own on long lanes, waiting for the shot, stepping out of sight on the bolt. A long way off with only an edge of someone showing, a sniper waits for the body or head (blind long shots fell by about two-thirds in our tests, with the same AWP accuracy). The CTs' opening hold moves off the Ts' AWP once it's seen or has hit them.
- Enemy AWPs: one that's seen, or has killed a teammate, is called out with its place.
- Callers and plans: a caller reads the other side by skill, experience and teamwork. CTs on a plan rotate on information but leave one player on the other site, fall back toward help when a site is hit, and meet up to retake together.
- Era playbooks: on 18 classic maps, the LAN party, Matchmaking, Locked in and Gods styles run playbooks from real matches on each side you haven't made your own plans for. Each side was tested against plain bots; only mirage's CT side plays without one. Condition Zero's versions of seven of those maps use the same books.
- In classic games, bots hear the steps players really hear: running jumps, landings, ladders and running right after a shot too. Walking and crouching stay silent.
- Bots retake and save like 1.6 teams did: real save spots, and retakes from the ways in with grenades first (from real matches on dust2, nuke, train, cbble and tuscan).
- Trades: a bot whose teammate dies nearby goes for the killer its own way: the bold swing or wide-peek, others peek a step or flash first, the careful hold the angle, and newer players now and then freeze.
- Pairs: at the start of a round, bots that play together pair up, an entry and a trade partner close behind.
- Rifles fire short bursts at range, with more counter-strafe stops and less shooting on the move. Top bots aim tighter; lower skills are unchanged.
- Grenades: about three times as many at contact, like real teams. Pop flashes go in short round the corner, smokes into a site or onto the bomb, early HEs over walls. Bots turn away from their own flashes, and fuses are timed right.
- Buying: each bot buys its own pistol round, force-buys like a player (a cheap rifle or Deagle with armor), and keeps a flash on an eco.
- Against an eco, CTs always retake. The last CT can tap the defuse to draw the Ts out, then defuse for real.
- Someone stepping out of the quiet, or a shot from out of view, takes a bot a human moment to find. Dark corners hide players: bots see the map's real lighting.
- Calm turns are slow like a person's, most bots hold spots standing, and each bot has its own gun habits (knife out on calm runs, a quick switch).
- Snipers: the team buys its AWP, and the AWPer opens holding the enemy's first crossing. They scope only with a clear view, never on the run or in the air.
- Plans: holds form real crossfires, groups time their moves to arrive together, broke rounds get broke-round plans, and an AFK person never stalls a round.
- Getting around: bots swim up for air and climb out of water, break what's in their way, take ladders one at a time on custom maps, stop retrying a spot they keep getting stuck at, and board moving rides.
- Stability: no more crash on quitting on Windows, after a nav analysis on a Windows dedicated server, when a kicked bot was driving a kart, or after some map changes (ze_jurassicpark4). A broken map-hint file can't hang a server, and map knowledge never overwrites a .nav changed on disk.

### Bots
- What bots remember (Bots > Memory): the moments you shared, the nickname a bot gave you and how it feels about you. Forget one, have a bot forget you, or clear it all; it stays on your computer.
- Bot friends: add bots you like, bring up to 8 to a game (with you, against you or at random), or make one in Bot people.
- Bot people › Played with: the regulars you've played with, exactly as you last played them (each one's real traits are saved as you play), and any of them can be made a named bot and edited from who they are now.
- Base Builder: bots build bases, hold the door and pick classes. Zombie bots crawl into tunnels people build.
- Base Builder bots build neater bases, faster, and don't crowd the barrier before the round.
- Base Builder: builder bots walk into their base and stay in through the build, late joiners too, and nobody is shut in or out: doors and gates stay walkable while someone is past them.
- Zombie Plague: bots know who's a zombie, and spend their ammo packs well.
- Zombie Plague: zombie bots climb up to you. They jump and crouch-jump onto crates and ledges, crawl into holes and vents, take ladders and teleporters, where they used to wait on the floor below. The zombie maps' bot navigation now covers the crates, beams, ledges and walkways people climb to.
- Zombie Escape: the first zombies go back to their spawn, bots and people alike.
- Bots cross the canyon beams on ze_jurassicpark4.
- SoccerJam: more goals and passes. Hide and Seek: hiders sneak, flee and use the dark; seekers chase at a run, stab crouched hiders, and climb ladders and roofs after them.
- Bots ride trains and lifts, drive karts, and use a map's teleports.
- Last Stand: bots hold lanes and fall back together, and shoot down flying creatures.
- Bot settings in sections, with an ⓘ that explains each choice.
- Bot sprays: add your own pictures on the Bots page (Habits & quirks) and bots spray them on walls, each bot its own, like players did. Until you add some, bots spray the Loner-Strike logo.
- Condition Zero has its own hostages again: they follow closely, crouch and flee from gunfire, and talk. Rules > Hostage AI switches back to the classic 1.6 hostages.
- Zombie Plague: zombies hunt the lone, reloading or hurt human from several sides, throw infection bombs into groups, pick the class the moment needs, and give up on a human they can't reach. Humans hold holdouts in groups, use high ground and move on together.
- Zombie Escape: bots boost each other up ledges, shoot barricades together, wait for stragglers, shut the door behind them, and keep a rear guard when zombies are faster.
- Deathrun: runners judge gap jumps with a fitting run-up, shoot or press door buttons, steer around lasers, rising lava and conveyors, and try another way when stuck. The activator reacts in a person's time.
- Death Race: bots pick crates by skill and greed, open walls by gun, HE or sacrifice, and swim the crate pools.
- Jailbreak: prisoner bots carry out the map's breakout plan, guards take posts, rebels use vents, and "leave alone" is obeyed.
- Battle Royale: squads land together on their drop and follow loot routes.
- Racing and Fun: karts follow the line, take jumps and leave stuck karts. In Fun and Race PvP bots ram, use mounted guns, and hop into vehicles to chase or escape.
- Base Builder: save a base with /bases and bots rebuild it; bots move their base when a person builds on it.
- Tactics plans work in Hide and Seek, Jailbreak, Base Builder and Battle Royale squads, with ready-made plans for two Hide and Seek maps.
- Last Stand: hosts set the wave hunters' style mix (milder on easier difficulties); bots throw HEs into packs safely.
- Grenade War: throws lead runners and bank off walls. Scoutzknivez: bots strafe-jump and fly in low gravity.
- Bot hobbies: 123 from the 1.6 era, weighted by region and age. Bring in a BotProfile.db to add its named bots.

### Practice and match reviews
- Practice (its own page): Grenades (lineups with a path preview, rethrow and a flash check, and a lineup library), Prefire, Retakes, Aim & DM warmup, Executes (your plans against a sparring side that plays Plain, Rush, AWP, Slow or Fakes, with a dry run), Review, and Build a drill. In the game, F3 opens the drill's menu.
- /savethrow keeps a throw for the lineup library and your plans.
- In Career, an aim session of enough active minutes can count as an off-night for your player.
- Match reviews: turn the coach on, play a Classic game from Quick play, and when the map ends it explains why rounds were lost, the rounds that turned it, and tips for you. No AI: it reads the rounds.
- About 430 grenade lineups from real matches on dust2, inferno, nuke, train, cbble and cpl_mill, jump throws included.
- Drills on any map: aim rings, prefires along the T way, retakes. A new aim map, ls_aim_range, for 1.6 and Condition Zero.
- Share drills in Community from Build a drill.

### The overlay
- Press F9 (or say /overlay) in a game you started from Loner-Strike: switch the mode, change the map, add or kick bots, give orders, or start a map vote, in a small window over the game. In a Career match it adds the score, the caller's plan, the call box, timeouts and the Locker room.
- Play windowed or borderless. Where the overlay can't show (true fullscreen, the Steam Deck's Game Mode), /overlay opens the same in the game's menu, and your phone has it too.
- Change the key in Settings > Overlay. It's its own window: nothing is injected into the game.
- Pin keeps the overlay on screen, its Game tab shows the round, and it follows the game into your own server. On Linux it works on X11 and Wayland.
- Pinned over the game, the overlay's bar stays clickable: click it or press the key to use it. The window fits what it shows, and its × always closes it.
- At its narrowest, the overlay wraps its buttons and tabs onto a second line instead of scrolling sideways.

### Modes
- Switching modes leaves nothing behind: items, the weapon list, music, the sky and your own game settings.
- Paintball gets its maps, and Zombie Escape no longer shows Zombie Plague's name.
- Battle Royale: the first crate no longer hands you a bomb, and the weapon list no longer disappears.
- Base Builder: zombies get through openings and chase builders inside.
- Last Stand: a downed player's view is low, and only enemies at a gate hurt it.
- Jailbreak (jail_ and jb_ maps): the warden gives orders and runs games, prisoners rebel, and the last one gets a last request. Bots play every role. The warden's orders work in plain words, by voice or chat, and "warden, ..." gets you the warden's answer.
- Racing (kart and race maps): to the finish or laps. Bots drive.
- Death Race (deathrace_ maps): race with a knife, break crates for speed, godmode or a gun, stay away from the death crates, and hit the finish button first. Bots race too. Comes with deathrace_simple, deathrace_toronto and deathrace_seaside.
- Zombie Escape (ze_ maps, with Zombie Plague Advanced): run for the escape. Bots press the buttons, hold the doors, ride the heli and get out on the maps in its rotation: ze_glacial_facility_dp, ze_glacial_facility_1_dp and ze_jurassicpark4 (and ze_dustwood_lb, if you have it). On other ze_ maps they may not make it to the end.
- Fun (fun_ maps): the map as it's built, with its own buttons, teleports and guns.
- Grenade War (he_ maps): HE grenades only, a new one after every throw.
- Gun Game (Solo): two teams, every player levels up alone.
- Practice: the mode Practice's drills run in.
- Mode groups: Classic, Deathmatch, Weapon only, Zombies, Survival, Movement, Party, RPG and More modes, in every list of modes (Play, a server's Modes tab and rotation, the mode vote, the overlay) and in the game's F3 menu. Move a mode to another group from its card.
- New map packs for Gun Game, Grenade War and Fun, and map types for Jailbreak, Zombie and Racing on the Maps page.
- Help for every mode in the game (/help), in your language.
- About 130 new mode settings on the Rules page, and tables to edit: Deathmatch's guns, Last Stand's armory, Zombie Plague's classes and items, SuperHero's heroes, Battle Royale's loot and Warcraft 3's shop.
- Zombie Escape plays as classic ZE: no armor, tougher zombies, ZE speed rules. It lists the old zm_ escape maps too, and every mode has Show all maps.
- Base Builder: unlock speed, Bots per base, and a round time that follows the phases. Jailbreak last requests can be duels with custom weapons.
- Gun Game maps run 45 minutes by default; Death Race rounds are 9 minutes.

### Base Builder
- Menus, messages and commands in English, like /guns, /shop and /commands. The old Polish commands still work.
- Base spots: a map hint that says where bots build.

### Battle Royale and add-ons
- Healing items are in slot 5.
- You drop in in third person, and bots steer their glide.
- Parachute add-on: hold jump while falling.

### Maps
- Bots no longer try to climb straight up walls or take falls that would kill them. When you teach the bots a map, its nav only links places a player can really get between: a walk, a step, a jump or crouch-jump, a fall you live through, a ladder, water you can climb out of, or a teleport. The downloaded navs that had such links (ze_mario_tower_lg, ze_atix_apocalyptic_dp, ze_keep_surviving_dp_v2, ze_jurassicpark4, ze_blackmesa_cave, jail_rehab, deathrun_temple, deathrun_jigsaw2, fun_allinone) are fixed too.
- Map hints for camp, sniper and hold spots, buttons, jumps, routes and areas to avoid: in the Nav fixer (H) and the map editor (Y). Send to my servers takes them along.
- Import waypoints from YaPB, PODBot, SyPB and E-Bot as hints.
- Map downloads leave out files named like Half-Life's own, which changed that sound or sprite on every map.
- Mac: RAR map downloads unpack.
- Surf comes with its maps: setup brings surf_ski_2 and surf_water-run, the two most popular surf maps on GameBanana (their authors credited, a backup copy in case GameBanana is down). Picking Surf in Play offers them.
- Surf bots ride sooner: the bot navigation download brings each surf map's lines, worked out ahead of time, so bots don't spend the first minute learning the map.
- Mode downloads and the era maps have a backup copy on our download server, for when GameBanana is down.

### Studios
- Weapon Studio: make guns, launchers, gadgets, items and power-ups. Copy one of the game's guns or start from a ready-made one, like a plasma launcher, a grappling hook or a medkit, and try it on a 3D test range with charts against the game's own guns. Damage, ammo, recoil, accuracy, models, sounds and price, plus shots that bounce, stick, home in or split, bullets that ricochet or go through walls, and powers like freeze, teleport and heal. A weapon is off until you add it to a mode; players say /weapons to buy it and don't install anything. Bots buy custom weapons and use them for what they are.
- Class Studio: make kinds of player, with a look, health, speed, jump, starting weapons and up to 16 abilities, like a dash, a jetpack, a shield or a scream, all shown in 3D. Abilities go on the game's keys, the rest on a quick menu (hold E, then a number). Players pick one from /class, or the mode hands them out. Bots pick classes that suit them and use their abilities. Classes work in Zombie Plague and Jailbreak too.
- Skin Studio: your own look for any of the game's weapons or your Weapon Studio ones, player models and the first-person hands, with colors, pictures, stickers and Recolor a part, seen live in 3D. Send weapon and player skins to your servers (a player skin is worn by its class only), save them as .lsskin files, or share them in Community.
- Export for any server: a Game Mode Studio mode, a weapon, a class or a creature as one zip for a plain ReHLDS or HLDS server with Metamod and AMX Mod X, no Loner-Strike needed.
- Game Mode Studio: your mode's text in up to 37 other languages (Translations), a Category that picks its mode group, events for custom weapons and classes, Set Class, and graphs of up to 2,000 nodes that stay quick to edit.
- Creature Studio: creatures that fly, roost and shoot. Fliers come into Last Stand from air spawners.
- Plugin packs: Your own plugins takes a whole download with its models, sounds and settings, shows what's in it first, and takes it all out again.
- The map editor, Game Mode Studio, Creature Studio and Plugin Studio are finished.
- Custom weapons work as Zombie Plague extra items and are free in Deathmatch's /guns. Creatures can drop items or custom weapons, and can hate one class. Prefabs and maps carry the custom weapons they place.
- Plugin Studio has a Custom weapon template. Compile puts a map in the game, and every studio has Playtest.
- Maps without an overview get a radar made for them (on unless you turn it off).

### Map editor
- Terrain tool (K): rolling ground for outdoor maps. Sculpt it, paint it by slope, or import a heightmap. Slopes too steep to walk show in red, and the panel estimates the map's engine limits as you go.
- Ramp tool (J): draw a path and get surf ramps whose pieces meet exactly, so nobody stops on a seam. Edit a ramp later from its settings.
- Timings (Map menu): seconds from each team's spawn to the bomb sites, hostages and mid, with a knife or a rifle, and where the teams first meet.
- Try it with bots (Map menu): compiles the map, bots play quick rounds, and a heat map shows their routes, fights and stuck spots.
- More common map-editing tools: a Decal tool (Shift+D), a sky picker with the sky in the 3D view, render modes and sprites as the game draws them, compile profiles, texture lights, func_detail, path tools, a "Used in this map" texture filter, Triangulate for invalid solids, Export for Hammer or J.A.C.K. (.rmf, .jmf), prefabs from .ol, .jol and .rmf files, background pictures, portal files, and animated textures in the 3D view.
- The tour starts from New map's ready room: cover, light, spawns, play.
- Shortcuts follow your keyboard's letters (AZERTY, QWERTZ).

### Tools
- Tactics (Map extras): make plans for a map's bots: groups, where they go, wait or hold, what they throw (your own throws saved with /savethrow), and a playbook of which plan for which round.
- Tactics shows a map's built-in playbooks read only, in their Pro and Main versions (Locked in and Gods play Pro, Matchmaking and LAN party Main). Copy to my plans, or Copy all for a side, to start from them.
- Tactics: your plans replace the built-in ones only on the side you made them for. Make T plans for a map, and its CTs still play the built-in plans. For the old way, where any plan of yours turns them off for both sides, set Your plans replace to Both sides on that map.
- The replay viewer's Follow comes in close to the player (it stayed at the whole-map distance), and the flat view zooms in.
- Mode balance: bots play a mode several times, and you see which side wins more. It also tests a custom weapon against the game's.
- Clip for Discord (Demos): a video from part of a demo.
- The Map simulator's report shows how smoothly the server ran.
- AI agents (MCP) can make weapons and classes, place map hints, run Practice drills, read match reviews, change a Studio mode's settings, sculpt terrain, test balance, make clips and change settings: 258 tools. What they ask you says exactly what they'll do.
- For plugin makers: the Bot API (ls_bots.inc, docs/BOT-API.md).

### Hosting
- Add one you already run: servers Loner-Strike set up on a Linux machine, from another computer or before a reinstall, are found there and added as they are. Remove from this computer only takes one off this computer's list and leaves it running.
- Linux servers: an update that fails, or is cut off by the app closing or a reboot, is put back by sending the last good version again, and the server doesn't start on half-updated files.
- Linux servers started unlisted (the default) or for LAN no longer restart about every 3.5 minutes (since 1.0.0, the watchdog took them for stuck).
- Linux servers on Ubuntu 22.04 or Debian 12 start again: 1.0.0 to 1.1.0 put a Metamod build there that needs a newer system ("Couldn't get DLL API from ... metamod.so"). Setup now stops on a machine older than Ubuntu 22.04 or Debian 12, and says why.
- Linux servers' system services are rewritten (the app does it before each server's next start), with a tighter sandbox: a server can change only its own files, can't read another server's, and can't reach the machine's system services.
- Bot voices and AI Conversation on Linux servers, per server, off until you turn them on.
- Bots are no longer dropped when a person leaves and rejoins (the game server's Steam guest kick).
- Windows: a server's first start offers Allow and start, which adds one firewall rule, "Loner-Strike game server". Windows' own prompts now name the game server and HLTV as Loner-Strike's.
- A server copied from your game gets your own plugins too.
- Chat commands: pick your own words in Rotation & extras.
- Turning on a mode copies the rotation maps a server lacks from your game.
- A server's page has five sections; Overview shows whether it's up, how friends join, and what to do next.
- Friends joining from your network see this computer's LAN address, never 127.0.0.1.
- Linux servers remove AI and voice models no server uses any more.
- Restoring a backup keeps the server's join password.

### Languages
- The app in 45 languages, right-to-left ones included. The game's menus and messages follow the one you pick.
- Bots chat and take orders in 38 of them, and answer in the language you write in if they speak it.
- Bots from elsewhere (Bots page): some bots come from other countries, like in a real pub.
- Servers have a Server language, for players whose game doesn't say theirs.
- The match review coach answers in the app's language. Kick reasons and colored chat keep translated letters.

### The app
- The sidebar has six hubs (Career, Play, Host, Create, Library and Community), and Jump to (Ctrl+K, Cmd+K on a Mac) finds any page, setting, server or tool.
- Settings › Accessibility: color vision modes (red-green and blue-yellow) change the colors and add shapes where color was the only clue. Text size moved there too.
- Settings › Downloads & features shows what each AI feature needs and what your computer will get, before anything downloads.
- Steam Deck and small screens: the window fits the Deck's desktop at any scale and opens maximized, once. The Play page and the docs give a controller layout for the game, and tapping a text box opens Steam's keyboard. The app runs in Game Mode as a non-Steam game.
- Linux and the Steam Deck are fully supported.
- Help links on 27 pages open the matching part of the 2.0 docs.
- The live voice model's download can be paused, resumed or canceled.
- The radio, in the app and on the website, adds two stations from Generations, the Paris hip-hop station: 2000s rap and R&B, and throwback R&B.
- Five more radio stations, in the app and on the website: 90s90s Eurodance, laut.fm Eurobeat, SomaFM Metal Detector, Radio Bob Metal and Radio Bob 2000s Rock. That makes 28.
- Your own radio stations: Add a station takes a name and a stream link (MP3 or AAC, or a .pls or .m3u playlist), checks that it plays, and keeps it on this computer under Yours.
- When a station doesn't play, the radio says why: on Linux, the GStreamer plugins to install for MP3 and AAC; on Windows, a firewall that lets Loner-Strike through but not Microsoft Edge WebView2 (msedgewebview2.exe), which the radio streams through.
- Lost your owner rights in your own game (users.ini lost its owner line, or plugins.ini no longer loads the admin plugin)? Play and Mods say so, and Put back my owner rights adds only what's missing, after a backup. Lines you switched off or changed by hand are left alone.
- Play and Mods warn when another mod or bot pack replaced the bot brain or, in CS 1.6, the bot files (BotProfile.db, BotChatter.db), so the bots aren't Loner-Strike's. One click puts Loner-Strike's back; the other pack's files are backed up, and removing Loner-Strike puts them back.
- Linux starts the game borderless by default, like Windows.
- Setup's chooser shows what it will install, modes and AI features included, with their sizes.
- Quick play: the mode picker has search, and Jump straight in offers only maps that fit.

### Safer updates and saves
- Updates to servers on your computer are prepared first, then go in whole or not at all.
- Quitting or updating with unsaved work asks first, and the studios offer a recovery copy after a crash.
- Backups take your weapons, classes, creatures, modes and map hints along.
- A map's hints stay when you download it again.
- Loner-Strike keeps a record of every file it puts in your game, so removing it takes out only what it added; your own maps, configs, saves and demos stay. On Windows, the uninstaller's first page has "Put my game back the way Steam had it", checked.
- Updating from 1.1.0 keeps your settings, servers and the game's setup. Voice commands stay in English and nothing new downloads by itself.

### Fixes
- After Zombie Plague, bots no longer play the next mode as if it were zombies.
- Zombie Escape no longer crashes the game as a map starts and you spawn.
- Condition Zero's Tour of Duty missions play as made: custom weapons, classes, tactics, bot fun and bot voice lines stay out of them, and CZ's own bot chatter is back.
- Fun maps that take your guns at spawn take the bots' too.
- Servers get every plugin file again, so bot chat stays up to date.
- A new server's first start no longer stops at "Unable to initialize Steam" (Windows and Mac).
- A server's page opened before its first start no longer keeps a wrong RCON password, so its console and bot controls work (every system).
- Linux: a game folder you add is used at once, new servers start with bots and bot chatter, and HLTV runs.
- Busy servers keep their frame rate better.
- Discord's "people are on" message names the server.
- Security: the app's local connection needs a key that only its own window has; downloads and co-op never follow a redirect to plain http, this computer or your network; a map's bot profile can't run console commands; saved console logs never hold the RCON password; a crafted voice packet can't knock out voice orders; secret files in game folders are readable by your account only.
- Join passwords with + or - are no longer cut.
- No empty welcome window on first join, and a clean Zombie Plague install no longer stops on flame.spr.
- Zombie modes get zombies when people join a round late.
- Battle Royale: nobody stays in the drop-in, and the zone hurts everyone outside it.
- Kreedz no longer forces auto bunnyhop off, and air movement resets after modes that change it.
- Model downloads that stall for 90 seconds no longer hang.

## 1.1.0

Loner-Strike on Linux and the Steam Deck, smarter bots, and Hackers:
- Linux and the Steam Deck: setup, play, servers on your computer and the map editor, native or with Proton
- Smarter, more human bot movement
- Hackers is a hacking server: every bot cheats, each its own way
- Admins and Moderators get the parts of the in-game menus their role is for, and chat tags
- Maps like the editor's starter room now count as learned by the bots
- The app could open to a white square on a black window (Windows, after updating)

### Linux and the Steam Deck
- Downloads: an AppImage for any 64-bit Linux and the Steam Deck, a .deb for Ubuntu, Mint and Pop!_OS, and an .rpm for Fedora and Nobara. All three update from the app.
- Works with Steam's own Counter-Strike and Condition Zero, native or with Proton turned on: setup puts in the mods for both, so you can switch any time. Steam is found in its usual places, Flatpak and Snap included.
- Play, the in-game menus, bots, the Game Mode Studio, the map editor and its compiler, and servers on your computer, all on Linux.
- On the Steam Deck: run setup in desktop mode, then play in Game Mode. The app opens maximized on small screens.

### Bots
- Bots watch where they're going as they move, instead of running sideways into a doorway looking at something else.
- Before stepping into the open, a bot checks what's ahead first. Better and more careful players check more.
- On hostage maps, part of the Terrorist team guards the hostages, spread out, and the rest go out and play, instead of most of the team sitting on them.
- A new server made from another one gets its own bot regulars and doesn't copy the last map's people, so servers don't share the same faces.

### Hackers
- Hackers is now a hacking server: every bot cheats. Each hacker's cheats come from its personality, and a regular keeps the same ones: wallhack and ESP, aimbot, triggerbot, spinbot, no recoil, no spread, no flash or smoke, wallbangs, a bhop script and backtrack. Bot people shows each regular's cheats.
- How blatant: Closet (could pass for a good player), Mixed (by personality: show-offs and trolls rage, careful players hide it) or Rage. Each cheat can be turned off in the bot settings.
- Hackers play aggressively and come for you, and talk like an HvH server.
- Occasional hacker (off by default): in other styles, one hacker (now and then two) slips in on about one map in twelve. The others call it out, and after a few kills someone starts a vote to kick it.
- Gods now comes before Hackers in the style list, since Hackers is the hardest.

### In-game menus and roles
- The Game Mode Menu follows each person's role on a server: an Owner gets everything; an Admin gets the match side of F3 (modes, maps, bots, match settings), F4's restart, bot count, respawn and peaceful bots, team moves and map and mode votes; a Moderator gets F4's round restart, bots, peaceful bots, team moves and the votes. God mode, noclip and saving a spot follow What each role gets. Healing, money, add-ons and the server's setup stay the Owner's.
- Chat tags by role: [OWNER], [ADMIN], [MOD] and [VIP], each set in What each role gets.
- Moderators get a reserved slot.
- A role change applies at once, without the player rejoining.
- Whoever runs Loner-Strike is added as Owner on their own servers (a role they pick for themselves afterwards stays).

### Servers
- A dedicated server no longer crashes when a packet arrives while Steam's server isn't running (seen on Linux).

### Maps and bots
- A map that's one open room (like the editor's starter map) learns to a single nav area, which the app took for an empty nav: such maps showed as not learned, and teaching the bots waited 45 minutes. They count as learned now, and a nav with nothing in it ends the learning at once.
- Bots learn Counter-Strike 1.6 maps on the hidden server reliably, and maps with a hyphen in their name (like aim_ak-colt) can be learned.

### The app
- The window opens in the app's own color and shows once its page is ready, instead of white. If the page hasn't loaded after 8 seconds, it's loaded again by itself.
- Uninstalling also removes the backups and logs Loner-Strike wrote while in use.

### Tools
- Finished: Map doctor, Map simulator, Nav fixer, Callouts, Radar maker, Crosshair & config, Bot people, Demos, Textures & models and Community. The map editor, Game Mode Studio, Creature Studio and Plugin Studio followed in 2.0.

### Game Mode Studio and Creature Studio
- The Test run tab has its own start button, and Help reads "Help" in the narrow layout's More menu.
- Creature Studio: switching creatures quickly keeps the 3D view up: the last model stays, dimmed, until the next one is ready, instead of a blank panel, another creature's model or a black shape.

## 1.0.2

Map editor fixes from a tester's report and two audits of the editor:
- Flying in the 3D view no longer stops on its own
- The 2D views stay straight after zooming
- Wireframe, sky brushes and two 3D views work the way you'd expect

### Map editor
- Flying (Unreal right mouse, Hammer left mouse or Z, Blender fly) keeps going when the editor redraws: an edit, autosave, resizing the window or clicking another view used to stop it.
- Hammer Z mouse-look: if the system lets go of the mouse mid-flight you keep flying, and a move key or click takes the mouse back. Esc stops it in one press, also with a move key held. If the mouse can't be hidden, it still turns the view.
- Z over the 3D view works while a 2D view is the active one, and doesn't start while a dialog is open.
- Pressing a second mouse button while flying, or switching windows mid-flight, no longer leaves the camera stuck.
- With two 3D views, only the one you're using flies.
- Blender fly in Quad: W picks the Move tool when a 2D view is active instead of also flying. Pressing F to switch to the fly camera no longer breaks the editor.
- A fly camera left on from Blender or the map viewer no longer stops clicks and tool keys in Unreal and Hammer. View > Fly / orbit camera is for the Blender keys.
- The Front and Side views no longer tilt after zooming at a corner.
- Frame all and Frame selection stay within the 2D zoom limits, and big maps can zoom in close in a small view.
- 2D views keep their zoom and place when you switch layouts and back.
- Sky brushes show their outlines in the 2D views in every drawing style, and can be picked there when nothing else is under the mouse.
- Wireframe draws entity models as lines.
- A click right after picking the Box or Clip tool uses that tool.
- Typing in a text box works when you click it during a mouse-look.

## 1.0.1

Polish from the first week, and the fixes people asked for:
- Map editor: Hammer users can fly with left mouse + WASD, a Brush menu, a right-click menu, and compiles that show each stage's time with Stop always in reach
- Discord messages and fast downloads on a Linux server without needing a website
- An in-app bar when an update is out
- Clearer wording and layout across the app, especially in smaller windows

### Map editor
- Hammer navigation: hold the left mouse button in the 3D view and WASD/QE fly, like J.A.C.K. Z mouse-look still works.
- A new Brush menu (Transform, Group, Tie to entity, Hollow, Carve, Snap to grid, Flip, and more), so nothing is hidden at the bottom of a long Edit menu.
- Right-click in a view for a menu of what you can do with what's under the mouse.
- F9 compiles in every key set. Keys that need something picked say so ("Pick a brush first to hollow it") instead of doing nothing.
- One name for framing what's picked: Frame selection (F).
- The Compile panel lists each stage with its time, and says which can take minutes on big maps. A playtest shows its steps, timed, with Stop and "Skip teaching, play now" pinned where you can always see them. The Compile tab shows when something is running, even folded.
- Teaching bots shows how long it's been going and what it's doing, instead of "about a minute". Bots aren't re-taught when the map's layout hasn't changed, and you're asked when it has.
- The last compile and playtest logs are kept for each map, with errors shown in the panel and a button to open the full log.
- In smaller windows the 3D view gets much more room, and the bottom panel starts folded.
- Remove missing maps from the Recent list.

### Nav Fixer and other tools
- The Nav Fixer has a Fly camera: hold right mouse to look, WASD to fly.
- Problems name their areas ("areas 257, 1142 and 1143"), and Show me frames them from above.
- Game Mode Studio fits smaller windows: one toolbar row with a More menu.
- Map doctor uses one name for each fix. Clearer Replay, Bot people and Map viewer wording.

### Servers
- Website, downloads & Discord (was Website status): Discord messages work without a website. Fast downloads and shared control need a web address on your domain, but no site list.
- Checks say what to do next when something fails.
- The port shown before install is the one that gets used, also for a second server on the same machine.
- Copy to my game for demos from a server on this computer.
- Clearer server setup: no "This network" for a VPS, a note on reaching a home server from outside, plainer map rotation and vote settings.
- The server list shows a server added by name and by address once.

### Sharing
- Publish asks "Did you make this map?" for downloaded maps and credits the maker.
- Add to Community is the one name for adding a page. The Published tab is now Yours.

### The app
- A bar on every page when an update is out, with Install.
- The sidebar fits at 1440x900 and fades when more is below.
- Find servers: Join everywhere, and No reply for servers that don't answer.
- The mode you're playing says Playing now. Recently played and favorite maps come first in the map picker.
- Placeholders are dimmer, so empty fields don't look filled in.
- Status hints wrap instead of being cut off, and many small wording fixes.

## 1.0.0

The first full release:
- Bots that play like people, on Loner-Strike's own bot brain
- Talk to them in team chat, or on your mic with voice commands
- An easier app: a clearer sidebar, settings before a game, and My library
- Servers that look after themselves: updates, health checks and daily backups
- Docs for everything at lonerstrike.com/docs

### Bots
- Loner-Strike's own bot brain (a fork of ReGameDLL) rebuilds how bots see, aim, move, plan and talk. Dedicated servers also run our fork of the ReHLDS engine. Both are open source.
- Talk to them in team chat: "money?", "where'd they go", "rush b", "fake a", "flash for me", "two long", "someone buy me an awp". They answer from what's really going on, do it or say no in character, and only one ever buys you that awp. Start with a name or nickname to ask just one.
- They aim like a hand on a mouse: still, then a flick that lands a touch off and gets corrected. Better players are quicker and steadier.
- They play as a team: trades and flanks, Ts gathering out of sight and taking a site together, CTs holding and retaking, one T picking up a dropped bomb, guards around a planted one.
- They look where it matters, hold angles, aim around the chest, glance back at a sound, and panic, tilt and back off like people.
- Each bot is someone: a personality, mood and skill, and regulars who remember you.
- Every mode is played right, from deathmatch to Gun Game's knife level, and fy_, awp_ and aim_ maps no longer stall.
- Surf: bots really surf. They learn each surf map while it's played, working out where riding the ramps can take them, then pick a line somewhere new or toward an enemy and follow it, steering back onto it when they drift. On a course they stay on runs about twice as long as before.
- Call plays to your whole team: "rush b" sends the team, "two go a, rest b" splits it.
- They read flashes like people: turn away from one they see coming, then look back where it came from.
- They notice a gun barrel, shoulder or foot past cover, and the better ones shoot through it.
- They remember who they backed off from and decide what to do about it: hold, take another angle, go back in or go round, each in their own way.
- Fights look more human: they spread out instead of stacking, stop to shoot by habit, reload out of sight, and fire a shotgun mid-reload.
- They buy ammo with their Deagle and don't charge in with an empty gun.
- The bot brain is now ls23.

### Game modes
- Battle Royale, rebuilt: a compass and zone status on screen, a storm wall and fog you can see coming, a gliding drop through the fog, a gear panel, loot you pick up by walking through it, an end screen, and spectating once you're out. br_valley is reworked to match.
- Last Stand: grenade limits, a mystery box, and waves that hunt you down. Each is a setting.

### Voice commands
- On a dedicated server, the bots understand voice chat the same as typed team chat, loose wording included. An optional add-on per server (about 500 MB, once per computer), installed and removed from its Bot voice commands tab. Speech is turned into text on the machine running the server; no audio is kept or sent anywhere.

### The app
- The sidebar is grouped Game, People, Online, My library and Hosting, and a bar on every page says whether you're changing your game or a server.
- Bots, Rules, Fun and Add-ons work before a game starts, and Reset bot and fun settings puts the defaults back.
- My library: Maps, Mods, Skins & models (what you've installed, with Remove), Sounds and Get more.
- Counter-Strike 1.6 no longer lists Condition Zero only maps it can't load.
- The quick bar changes bot difficulty and style in one click.
- Settings, Help fixes the usual problems by symptom, and the app's messages say what to do next.
- The maps Loner-Strike installs and the stock maps (all but the biggest, de_survivor) come with ready-made bot navigation and map knowledge, so bots play them straight away with no learning. On the stock maps bots name places in chat, like BombsiteA, Middle or Tunnel.
- Bots learn maps split by a wall or barrier properly (Base Builder, Deathrun): every spawn gets navigation.
- Zombie Plague Advanced no longer crashes when a map loads on Windows and Mac servers: its settings were read back empty.
- Base Builder: aiming at a block on maps with long entity names (bb_street) no longer breaks that player's building controls.
- Setup now adds 27 fun and popular maps (about 70 MB): scoutzknivez, aim_map, fy_iceworld, awp_india, he_glass, de_mirage, de_tuscan, the Rats pack and more. Remove any it added that you don't want in Maps, and they won't come back. Dedicated servers keep to the maps you give them.
- Map downloads are checked first: one missing a model or sprite it needs, which would crash the game when it loads, isn't installed.
- Zombie Plague now comes with zm_zod_labtest instead of zm_halloween, which crashed on loading, and zm_tehina is removed (unless you added it yourself). Kreedz now comes with kz_beginner and kz_airmountain; kz_urban (which crashed too), kz_summercliff2 and bkz_goldbhop are removed when you update, unless you added them yourself. Base Builder no longer comes with bb_dust_iplay, which has more models than the game can load with the mode running.
- Scoutz on scoutzdeaglez gives you the deagle the map is made for.
- First setup is faster: the fun maps download four at a time, the progress bar moves while they come in, and the time estimate counts them.
- A map with more models than a mode has room for is skipped by that mode, refused with a message if you pick it, and never crashes the server. `gm_mapfit <mode> <map>` in the server console shows the numbers.
- Easier to read: stronger contrast throughout, and every text field and box in the app's own style.
- Docs buttons on the main pages and tools open the right part of the docs, and Game Mode Studio and the map editor also have a Reference button.
- New installs start with Quake sounds off and bot chat at Normal. Your settings, plugins, admins and edited config files are kept through updates.

### Make and share
- NPCs and interactables: characters people talk to and things they use with E (levers, terminals, notes, pickups), placed in the map editor. In Game Mode Studio, Say and Say and Choose give them lines and replies, Run Dialog plays a whole conversation from a table, and the example The Quest Giver shows a small quest.
- Bots use interactables marked Bots may use, and Game Mode Studio warns when bots won't know about something your mode wants them to use.
- New Game Mode Studio nodes: Status Icon, Objective Marker and Remove Marker, and Kill Feed Line.
- Game Mode Studio's Starter library: ready-made functions and macros to drag in and change (double jump, dash, jump pads, teleporters, abilities with cooldowns, a fireball, mines, health and weapon pickups, spawn protection, lives, burn, slow and freeze, kill streaks, a countdown, capture zones, a leaderboard, a kill cam, a victory camera, hot potato and quest steps). Bots know how to use them.
- Shared creatures: the custom creatures a map, mode or prefab uses go with it, and Creature Studio shares a creature on its own as a creature kind. Remix one like anything else.
- Share and remix maps: publish a map with its editable source, ready for the map editor, TrenchBroom, Hammer or J.A.C.K.
- TrenchBroom: its groups and layers come in on import and go back out on export.
- Plugin Studio: Export and Import plugins.
- Publish fills in the GameBanana credits.
- Game Mode Studio's types: pickers for models, sprites, sounds and decals, a Color picker, Transform, lists for Weapon, Hit Zone and Damage Kind, typed handles (NPC, Creature, Projectile and more) with casts, and a # on pins that take whole numbers.
- After an update, a pin a node no longer has shows in red for you to rewire, and Refresh nodes brings a mode's nodes up to date.
- The files a mode uses go with it when you publish it, and updates never break a mode made with 1.0.
- Modes can't overload the server: effects have a budget per player, and loops are spread out so they never freeze it. If a mode still fails to load, the server falls back to a safe mode instead of crashing.
- Map editor: Alt+drag copies what you drag, and Inspect can copy and paste an entity's settings.

### Servers
- A server's tabs are grouped Server, Game, People and Library, with new Health, Who can join, Moderation and Stats tabs. Helpers see what's owner only.
- Servers update themselves once nobody's playing, or with Update now, and show their progress.
- Health checks a Linux machine in plain words (logins, RCON, updates, fail2ban, disk, memory) and fixes what it can. New servers start locked down.
- Linux servers are backed up to your computer every day, and Discord hears when one goes down.
- Shared control is safer: Moderators can't act against the owner or Admins, and can see bans.
- Choose a server's tick rate in its advanced settings.
- Server names can be up to 63 characters, in any language.
- A mode rotation: every few maps the mode changes to the next one on your list, or a random one, even with nobody on. Rock the vote still works on top.
- Modes played on their own maps (Deathrun, Base Builder, Kreedz, Surf, SoccerJam, the zombie modes, Hide and Seek) go through those maps by themselves, so a switch never lands on de_dust2.
- From your phone you can now change a server's settings, use its console, run its security checks, set up HLTV, website status and voice chat, share lists between servers, and install maps, sounds and add-ons. Deleting, reinstalling, making servers and shared control stay on the computer.

### Fixes
- No bots or "Bad Rcon": the app puts back what a Steam update undid and says what's wrong. Mods has a Repair button.
- Dedicated servers load de_survivor, cs_siege, cs_747 and other maps the 25th anniversary update changed, which used to stop the server with an error.
- Windows: voice runs without extra installs on any processor from about 2013 on, updates don't trip over it, and game folders in any language work.
- Big downloads resume where they stopped, and a full disk is named as such.
- Paintball runs lighter in busy fights: fewer balls and marks on screen at once, marks that fade sooner, and splash sounds heard nearby only.
- Old retail or repacked copies of the game are caught at setup.
- "Remove everything" no longer deletes the app itself on Windows.
- Updates show what's new before you install, and once after.
- Bot pings on the scoreboard stay believable, rarely over 100.
- Base Builder saves players' progress again.

## 0.1.2

- Gun Game (every player for themselves) has no teams underneath any more, so bots stop moving in groups with teammates they couldn't shoot. Team Gun Game is unchanged.

## 0.1.1

### Fixes
- The game no longer crashes on a map change on Windows. AMX Mod X's Ham Sandwich module used memory it had already freed, which Windows caught. Loner-Strike brings a fixed build of it, on Windows, on the Mac through CrossOver (where Wine only hid the bug) and on dedicated servers on Linux.
- Windows 10: map downloads packed as RAR files unpack again (Windows 10's own unpacker can't open many of them, so the Windows app now brings 7-Zip).
- Windows: Base Builder and other modes with their own folder compile during setup.
- Mac: Base Builder's compile no longer crashes in Condition Zero under CrossOver.
- Changing the resolution in the game while hosting no longer crashes it: the game goes back to its main menu, and you start the game again from there or from the app.
- The window fits the screen it opens on, when it was last used on a bigger monitor.

### Changes
- Bots start at Hard, and bot chat at Chatty. Changing bot chat takes effect straight away.
- Map pictures are looked up for every map in the background, and fill in on their own. Radar pictures lose their green background.
- Website status can keep a Discord message up to date with who's playing, and post when people come on.
- Website status can serve fast downloads (maps, sounds and models) from the server itself, and sets the download address.
- Find servers: a server browser like Steam's old one, with Internet (servers Loner-Strike hosts share), Favorites, History and LAN, server info with who's on, filters and passwords. A server can be put on the list from its settings.
- The radio has eleven stations, with old-school hardcore and jungle, hands up, hardstyle, demoscene, video game music, 2000s hits and nu metal added, plus shuffle and a station list.
- Copy diagnostics includes the end of AMX Mod X's error log.
- Servers can use weapon skins and player models: a new Skins & models tab lists what a server uses, who sees each (everyone, one team or admins), and how close each map gets to the engine's limit of 512 models and 512 sounds. They go in under their own names, so players download them when they join. Modes with their own models, like Paintball, keep them.
- Paintball is lighter to draw: at most 85 paintballs and paint marks at once (PBR_MaxBalls), with the oldest marks making room instead of shots going missing, and dropped guns gone after 10 seconds. Busy areas had dropped players' games to single-digit frame rates.
- Gun Game spawns players at random again on maps without a CSDM spawn file: the spots taken from the bots' map count as a proper random set.
- A server's content is together under Content: Mods, Maps (with Get maps), Skins & models and Sounds.
- Two announcers for Quake sounds, picked per game or server on the Sounds page.
- Quake sounds are heard: setup brings the announcer (first blood, multi kill, godlike and the rest, from Advanced Quake Sounds) and switches the announcements on. Servers send the sounds to players like any mode's.

## 0.1.0

The first public version.

### Setup
- Sets up Counter-Strike 1.6 and Condition Zero on Windows, and on Mac through CrossOver: Metamod-P, AMX Mod X, ReGameDLL, the Game Mode Menu and the mods you pick.
- Everything it changes is backed up. Remove one mod, or all of Loner-Strike, and your game goes back the way it was.
- Updates from the app itself, and an update bar when a part of your game or a server needs refreshing.

### Playing
- 22 classic community modes, from Zombie Plague, Warcraft 3 and SuperHero to Gun Game, Deathrun and Surf, patched so bots can play them.
- Start a game from the app: pick the mode, map and bots, and it starts the game and loads straight in. If the game is already open, it restarts it into your game.
- Presets for a quick setup (Competitive 5v5, Arcade chaos, Zombie night and more), and a quick bar for the round, the map, bots and yourself.
- Maps with screenshots, search and filters, favourites and hidden maps, map downloads from GameBanana, and map presets that switch the mode for a map.
- Round-end music, Quake sounds and sound packs.
- A radio in the app, with Bassdrive and SomaFM.

### Bots
- Bot styles with human-like reactions and aim, from a newbie lobby to bots that bunnyhop, and a Personality setting for how much of their character shows.
- Bots play as individuals: rushers, roamers, lurkers and careful players, holding angles on aim maps, and no shadowing you around the map. Only Classic and Match play as a team.
- Short, quiet 2004 pub chat: they react to kills and rounds, answer you when you talk to them (where he was, the score, the bomb, how you died), keep short conversations going and don't repeat themselves.
- 1,600 regular names that come back, a few of them in small clans.
- Bot map files shared from your game to your servers, and Teach bots maps to learn custom maps ahead of time.

### Servers
- Dedicated servers on your computer or on a rented Linux machine (VPS) over SSH, set up and run as a service that keeps going with the app closed.
- Each server has its own modes, maps, admins, bans, welcome page, sounds and settings, and changes go up as you make them. Files the server keeps itself, like mutes, favourites and stats, are read from the server.
- A public address (like play.example.com), bots on an empty server so it looks alive in the server list, and network settings tuned for steady play.
- Copy your own maps to a server, with everything each map needs.
- HLTV to watch matches and record demos.
- Website status: a small service on the server that tells your site the live player count and counts visits, over its own HTTPS or a Cloudflare Tunnel.
- Mode voting: rtv picks the mode first, then a map that suits it, with an optional mode vote at the end of a map.

### People
- A players list with a menu on each row: kick, timed bans, mutes, admin and VIP roles, respawn, heal and more, with bots tagged and a filter for people or bots.
- Admins and VIPs, shared ban and admin lists across servers, stats and moderation, player reports and a word filter.
- Seven ways for friends to join: the same network, a direct connection through your router, playit.gg, Tailscale, ZeroTier, Radmin VPN or Hamachi.
- A control panel on your phone, signed in with a QR code.
