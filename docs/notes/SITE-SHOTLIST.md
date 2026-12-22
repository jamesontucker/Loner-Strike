# Screenshots for the 2.0 site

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

The carousel stays hidden until at least one of these is in `site/img/2.0/` (PNG, 1440 x 900, the names exactly as
below). Each shows by itself once its file is there, in this order; `?drafts` on the URL shows every slot. Same Quick
start career (Ascension) as C1-C2, a few weeks into its first season, unless a row says otherwise.

| Code | File | What to show |
|---|---|---|
| K1 | `career-home.png` | Career › **Home**: this week's night card, the league table and the Locker room's latest lines. The Career menu open in the sidebar. (Can be the same picture as C1.) |
| K2 | `career-league.png` | **League › This season**: the division's table with your clan highlighted, a rival marked, and the regional cup's place on the calendar. |
| K3 | `career-scout.png` | Before a league night, **Get ready › Scout them** for the next opponent: what they ran on T and on CT, and the coach's line. |
| K4 | `career-night.png` | A league match in progress, the **live match page**: the map from above with everyone on it, the kill feed and the score. Mid-round, not freeze time. |
| K5 | `career-locker.png` | The **Locker room** with a player's question open and its answers (can be the same picture as C2). |
| K6 | `career-wcg.png` | The **World Cyber Gathering**: its groups or bracket with the 8 clans. Needs a career that has reached it (a later season, or a save from the review build). |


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
