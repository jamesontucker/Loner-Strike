# Try UX pass 4 (fake app, no game needed)

Open **http://127.0.0.1:5300** in your browser. It's the real app page with a fake Loner-Strike
behind it: CS 1.6 and Condition Zero installed (the CS 1.6 / CZ switch works), your game hosting
de_dust2, five servers (My first server just made, Dust2 only running with reports waiting, Zombie night stopped (CZ), Surf
EU on a Linux VPS, Pals' pub shared with you as moderator), and a Career half a season in.
Switches you flip stay flipped until the server restarts. Restart it: `cd ~/loner-strike-nav/app/ui && npm run fake:app`

What to click:
1. **Host › Dust2 only.** The bar across the top: Overview, Game, Players, Library, Advanced. Each
   opens its tabs below. Players shows a 2 (reports), Overview a 2 (updates). Open Players ›
   Moderation, go to Game, come back to Players: it reopens Moderation.
2. **Surf EU** has every tab (Advanced › Website, downloads & Discord). **Pals' pub**: tabs that
   aren't a moderator's are dimmed and say whose.
3. **Host › Your game** (the list's first row): Overview, Game, Players, Library. Players holds
   Moderation, Admins, Stats and Welcome page (they're gone from the sidebar). Game and Library link
   to the Play and Library pages, each with "Back to Your game".
4. **⌘K** and type "welcome": "Welcome page (your game)". With a server open, type "rotation":
   that server's tab.
5. **Settings**: the "On this page" row, then **Overlay** (new): the two switches, Phone page →
   Settings › Phone, What it looks like → Career › Overlay.
6. **Career › Overlay**: the settings are a line now, with "Change in Settings › Overlay →". The
   panel's Bots row says "same as Bots" and "Changes now, in this game."
7. **Quick play** with your game not hosting: open **http://127.0.0.1:5300/?idle** (the fake game
   isn't hosting at that address). Under Bots: "Same as Bots · changes apply when you start a game".
8. **Host › My first server** (brand new): its Overview starts with "Next steps for a new server",
   each step a link to its tab. Zombie night has one left (an admin); the others are done, so no card.

Checklist of where every old function went: `UX4-CHECKLIST.md`. Pictures at 1440, 1024 and 440:
~/loner-strike-bench/ux4-shots/.
