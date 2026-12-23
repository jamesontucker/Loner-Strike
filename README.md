# Loner-Strike

[![Latest release](https://img.shields.io/github/v/release/jamesontucker/Loner-Strike?label=release)](https://github.com/jamesontucker/Loner-Strike/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jamesontucker/Loner-Strike/total)](https://github.com/jamesontucker/Loner-Strike/releases)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Mac%20(CrossOver)%20%7C%20Linux%20%7C%20Steam%20Deck-informational)](#install)
[![License: GPL-3.0](https://img.shields.io/github/license/jamesontucker/Loner-Strike)](LICENSE)
[![Discord](https://img.shields.io/discord/1568421500636233748?label=discord&logo=discord&logoColor=white)](https://discord.gg/K9eBHVVwZE)

[![Loner-Strike: the Play page, the map editor and Game Mode Studio](site/img/og.jpg)](https://lonerstrike.com)

**Play Counter-Strike like it's 2004, alone or with the friends you don't have.**

One app for everything 1.6 + CZ: bots you can talk to, a clan to run through the old scene, the classic mods, tools to build your own, and servers for you and your friends. Free, for Counter-Strike 1.6 and Condition Zero (bring your own game), in 45 languages.

> A side project I work on now and then. Bugs and ideas are welcome in [Issues](https://github.com/jamesontucker/Loner-Strike/issues).

## New in 2.0

- **Career:** run a clan through the 2000s scene, 2003 to 2007: seven regional leagues, weekend cups and the World Cyber Gathering. Call the shots, play under a bot caller, or coach. Up to four friends can join your clan.
- **Talk to your bots:** orders in chat or on your mic, replies they write themselves with AI Conversation, and 545 voices of their own, from kids to grandpas, in 10 languages. It all runs on your computer.
- **A smarter bot brain:** bots trade and pair up, throw grenades like real teams, buy, save and retake the way 1.6 teams did, and run era playbooks from real matches on 18 classic maps.
- **Practice:** grenade lineups, prefires, retakes, aim and executes, your own drills, and Match reviews from a coach.
- **The overlay:** press F9 in the game for modes, maps, bots and orders.
- **New studios:** Weapon Studio, Class Studio and Skin Studio, and Export for any AMX Mod X server.
- **Eight new modes:** Jailbreak, Racing, Death Race, Zombie Escape, Fun, Grenade War, Gun Game (Solo) and Practice, with bots in all of them.

Everything else: [What's new in 2.0](https://lonerstrike.com/docs#whats-new) and the [changelog](CHANGELOG.md).

## What's in it

**Play**
- Bots that play like people: our own bot brain studies every map (sightlines, cover, wallbangs), sees only what you could, and plays as a team
- 11 playstyles, from a newbie lobby to Gods and Hackers, and 1,600+ regulars with clan tags who remember you
- 34 modes: community classics patched for bots, plus Last Stand, Battle Royale, Jailbreak, Racing and more made here ([all modes](https://lonerstrike.com/docs#game-modes))
- About 100 fun, surf and classic maps installed, and thousands more from GameBanana, checked before they're installed

**Career and Practice**
- A Career with leagues, cups, a Locker room where your players talk to you, and nights you play, watch or let your bots play
- Practice drills, a lineup library, and Match reviews that explain why rounds were lost

**Make**
- Map editor: brushes and entities in 3D, terrain and surf ramps, live checks, Hammer, J.A.C.K. and TrenchBroom import, F5 to playtest with bots
- Game Mode Studio: modes from node graphs, playtested with bots and debugged live in the game
- Weapon, Class, Skin, Creature and Plugin Studio, and Tactics: plans for a map's bots

**Host**
- Dedicated servers on your computer, or on a rented Linux machine (a VPS) the app sets up over SSH
- Servers update, check and back themselves up; friends can help run them as Admins or Moderators
- Bot voices and AI Conversation on your servers, if you want them; the Loner-Strike server list, and a live status in your Discord

**Share**
- Community: maps, modes, prefabs, weapons, skins and more made with Loner-Strike, hosted on GameBanana under the LonerStrike tag
- Publish with credits filled in, the files a mode or map uses, and its editable source for others to remix

## Install

Bring your own game: your own copy of Counter-Strike 1.6 or Condition Zero on Steam. Loner-Strike adds to it and never includes or downloads the game. Download it from [lonerstrike.com](https://lonerstrike.com) or [Releases](https://github.com/jamesontucker/Loner-Strike/releases).

- **Windows 10 or 11:** run the -setup.exe. If Windows says it protected your PC (SmartScreen), click More info, then Run anyway.
- **Mac** (Apple silicon or Intel): the Mac version of Counter-Strike can't run mods, so play through [CrossOver](https://www.codeweavers.com/crossover). Install Windows Steam and the game in a bottle, then install the .dmg and open Loner-Strike: it finds the game there. ([Mac setup](https://lonerstrike.com/docs#mac))
- **Linux and the Steam Deck:** the AppImage runs on any 64-bit Linux from Ubuntu 22.04 on, and on the Steam Deck; there's also a .deb for Ubuntu, Mint and Pop!_OS and an .rpm for Fedora and Nobara. It works with Steam's own Counter-Strike, native or through Proton. ([Linux setup](https://lonerstrike.com/docs#linux))

Open it and it finds the game and sets it up. Everything it changes is backed up, and removing it takes out only what it put in. Updates come through the app. Setup, servers and the usual problems are in the [docs](https://lonerstrike.com/docs).

## Links

[lonerstrike.com](https://lonerstrike.com) · [Docs](https://lonerstrike.com/docs) · [What's new in 2.0](https://lonerstrike.com/docs#whats-new) · [Reference](https://lonerstrike.com/reference/) · [Discord](https://discord.gg/K9eBHVVwZE) · [Issues](https://github.com/jamesontucker/Loner-Strike/issues) · [Changelog](CHANGELOG.md)

## Building it

You need [Rust](https://rustup.rs) with the Tauri CLI (`cargo install tauri-cli --version "^2"`), Node.js 22 and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```
cd app/ui
npm install
npm run tauri dev
```

`cargo test` in `app/src-tauri` runs the tests. Releases are built by GitHub Actions when a `v*` tag is pushed. The app is in `app/` (Rust and React), our plugins in `plugins/`, the mods with our bot fixes in `mods/`, what each mod installs in `catalog/`, and the website in `site/`.

Setup installs [Metamod-P](https://github.com/Bots-United/metamod-p), [AMX Mod X](https://www.amxmodx.org), and our builds of [ReGameDLL](https://github.com/jamesontucker/ReGameDLL_CS) (the bot brain) and [ReHLDS](https://github.com/jamesontucker/ReHLDS) (for servers). Mods come from their original sources, checked against pinned checksums. Voice commands use [whisper.cpp](https://github.com/ggml-org/whisper.cpp), the order model and AI Conversation run on [llama.cpp](https://github.com/ggml-org/llama.cpp), and live bot voice lines use Qwen3-TTS through qwentts.cpp, all on your own computer or server.

Contributions are welcome; for anything bigger than a fix, open an issue first.

## Credits and license

Made by [nanoshrine](https://nanoshrine.com). It stands on twenty years of community work: [GameBanana](https://gamebanana.com) and its creators, [AlliedModders](https://www.alliedmods.net) (AMX Mod X and most of the classic mods), [the ReHLDS team](https://github.com/rehlds) (ReGameDLL and ReHLDS), and every mod and map author, named in [CREDITS.md](CREDITS.md).

GPL-3.0. Third-party mods keep their own licenses (see CREDITS.md). Not affiliated with Valve. Counter-Strike and Condition Zero are Valve's trademarks. No game files are included; you need your own copy.
