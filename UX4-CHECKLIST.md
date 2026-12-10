# UX pass 4 (ux4-120): where every function went

Branch `ux4-120` (off `ux3-120` 8676324b0). Two approved changes:
- (a) A server's page uses a **section bar with tabs**: Overview, Game, Players, Library, Advanced across the top, with the open section's tabs below.
- (b) **One home for each setting**: Settings › Overlay, Your game as the first row of Host's list (its Moderation, Stats, Admins and Welcome page under its Players section), and Bots as bot count's home.

Each line was checked in the running app: the fake app (`npm run fake:app`) in a browser, and/or the
Playwright spec named in brackets (`tests/server-sections.spec.ts` = **SS**, `nav-hubs` = **NH**,
`career-overlay` = **CO**). Mark: ✅ checked and works. **walk** = the headless walkthrough of the fake app (`scratchpad/walk.mjs`, 17 checks, all OK). The 24 tabs on all four fake servers and 23 of your own game's pages were also opened by a crawl with no page errors.

**Result: every item checked, nothing lost.**

## (a) The server page

### Header and bars (unchanged, above the section bar)
| Function | Before | Now | Check |
|---|---|---|---|
| All servers (back) | top of page | same | ✅ walk |
| Name, role tag, info line (type, game, address or port, state, crash badge) | top | same | ✅ walk |
| Join / Restart / Stop / Start (+ start mode pick) / Try again / Docs | top right | same | ✅ walk (s1 running, s2 Start) |
| Setting-up job, safe mode, updating, update queued banners | under the tabs | under the section bar | ✅ code unchanged, renders above the bar (updates banner seen on s1) |
| Shared role banner + "What you can do" | under the tabs | same | ✅ walk (Pals' pub) |
| Restart bar (Restart now) | under the tabs | same | ✅ walk (Surf EU) |
| Can't reach (guide), error line, service stale, Add Loner-Strike, job progress | under the tabs | same | ✅ code unchanged, above the bar |
| Live tab waiting: Start the server / Try again / Open the console | tab body | same | ✅ walk (s2 Players) |
| Locked tab panel (shared role) | tab body | same, and the tab is dimmed with whose it is | ✅ SS |

### The 24 tabs
| Tab (id) | Old row | New section | Check |
|---|---|---|---|
| Overview (`overview`) | Server | Overview | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Health (`health`) | Server | Overview | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Who can join (`join`) | Server | Overview | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Modes (`modes`) | Game | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Rotation & extras (`extras`) | Server | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Rules (`match`) | Game | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Bots (`bots`) | Game | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| AI & voice (`ai`) | Game | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Effects (`fun`) | Game | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Add-ons (`addons`) | Game | Game | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Players (`players`) | People | Players | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Moderation (`moderation`) | People | Players | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Admins (`admins`) | People | Players | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Stats (`stats`) | People | Players | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Welcome page (`welcome`) | People | Players | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Maps (`maps`) | Library | Library | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Mods (`mods`) | Library | Library | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Skins & models (`skins`) | Library | Library | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Sounds (`sounds`) | Library | Library | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Get maps & more (`more`) | Library | Library | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Community content (`creations`) | Library | Library | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Spectators & demos (`hltv`) | Server | Advanced | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Shared control (`share`) | People | Advanced | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |
| Website, downloads & Discord (`webstatus`, Linux only) | Server | Advanced | ✅ SS (opened on Surf EU, all 24) + agent crawl on s1/s2/s3/shared |

### New: a new server's next steps (Overview)
| Function | Where | Check |
|---|---|---|
| "Next steps for a new server": Pick its mode, Set its map rotation, Decide who can join, Add an admin | Overview tab, above Settings | ✅ SS (My first server: 4 of 4 left) |
| Each step done from real state (`GET /api/servers/<id>/next-steps`: current mode file, rotation saved, password or visibility changed, someone in its admin list) | Rust servers.rs | ✅ SS (Zombie night: 1 of 4 left, 3 ticked) + PC build/tests |
| Each open step links to its tab (Modes, Rotation & extras, Who can join, Admins) | | ✅ SS |
| Gone once all are done | | ✅ SS (Dust2 only: no card) |
| MCP: the route is in `ROUTES` (GET, read) and the servers area says what it is | mcp/routes.rs | ✅ PC tests |

### Ways in
| Way in | Check |
|---|---|
| Tab ids through `openServerTab` / `TabLink` (links on other tabs, e.g. Overview's "See Health", Name's "Who can join") | ✅ walk + SS |
| Older tab names: `community`, `friends`, `voice`, `chatty`, `aiConversation` (plus new aliases `getMore`, `rules`, `effects`, ...) | ✅ SS/NH |
| A section's name opens its tab you last had open, else its first | ✅ SS/NH |
| `servers@<id>` (sidebar, Jump to, hub's last page) | ✅ SS/NH |
| `servers@<id>:<tab>` (new deep link) | ✅ SS/NH |
| Strip's "Update waiting" pill opens Health | ✅ walk + SS |
| Phone bottom bar's Players with a server open opens its Players tab | ✅ walk + SS |
| The page opens on the tab you last had open (switching servers too); a moderator starts on Players | ✅ SS/NH |
| Jump to: the open server's tabs ("Rotation & extras · Game · Zombie night") | ✅ SS/NH |
| Keyboard: ← → Home End along sections and tabs; Enter/Space opens | ✅ SS/NH |
| Unsaved edits on a tab are asked about before leaving (tabs and sections) | ✅ walk + SS |
| Shared server: every section shows; tabs not for your role are dimmed and say whose | ✅ SS/NH |
| Attention counts: Moderation (reports waiting) and Health (updates waiting), on tab and section | ✅ SS/NH |
| Phone (440): the section bar scrolls sideways, tabs wrap, no page side scroll | ✅ walk + SS |

## (b) Settings homes

### Overlay settings
| Function | Before | Now | Check |
|---|---|---|---|
| Start the game as a borderless window | Career › Overlay (checkbox) | Settings › Overlay (switch); Career › Overlay shows the value | ✅ SS/NH |
| Loner-Strike menu key in the game | Career › Overlay | Settings › Overlay; Career shows the value | ✅ SS/NH |
| Phone page on/off | Career › Overlay + Settings › Phone (same switch) | Settings › Phone (the one switch); Settings › Overlay shows the value + link; Career shows the value | ✅ SS/NH |
| Open the overlay | Career › Overlay | Career › Overlay and Settings › Overlay | ✅ SS/NH |
| The preview + what works where | Career › Overlay | same; linked from Settings › Overlay ("Career › Overlay →") | ✅ SS/NH |
| Change in Settings › Overlay → (with Back to Career) | none | Career › Overlay | ✅ SS/NH |
| Settings "On this page" row (Updates, Overlay (new), Phone, Game, Setup) | none | Settings | ✅ SS/NH |
| Same API: `/api/app/overlay/settings`, `/api/app/phone`, `/api/app/overlay` | | unchanged | ✅ SS (posts) |

### Your game's people pages
| Function | Before | Now | Check |
|---|---|---|---|
| Moderation (`moderation`) | Host › Your game row | Host › Your game › Players › Moderation | ✅ SS/NH |
| Stats (`stats`) | Host › Your game row | Your game › Players › Stats | ✅ SS/NH |
| Admins (`admins`) | Host › Your game row | Your game › Players › Admins | ✅ SS/NH |
| Welcome page (`welcome`) | Host › Your game row | Your game › Players › Welcome page | ✅ SS/NH |
| Who's on in your game (`players`) | Play › Players | Play › Players, and Your game › Players › Players | ✅ SS/NH |
| Your game's Game pages (Quick play, Bots, Rules, Effects, Add-ons, Rotation & extras, Play with friends) | Play hub | Play hub; linked from Your game › Game (with Back to Your game) | ✅ SS/NH |
| Your game's Library pages (Maps, Mods, Skins & models, Sounds, Get maps & more) | Library hub | Library hub; linked from Your game › Library | ✅ SS/NH |
| Reports waiting pill | Moderation row | Your game row, Players section, Moderation tab | ✅ SS/NH |
| Saved place `ls.section` = `community` / `moderation` / ... | opened that page | opens Your game on that tab | ✅ SS/NH |
| macOS Go menu `section:moderation` / `stats` / `admins` / `welcome` (+ new `section:yourgame`) | | open Your game on that tab | ✅ SS/NH |
| Jump to: Moderation, Stats, Admins, Welcome page | | "… (your game)", open that tab | ✅ SS/NH |
| ⌘3 (Host) reopens the last Host page (a Your game tab too) | | | ✅ SS/NH |
| `yourgame:<section>` deep link (new) | | | ✅ SS/NH |
| Back goes back a tab (each people tab is its own history entry, as before) | | | ✅ SS/NH |

### Bot count
| Function | Before | Now | Check |
|---|---|---|---|
| Play › Bots slider (home) | | unchanged | ✅ SS (Quick play 5 → Bots shows 5) |
| Quick play's Bots buttons | | kept, with "Same as Bots … Changes apply when you start a game" and a link to Bots | ✅ SS (Quick play 5 → Bots shows 5) |
| Overlay's − / + | | kept, with "same as Bots" and "Changes now, in this game." | ✅ CO + walk |
| Overlay Bots tab's Add a bot | | unchanged | ✅ CO + walk |
| Saved in one place (`/api/app/saved-settings/bots`, the live `gm_bots count`) | | unchanged | ✅ SS (Quick play 5 → Bots shows 5) |

## MCP parity
No route changed (the UI moved; every `/api/...` call is the same). The macOS Go menu gained "Your game" (`section:yourgame`). Check: `git diff ux3-120 -- app/src-tauri/src/mcp` is empty.
