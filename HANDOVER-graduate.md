# graduate-120: every Beta / Experimental label gone (2026-12-10/11)

The user's call (2026-12-10): "drop all beta labels". Each label went only after the thing under it was
brought to release quality. Branch `graduate-120` off test-120 e7df79e26, local only, nothing pushed.
The three studio audits ran as sub-agents on their own branches and are merged here; their own
handovers have the detail: HANDOVER-grad-weapons.md, HANDOVER-grad-classes.md, HANDOVER-grad-tactics.md.

## What graduated

| Item | What stood between it and release | Fixed | Commits |
|---|---|---|---|
| D7 labels in agent-facing text | "Demo to clip (Beta)" in the MCP description; Beta/experimental in ~10 doc comments | Removed | b436d2ac4 |
| D5 AI Conversation | Model lines claimed later games (CS2...); real bad news got jokes and banter after it; a crashed model stayed off until the next game; stale info text | Later-era lines fall back to the written line (plugin + app); `[r_irl_grave]` kind lines for real bad news (no model, no emoticon, no banter after); crashed model restarts after 90 s, 3 times a session; Experimental tag and key gone in every language; docs/site/CHANGELOG | 8359ea04f |
| D6 Career overlay on a Mac | Play's borderless window was twice the screen on Retina in CrossOver; full-screen size let the game cover the overlay | Sized in points unless the bottle's RetinaMode is on, to the screen less menu bar and Dock; Mac row says Borderless | fca55c750 |
| D8 Steam Deck / small screens | Minimum window bigger than the Deck's desktop at 125%; a reload re-maximized | Size and minimum clamped to the work area; maximize once; `small-screens.spec.ts` | 3b056a7bd, 864dd29d0 |
| D1 Weapon Studio | see HANDOVER-grad-weapons.md (runtime caps, file travel, sharing safety, translatable checks, stock sounds on dedicated servers, Jailbreak custom duel) | Merged; Beta tag, docs/llms/CHANGELOG beta lines gone | a1462ed3c, 7e4db1e29 |
| D2 Class Studio | see HANDOVER-grad-classes.md (model budget, pick menu size, sv_maxspeed, passives, uninstall/remix safety, translatable checks) | Merged; Beta tag, docs/llms/llms.txt/CHANGELOG beta lines gone | f6c985ab3, df6e548a2 |
| D3 Tactics | see HANDOVER-grad-tactics.md (save safety, duplicate throw ids, limits said, MCP rename/delete with a safe question) | Merged; Beta tag and docs beta line gone; llms-full now describes Tactics | 0abae041d, 3bea0e598 |

No tool has a Beta tag now. The registry keeps its `beta` flag for tools that start out in beta.
Release history sections (1.0, 1.1) keep their beta wording.

