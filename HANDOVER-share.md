# Share cards (branch share-120, worktree ~/loner-strike-share)

Branched from test-120 (ac117a607). Commits are local only, none pushed.

## What's in it
- Rust `app/src-tauri/src/share/`: card.rs (25 templates drawn as SVG, rendered with resvg and the bundled fonts in share/fonts), privacy.rs (filter), text.rs (fonts and measuring), native.rs (arboard clipboard, macOS NSSharingServicePicker, Windows DataTransferManager), mod.rs (routes /api/cards*, Discord webhook in <app dir>/share/discord-hook.txt), tests.rs (snapshots in share/snapshots, privacy tests), samples.json.
- MCP (mcp/routes.rs): render/save/copy are Change; os-share and discord/post Ask (outward); discord/hook is UserOnly + LEFT_OUT.
- UI `app/ui/src/share/`: cards.ts (types, routes, post links, capture via html-to-image), ShareDialog.tsx, ShareButton.tsx (ShareButton, SharePageButton), highlights.ts (Replay best round/ace), creations.ts (weapon/creature cards), share.css; locales/en/share.json.
- Entry points: MatchMode history, Community Stats (row + page picture), Replay viewer, Weapon Studio item row, Creature Studio aside, Friends (my squad).
- Tests: `npx playwright test -c tests/share.config.ts` (Chromium large/small + WebKit, all pass). Rust: `cargo test share::` + mcp:: + mcp_route_coverage on the PC (F:\ls-share, rust.cmd; `rust.cmd update` writes snapshots, which then need copying back into the repo from F:\ls-share\repo\app\src-tauri\src\share\snapshots and committing).
- Card lab for visuals: scratchpad cardlab + lab.sh (PC renders every card to F:\ls-share\cards).

## State
- Rust share tests 18/18 pass on the PC; mcp_route_coverage passes; mcp::every_question_shows_what_its_route_acts_on fails on unchanged test-120 too (/api/cmd, /api/roles..., not cards).
- Playwright share spec passes (Chromium 1440/1024, WebKit).
- Security review fixes in 6c17a60de.

## Open
- Skin Studio (skins-120) and bot friends (friends-120) aren't on test-120: add `<ShareButton card={() => card("skin", {...}, {images:{main: canvasIn(el)}})} />` there after merge.
- Career: note sent to agents abaf81fdb69823373 / a99fcee7f6d35df71 (career-more handover has the field names). Verdict accepts guilty/notProven.
- Share sheets compile-checked only (Windows build, aarch64-apple-darwin check); not clicked in a real app window.
