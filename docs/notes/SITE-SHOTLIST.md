# Screenshots for the 2.0 site

**Taken 2026-12-22 from the 2.0 review build (r65b, feat14 5b141ebd4)**, headless on the PC (Edge, no window): the r65b
UI (F:\ls-dev\wt-r65b) over the r65b test build's whole-app server (`serve_updates_dev`) with its own app folder and its
own game copy (updated to r65b by the app's own Update), and a Quick start career (Ascension) played on Match
simulation Quick (no server) to week 6, then to the season's end for the WCG. Tools shots: site-shots.mjs (Windows
copy) with the same test build. Contact sheet: ~/loner-strike-bench/SITE-SHOTS-2.0-contact.png.
- Done: C1, C2, P1, M1, S1, D1, D2, D3; K0-K3, K5, K6, K7 (plus Cups, Crest, New career retaken); H3 og.jpg (v=2.0.0);
  retakes maps.jpg, friends.jpg (+ app-friends), app-phone-server, tools (Create › Overview) and the Tools/editor/Studio
  shots site-shots takes.
- Taken 2026-12-22 afternoon (same r65b build; a hidden LAN server "Friday Frags" on 127.0.0.1, -nomaster, not
  27015; the game from the agent's own copy, OK'd by the owner for this round): servers.jpg + app-servers (console,
  no address on screen), app-server-maps, play.jpg + app-players (Players in a live game), health and replay (map
  simulator, de_dust2), demos (three HLTV demos), P2 + K8 overlay (`overlay`: the overlay page composited over a
  cs_havana game frame, Game tab), K4 `career-night` (a skipped league night played by bots on a hidden server,
  watched live), the two new maps' renders `render-port` / `render-lab` (map viewer, 1092 x 682) and in-game
  `br-port-game` (Battle Royale) and `ls-lab-game` (Last Stand, wave 1) for docs#br-port and docs#ls-lab.
  Game frames are 1024 x 768: the PC has no monitor, so the game can't go bigger.
- Later the same day: the hero maps.jpg retaken with "Your game" live (the agent's game copy hosting de_dust2
  Classic with 6 bots, sv_lan 1, OK'd by the owner for that shot), so the topbar shows the score, controls and Live.
  Stock maps show their radar overview: 2.0 only takes a GameBanana picture whose title is the map's own name, and
  stock maps have none. Career clan website shots `career-site` (home) and `career-site-roster` in the Career set,
  `career-site` also in docs#career-pages. The share image og.jpg has no version number (?v=2.0.2).
- Not taken: C3 (a Career night is a listen server in your own game on 27015, which agents may not use; needs a
  person), app-website-status (Linux only), roles-* (needs the live Discord/roles service), crashes (needs a real
  crash). career-wcg is still the season 1 take ("Played without you"): the Quick start career stayed in Open
  through the era's end, so it never qualified. Kept from 1.0: radar (the new take drew a green
  background), editor-compile (its log showed agent paths), editor-facesheet and editor-io (site-shots' steps no
  longer match the editor).
Every picture the site still needs for 2.0, taken from the owner's final review build. Each placeholder on
the site has a code (`data-shot="C1"` in site/docs.html, a `SCREENSHOT` comment next to it).

**For every shot**
- The installed 2.0 app, the window at **1440 x 900** (the docs' other pictures are this size), the default
  text size and the dark default theme, English.
- Real data from a real game, not a test fixture: no "test", "agent" or bench names on screen, no server
  addresses, SteamIDs, IPs or Discord IDs. Career: a career started with **Quick start** (Ascension), played
  a few weeks in, so the pages have content.
- Save as PNG at full size, plus a WebP next to it (`cwebp -q 82 x.png -o x.webp`), in `site/img/2.0/`.
- Swap the placeholder for the docs' usual figure (an `alt` that says what's in the picture, the real
  width and height, `loading="lazy"`, and a one-line caption):

```html
<figure class="shot">
  <picture><source srcset="img/2.0/career-home.webp" type="image/webp"><img src="img/2.0/career-home.png" alt="..." width="1440" height="900" loading="lazy"></picture>
  <figcaption>...</figcaption>
</figure>
```

## Needed (placeholders on the site now)

| Code | File | Where it goes | What to show |
|---|---|---|---|
| C1 | `career-home` | docs#career | Career › **Home** of a Quick start career a few weeks in: this week's night card, the league table, the Locker room's latest lines. The sidebar's Career menu open. |
| C2 | `career-locker` | docs#career-locker | Career › **Locker room** with one player's question open and its 2-4 answers, **Show what each answer does** turned on. |
| C3 | `career-overlay` | docs#career-nights (bottom) | In the game, a league match, the **overlay** (F9) on its **Career** tab: score, the caller's plan, the call box (Suggest it / Overrule: run it). Game windowed or borderless so the match shows behind it. |
| P1 | `practice` | docs#practice | **Practice**: the drills list on the left, a **Grenades** drill on de_dust2 picked, with a lineup and its record ("n of n landed"). |
| P2 | `overlay` | docs#overlay | In the game (any Classic map, bots in), the **overlay** on its **Game** tab: mode Switch…, map Change…, bot difficulty and style. |
| S1 | `skin-studio` | docs#skin-studio | Create › **Skin Studio** on an AK-47 in 3D, **Recolor a part** open with a part picked (the barrel or stock), the Color tab. |
| M1 | `mode-groups` | docs#mode-groups | Play › **Quick play**, **Pick a mode** open: the groups (Classic, Deathmatch, Weapon only, Zombies, Survival, Movement, Party, RPG) with their modes. |
| D1 | `map-hints` | docs#map-hints | Create › **Nav fixer** on de_dust2, the **Hints** layer, a camp spot picked with its facing arrow and the hint panel open. |
| D2 | `weapon-studio` | docs#weapon-studio | Create › **Weapon Studio**: the whole page, a weapon on the **Range** tab, only "Name and kind" open. |
| D3 | `class-studio` | docs#class-studio | Create › **Class Studio**: a class in 3D, the **Abilities** tab with two or three abilities. |

