# English issues reported by translators
- [done] players.ban1h / banForever are fragments inserted into sentences (zh) -> whole sentences (banFor.*, banAsk.*, banned.* per length).
- [done] getMore: both mapsDeleted and mapsDeleted_one/_other exist (stale key?) -> the countless one is mapsDeletedUnknown.
- [done] mods.whatAll "Loner-Strike from {{where}}" reads oddly inside "Removed {{what}}" -> doneRemovedAll*, removeFailedAll*, *Basics sentences.
- [done] play.notSetUp.or / stillNotOpen are split sentences (now whole sentences with <start> link markup).
- [done] Rules/mode setting labels (Fixed, Fill server, Bots can be rude, Spawn protection, Bots answer you, Welcome screen...) aren't in any catalog: they come from backend/config data -> need translation keyed by cvar/id (overlay like studio nodes).
  -> source: gamemodes.sma settings table (names + "|" value labels), in game as GMS_<CVAR> / GMS_<CVAR>_V in loner_en.txt. App's Rules page shows backend English. Fix: script generates app/ui/src/locales/<lang>/modeSettings.json from loner_<amxx>.txt GMS_* (single source: the game dictionary), UI translates by cvar with English fallback.
  -> done: scripts/i18n-game-to-app.py (+ --check), en/modeSettings.json, Settings.tsx settingName/settingLabels; documented in TRANSLATING.md.
- [done] match:switchAskPlayers_one has no {{count}} (breaks languages where "one" covers 21, 31...): add {{count}} or use a non-count wording.
- [done] docs/i18n-context/common.md: common:enter is the Enter key's tooltip (note it) -> common:enter was unused and is removed; the tooltip is toolsCommon:enter, noted in toolsCommon.md.
- [done] getMore:section.sprites.one ("Effects & sprite") / section.gui.one ("HUD & menu") read oddly -> "Effect or sprite", "HUD or menu".
- [done] common:enter unused? (removed from every language)
- [done] Mods.tsx:126 and Sounds.tsx:253 hard-code "this server"/"your game" as {{where}} values -> separate keys per case (<key> with {{game}} / <key>Server).
- [done] common context note says keep "Get more" English, but it's a sidebar label -> fix the note (translate it).
- [done] Bot command / voice examples: note that bots understand English commands only (context note).
- [done] UK spellings slipped past check: "practising" (rules:info.bot_walk), "tick"/"unticked" (backup:pluginCodeNote) -> practicing, check/unchecked; add to us-english-check WORDS.
- [done] mods:doneRemovedNext "Removed X. It loads on the next map." -> "The change takes effect on the next map."-style.
- [done] sounds:addedTracks_one says "They play" for one track.
- [done] friends:lanOnly quotes Who can join options from another namespace (sharing?) -> context note cross-reference.
- [done] misc.job.minutesLeft uses {{count}} without plural forms.
- [done] misc.welcome repeats style/placeholder as styles/fields (duplicate keys?).
- [done] common:charsLeft "{{count}} left" has no noun (-> "{{count}} bytes left": it counts bytes).

## For later (namespaces other agents are translating now; English not changed yet)
- admins:tickTheAbilitiesEachRole "Tick the abilities..." and sharing:changesToTheHereAre "...the servers you tick", sharing:tickTheServersToShare "Tick the servers...": US English says check (check box sense); fix the English and their translations once those batches land.
- Mods.tsx (doneNotBuilt toast) picks backend notes by comparing English text (n.includes("Couldn't compile")): compare the notes' keys (notes_keys) instead.
- getMore:searchWhat / addingFromFile pass section.*.lower as {{what}} (a fragment): whole sentences per section if translators report case problems.
