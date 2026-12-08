# Tactics: plans bots carry out (1.2.0)

A person makes plans per map; bots carry them out. No plans on a map (or `bot_ls_plans 0`): nothing changes.

## The file: maps/<map>.lsp (game folder, next to the nav and hints)
One line a thing; `name=` takes the rest of the line. Unknown kinds and settings are skipped, bad lines
skipped and logged. Both the app (plans, books) and the game (`/savethrow`: throw lines) write it, each
re-reading it first and keeping the other's lines.

    lsp 1
    throw id=1 kind=smoke at=x,y,z view=pitch,yaw vel=x,y,z land=x,y,z how=stand|duck|jump|run name=Mid doors
    plan t when=any|pistol|broke often=never|rarely|normal|often name=Long split
    group 3 name=Long                      1-4 a plan, 1-16 bots each
    stop x y z                             the first is the start (where the group sets off from)
    stop x y z do=go|wait|hold throw=none|flash|smoke|he|#1 yaw=90
    finish name=A split                    0-6: the plan is an early part; the caller then picks one of these
    book t order|mix                       this side's playbook, how its gun rounds go
    book t pistol|won|lost|gun|slump|last name=Long split       (no name: a round of normal play)

Limits: 64 plans, 12 stops a group, 64 throws, 32 book lines a side, 256 KB. `often=never`: only when called, a
finish or in the book. An unknown plan name in a book or finish is ignored.

## The brain (cs_bot_ls_plans.cpp)
- **Pick** at round start, per side: forced (simulator) > a person's call > playbook > weights. Weight =
  often 1/2/3, x2 when the round is the plan's own kind, x1.4 won last, x0.8 lost, x0.35 lost twice. Never: none;
  Sometimes: six rounds in ten (a match with a playbook: every round); Always: every round one fits. Only
  bomb and hostage maps, with buying, no scripted mode.
- **The site**: a T plan's site becomes LsTSite for the round, so the carrier, the execute, and site memory
  (`bot_ls_site_memory`) all have one idea. Results are kept per plan, not per site: no second site memory.
- **Groups** at the end of freeze time: AWPers to the longest view, lurkers to the one-man group, the carrier to
  a group that ends at a site; fewer bots: the biggest first; more: spread evenly. People aren't sent
  anywhere; they count in the group they walk with.
- **Carrying out**: a tick beside LsOrderTick sends each bot stop to stop with the normal MoveTo. It never
  moves one that's fighting, hurt, trading, blind or under an order; 3 s after, it's back on the plan. The
  k-th `wait` of every group is one meeting; timeout by how far the last one is. A T's last leg into a site is
  handed to the existing execute (entry, trade, hold the site). Throws use LsPlanThrow / LsNadeStart.
- **Dropped**: under half alive, bomb planted, bomb lost (T), under 35 s (T), "forget the plan". One bot leaves it
  when ordered, rotating, or following someone.
- **Saved throws**: the brain notes every throw (place, view, speed, where it went off). A bot walks to the
  place, aims, jumps / ducks / runs as recorded; the launch speed is the recorded one with its skill's error.
- **Finish**: at the end of the early part the caller (best mix of skill and teamwork) weighs each finish by
  what the team has seen: enemies seen and deaths by its site count against it.

## Controls
`ls_plan` (server command): `list`, `force <t|ct> <plan|none|book|off> [rounds]`, `call <t|ct> <words>`, `forget <t|ct>`,
`sim <rounds> <t> <ct>`, `simstop`, `savethrow <player> [name]`, `throws`, `delthrow <name>`, `reload`.
Answers in the cvar `ls_plan_ev`; log lines start `LS_PLAN`. gm_tactics is chat and voice.