## Homepage Career carousel (index.html, `SETS.career`)

**Now: stand-ins.** The carousel shows six pictures from the Career naming review (real app pages with example data,
~/loner-strike-bench/careernames-shots), cropped to 16:10 and saved as WebP in `site/img/2.0/` (thumbs 240 x 150 in
`site/img/2.0/thumb/`):

| Slot | Stand-in file | Made from | Caption |
|---|---|---|---|
| K0 (first) | `career-team.webp` (1192 x 745) | The Team page's 3D stage, taken 2026-12-21 on the PC with the game's own player models (career-team.spec.ts's stage test, its example roster: Ascension's five), cropped to the stage and plates | Team: your five in 3D, and how they get along |
| K1 (as New career, now last) | `career-new.webp` | names-new-takeover-1440.png | New career: take over a clan, or build your own |
| K2 | `career-league.webp` | names-league-1440.png | The league table and the road through the season |
| K3 | `career-scout.webp` | names-packer-five-1440.png | Scouting the other clan's five |
| K4 (as Cups) | `career-cups.webp` | career-more-cup-offer-1440.png (sidebar cropped off) | A weekend cup: one day, eight clans, prize money |
| K6 | `career-wcg.webp` | names-worlds-1440.png | The World Cyber Gathering |
| K5 (as Crest) | `career-crest.webp` | names-crest-editor-1440.png | Your clan's crest, banner and tag |

**Later: the review build's shots** replace them. Same Quick start career (Ascension) as C1-C2, a few weeks into its
first season, unless a row says otherwise. Save each as WebP (`cwebp -q 84`, 1440 x 900) plus a 240 x 150 thumb, and
change its line in `SETS.career` (name and caption) and the carousel's first `<img>` if K1 changes.

| Code | File | What to show |
|---|---|---|
| K0 | `career-team.webp` | Career › **Team › Roster**: the five on the 3D stage with the game's models loaded and lit, their plates and the relationship lines; crop to the stage and plates (16:10). The stand-in already is this page; retake it from the review build's own career. |
| K1 | `career-home.webp` | Career › **Home**: this week's night card, the league table and the Locker room's latest lines. The Career menu open in the sidebar. (Can be the same picture as C1.) |
| K2 | `career-league.webp` | **League › This season**: the division's table with your clan highlighted, a rival marked, and the regional cup's place on the calendar. |
| K3 | `career-scout.webp` | Before a league night, **Get ready › Scout them** for the next opponent: what they ran on T and on CT, and the coach's line. |
| K4 | `career-night.webp` | A league match in progress, the **live match page**: the map from above with everyone on it, the kill feed and the score. Mid-round, not freeze time. |
| K5 | `career-locker.webp` | The **Locker room** with a player's question open and its answers (can be the same picture as C2). |
| K6 | `career-wcg.webp` | The **World Cyber Gathering**: its groups or bracket with the 8 clans. Needs a career that has reached it (a later season, or a save from the review build). |

## Homepage Practice and overlay (index.html)

The Practice and overlay windows stay hidden until their picture is in `site/img/2.0/` (`?drafts` shows the slots).
WebP (`cwebp -q 84`) at 1440 x 900 plus a 240 x 150 thumb in `site/img/2.0/thumb/`, same names.

| Code | File | What to show |
|---|---|---|
| K7 | `practice.webp` | **Practice**: the drills list, a Grenades drill on de_dust2 picked, with a lineup and its record (can be the same picture as P1). |
| K8 | `overlay.webp` | In the game, the **overlay** (F9) over a Classic game on de_dust2 with bots, on its Game tab; or over a Career match on its Career tab with the call box (as P2 / C3). Windowed or borderless so the game shows behind it. |

## Homepage (optional, nice to have)

| Code | File | Where it goes | What to show |
|---|---|---|---|
| H1 | `trailer-poster.jpg` (1280 x 720) | index.html, `data-poster` on `#trailer-frame` | A still from the trailer, for before it plays. Not needed if the trailer is a YouTube video and a dark frame is fine. |
| H3 | `og.jpg` (1200 x 630) | every page's share picture | The share card still says nothing about 2.0. A new card: logo, "Loner-Strike 2.0", "Career · bots you can talk to · studios". Bump `?v=` in the `og:image` and `twitter:image` tags. |

## Retakes (the 2.0 sidebar changed)

2.0's sidebar has six hubs (Career, Play, Host, Create, Library, Community), so every picture that shows the
1.x sidebar looks out of date. Same framing as the old picture, same file name (so nothing else changes):

- Homepage: `img/maps.jpg` (hero), `img/play.jpg` (Bots that play like people), `img/friends.jpg` and
  `img/servers.jpg`, and the `img/1.0/app-*.webp` pictures the homepage's slideshows use.
- Docs: `img/1.0/tools.png` (now **Create › Overview**), and any `img/1.0/*.png` where the sidebar shows.
  Tool pages that fill the window (editor, studio, nav fixer...) don't need retakes unless their own UI changed.