## Merge notes
- `ls_fx.inc`: weapons and classes made the same one-line model-budget fix; the weapons side is kept (it also
  checks a model's T and 01 files). Identical to grad-weapons' file.
- Weapon and Class Studio share many English sentences (15 pairs, e.g. "Give it a name players see.").
  Message keys are found by their English (`i18n::recognize`), so a check may come back under either studio's
  key; both say the same. The weapons test now checks the key's English, not its name (91064b567).
- `editor-batch.spec.ts` still expected the map editor's Beta tag (gone since f64f8d5a1); fixed in 3bea0e598.
  Not run here: it needs the game set up (LS_TEST_GAME).
- Studio-export agent (studio-export-120) edits `tools/studio/mod.rs`; D7 touched its line 1 (a doc comment):
  expect a trivial conflict.
- Proposal branch `grad-voice-persona` (68ae64485, on voice-120): women bots get "new mom"/"her" in their made-up
  lives. Compiles. Cherry-pick after voice-120 merges.

## Tests
- PC cargo, full suite on df6e548a2: 1810 passed, 7 failed. Five are the known ones (pyrandom x2, wad_list_tricks,
  wads_beside_the_project, export_carries_own_includes). The other two:
  - `weapons::graduation_checks_your_names...`: the shared-sentence key (above), fixed in 91064b567.
  - `safety::hooks_keep_into_the_app_store`: its undo also caught `configs/zed.cfg`, which
    `pluginpack_tests` writes through the same global store at the same time (a parallel-test race, not
    graduate code). Rerun alone: see below.
- PC rerun on 91064b567 (safety::, weapons::, MCP coverage incl. mcp_route_coverage): 26 passed, 0 failed
  (RESULT 0); the safety test passes on its own, as a race would.
- Earlier PC runs: smartchat 37/0 (8359ea04f); tactics 21/0; weapons 72/0 + i18n 4/0; classes 49/0 +
  mcp_route_coverage ok.
- tsc clean on the merge (df6e548a2).
- Playwright: small-screens 69/69 against graduate-120's own fake app (port 5301, LS_API closed) on the merge
  (the earlier 69/69 had reached another worktree's fake app on 5300); 102 passed / 36 skipped with app-fakes
  only. Agents: tactics 60/60, classes 75/75, weapons-graduation at three sizes (2 older weapons specs fail
  before and after: HANDOVER-grad-weapons.md).
- Bench (testbench_ubuntu, my server on 27360, now deleted): all 33 merged plugins compile with the bench's
  amxxpc, no warnings; gm_customweapons and gm_classes loaded together with 10 bots on de_dust2, then a map
  change to de_inferno: no AMXX errors. Earlier: the botchat plugin self-test 0 failures, real-server chat clean.

## Fixed after the merge
- Class `limit`: two players could pick a limit-1 class for their next spawn. A pick now holds its place (the
  limit counts others' picks for their next spawn), and a pick is checked again at spawn against who holds the
  class then (cleared, with "full", when it lost its place). New `lsc_pick <#id> <class>`: the menu's path for a
  player (team and limit kept), documented in docs/CLASSES.md (cf2ddd341). Bench: gslower limit 1 in a menu
  mode, all 10 bots picking it through lsc_pick: picked for #1 (CT) and #2 (T), refused for the other 8; after a
  round restart lsc_list shows one holder per team.
- CHANGELOG 1.2 Tools: a Tactics line (7556b567c).
- "Bots didn't rejoin after a map change" (my first bench check): the bench, not the plugins. The bench server's
  saved Game Mode Menu settings (data/gamemodes/global.cfg) say bot_quota 0 and the mode applies them each map;
  my rcon bot_quota 10 wasn't saved. With 10 saved, on c7night's brain and plugins with the merged builds:
  weapons/classes off, weapons alone, classes alone, both on: 10 bots before and 10 after de_dust2 -> de_inferno,
  no AMXX errors.

## Open
- Two weapons UI specs fail as before this work (studio-weapon-nodes at large; weapons-cross-studio:163 needs the
  app's server on 8027).
- For the end-of-release translation pass: the used-by labels inside Class, Weapon and Creature Studio messages
  ("used by <map> (map)", "<mode> (Game Mode Studio mode)" and the like) are English inside a translated sentence.
- `gameText.json` "Zombie Escape (beta)" is the ZE graduation's (ze-grad-120), not this branch's.

## Bench slip (reported to the coordinator)
Building a bench copy with `cp -al ~/c9night/srv` copied a symlink (c9night/srv -> c7night/srv), so my next
commands ran in c7night's real folder: they deleted its lstrace.csv (integration's c9 night trace, ~122 MB, the
run had finished) and split two files into same-content copies (valve/dlls/hl.dylib, director.dylib). My earlier
grad-main copy had also shared that trace by hard link, so its test rows went into it. Rule now: readlink -f
before writing into a bench folder, and no cp -al from a folder that isn't mine.

## Cleanup done
Agent worktrees removed after their merges; bench folders (grad-main, grad-bots, grad-weapons, grad-classes)
deleted; PC lock free. Left: this worktree, `S:\ls-agents\graduate` (runner, bundles, logs).
