# UX pass 3 (ux3-120) handover

Branch `ux3-120` (worktree ~/loner-strike-nav), cut from `ux2-120` 2cebb65c5 with `friends-120`
fc8acf3c6 merged first. Local commits only. Source: the whole-app audit,
~/loner-strike-bench/UX-AUDIT-APP.md.

## What's built
- **Test in Play (H2)**: `stores/studioPlay.tsx`. Each studio registers its one play action, and the
  header button (plus the focus bar, where the header is hidden) runs it. The button is off, with
  the reason in its tooltip, while nothing is open.
  - Map editor and Game Mode Studio: their own bar's button is renamed Test in Play. It's the same
    action as before (Playtest), and the header's button is left out while a map or mode is open.
  - Weapon and Class Studio: Play it moved to the header.
  - Plugin Studio: Try it in my game moved to the header.
  - Creature Studio: Apply to game is folded in. With creatures in the running game it applies them
    and spawns one in front of you. Otherwise it starts the first mode, waves or map that uses the
    type (Used by).
  - Skin Studio (new): puts the skin on, starts the game on the last mode and map (restarting an
    open game, after asking), then hands you that weapon at spawn. The handing goes through
    `lsw_give weapon_*` (gm_customweapons.sma), which gives a stock weapon to the first human, now
    or at their next spawn. A custom weapon is given by its name.
- **Phone and overlay bottom bar (M4)**: Play, Career, Players, Host, then More. The tabs are fixed
  and named like the desktop hubs.
- **Sidebar (M7)**: when the open hub's pages don't fit, they scroll on their own, fading at the
  edge. The hubs below and Settings stay in view.
- **Maps (M5)**:
  - Get more (GameBanana) is now **Get maps & more**: the page, the server tab, the macOS Go menu,
    the Rust messages and the docs.
  - Its "Where from" switch has two options: GameBanana, and Made with Loner-Strike (Community,
    opened on the same kind).
  - Maps has a single **Get maps ▾** button: From GameBanana or Made with Loner-Strike. A server's
    Maps page keeps one button.
- **Bot friends (M8)**: the row is named "Bot friends". It starts folded to "2 of 8 coming ·
  Change", and the folded state is remembered per computer.
- **Small**:
  - L3: no Back when there's nowhere to go back to.
  - L4: Your game shows in the Where bar on Play and Host pages only.
  - L5: on Career, the top bar keeps the Overlay button's place, and Career's dates say 2004-2007.
  - L6: Skin Studio gets a Docs button and a docs section.
- A test run's stray file, `app/ui/F:\ls-nav\appdir\kits/...`, broke checkout on Windows. It's
  removed here, but it's still in nav-120 and ux2-120.

## Decisions (made without the user)
- Phone tabs: Play, Career, Players, Host. Maps and Bots moved under More. Players stays because it
  carries the live count and is the overlay's most-used page in a game.
- The editor and Game Mode Studio keep their in-page button (renamed), because their bar holds what
  the play uses (the map and bots pickers, step progress, Cancel). The other studios use the header
  button only. Send to servers, Spawn one and Save and apply stay; they aren't play actions.
- Creature Studio picks a mode or waves before a map when several use the type.
- Skin Studio can't preview a skin without applying it, because no temporary apply exists. Test in
  Play applies the skin for real (Revert undoes it). If the weapon can't be handed over within
  about 2 minutes, a toast says to buy it.
- The page name is "Get maps & more" rather than "Get maps", because the page also has skins and
  sounds. Maps' button is "Get maps".
- "Who was in your last game" stays under the Play button, which is already below the fold.
- The phone More sheet's "Needs a game" note (L5) is left as is: on a touch screen there's no
  tooltip to carry it.
- Skin Studio has no History, because Skin Studio writes no history entries (its undo is Revert).

## Not built (mockups for the user)
~/loner-strike-bench/ux-app-mockups/ (index.html):
- (a) The server page in five sections: Overview, Game, Players, Library, Advanced.
- (b) One home for each setting: Settings › Overlay; your game listed with the servers, with
  Moderation, Stats, Admins and Welcome under its Players section; Bots as the home of bot count.

## Tests
- Fake suite: `bots.config.ts`, which now includes nav-hubs and botfriends.
- Main suite, against the PC tools dev server (F:\ls-nav, port 8057, tunnel): the new
  studio-testinplay, plus studio-tasks, editor-bar and the studio, creature, skin, plugin and tools
  specs.
- Other locales still use the old English names, "Get more" and "Bot friends" included, until
  their translations follow.
