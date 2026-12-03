# nav

The app frame: the sidebar (sections and groups), the phone's bottom "More" sheet, the game
switch (CS 1.6 / CZ), the update banner, the live status strip at the bottom (players,
score, time left) and "waiting for a game" placeholders. Seen constantly; space is tight.

## Terms

- **Play**: the page where you start a match, not a theater play.
- **Rules** (`section.match`): match settings (time limit, rounds, money), not legal rules.
- **Fun** / **Fun & effects**: fun game modifiers (gravity, effects).
- **Add-ons**: extras that work on top of any mode (grappling hook…). **Mods**: the page that installs modes and add-ons.
- **Moderation** (`section.community`): player reports, bans, mutes.
- **hosting / host**: running the game as the server that others join. **dedicated server**: a separate server process, listed under Servers.
- **your game / my game**: the user's own game on this computer, as opposed to a server they manage.
- Keep: Loner-Strike, CS 1.6, CZ, T, CT, nanoshrine.

## Keys

- `section.*`: sidebar items; keep to 1-2 short words. `group.*`: small sidebar group headings.
- `beta`: small tag next to a sidebar item.
- `needsHostedGame`: tooltip; `needsGame`: small grey line under a sidebar item.
- `mine.head`: small heading "My game" above the user's own pages while viewing a server; `{{server}}` is a server name or `mine.theServer`.
- `serverState.*`: lowercase status words shown after a server name ("crashed", "not finished" = setup didn't finish).
- `servers.admin` / `servers.moderator`: the user's role on a server shared with them.
- `strip.*`: the narrow status bar. `strip.left` = "{{time}} left" in the map; `strip.next` = next map; `strip.rounds`/`strip.kills` are small labels after a score; `strip.live` = connected live; `strip.healthTab` is a tooltip pointing to the server's Health tab.
- `uptime.*`: server running time; h = hours, d = days, min = minutes. Abbreviate the way your language does.
- `working.more`: appended after a busy label, "(+2 more)" jobs.
- `attention.*`: tooltips on badge counts in the sidebar.
- `foot.madeBy`: keep `<link>nanoshrine</link>`.
- `homeHint.*`: keep `<b>` around the iOS/Android menu names, and use the names those phones show in your language (Share, Add to Home Screen).
- `update.hide`: button that hides the update banner.
