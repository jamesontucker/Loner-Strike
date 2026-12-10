# Sidebar 2.0 (nav-120) handover

Branch `nav-120` (worktree ~/loner-strike-nav), from test-120 02907f9d8 (cut c7). Local commits only.

## What's built
- `app/ui/src/hubs.ts`: the six hubs (Career, Play, Host, Create, Library, Community) and their pages
  (section ids + tool ids, unchanged except Moderation: `community` -> `moderation`, a saved
  `community` opens Moderation), each hub's last page (`ls.hubLast`), `openPage` / `crossGo`
  (cross-links remember where they came from -> "Back to …" pill), the one-time moved note
  (`ls.navMoved`: shown when 1.1 left `ls.section`/`ls.toolsOpen`/`ls.serversOpen`).
- `app/ui/src/HubNav.tsx`: sidebar + phone More sheet (same component), Jump to palette (⌘K /
  Ctrl+K; ↑↓ Enter Esc; pages, servers, New server, Check for updates), `pagesNamed` for the editor.
- `App.tsx`: ⌘1-⌘6 hubs, ⌘K (skipped while the map editor is open: its own palette), macOS menu
  `hub:<id>`, hub hints/pills (`hubStatus`: Career week+clan / Locker room count from /api/career,
  Play live map, Host "n of m running" + attention, Create/Library last page, Community updates),
  `BackPill` in the Where bar, ServersNav `bare` inside Host.
- Cross-links (`crossLinks.tsx`): Bots ↔ Bot people, Skin Studio -> Skins & models, Community ->
  Get more (Skins & models' banner and Get more's Community link already existed; they now use
  crossGo), Test in Play in every studio's header, Play banners "You came from …"/own mode/own map
  with Edit in, Career Clan tab + Cabinet "Open Skin Studio" -> Back to Career · <clan>.
- Editor palette (`CommandPalette.tsx`): "Go to" section after commands/entities, only when a page
  name is typed (2+ chars); Mod+Shift+P unchanged.
- Registry: Replay in Test & fix, Demos in Customize (= Library "Yours"), Skin Studio last of the
  studios; Create's overview shows only Create's groups; crumbs start at "Create".
- `main.rs`: Go menu = hubs ⌘1-⌘6 + pages; `hub:` allowed in menu_clicked. MCP: only rpc.rs text
  ("Create > Map editor"); no routes changed. Share descriptions in weaponskins/weaponkind/
  creaturekind say "Community" instead of "Tools > Community". Site docs/MCP.md names updated.
- English keys in `locales/en/nav.json` (hub, page, desc, hint, jump, moved, crossLink, backTo);
  other locales fall back. `section.community` renamed to `section.moderation` in every locale.

## Decisions (made without the user)
- Library's second group is called "Yours" (Crosshair & config, Spray maker, Bot people, Demos).
- Host's people pages sit under "Your game" (they're for your own game when it hosts).
- Get more's sidebar label is "Get more (GameBanana)" (English).
- Clicking the hub you're in folds/unfolds it; other hubs open their last page.
- Career and Community are single-page hubs (no caret).
- On Play after Test in Play, only the banner's Edit in shows (no Back pill too).
- "Host this map" from the map editor (study's optional idea) not built.

## Tests
- `tests/nav-hubs.spec.ts` (fake app, bots.config.ts): 15 tests x 2 sizes.
- `tests/editor-palette-goto.spec.ts` (editor-dev.html, tools dev server).
- Updated: qa4-core UX 12, server-name-bytes, tools.spec crumbs, bots-tabs, play-page, app-fakes
  (`movedNote` option; otherwise the note is marked seen).
- PC dev server for the full suite: F:\ls-nav (worktree wt, target, build.cmd/start.ps1/serve.ps1,
  test game F:\ls-dev\hlcopy, app dir F:\ls-nav\appdir, port 8057, SSH tunnel from the Mac).
  Delete F:\ls-nav (cargo target ~GBs) and the PC repo's nav-120 worktree when done.
