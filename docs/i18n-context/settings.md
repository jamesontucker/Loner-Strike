# settings

The app's Settings page: updates, phone access (QR code), text size and language,
notifications, which game folder to use, where dedicated servers go, setup/remove,
backup & restore, storage, help/diagnostics, About, and "Remove everything".

## Terms

- **phone access**: letting a phone on the same Wi-Fi control the app by scanning a QR code.
- **sign out (phones)**: revoke phones' access; not an account logout.
- **dedicated server**: a standalone game server the app runs, separate from the user's own game.
- **CrossOver bottle**: CrossOver's term for a Windows environment on a Mac; keep "CrossOver", translate "bottle" only if CrossOver does in your language.
- **Forget** (a game folder): remove it from the app's list without deleting files.
- **setup / Run full setup**: the installer that adds Loner-Strike's mods to the game.
- Keep: Loner-Strike, Finder, Explorer, GitHub, Discord, Windows/Mac menu names (use the OS's translated names: "Settings, Network & internet", "System Settings, Network, Firewall"), cstrike, czero, Half-Life (folder names), /report.

## Keys

- `trouble.*`: troubleshooting rows; `*Fix` are short buttons that jump to a page (keep page names as in `nav`).
- `updates.auto` is the short checkbox text; `updates.autoLabel` its accessible label.
- `phone.signOut` (button) vs `phone.signOutAll` (heading).
- `app.languageAuto`: `{{name}}` is the detected language's name. `app.draft`: `{{name}}` is a language name.
- `notifications.joinsLabel`: accessible label of the checkbox `notifications.joins`.
- `game.notFoundAsk`: `<pick/>` is replaced by the `game.pickFolder` button; place it where the sentence needs it.
- `game.forget`: button; `game.forgotten`: toast.
- `serversDir.change` / `serversDir.usual`: buttons.
- `backup.lastBackedUp`: `{{ago}}` is `lessThanHour`/`hoursAgo`/`daysAgo`; `{{count}}` = copies kept.
- `backup.where`: keep `<code>{{dir}}</code>` (a folder path).
- `storage.clear`: button (deletes cached files). `storage.cleared`: toast.
- `help.copy`: button. `help.diagnostics`: row title.
- `about.text`: keep all tags (`<site>`, `<discord>`, `<github>`, `<maker>`, `<terms>`, `<privacy>`); "Play Counter-Strike like it's 2004, alone or with the friends you don't have" is the tagline: a joke, translate the humor.
- `nuke.*`: the "Remove everything" dialog; `nuke.sure` is a checkbox the user must tick.
- `nuke.games`/`servers`/`away`: `{{games}}`, `{{servers}}` are lists of names.
