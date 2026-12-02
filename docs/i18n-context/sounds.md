# sounds

The Sounds page: round-end music (a short track for the winning team), Quake sounds (the
kill-streak announcer), classic sound packs from GameBanana, and sounds the user
downloaded. For the user's game or a server they host.

## Terms

- **round-end music**: an add-on that plays a track when a round ends. **track**: one music file.
- **Quake sounds / announcer**: the voice that says "First blood", "Headshot", "Double kill", "Killing spree", "Monster kill", "Godlike". These are the famous English announcer lines; keep them in English.
- **take**: one recording of the announcer lines (Classic or Alternate).
- **sound pack**: a GameBanana download that replaces game sounds or adds music.
- **next map / map restart**: when changes take effect.
- Keep: GameBanana, Advanced Quake Sounds, mp3, wav, Hz, mono, 8/16-bit, /music, Counter-Strike 1.6, Condition Zero, Mods (page name).

## Keys

- `quake.takesClassic`, `quake.takesAlt`: the two announcer recordings to pick from.
- `playName` / `stopName`: play/stop a preview of the track (audio playback), not start a match. `{{name}}` = track or pack name.
- `onNextMap`/`offNextMap`/`onRestart`/`offRestart`, `nameOn`/`nameOff`: toasts; `{{name}}` = an add-on or pack name.
- `offSuffix`: appended text starting with " · ".
- `moveTo`: label of a dropdown that moves a track to another list (T wins, CT wins, both). `moveName`: its accessible label.
- `music.forBoth`/`forT`/`forCT`: notes for the three track lists.
- `overLimit`: `{{on}}` tracks switched on, `{{limit}}` how many the game picks per map.
- `tracksOn_*`: `{{count}}` tracks, `{{size}}` total size like "4.2 MB". `formats`, `friendsDownload`: `{{size}}` is a size limit.
- `removePackAsk`: `{{what}}` is `packs.originalsBack` or `packs.tracksDeleted`.
- `pageNote`, `musicNotInstalled`, `setUpFirst`: about your own game; `*Server` and `setUpFirstThisServer`: about "this server" (the server whose page it is).
- `byAuthor`: `{{author}}` = pack maker.
