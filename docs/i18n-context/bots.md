# bots

The Bots page: how many bots, difficulty, personality strength, adding/killing/kicking bots,
teaching bots a new map, and AI Conversation (a local AI model that lets bots chat back and take orders).

## Terms

- **bots**: computer players. **Terrorist / Counter-Terrorist**: the CS teams; use the game's official names in your language.
- **Kill all** (bots die, back next round) vs **Kick all** (bots removed from the server until added again): keep the difference clear.
- **learn a map**: bots build their navigation file (.nav) for a new map.
- **personality**: how strongly each bot's quirks show (tilt, show-off, chat). **tilt**: playing worse after a bad run.
- **model** (AI Conversation): an AI language model file, not a 3D player model.
- **written lines**: the bots' prewritten chat lines.
- **player slot**: a place on the server for one player.

## Keys

- `count`: label "Bots" (number field). `fewer`/`more`: +/- button labels.
- `addT`/`addCT`: buttons; `addingT`/`addingCT` busy labels.
- `killAll`/`kickAll`: short buttons.
- `learn`: button "Learn this map". `learning`, `learningSent`, `learningStep`: banners; `{{map}}` map name, `{{step}}` a step name from the game (may be English) or `working`, `{{pct}}` percent.
- `learningBatch_*`: `{{count}}` = maps still to learn.
- `personality.plain`…`exaggerated`: level names for the slider value; `personality.info` tooltip.
- `smartChat.title`: feature name "AI Conversation" (formerly "Smarter chat"; see the glossary). `smartChat.note`: one-line pitch under the title, "AI-powered conversation: …". (There is no Experimental tag any more.)
- `smartChat.notWorking`: `{{reason}}` is a system message (may be English).
- `smartChat.removeAsk`: `{{name}}` model name, `{{size}}` like "1.2 GB".
- `smartChat.inUse`: tag on the active model. `modelPage`: link to the model's web page.
- `smartChat.tryIt`: button; `tryTitle`: dialog title. `itWrote`: `{{text}}` is the model's raw output.
- `smartChat.nothingUsable`: the model's reply was rejected, so a prewritten line would be used.
