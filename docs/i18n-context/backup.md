# backup

Back up and restore dialogs (for the user's game, a server, or everything) and the
"Backups & defaults" page (earlier versions of files Loner-Strike changed, restore defaults).
Users read it carefully: it's about not losing their setup.

## Terms

- **backup**: a .lsbackup file holding settings, lists and optionally maps and passwords. **restore / restore over**: put a backup back, replacing an existing server or game.
- **Light** vs **Everything included**: two backup sizes (settings only vs with maps and mod files).
- **app preferences**: the app's own settings.
- **RCON / console password**, **join password**, **HLTV** (spectator/TV relay), **webhooks** (Discord), **website status tunnel token**: server secrets.
- **machine**: a Linux computer (often rented) that runs servers.
- **regulars**: returning players list; **bot people**: the bots' names/personalities files.
- **defaults**: how Loner-Strike ships a file; **original**: the file before Loner-Strike first changed it.
- Keep: .lsbackup, .amxx, .sma, .cfg, server.cfg, users.ini, rcon_password, sv_password, RCON, HLTV, GameBanana, Valve, USB, 27015-27019.

## Keys

- `part.*`: checkbox descriptions of what each part holds.
- `why*`: short reasons shown when the Save/Restore button is disabled.
- `savedTo`: keep `<path>{{path}}</path>`; `{{size}}` like "12 MB".
- Saved summary: `files_*`, `mods_*`, `downloads_*`, `secretsIn` are list items (joined with `common:listSep`); `pwLeftOut_*`, `oddNames_*` are sentences after them (joined with `common:sentenceSep`). Each stands alone: no leading punctuation.
- A backup's details line: items joined with " · " (`mods_*`, `downloads_*` again, then `madeOnWith` / `madeOn` / `withVersion`). `{{date}}` a date, `{{version}}` the app version.
- `onHostSuffix`: appended " (on {{host}})", host = machine name.
- `prefsList`: `{{updates}}`, `{{keep}}`, `{{joins}}`, `{{helpers}}` are `on`/`off`/`unchanged` (lowercase).
- `gameOn`: `{{game}}` on `{{host}}` (machine). `yourGame`: `{{game}}` game name.
- `namePlaceholder`: example server name (a fun one; adapt).
- `putBack` / `putThemBack`: buttons; `restored2`: heading "What's restored".
- `overOk`, `withoutThem`, `another`, `openAnother`: buttons.
- `defaults.area.*`: group headings. `defaults.sure_*`: second confirm; `{{names}}` = file names (`defaults.andMore`).
- `defaults.usage`: `{{files}}`, `{{versions}}` are the `files_*`/`versions_*` texts; `{{cap}}` a size like "500 MB".
- `defaults.history`: button opening a file's version list.
