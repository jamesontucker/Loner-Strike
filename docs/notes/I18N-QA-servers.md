# Visual QA: servers

Area: Servers list, New server, every tab of a server page that the brief names (Overview with
console, Who can join, Health with crashes and maintenance, Rotation & extras with its six
sections incl. the FastDL mirror, Spectators & demos, Website/downloads/Discord, Admins with its
three sections, Shared control with invites, roles and applications), map copy, sharing (share
list, join as moderator, invites), the hosting guide, toasts, empty and error states, and a
server shared with you (Admin role, owner-only tabs). Harness: Playwright against Vite (port
5192) with the API stubbed, layout check on every screen and every scrolled page, screenshots
looked at by eye (all languages at 1440 and 390 for the flagged screens, en-XA/de/zh-CN/en-XB
of every page at 1024 and 390, samples of the rest).

Cells: 1440 1024 390. `fixed` = was broken, fixed and checked again.

| Page | en | en-XA | en-XB | uk | ru | pt-BR | de | zh-CN | tr | es | pl | lv |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Servers list (own, shared, failed, unreachable, updates) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Servers list, empty | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Servers list, couldn't load (error) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Where to host / good practice / Linux hosting guide | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Error toast (start refused, backend message) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| New server: this computer | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| New server: Linux machine (empty form) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok fixed | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| New server: Linux machine checked (fingerprint, port) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok fixed | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| New server: Linux machine, check failed | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Join as moderator (invite pasted) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Add one you already run | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Server page header + tab strip (every tab) | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Overview: settings + console (Linux server) | ok ok ok | ok fixed ok | ok ok ok | ok fixed ok | ok fixed ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Overview: server on this computer | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Who can join | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Health: updates, security, crashes, backup, daily restart, maintenance | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras: Map rotation | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras: Chat messages (+ share list) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras: AFK & ping | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras: Joins & votes | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras: When it empties | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras: Fast downloads (FastDL mirror) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Spectators & demos (HLTV) | ok ok ok | ok ok fixed | ok ok ok | ok ok ok | ok ok fixed | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Website, downloads & Discord | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed | ok fixed fixed |
| Admins: Admins & VIPs (+ share list) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Admins: What each role gets | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Admins: VIP & donations | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Shared control: members, invite form, activity, roles, applications | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Shared control: invite made | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Shared control, server on this computer | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Maps tab | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Map copy: Copy maps from your game | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Shared server page (Admin role) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Shared server: owner-only tab | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |

## Issues

1. Server page header, 390, every language (English too): the line under the server's name
   ("Linux server · Counter-Strike 1.6 · address · Running") had no break opportunity (each part
   nowrap, the separator's space inside it), so it pushed the page to 560 px wide. Fixed in
   servers.css: a zero-width break after each part (English at 1440 unchanged; at 1024 the
   header buttons sit 2 px further right, as the title block may now shrink). This also stopped Join/Restart/Stop/Docs stacking in one column at 1024 (ru, en-XA, zh-CN).
2. Overview > Console head, 1024, uk, ru, en-XA: "Follow new lines" squeezed to three lines and
   "Console" broke in two. Fixed in servers.css: the head may wrap, the tools stay whole and wrap
   as a group (English unchanged: it fits on one line).
3. Website, downloads & Discord > Cloudflare Tunnel, 390, every language (English too): the Copy
   buttons beside Hostname/Path/Service URL broke inside the word ("Cop/y", "Копиров/ать").
   Fixed in servers.css: the button keeps its width, the value wraps.
4. Website, downloads & Discord > Status page / visit counter / fast downloads addresses: cut
   with an ellipsis without a tooltip (every language, 1024 and 390). Fixed: the address is its
   own title (WebStatus.tsx CopyRow).
5. Spectators & demos > Demos, 390, ru and en-XA: "Копировать в мою игру" wrapped to two lines in
   its half-width button. Fixed in servers.css: the button text stays on one line and takes the
   width it needs; the two buttons still share the row equally when both fit (English unchanged).
6. New server > A Linux server, 390, de: the machine picker's first entry was cut off in the
   select. Shortened `servers:newServer.pickOneOrTypeA` (noted in I18N-validation-de.md, QA).

Seen and left as they are (on purpose, every language): the tab strip and the Admins section
chips scroll sideways on a phone with faded edges; the Admins "What each role gets" table scrolls
sideways in its own box; en-XA's display-font headings show the pseudo accents oddly (the
pseudo-locale, not a real language). No tofu in zh-CN, ru, uk, lv, pl, tr. RTL (en-XB) mirrors
cleanly on every screen. The server browser isn't reached from the Servers pages (it's Find
servers, app pages).

## Needs a change elsewhere

Done 2026-12-02:

- `.strip-meta` has a `title` with the whole line (mode, players, bots, time left, next map);
  the idle strip's reason and the uptime too. At 1024 the map column is now at least as wide as
  the map name (the line under it trims instead of widening it) and the uptime gives way with an
  ellipsis, so the scoreboard no longer covers DE_DUST2 in ru/en-XA. English at 1024 and 1440 is
  laid out as before; on phones the score stays beside the map as before.
- `.where-text` has a `title` with its full text (server name and shared role, your game).
- The servers.css rules for `.control-route`, `.console-tools` and `.hltv-demos` moved next to
  their base rules in styles.css.
