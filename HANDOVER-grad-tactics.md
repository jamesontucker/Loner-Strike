# Handover: Tactics graduation (D3), branch grad-tactics

Branch `grad-tactics` off test-120 e7df79e26 (worktree ~/loner-strike-grad-tactics). Local commits only.

## Label can go?
**Yes, once the coordinator merges this branch** (and the PC cargo run below is green). Nothing on the page waits on the
mode-tactics or playbook agents; their changes merge cleanly on top (see "For the coordinator").

## Findings

| # | Finding | Severity | Status |
|---|---|---|---|
| 1 | Every server message from tactics.rs / format.rs / tacticsmap.rs was English-only | medium | Fixed: `Msg::new("tools.tactics.*")`, server.json regenerated (scripts/i18n-rust.py) |
| 2 | A file from a newer app (`lsp 2`) was rewritten as `lsp 1` on save (its newer lines kept, but under the old version) | medium | Fixed: `format::version_of` / `write_as` keep the higher version; the page says "made with a newer Loner-Strike" (`newer` in the answer) |
| 3 | Saving no plans removed the own file even when a `.lsp` that came with the map (next to its .bsp in another folder) would then be read by the bots | medium | Fixed: an empty file is kept in that case (`save_to(.., under, ..)`), test |
| 4 | No safety-net copy before a tactics save or "add the plans that came with the map" (other tools keep one) | medium | Fixed: `safety::before("Tactics", ..)`; History button for Tactics (History.tsx: `maps/<map>.lsp`) |
| 5 | shared/add read the own file without the 256 KB size check; it said "Added" even when the map had no room for some | low | Fixed: goes through `read_file`; answers `added`/`full`, page says what didn't fit |
| 6 | Playbook's 32-line limit was hard-coded in the page (format.rs MAX_BOOK) | medium | Fixed: `limits.book` in the answer; the playbook agent's 64 now reaches the page by itself |
| 7 | Group numbers: `withoutGroup` only renumbered 1-4, colors indexed past 4 were undefined | low (would bite with MAX_GROUPS 5) | Fixed: any number; colors wrap (`gi % COLORS.length`) |
| 8 | Limits hit silently: New plan / Add stop / Add group / playbook buttons just disabled or vanished | medium (UX) | Fixed: "A map can have up to N plans.", "N at most", "N groups at most", "N lines at most" |
| 9 | A map without a nav: page had no bar (no Other map) and the text said "any of your maps" | medium (UX) | Fixed: bar stays, says what's missing, "Open the map doctor" |
| 10 | A nav with no place names (nuke) named every stop "Unnamed place" | medium (UX) | Fixed: falls back to the map's own zones ("Near A site", "Near T spawn"), a one-line note with "Name places in Callouts". Unreliable names (inferno "Alley" = banana) are the nav's data: shown as the nav has them |
| 11 | A hold's `until` (era books use it on 104 holds) couldn't be seen or edited; the "set" dot showed for on=contact without a throw (does nothing in the brain); preview ignored a hold's until | medium | Fixed: "Leave by" next to "How long"; preview leaves at the earlier of the two (matches cs_bot_ls_plans.cpp); dot only when on=contact has a throw |
| 12 | Renaming a plan didn't reach `if ... name=` lines (era books have them) | medium | Fixed: `swapIfNames` in the rename |
| 13 | cleanName didn't strip backslashes (regex `\;`), so a name with one failed at save | low | Fixed |
| 14 | "Other map" asked Leave/Stay only; other ways out offer Save and leave | low | Fixed: `confirmLeave` (Save and leave / Leave / Stay); recovery copy dropped on Leave |
| 15 | Plans for other modes' sides (seekers, guards...) are kept but were invisible | low | Fixed: "+N plans for other game modes" note in the plans list |
| 16 | noWay message didn't say what bots do | low | Fixed: "They'll use the nearest spot they can reach, or skip it." (brain moves within 250 or skips) |
| 17 | MCP: tactics_save couldn't rename/delete saved throws (the page can); maxItems hard-coded 64; area text only "read, save" | medium | Fixed: delete_throws/rename_throws, `format::MAX_PLANS`, descriptions list every route, what bots do with unreachable stops; no "beta" anywhere |
| 18 | Security (coordinator's review): agent-supplied throw ids went into the consent question | medium | Fixed bfe3fd460: ids digits only and bounded, the question names throws by their names in the file (prompt::listed/quoted), unknown ids refused, test |
| 19 | "Beta" in Tactics.tsx header comment | - | Removed. site/docs.html beta line and llms-full.txt left to the coordinator as asked |
| - | Unsaved work on quit/update, recovery copies, Windows saves | - | Already right: useSaveOnQuit + useDraft("tactics") (8918b0f8e), saves through sys::write_atomic -> rename_over |
| - | Round trip of unknown settings/lines, bad lines, name injection | - | Already right (format.rs tests); added a newer-version round-trip test and save/read-back tests in tactics.rs |

## Commits
- 04a9559c6 Rust: versions, safety net, empty-file rule, shared/add counts, Msg everywhere, MCP throw edits + descriptions
- bfe3fd460 MCP consent question hardening (finding 18)
- 86a3d7358 Page: findings 6-16, History, site docs paragraph on limits
- 973b251a8 Duplicate throw ids kept apart; 69dce9953 its compile fix
- (this file)

## Tests
- `npx tsc --noEmit -p .` (app/ui): clean.
- Playwright (Vite only, own config, port 5263), tactics.spec.ts + new tactics-limits.spec.ts at large 1440x900, small 1024x680, deck 1280x800: see the result line at the end.
- Cargo on the PC runner (`tactics` + MCP coverage tests): see the result line at the end.
- Screenshots looked at for all three sizes (plans, picked stop, play, new plan sheet, playbook, throws, limits, no nav, no place names, hold): slim, aligned, no horizontal scroll.
- No real-server check: nothing changes what the brain reads except a header-only file in the case of finding 3 (brain: no plans) and keeping a newer version number.

## For the coordinator
- Merge notes: the playbook branches (playbook-120 / qp-books-120 / career-playbook / core-maps-120) change format.rs constants
  (MAX_PLANS 128, MAX_GROUPS 5, MAX_BOOK 64), PlanMap COLORS (5th color) and plans.ts withoutGroup's regex `[1-4]` -> `[1-5]`.
  Mine changes that regex to `[1-9]\d*`: on conflict keep mine. COLORS line: take theirs (5 colors). Constants: theirs.
  History.tsx TOOL_IDS is one long line other graduation agents may also touch: keep every entry.
- llms-full.txt: add the docs.html paragraph "Bots need a map's nav to follow plans on it..." to its Tactics part.
- Playbook agent: "load era playbook" isn't on the page yet; when it lands, the page already shows `if` lines' renames, hold until,
  5 groups and the file's limits. Era plan metadata (src=, era=, conf=, id=, ref=) is kept as unknown opts.
- Mode-tactics agent: the page leaves plans of other sides alone (kept, counted in the note); no per-mode editing on the page.
  If they want mode sides editable on the page, that's new UI (side picker beyond T/CT), not in this branch.

## Needs a person (lines for NEEDS-A-PERSON.md)
- Tactics: on de_dust2, make a plan from "Split", Play plan, Save, then play a round with bots: they run it (and saying its name calls it).
- Tactics: on de_nuke (no place names), open a plan: stops read "Near A site"/"Unnamed place" and the Callouts link works.

## Results
- Playwright tactics (tactics.spec.ts + tactics-limits.spec.ts, 3 sizes): 60/60 passed.
- PC cargo at 69dce9953 (`tactics`, MCP coverage tests, i18n): 21 passed, 0 failed (RESULT 0). The run of d20485439 hadn't compiled (closure lifetime at format.rs:213); 69dce9953 fixes it.
