# Integration handover (test-120 / bot brain), updated 2026-12-15 03:50 (c13 built and gated, not installed; c12 installed)

Local only: never push test-120, sec-120 or the brain branches. Release is squash-merged later.
Version shipping as 2.0.0 (do not rename branches/builds yet).

## mirrormods-120 (mode download backup copies agent, 2026-12-20 22:10-23:35): ready to merge, uploads done, nothing installed or pushed
Owner OK'd 2026-12-20 (B4 / D-001 + D-002). Branch **mirrormods-120** off feat14-120 a7f250dc0, code commit **2156dd615**.
- **Mirror:** https://dl.lonerstrike.com/mods/<component id>/<file> + README.txt per folder (catalog credits, original URL, size,
  SHA-256, takedown contact), mods/README.txt, mods/index.json; addon-quakesounds also has the MIT LICENSE.txt. 79 files in 11 folders
  (78 unique downloads; zp508 tarball under both mode-zombie and mode-zp5), 93 keys, 129 MB. Upload-only (If-None-Match '*'), nothing
  existed under mods/ before; every file downloaded back over HTTPS and checked (size + SHA-256, READMEs byte for byte). Not at the
  top level, so r2-sync.sh's cleanup never touches it.
- **Covered:** the 48 pinned downloads from the audit (Parachute, Gun Game, Base Builder wavs, SuperHero 18, SoccerJam 25), the 6
  codeload tarballs without an archive hash (DICE, BaseBuilder-TURBO, PaintBall, war3ft, zp508 x2: their copy has its own SHA-256)
  and the 25 Quake sounds' announcer files (plugins/configs/quake/sounds.json; core setup, also raw.githubusercontent only).
  All originals were up and matched their pins (tarballs: every listed inner file matched); no re-pin.
- **App:** each fetch item gains "mirror" {url, sha256, size} (one inserted line per item). setup/fetch.rs `Backup` (only
  https://dl.lonerstrike.com/mods/ outside tests), download_original, download_backup; components.rs fetch_all -> get_checked: the
  original first (as the era maps), the copy when the download fails or the archive's files don't match; an original host that failed
  once in an install goes straight to the copies (no 37 s retry per file). Archive files are all checked before any is placed. Items
  without "mirror" keep the old path (flat mirror_url first for pinned ones). scripts/mode-resources-check.py downloads the same way.
  CREDITS.md explains the copies; catalog credits unchanged.
- **Tests (PC slot2, -j 2, below normal, guard.ps1; S:\ls-agents\mirrormods):** setup:: 56 passed (new: every_download_has_a_backup_copy,
  backup_copies x6), "catalog" filter 8/8, live_mod_backup_copies (ignored, network) ok. mode-resources-check, i18n-rust --check and
  us-english-check clean (Mac, light).
- **Merge notes:** touches setup/fetch.rs, setup/components.rs, setup/tests.rs, 10 catalog/parts files, quake sounds.json, CREDITS.md,
  scripts/mode-resources-check.py. A changed catalog fetch item needs a new copy staged + uploaded (bench mods-mirror/stage.py, upload.sh).

## Install 4 (integration, 2026-12-19 15:20-): merged into feat14 (--no-ff, all clean): modes-settings 3e4aff0d6, overlay-audit e0f0725b0,
micspam2 bec3e30ba, srvmaps d1073e5ef, rehlds-ls11 1b8ed12f3, wktest 2cedbbea8. **Pin install-r60 84ea26186**, then **install-r60b 48f10f1b9** (+ modes-settings 7d9cdd988: dm_guns.ini, laststand.shop.ini,
war3ft/items.ini as shipped files, their Rules tables; rerun g13a, modetables, mcp::, Rules Playwright on it), r60tests 35fe4e9c3 (overlay key text
in server-sections.spec), then **install-r60c 0713fb3cb** (+ career-growth 82acb233e: season archive/<year>-<season>.json, stats.json, compact
career.json, GET /api/career/:id/archive/:season, export/import/transfer carry them, S-02..S-05; its runs: unit 554, career Playwright 590, soak
7x10 + 3 seasons; week.css conflict - both blocks kept; built off e01d201f2, so rerun the full cargo + career specs on r60c) then **install-r60d 32ce509cb** (+ hardcore a70f28740: Hardcore only, fate.unpaid, fate.dead.why, S-06; conflicts Week.tsx/home.tsx: Career
IA's Needs you list with Hardcore's warnings first (urgent), IA's fund row skipped when Hardcore's broke/billsDue says it, skipLocker left out as
Career IA removed it, HARD_GO kept) (app only;
hardcore to come). App gates f14r14a/b on brain r11b (g13a, selftests, cargo full + MCP; Playwright fake/configs, WebKit touched + career-overlay
+ rotation-server-maps, editor); the ZE/ZP regs (ZP 4.3 speed 189 -> 300), Practice, nights and the voice gate wait for brain r12. Brain r12 trial
merge (merge-tree, ~/regamedll-feat14): ls-120zehuman bc5e3768 + ls-120modecvars c7f35d29 + ls-120bombstall 64b811c8 on r11b 710a4dc6 - clean
(zehuman and bombstall both touch cs_bot.h, cs_bot_ls.cpp: compile check with the final heads). Linux: the app crate on install-r60 in ubuntu:22.04 (release.yml's
packages, rustc 1.100.1) on testbench_ubuntu Docker (--cpus 2): cargo check 0 and cargo test --no-run 0 - overlay-audit's Wayland and
cfg(linux) code compiles and links; ~/int-linux cleaned (run.log kept), the ubuntu image removed.
## Queued for install 4: modes-settings-120 **3e4aff0d6** (47 commits on feat14 4d9f42a79, ~/loner-strike-modeset): ~130 new Rules rows, Rules
tables (ZP classes and items, SuperHero heroes, BR loot), base.cfg leak resets, visibility from the family table, MODE_GAME_CVARS for the brain's
mp_ls_* (needs brain ls-120modecvars c7f35d29 in r12: ZE armor and Last Stand grenade limits do nothing without it). Its tests: modetables 5/5,
saved 6/6, mcp 75/75, scrim 5/5, Rules Playwright 38/38. Take it whole (many commits touch gamemodes.sma's table/MODE_FAMILIES/MODE_REPLACED,
loner_en.txt, en modeSettings.json/rules.json). Behavior change: ZP 4.3's CRLF class file is read for the first time, so the shipped class values
apply - classic zombie speed 189 -> 300: run regzez's ZP 4.3 check and say so in the owner's install notes. Overlaps ze-speed (built on it).
## Queued for install 4: micspam2-120 **bec3e30ba** (rebased onto feat14 d9391bcf3, was 32cce6914; gm_botvoice merged clean, selftests 39/0 and gm_botchat 1484/0 on it): Bots > Mic spammers its own side-nav page + a server tab; gm_micspam off by
default; gm_micspam_bots (how many) split from gm_micspam_rate (how often); per-bot Mic spam in Bot people > Named bots and Career Looks (micspam= on
the people line, gm_people people_micspam / gm_botvoice); zip/rar/7z/folder packs, 200 clips, Add all from Sounds. Plugins gm_botvoice, gm_people,
gamemodes settings rows + base.cfg. Its runs: gm_botvoice selftest 39/0, gm_botchat 1462/0, cargo (persona/night/rosters/custom, botfriends,
tools::people, botvoice::micspam, mcp::) 183/0, tsc 0, Playwright 54 + the bots/server/nav specs; bench Off = 0 plays, a Music bot plays in 45 s.
Merge note: gm_botvoice also changed in install 3 (voice-share, alive-count) - resolve against feat14.
## Also merged for the next pin: ux-d-120 **e5eeb4404** -> 0fcf9ec1a clean (Career UX-d P1/P2/P3 text/P7/P8 + career-uxd.spec; agent: tsc 0,
career*/overlay-round/small-screens 818 + 56 on the final tree); wkclip-120 b8570f227 -> dc6cff04c; secl4test-120 0b9581faa -> 50e045135.
sidecar-fix-120 **8a1188532** -> d5563183e clean (SC-1..5; build ls-voice/-vk, ls-intent/-vk from the pin, not afterbin). i18n-rust.py --check
was red since install-r58d (en/server.json missing friendCaller move + 5 mic spam/soundboard keys; English falls back fine): regenerated a25bd9f6d.
g13a (from the next pin on, coordinator): runs every i18n --check (i18n-check, i18n-rust, i18n-game-to-app, i18n-studio-nodes,
botlang-choices); "I18N FAILED: ..." and exit 3 on any (old step kept as g13a-before-i18n.ps1). On r62: i18n-rust and i18n-game-to-app red -
the second was loner_en.txt's Mic spammers menu text from before micspam2 (GMS_GM_MICSPAM_V 4 choices, _BOTS/_RATE missing; the game
already fell back to gamemodes.sma's labels, the app's modeSettings.json was right): fixed 9b80bec2c. All five clean on feat14.
Still to come for the next pin (coordinator): brain r13 (ls-120stabfix + zehuman-jp only if its ZE checks pass).
## Merged into feat14 after the install-4 pin (not in install-r62): sec-fix-120 **41356a35c** -> 034580842 clean (SEC-H1 Linux server reads
under the fence / no-follow reader, SEC-L1 map copy .lsh/.lsp checks, SEC-L2 downloads redirect guard, SEC-L3 nav pack map names, SEC-L4
/thumb/ + /career-report need the window key bar the MOTD token GET). Needs the next pin's gates + a Linux-host check when testbench_ubuntu is
back from the Windows VM; coordinator: next pin (with sidecar-fix, brain r13, ux-d bug fixes, wkclip). SEC-L4 proof (secl4test-120 0b9581faa on
41356a35c: local-key.spec + 3 tests): serve_with_local_key built from sec-fix (S:\ls-agents\integration\secl4, target-gn), server:: unit 16/0,
Chromium 6/6, WebKit 6/6 - map pictures by <img>/fetch with the key, an ?overlay=1 page in the same context, 403 without, the MOTD token GET
open, POST/short refused. Code read: guard_local is the only caller; overlay = same origin, no data_directory; no UI file loads
/career-report; the phone's guard_lan untouched. Not run for real yet: a real overlay window's pictures, a real MOTD report (bench/person).
## Brain r14 (owner approved, coordinator): ls-120r14 = r13 + the 9 ls-120fun sniper commits, built by a new agent (clean Windows build, sniper
before/after sims, the r13 regression gates). Final review pin's brain = r14 once green; the Linux agent builds a clean cs-r14.so. r13's gates (for
that agent): brainfix's own (crafted nav BR-1, crafted .lsp BR-3, ls_ride stoptest, fuzz c1/z1, dustwood, quick classic) + integration's (gord13
regzez on zz-upd old/new; zp5ab x3 = 6 windows per brain on zm_ice_attack3; Practice sfrun all drills with the fixed bot-count harness; SUGDEAD;
nights person16/personh/personcc; the voice gate; clean build + .text compare; Linux glibc_test).
## FINAL REVIEW PIN contents (coordinator 2026-12-20 ~23:00, owner approved; agents send hashes): r64 cd3944f8c + (a) brain r14 published as
the 2.0 brain release and foundation.rs pinned to it (sniper agent, once r14 green; the review build downloads it like a player's), (b) the 48
mode downloads mirrored on dl.lonerstrike.com + app pointed at the mirror (catalog), (c) one more Tactics round: train T, mirage CT, contra CT
(books), (d) ReHLDS ls12 with a clean firewall name, pinned; reviewfix (version 2.0.0, editor tour step, Career random-bot test, NEEDS-A-PERSON
refresh); deck fix a9f90b099 + botfriends fix (naming agent); Linux checks + voice remake fixes. Slot order (added to F:\ls-buildslots\RULES.txt):
integration, r14 brain, tactics, rest. Still no install on the owner's PC without the coordinator's explicit go.
## r64 Practice (r23p, 22:55): all drills, refusals none, amx_errors [], kills pistols 45 / deagle 36 / awp 29 / scout 32. "15/14" = bot_quota 15,
14 bots (humans never counted): regamedll cs_bot_manager.cpp:1096 caps bots at maxplayers - humans - 1 with bot_auto_vacate; the harness
server is maxplayers 16 + 1 tester = 14 max (Play uses maxplayers 32, app_api.rs:1232). sfprac.py now prints "quota N: B bots + H humans (max M
bots)" (old: sfprac-before-split.py).
## Bench order (testbench_win, one VM at a time): winfix r64 pass -> rehlds12 a1a9b0f8996c86922 (~20 min, C:\wbtest-ls12 only, -nomaster +sv_lan 1,
firewall prompt Name screenshot, cleanup + rule list before/after) -> Linux checks aea86394c2e45eeef switches NERV to Ubuntu (I tell each in turn).
ReHLDS ls12 = ls11 3d97bc4 + CI cfaf17b (rcedit FileDescription "Loner-Strike game server"/"... HLTV server", ProductName Loner-Strike).
## r64 track A cont.: SUGDEAD PASS (8 PASS / 0 FAIL), CRTGATE PASS (old crash reproduced 0xC0000005, fix loads, completion 227 ms). Quiet PC for
timed gates: F:\ls-dev\c13\quietpc.ps1 raises F:\ls-buildslots\WAITING-integration and waits (<= 90 min) until no other agent's hlds under
S:\ls-agents\ runs; r23vg.cmd calls it first and drops the marker on every exit (old: r23vg-before-quiet.cmd). tactics5 a0eca9d78b890e058
(12 lanes, S:\ls-agents\tactics5) and the r14 agent hold off while it is up.
## ReHLDS ls12 (rehlds12 a1a9b0f8996c86922): released 3.15.0.896-ls12 (tag cfaf17b = ls11 3d97bc4 + build.yml rcedit; CI 50747901378 green),
zip 50118f3f..., hlds.exe 287601ac..., swds.dll cbf6379a..., engine_i486.so d22d6b61...; on GitHub + dl.lonerstrike.com. Pin rehlds-ls12-120
3a1726b9f (foundation.rs only: REHLDS -> ls12, new LinuxFoundation 741d8ce250118f3f29745559). Merge after its cargo counts; r14's foundation
commit goes on top. PC: unit 52/0, a2s 1/2/0 pass, bots kept over join/leave. Bench firewall shot after winfix (~01:30). Linux agent told.
## winfix MOTD (r64 bench): blank white "Half-Life" window on the first join = Valve's stock HTML motd.txt sent before gm_pubserver's plugin_cfg
sets motdfile to no_motd.txt (the local player joins first). Fix winfix-120 32f49dc39 (app_api.rs server_start_lines: motdfile before map; test
the_first_join_never_opens_valves_motd) -> merged 70e222beb. Owner's PC (read-only check): same stock motd.txt, so installs 4/5 showed it too.
Live check owed on the final pin's bench pass.
## reviewfix a34156d005b4a237b (reviewfix-120, S:\ls-agents\reviewfix): PL-11 random bot in a Career night = real (bot_add raises bot_quota;
a listed bot leaving mid-live gets a random fill, lsc_keep_teams re-add leaves quota want+1); fix gm_scrim 7451dff11 + ignored test
career::localrun::local_night_bot_drop_real. Its 2 real nights (old/fixed) run on a copy of integration\game only after COOPCOACH in r23a.log
(the person nights share HKCU Half-Life) and not while WAITING-integration is up.
## Voice remake a61c78d7a0edd1576: GPU job since 22:59 (S:\ls-agents\voiceremake, ~4.5 GB VRAM then ls-tts-vk ~3 GB, Whisper CPU 3-6 threads);
gpu-want handshake tested end to end 23:09 (off the card and F:\gpu-lock gone in 75 s); whole chain waits (<= 4 h) while gpu-want exists; GPU done
~06:00-07:00, then pack + QC on CPU; pack hash comes to integration for the final pin.
## Merged for the final pin so far (feat14-120): deck a9f90b099, botfriends b7483fb9c, MOTD 70e222beb, mirrormods dab6c5f15, ReHLDS ls12
7999ade5a (rehlds12 cargo: filtered 81/0/10 ign; full 2576/0/125 ign, S:\ls-agents\rehlds12\cargo.log). r64 bots.config: 1241 passed / 18 failed (= 12 deck + 6 botfriends, both fixed
above) / 87 skipped; botchat 16/0. r14's foundation.rs commit goes on 7999ade5a or later (told).
## r14 CANDIDATE (ac353af8441220f8e): S:\ls-agents\snipe14\brain-e.dll sha256 b9a38cb4bc5ebb91d986cb25142bd71141a9fd6d4b2b9324c7f20fcde8d2b1f0
(certutil checked), ls-120r14 ad2ea6b5 = r13 + 6 sniper commits (3 hurt-zone dropped) + enemy-AWP awareness (bot_ls_awp*, on by default). App
commit snipe-120 181d544be (BRAIN_CVARS + docs/MCP.md + test, mcp:: 92/0). Forwarded to tactics5 as candidate. Coordinator: owner asked for
the awareness too; ships on by default, BUT each switch (awp/_call/_peek/_nades/_lane/_trade) must show its own A/B gain, else off by default or
dropped (and coordinator told). Merge r14 + snipe-120 after that + r13's gates green. A/B sims to ~02:00, then r13's gates.
## winfix r64 bench gate GREEN (2026-12-21 00:30; ~/loner-strike-bench/WINBENCH-2.0-winfix.md "r64 round: install gate"): 1.1.0 Everything ->
r64 -> Update all (17 parts x2), F3 mode groups, new career CXL/crests/roster, night 1 full 12 rounds + result page, auto radar, uninstall Put my
game back 0 missing / 7 CZ navs (1 extra cstrike\demoheader.dmf = engine's, left by Stop-Process). Findings: MOTD (merged 70e222beb); report
title cut at 31 bytes -> fixed here 539b05658 (report_title steps down; test the_report_title_fits_the_games_31_bytes; amxxpc clean on the PC,
F:\ls-dev\tmp\ctitle; cargo runs in the final pin's gate). Bench -> rehlds12 (go sent 00:3x) -> Linux.
## ls12 firewall proof (rehlds12, testbench_win 00:23): prompt reads "Loner-Strike game server", Publisher ReHLDS Dev Team
(~/loner-strike-bench/rehlds12-shots/ls12-fw-prompt.png, seen); release hlds.exe 287601ac + windowless copy, -nomaster +sv_lan 1 port 27222;
cleanup: 2 Cancel rules removed, inbound 278 -> 278, folder + task gone. Bench -> Linux agent (go sent ~00:35); winfix's final-pin pass later.
## Career ways to play vs real nights (coordinator ask, 00:45): (a) Coach + bot caller = local_bench_real only (stops after 1 suggestion +
timeout, ~103 s; r64 PASS), (a') co-op Coach host = local_coop_coach_real (caller "you", full night); (b) play + bot caller (UI/Quick default) =
NO real night; (c) play + you call = local_nights_real full (r64 PASS 2128 s) but the stand-in never calls. Proposed for the final pin: (a) full
night mode, (b) new real night with suggest/overrule, (c) stand-in "lets do <plan>" calls followed. Asked the coordinator for an agent.
COORDINATOR: agent spawned (careerroles-120) for all three; REQUIRED in the final pin's person gates (not green without them). Its nights get a
window from me that never overlaps person16/personh/personcc (shared HKCU Half-Life) or WAITING-integration.
r64 person16 so far: NIGHTS PASS (scrim 1-11, match 0-7), COOP PASS, COACH PASS, BENCH PASS; inferno running.
## Linux checks (aea86394c2e45eeef, 2026-12-21 ~00:50): clean cs-r13.so testbench_ubuntu ~/linuxchk/brain/cs-r13-clean.so 3eaf5ee0...ac6f1, glibc
rc 0 (GLIBC_2.7); vs incremental only the build-info length (same-URL clean rebuild: .text/.data identical). SEC-H1 e2e from the PC all PASS
(rotation save + old lsjail upgrade, remote 12/12, gamelimits real + sandbox_proof 0 FAILS, send-back, owner folders; logs
S:\ls-agents\linuxchk\*.log). Temp SSH key 00:32-00:40 owner re-approved ~23:10 for this run, removed + verified. Merged linuxchk-120
686a41cac -> dc672c3f6. Owed: brainfix's gates on the clean .so, Linux cargo + Linux-only halves, clean cs-r14.so, lsjail dd713677 back.
## r64 WebKit (PW webkit 00:46): play-wk 420/3 fail/12 skip, botchat-wk 7/1, others 0 failed (czpass 5, left-out 2, overlay 8, hostux 218/30
skip, uxc 33, stab-fix 71/1 skip, bot-unsaved 13, creator-tools 10, r4b15 11, global-look 15). Reds (rerun x3 alone, F:\ls-dev\c13\wkre64.cmd,
r23-wkre.log): (1) botchat "Lines in" stays en: REAL (dirty for a render after Save -> switch asks) -> fixed f1b4797a6 (after() resets from the
answer's status); rerun 3/3 pass = timing. (2) career-ia F-27 crest "access control" (blob URL in reruns, 3/3): writes are atomic + re-sent;
WebKit crest sync + pageerror cause -> careernames a7156be2c9b50824d. VERDICT not an app bug: WebKit writes all 16 crests
without a reload (valid 512 PNGs, no errors); WebKit raises "access control" pageerrors for CAUGHT fetches answered during a reload (9/10
probe). Test-only crestsync-120 23afc4df0 (F-27 waits for 1+others /crest posts) -> merged 1043343ca; WebKit 12/0 x3, Chromium 24/0. (3) play-hub x2 "Importing a module script failed" (2/2, rerun 1/6):
test-only (embedded assets; lazyPage reload-once) -> test waits networkidle before reload 1f1ebdedc; verify x10 on the final pin.
## NIGHT-lock (2026-12-21 01:00, in RULES.txt): every real night takes atomic mkdir F:\ls-buildslots\NIGHT-lock (owner.txt), removed after the
night + HKCU restore. After COOPCOACH: reviewfix a34156d005b4a237b (2 PL-11 nights) first, then careerroles a21fca542ae40a616 (3 nights).
The FINAL PIN's person16/personh/personcc must take NIGHT-lock too (wrap them). r64 person16: NIGHTS/COOP/COACH/BENCH/INFERNO all 0.
## careerroles a21fca542ae40a616 (careerroles-120, local 571a2f728 so far): REAL bug fixed there - gm_botchat heard_line returned before
gm_tactics when "Typed chat" or "Bots answer your chat" was Off, so plan calls/suggestions/overrules did nothing for those players; (c) proves it
with gm_botchat_humans 0. Runner S:\ls-agents\careerroles\night.ps1 (after COOPCOACH + reviewfix's NIGHTEND, NIGHT-lock). r64 personh PASS.
## Brain plan change (coordinator ~01:15, owner approved smarter bot callers): a callers agent builds ls-120r15 on r14 + app branch callers-120
(Career caller experience, calling-read display). FINAL brain = r15 if it passes, else r14. The sniper agent publishes ONCE from the final brain
(holds the release + foundation.rs pin until then). Tactics proofs must land on the final brain. Final pin later. (Sniper + tactics5 told.)
## Linux checks cont. (~01:30): Linux cargo compile rc 0 (test profile, debuginfo off: full debuginfo OOMs the 7.7 GB VM); Linux-only halves 2/2
(an_old_fence... + server_files_are_never_read_through_a_link_out), remote:: + gamelimits:: 43/0; whole suite 2609/5/127 ign -> 5 test/check-only
Linux issues fixed in linuxchk-120 69ac477eb (remote read_all grouping, hostile tar name written raw, mode-resources-check vendor case, crash
test started=now, sys test binary replaced by own run) -> merged here; 5/0 on Linux. brainfix gates on clean cs-r13.so 3eaf5ee0: c1/st/q1/
n1/n2/p2/z1/d1 all END ALIVE, 0 crash lines. Next: Linux .deb (release thin LTO) + app checks incl. ls12 hosting.
## r64 COOPCOACH 01:34: local_coop_coach_real PASS (de_inferno, overtime, 10-13, 2498 s; host watched, friend in the clan's lines, live at
start). All r64 person nights green. Night agents (reviewfix, then careerroles) may start under NIGHT-lock. Track A now waits for track B (editor).
## r64 track B end 01:53 (GENREF 0). VOICE GATE NOT RUN YET: first start 01:53 passed quietpc by mistake (Get-Process can't read other sessions'
paths; 25 hlds ran: tactics5 12, callers15 11, snipe14 2) -> stopped my own tree by PID 01:54, lock released, gpu-want deleted, log kept
r23-vg-aborted1.log ("VG 0" in r23a.log is the guard's code after the kill, NOT a pass). quietpc now uses CIM ExecutablePath (unreadable = busy);
r23vg exits NOTQUIET (10) instead of running if not quiet in 90 min. Rerun task r23vg2 started ~02:00 with WAITING-integration up. Editor sweep
(r23ed.cmd, per-pin outputs) after the voice gate.
## r15 CANDIDATE (callers a226b5c39328e398e): ls-120r15 e97fa40a, S:\ls-agents\callers15\brain-d.dll sha256 e26a9679...0bd6 (clean fresh-clone
MSBuild); app callers-120 3207ddd6d (off feat14 02894a005; career:: 443/0, Playwright career 196/0, gm_people amxxpc clean). Not final: r13/r14
regression proofs owed. Its runners hold on WAITING-integration (servers stopped for the r64 voice gate).
## r14 A/B (interim ~02:10): awareness works on its own measures (dry peeks 4.28 -> 0.68/rnd, blind long shots ~halved, fps = r13c); trade shows
nothing yet (-> default 0 if round 2 agrees). REGRESSION SUSPECT in the sniper commits (awareness off): still visible AWP targets hit 61->40%
(500-1000 u), 51->30% (1000-1500 u), kills/holder-round 0.76 -> 0.57 (~1.7 SE); shot choice not aim. Bisect queued (edge / offangle / "shot now"
gap exception in 31e42aba/b0121426). r14 not final until settled; r15 (callers) told to rebase onto r14's final.
## r14 fix candidate brain-h: ls-120r14 f128fe74, sha256 3b6de915...a431. Root cause: hold-fire settle timer counted time held at a wall/edge,
so shots fired with the view still turning/knocked (still visible 500-1500 u: r13 80% n=30 vs r14 54% n=134; bullet stray median 10 vs 5.5 u).
h: timer restarts while blocked/edge; flinch settles (bot_ls_snipe_flinch on); bot_ls_snipe_gap switch (on); trade default 0; ls_snipe holdtest.
A/B r13c / g-off / h-off / h-no-flinch queued, then ablation round 2, gates, Practice. snipe-120 BRAIN_CVARS must gain flinch/gap/trade defaults.
## r64 VOICE GATE GREEN (r23vg2: QUIET 02:41 after 46 min, lock TOOK, VGEND 03:17; HELPERS OK x5; vg-<cfg>23.log): Mg questions 8 heard/7 asked/7
replied (r63d 8/4/4), Bog + Rnog chat medians 997/868 ms (r63d 1024/886), Lang out loud 1850 ms n=1 (r63d 8583: the watch item better), Cpu
8/7/7 typed 7 (r63d 8/6/6), server fps median 250 everywhere. NOTE my 01:54 abort stopped the owner's tester and the rerun saved it as "not
running" -> left off; restored 04:35 (testerctl start, tester hlds back). Editor sweep r23ed started 04:36 (outputs pwed13r23s/r23w).
r14 brain-h A/B: hit rate restored (500-1000 46%, 1000-1500 39% vs r13c 41/39; old g 16% at 1000-1500), kills/holder-round 0.73 vs 0.77;
flinch never triggers -> default 0; ablation round 2 to ~05:45, then final defaults, clean build, gates, Practice.
## r14 FINAL CANDIDATE ls-120r14 c380be7f, brain-i sha256 0d484a8717e2...191e4d (clean). Per-switch A/B pooled (dust2/inferno/aztec, 27-31
rounds/arm): call ON (dry peeks 0.63 vs 1.67); peek OFF (no gain, AWP deaths 2.74 vs 2.03 worse on all maps, kills 9.52 vs 7.77); lane OFF; trade OFF;
nades 1 but inert without peek; flinch OFF; edge/offangle/gap on. App snipe-120 c52673be6 (all switches + defaults; mcp:: rerun in flight).
Gates + Practice + final-vs-r13c pair running (ETA 06:45 / 07:10). Coordinator told: owner's peek/lane/trade asks are off in 2.0 (no gain).
## r64 EDITOR SWEEP (outputs S:\ls-agents\integration\ed13\pw-sweepr23s.out / pw-webkitr23w.out, pwr23s.log / pwr23w.log): Chromium 643/0/25 skip
(r63d's 19 gone); WebKit 65/3/1: NEW classes-studio:432 (rg-view stays "playing"), classes-studio:477 (status stays "Press play"),
editor-insights:253 (access-control pageerror on editor/state?wait long poll). r63d's 4 WebKit reds fixed. Asked the coordinator for an agent
(real-bug check first). r64 ALL steps done; report sent.
## tactics5 interim (~06:00): branch tactics5-120 12ae42735 + 3063624ef (net: de_train.lsp only). train T candidate passes on r13c (gun book =
5 "Demo:" plays; plain vs book 64.4 vs 65.8 over 478/479 r). mirage CT + contra CT keep the fallback: a null CT plan is already 15.7/10.9 worse
than plain -> cost is the brain's CT plan mode, not the books (suggested brain look; coordinator told). Final-brain proof (480 r/arm, ~75 min)
on r14-i once its gates are green, rerun if r15 becomes final. Merge only after the proof on the final brain.
## callers (06:10): r15 rebased on r14 c380be7f. CT plan-mode root causes found: Rotate judged sites by bomb zone only (CT spots outside the zone
-> everyone rotated on fakes; now nearest site); plan bots never paired for trades (new bot_ls_plan_pairs); new switches bot_ls_plan_rotate/_fallback/
_cthold/_ctposts/_trade. 14-lane mirage/contra ablation (tactics5 protocol) to ~07:45 (asked <= 10 lanes until r14-i gates end), then defaults,
clean build, r13/r14 gates + chemistry recheck ~09:30. Caller A/B: sharp callers T win 61.0 vs 56.2 (480 r). Chemistry v1 made high-chem LOSE
~8 pts -> softened, recheck. Old r15 hashes void.
## r14 FINAL CANDIDATE NOW brain-k: ls-120r14 4af2a135 (clean), sha256 824d2bd893a2e72e063018d9d2c790042089dcfa0b0818d25a9f15d77cdc3a84; supersedes
brain-i (its gate results void). Security: CNavArea::Load rejects area IDs > 1,000,000 as corrupt .nav (covers m_nextID wrap + ID-sized tables;
the flagged s_areaIdx table is only in the awp2 redesign branch ls-120r14-awp2 b1d9ba4a / brain-l e85c1997, which also got a table guard).
Gates on k rerunning (+ crafted IDs 0xFFFFFFFF / 0x10000000 / 900000), ETA 06:40; Practice + pair ~07:30. Callers told to grep r15 for ID tables;
Linux agent rebuilds cs.so on 4af2a135; tactics5 restages on k.
## awp2 (coordinator): the redesign of peek/lane/trade (nades via peek), owner-approved in principle; each must prove its own per-switch A/B gain
to go in on top of r14 final (r15 rebases); else stays off. Before ANY awp2 merge: its s_areaIdx table carries the size_t guard (not only the central
Load check) + crafted-nav test (0xFFFFFFFF / 0x10000000 / 900000 / huge sparse top / >10,000 areas) + r13 gates. Sniper agent told.
## r14 FINAL CANDIDATE NOW brain-n: ls-120r14 761833f3, sha256 2867c0ba1c8824c366f0812bfa2f4158dd7c21da2f384b580aff4661a5a9e70d (supersedes k).
zp5ab on k found a real r14 regression: stuckspots 2/1/1 vs r13c 0/0/0 (ice_attack3 1720-1750 110): LsAwpDied lacked the zombie-mode guard (a
human's AWP kill taught zombies AWP spots -> jiggle-peek -> stuck). Fix: one Mode() check (LsFight, not solo/ZP/ZE) on every awareness entry.
k partial: dustwood zombies won both, glacial r14 humans out 2/2 (12), errors/dumps 0. Gates on n: ETA 07:05, Practice 07:25, zp5 x6 + pair 08:10.
awp2 rebased on n: 4103d7f8 / brain-o 37f1d5a9 (crafted navs + A/B after). tactics5 restages on n.
## webkit3-120 c087c6f62 merged -> 2649778f1: REAL bug - Test range playback capped 50 ms/frame (slow motion below 20 fps; Class/Weapon Studio
range; WebKitGTK without GPU) -> real time, stalls > 0.25 s cut (5e480cf53); editor-insights:253 test-only (build() waits for quiet; editor-sync
covers a cut long poll). webkit3 now on studio-3d small x3 (Chromium, fail without the branch too) + ContentBrowser.tsx:784 missing .catch.
COVERAGE GAP: ~115 of 249 spec files are in NO gate list (only the default playwright.config / tools-dev runs them): studio-*, weapons-*,
range-*, skin-*, most editor-*, tactics*, community-*, callouts, radio, send-modes, local-key, qa4-*, ... Proposed to the coordinator: the final
pin adds the full default config (large+small) + LS_WEBKIT_ALL=1 WebKit, with an agent to triage reds.
## FULL-SUITE BASELINE (coordinator: required gates for the final pin, 0 unexplained failures): F:\ls-dev\wt-120lf synced to feat14 2649778f1
(38 files, blobchk 0 differ, TREE-AT). F:\ls-dev\c13\fullbase.cmd (task fullbase via F:\ls-dev\mk20.ps1 = 20 h limit, guard): slot1/2 ->
cargo test --no-fail-fast into target-gn (tn-base.log), release slot, then S:\ls-agents\integration\ed13\pwfull.ps1 -Runs "full wkall" -Tag base
(copy of pwed13: default config, every spec large+small -> pw-fullbase.out / out-fullbase; then LS_WEBKIT_ALL=1 every spec webkit ->
pw-wkallbase.out / out-wkallbase; log pwbase.log). First start 06:47 stopped by me (mk.ps1's 6 h limit too short), restarted 06:5x.
Lists by area go to the coordinator after each pass (it spawns a triage agent).
SHARDED (coordinator): after the cargo step, pwfull.ps1 now starts guarded 20 h tasks sh-<kind><i>of<n><Tag> (cmd files in
ed13\sh\) running ed13\pwshard.ps1: Chromium full 3 shards (K 1-3) + WebKit all 2 shards (K 11-12) side by side, each with its own tools-dev
(port 8510+K), Vite (5510+K, own cache/config), game copy (robocopy hl13 -> ed13\sh\<name>\hl), app dir and outputs (ed13\pw-<name>.out/.log,
sh\<name>\out). The FINAL PIN runs the same way from the start. First failing list goes out as soon as any shard ends. FYI: a Windows Firewall notification dialog process
(rundll32 FirewallControlPanel, PID 16912) has been open on the PC since 2026-12-19 06:55 - not from tonight.
## careerroles-120 0566f74cb MERGED -> 9ab799dd8. All three ways-to-play nights PASS on the PC (r13c, NIGHT-lock, guard, HKCU unchanged):
(a) local_bench_night_real (= local_bench_real + LS_BENCH_FULL=1): Coach on Spectator, bot caller, scrim 12 rounds, 6 suggestions + 2 overrules
(typed/voice/overlay), calls 6/5/2, half-time notes, teamcheck; (b) local_botcaller_real: anchor + bot caller, 7 spot calls, 22 picks, 4
suggestions/answers, 1 overrule; (c) local_nights_real: every "lets do" (typed, voice, with Typed chat / Bots answer your chat Off, overlay Call
it) -> "Running <plan>." and picked. Real bugs fixed: gm_botchat heard_line skipped gm_tactics when chat options Off (tactics_offer); caller lines
lost at round start (ls_botsay.inc: put off + verified retry, gm_tactics + gm_scrim); gm_extras "ask host" on dedicated (test-only localinfo).
FINAL PIN person gates add: cargo test local_nights_real / local_botcaller_real / local_bench_night_real -- --ignored --nocapture (README),
each under NIGHT-lock, on the final brain + the pin's plugins. REQUIRED.
## r14 next final candidate ls-120r14 8d9e9473 (security MEDIUM): nav_file.cpp prunes links/approaches/encounters resolving to nothing,
links to ID 0 or missing areas = corrupt, null checks in the other nav-load loops. Found: a nav with one area ID 900000 crashed brain-n (null
links; stock loader, likely r13 too - r13c run queued). brain-n gates: fuzz/ride/lsp/crafted navs alive 0 dumps; dustwood r14 no round end in
window (more stuck) + zp5ab 1/0/1 vs 0/0/0 -> longer same-session A/B required before "noise"; holdtest 0/6 in 3 of 6 runs -> cause owed.
Build waited for a slot 07:13 (callers15 held 2 slots for sims) -> asked callers15 to free one. Full-suite shards (5) running since 07:03.
## callers15 freed slot3 (keeps slot1 only). r15 candidate pre-rebase: 92053525 / brain-fin2 a3fae8b5; app callers-120 dce21260c (mcp:: 92/0, 8 new
switches, bot_ls_plan_rotate default 0 - ask why in its final report). Rebases onto r14 8d9e9473 when built.
## r14 FINAL CANDIDATE NOW brain-r: ls-120r14 c1cbb411, sha256 15bc1ec06bf118edd4131a34f5f1716071dda855d8e6cab4968d68de4edb3cba (supersedes n; q
never built). = n + nav-load MEDIUM fix (8adeb8a2 + 8d9e9473: prune unresolved links/approaches/encounters, ID 0 / missing = corrupt; other
GetNavAreaByID users null-checked) + holdtest harness fix (c1cbb411: crouched sniper teleported mid-air, AWP air spread 0.85 -> stood on the floor;
timing 18/18). Gates on r: ETA 08:10, Practice 08:30, pair 09:00, ZE dustwood long A/B 09:10; r13c on the crafted navs (pre-existing?). Forwarded
to callers15 (rebase r15) and tactics5 (restage); sniper tells Linux.
## r15 rebased on brain-r: ls-120r15 93767235, S:\ls-agents\callers15\brain-fin3.dll sha256 f7698246e562a93742a8a4bd98792e3769b0ed0fbe1b749add550460aad4d11c.
Gates (r14's set, A = brain-r, B = fin3) from 07:25, ETA ~08:50; callers cut to 10 lanes + 1 gate server on slot1 for brain-r's perf gates;
Practice on fin3 after. tactics5's r15b screen on fin3 from 08:15 (8 lanes).
## webkit3-120 82fca89cc MERGED -> 8256911ec: e26d594ef test-only (studio-3d small: Weapon Studio folds its list behind a sheet button at <=1180 px;
Chromium 24/24 x3, WebKit 4/4); 82fca89cc APP fix (ContentBrowser sprite/sound details failures handled: "No preview: the app couldn't read this
sprite."; new editor-content test, 6/6 Chromium, 4/4 WebKit; adds an editor.json key -> i18n checks in the final pin). FOR TRIAGE LIST: editor-content
:41 (drag a model onto the map) and :83 (sprite details > 5 s, badge stuck "Checking...") fail in WebKit on old code too, in no gate.
## brain-r core gates GREEN (~08:15): fuzz classic+ZE, lsp, ride 5/5, crafted navs (big/NaN/0xFFFFFFFF/0x10000000/900000/sparse/link-0/link-missing)
alive 0 dumps 0 errors; r13c CRASHES (0xC0000409) on ID-900000 + link-missing navs = pre-existing, fixed in r14. holdtest 36/36. Same-session ZE/
zombie: glacial 2/2 escapes both; dustwood 360 s no round end both, stuck 26 vs 31; zombie stuck 0 vs 3; zp5 r13c 0/1/13 vs r14 1/1/0; frame times
in line. Pending: 3 more zp5 pairs, dustwood 600 s x2, Practice, r13c-vs-r pair (to ~09:20). tactics5 GO given for train T on brain-r.
## FULL-SUITE triage agent spawned by the coordinator (branch fullsuite-120, S:\ls-agents\fullsuite, own ports) with the interim list (A config
skips: deck/site-*/walk-flows/local-key; B studio-3d fixed; C ~25 specs + editor-content :41/:83 WebKit). Updated lists go to the COORDINATOR
(it forwards); the agent may send hashes directly.
## FULL-SUITE FIX (08:21): pwfull.ps1 gave both WebKit shards K 10 ("10 + $i" in a PS array literal) -> one tools-dev/Vite/game copy shared,
2nd shard's servers failed to bind (found by triage agent ac2091000f3013ba7). Fixed "(10 + $i)", both WebKit shards stopped by PID, outputs kept as
pw-wkall{1,2}of2base-sharedK10.*, relaunched 08:21 on 8521/5521 + 8522/5522 (binary 692E6F3FA623 = 2649778f1's test build). Interim WebKit-only
reds VOID. Chromium shards (K 1-3) fine.
## FULL-SUITE harness fixes 2+3 (triage agent): stray specs in wt-120lf (not in git) moved to F:\ls-dev\c13\stray-tests\ (audit4/audit4.spec+config,
c10-shots.spec, zz-tactics-real.spec: 22 baseline reds VOID); zz-*wk configs stay (track B, config only). editor-checks-webkit launches WebKit under
large/small -> pwshard now uses F:\ls-dev\pw-all (junctions: F:\ls-career\pw chromium/headless/ffmpeg/winldd + F:\ls-dev\pw-wk webkit-2388).
FINAL PIN: before its run, check wt-120lf has no untracked spec files (git ls-files vs dir).
## r15 FINAL SET (callers): ls-120r15 93767235 (9 commits on r14 c1cbb411), fin3 sha256 f7698246...d11c; app callers-120 dce21260c (career:: 443/0,
Career PW 196/0, mcp:: 92/0, 8 new switches). Switches: caller_read ON (poor calls T 15.4->5.6%, CT 15.6->8.1%; T win +2.8 noise), chem ON (+8-11 T
win), plan_rotate default 0 (off better: mirage 51.7 vs 39.2, contra 37.5 vs 33.6), plan_pairs 0, fallback/cthold/ctposts/trade = r14. Gates fine
(0 dumps/errors). OPEN before r15 final: dustwood frame-time pair 144/2 vs 372/7 (which side?), Practice weapon kills fin3 < r13c (28/29/24/25 vs
45/36/29/32) -> brain-r vs fin3 back to back. CT plan mode on mirage/contra NOT closed (coordinator's call: trace A/B or fallback as follow-up).
callers-120 merges only once the final brain is decided.
## r15 follow-up: frame times A=brain-r / B=fin3: dustwood 372/7 (r14 single hitch) vs 144/2, others in line -> no r15 regression. Practice brain-r vs fin3
back to back running (~50 min). Coordinator asked chem retuned to ~2-4 pts at full chem (+8-skill zero-chem recruit must beat an average long-time
teammate) -> new r15 hash coming with its own A/B; final brain decided on that build.
## brain-r results (~09:00): Practice p14r2 all drills ok, kills awp 32 / scout 23 / deagle 30 / pistols 19 (r23p r13c 29/32/36/45; PC much busier
now -> r13c vs r ON THE SAME COPY back to back required). Final pair r13c vs r (dust2+aztec): AWP kills/holder-rnd 0.73 vs 0.72, blind long 6% vs
19%, long hit 33 vs 25%, still visible 500-1000 u 43% vs 70% (n 44/30) -> awp_india A/B queued. Dustwood 600 s pair 1: r13c humans 2/2 vs r14
zombies x2 then humans; zp5 6 pairs kills r13c 60 vs r14 30 (round ends similar, stuck similar) -> 6 more alternating pairs; asked for an explanation
if it holds. PC load 09:0x: CPU 77%, commit 58/73 GB (voiceremake 14.2 GB, my shards 4.8 GB). r14 final not settled; ETA ~10:30.
## 09:18 SHARDS SUSPENDED (coordinator: brain correctness first): F:\ls-dev\c13\shpause.ps1 -Do suspend|resume|list (NtSuspendProcess on the
pwshard children: Playwright, browsers, node/Vite, tools-dev; 59 of 68). Asked voiceremake to pause design.py (~5.6 cores) and the sniper agent to run
its deciding same-session A/Bs now (awp_india still-target, zp5 x6, dustwood 600 s pair 2, Practice r13c vs r on one copy). RESUME the shards when
it reports done (expect a few timeout reds on the tests in flight at the pause: rerun those). The 500-1000 u still-target gap must be explained
before r14 is final (coordinator).
## voiceremake (09:2x): design.py + chain pinned to 2 cores (affinity 0xC000) for the brain A/Bs, GPU continues; restore when integration says.
Pack 2e not built: 139/160 kid/old voices have passing references; gated pack + upload + hash ETA ~15:00-16:00 (cap may slow it a little).
## tactics5 report: tactics5-120 6b65d035b (off feat14 72d9969cc; de_train.lsp -31 "book t gun" lines + de_train T PROVEN in era.rs + playbook.rs).
train T PROVEN on brain-r (sha checked per arm): book 63.1% vs plain 61.0% T win (477/477 r; SE 3.1; bar <= 5 worse). mirage/contra CT keep the
fallback. Merge HELD until the final brain is decided (r14-r: merge as is; r15: rerun ~70 min first). Cargo tactics:: / career::playbook in the merged
gate. fin3 mirage/contra screen running.
## fullsuite-120 interim (triage ac2091000f3013ba7; 19 local commits eb80a5eef..8578543b7 on 612f52a0b, NOT final): real fixes - spray font scan
1 GB/24.5 s -> name tables 0.3 s (425145f53), FontPicker 9.7 s freeze -> 0.2-0.4 s (fac5d06a1), terrain dabs follow the clock (be5f7d032), .tl-check
contrast 2.30 -> 3.17 (3e43ccf77), navfix text (eb80a5eef), radar "Writes North up" keys (e992601c4); 14 test-only. Open: 595 idle spinner
animations (WebKit editor 14 fps idle), studio-cap-edit x3 + studio-final-perf (Chromium), default-config skips + fixtures.config, new shard reds.
Merge on its FINAL hash only.
## r15 Practice A/B (callers, same load, brain-r 09:13-09:37 then fin3 09:37-10:02): drills identical, 0 AMXX errors; weapon-mode kills r vs fin3
pistols 24/20, deagle 22/26, AWP 48/29, scout 12/29 (total 106/104), swings follow each run's bot-quota ramp -> noise, not an r15 drop
(S:\ls-agents\callers15\prac\run\p15r.out, p15fin3b.out). NOTE: Practice weapon kills vary ~2x run to run -> not usable as a brain bar alone.
Chem retune candidate fin4: r15 de51afe2, sha256 41a6ca84b4d8faf3bb4dd6c626fd6e59280074ef2e5f067cd10b03237f70168a, A/B results ~10:40.
## brain-r deciding A/Bs (quiet PC, same session, alternating): awp_india still-target 500-1000 u r13c 39% (n28) vs r14 42% (n31), 1000-1500 34 vs 40%,
all-shot 30.4 vs 30.5%, blind 16 vs 5%, AWP kills/rnd 9.46 both -> the dust2/aztec 43 vs 70% gap = bucket shift (r13 fires edge shots blind; r14 holds
them -> marginal visible shots) + small n; pooled 500-1000 all-shot 42 vs 42%. zp5 12 pairs: kills 96 vs 81, round ends 36 vs 31, stuck 22 vs 11,
per-pair 5/6/1 -> noise (ZP paths match r13). Remaining: Practice r13c->r (10:45), dustwood pairs 3-4 (10:36). Shards still suspended.
## r15 CANDIDATE fin4 (supersedes fin3): ls-120r15 de51afe2 on r14 c1cbb411, S:\ls-agents\callers15\brain-fin4.dll sha256
41a6ca84b4d8faf3bb4dd6c626fd6e59280074ef2e5f067cd10b03237f70168a. Chem scaled ~0.3: T full/CT none vs swap 61.2 vs 59.1% (480 r/arm, 4 maps);
recruit test (+8 skill, chem 0 vs mates at 100) recruit's team still ahead (dust2 54.6 vs 53.3, inferno 63.3 vs 59.7). Gates on fin4 (A = brain-r)
10:57 -> ~12:20. CT plan mode: contra null follows trade partners less (LsPlanNoTail at assignment stopped every follow) -> fix on SEPARATE branch
ls-120r15ct f1107768 (brain-ct1 af43ed63...), A/B ~12:20; fin4 is r15 unless ct1 proves out before the pin.
## tactics5 fin3 screen (239/240 r per arm, T win plain vs book): mirage CT t5md 55.2 vs 58.8 (book 3.5 worse, inside the bar, one wave = screen only);
contra CT t5ca 50.6 vs 70.3 (book 19.7 worse: bomb down 73-81% vs 47-56%). Branch 6b65d035b unchanged (only train T proven). On the final brain:
train T rerun + mirage CT proof on t5md (480 r/side) + contra CT if ct1 changes it. Nothing of tactics5 running now.
## fullsuite-120 candidate b9814dc8f (32 commits on 612f52a0b; verification run going, FINAL hash to follow). New real fixes: e864d9379 595 idle
Content Browser spinners (WebKit idle editor 14 -> 61 fps), 7c22acd3d empty Studio canvas press takes the keys (Ctrl+A/Z/V), 15a8f7f3e node list
cursor follows real mouse only (WebKit Enter opened a folder), d27e219fd Creature Studio Try-it box 2 px overflow at 1024. Default config ignores
deck/site-*/walk-*/local-key + 4 fixture specs -> tests/fixtures.config.ts (LS_DEV_BIN = the shard's ls_dev.exe). pwshard.ps1 now runs fixtures.config
after shard 1 of each kind (old: pwshard-before-fixtures.ps1). WebKit on Windows reports a Mac UA and no media requests (specs say so).
## brain-r DECIDING RUNS DONE (~10:55): Practice same copy r13c vs r14 pistols 33/43, deagle 34/30, AWP 10/27, scout 30/32, drills match, 0 amx errors.
ZE dustwood 4 pairs x 600 s: escapes r13c 4/6 vs r14 3/9 (Fisher p ~0.3), stuck 200 vs 183; glacial both 2/2. Only ZE difference: sniper hold-fire
order for human scout/AWP holders. Offer: 1-line LsSnipeHoldFire uses r13's order in ZE (rebuild + ZE gates/fuzz ~1 h); recommended to the coordinator,
its call. Linux clean cs.so for brain-r addd152c... Shards RESUMED (shpause -Do resume). Voice remake at 6 cores until r15 gates end (~12:20).
awp2 A/B on brain-s running (off the final).
## COORDINATOR: take the ZE-only hold-fire change (mode check; classic + other modes keep r14's order). Prove ZE = r13 (ZE gates + ZE fuzz + dustwood
pairs if time), classic unchanged (holdtest 6/6), clean build -> new r14 final. r15 rebases: clean build + ZE gates/fuzz on its own final build
only (its other gates on brain-r stand). Sniper + callers told.
## Full-suite Chromium shards 2+3 ended 11:11 (59/60 failed; ~35 own-config/stray each, rest on the triage list). New reds -> triage verdicts (no app
bugs): career-ia F-27 small = load timing (16 crests drawn one by one; poll 5 s -> 30 s, 61020abc3); editor-coverage-commands Quad small = my 09:18
suspend (in flight, timed out in setup; 17 "did not run" = its serial followers; rerun queued); studio-overflow :59/:93 small = stale test (Weapon
Studio list behind .ws-switch <= 1180 px; open at 1440 then sweep). Final fullsuite hash after its runs.
## Linux checks (~11:30): .deb from 69ac477eb (feat14 855b3854f + its 2 commits) on Ubuntu 22.04 X11 PASS: Update all (CS 25 + CZ), mode groups, New
career (crests, CXL, WCG, Cup), Game Mode Studio Make it mine, auto radar, borderless. ls12 hosting: engine d22d6b61, -nomaster +sv_lan 1, a2stest ALL
PASS (9 bots), real client join, bots leave/return, 0 Steam kicks, watchdog knock 18/18, Metamod-P GLIBC_2.4 OK. FOUND (real, Linux GNOME/X11): overlay
on F9 doesn't take focus when shown again (tao drops set_focus before show) -> first fix f830ed5bb NOT to merge; second approach (_NET_ACTIVE_WINDOW)
testing. Bench: ~/.profile cargo line guarded (GNOME never started before), QXL crashed Xorg twice. Linux r14 builds follow the r14 agent
(latest ec453f2d -> 1c96a7e0...).
## Full-suite CHROMIUM PASS COMPLETE (11:22): shard1 1210/35/33 skip, shard2 1242/58/42 skip/17 dnr, shard3 1023/59/67 skip; all reds classified
(stray / own-config / triage list); new from shard 1: extras.spec :171 (own extras.config, in no gate) -> triage. WebKit shards (rerun from 08:21) running.
## triage update: extras :171 = suspend artifact (screenshot timeout while suspended; 42/42 x2 at large/small/WebKit; stays under the default config).
editor-content :41/:83 WebKit: Playwright WebKit (Windows) drops the app's own drag MIME types -> the view also accepts drags known to come from the page
(422aba114; editor-content + editor-kits 48/48 x2). studio-overflow fafcb25f4 (4/4). studio-cap-perf 400 WebKit timed out once under load -> rerun.
## CT plan-mode VERDICT (callers): contra plain 51.3/30.0 (identical arms!), null fin4 45.0, null ct1 49.6/45.0, book t5cd 33.6 (plants 78% vs 58-68%);
mirage plain 55.5/43.3, null fin4 42.0, null ct1 39.2/40.0, book t5md 36.7. Null CT plan within plain's spread -> no plan-mode brain bug left;
ct1 no gain -> NOT included (ls-120r15ct side branch); mirage/contra CT stay on the fallback (book content). Method flag: identical arms differ up to
21 pts at 120 r -> pool 4+ lanes, report per-lane, investigate outliers (tactics5 told). r15 = fin4 rebased onto r14's ZE head.
## LANE NOISE explained (tactics5, 72 arms): no harness cause; rounds streak within 15-round halves (after 3 T wins next T 71.5%, after 0 45.5%) ->
120-round arm SD ~6.6 not 4.5; binomial SEs understate ~1.5x. RULE for every win-rate A/B: pool 4+ lanes, report per lane, SE over halves
(S:\ls-agents\tactics5\clusterab.py t|ct plainDirs bookDirs). train T still passes (book +2.1, SE 4.7). r14 switch decisions stand (own measures /
AWP deaths). r15 bot_ls_plan_rotate default flip (mirage 51.7 vs 39.2, contra 37.5 vs 33.6 at 120 r) is weak under half SEs -> proposed recheck.
## COORDINATOR: callers reruns bot_ls_plan_rotate on/off (4+ lanes/arm, clusterab.py half SEs) in parallel with r14 ZE gating; off clearly better -> 0,
noise -> r14's behavior. Same rule for any other r15 default resting on win rates. Callers told.
## tactics5 CT book round (coordinator ask) on brain-r from ~12:00 (12 then 8 lanes; reruns on the final brain): contra book lets T plant A 43-45% vs
32-34% plain (A holds forward at te6/alow); new variant = holds on their site + crossfire within 450, mid stays, no posts, eco stack out. Waves:
mirage (plain/site holds/MD x4), contra (plain/site holds x4), done ~14:30; pooled 4 lanes, half SEs; PROVEN commit only if a side passes ON THE FINAL
BRAIN (final != brain-r: r14 ZE head + r15).
## Linux overlay focus FIX merged: linuxchk-120 ebd2e576b (replaces f830ed5bb) -> 4c29074a9. overlay.rs focus_now_linux: present on the app thread,
then pager-style _NET_ACTIVE_WINDOW via x11-dl once mapped; Linux-only deps gtk/gdkx11 0.18, x11-dl 2.21 (already in the tree via tauri/tao);
non-Linux stub. Proof (deb, LTO off): GNOME X11 3/3 F9 focused + Esc returns; GNOME Wayland (XWayland) 3/3. Linux r14 ec453f2d .so 1c96a7e0...
smoke + 4 crafted navs alive. Linux agent done with NERV; Ubuntu left up (paused jurassic agent); winfix's final-pin pass needs the Windows switch later.
## r14 FINAL = ls-120r14 ec453f2d, brain-t: Windows sha256 50407434ffe3e7e47bc013c97d7fc9d6920bf7ce8ad6e1ed77d518dfb02cb874; Linux clean cs.so
1c96a7e0dfea0c96bc23a98f62437e135e47507703dab6f56899fe4f37f84b16 (glibc rc 0). = c1cbb411 + ZE-only hold-fire (r13 order). ZE vs r13c same session:
0 dumps/errors, glacial 2/2 both, dustwood 600 s x3 r13 4/6 vs t 2/5 (p ~0.6, code = r13 in ZE), ZE fuzz alive. holdtest 5/5 (6th refused: overlap)
-> 6th requested. brain-r's other gates stand. Linux smoke 12/12 alive. r15 (fin4) rebases onto ec453f2d -> clean build + ZE gates/fuzz -> final brain.
awp2 A/B on ec453f2d resumes (~2 h). Release held until the final brain is named.
## Full-suite WebKit shard 2/2 ended 12:16: 813/68/49 skip. New -> triage: field-look :77/:103 (goto interrupted by a 2nd navigation), sim-replay-qa4
x4 (launches Chromium in the webkit project; old pw-wk path -> harness, pw-all fixes), studio-keys-after-delete :12 (60 s wait), studio-ux :170 (count
0 vs 1), studio-v3 :227 (8 vs 9). Rest own-config/stray/known. WebKit shard 1 still running.
## triage verdicts WebKit shard 2: field-look = Vite cold-cache reload (harness; passes warm) -> FINAL PIN shards must start with a WARM vitecache
(copy a warmed cache into each shard's vitecache before the run, or a warm-up page load before Playwright); sim-replay-qa4 = harness (pw-all);
studio-keys-after-delete = predates 7c22acd3d, rerunning; studio-ux :170 + studio-v3 :227 REAL (Playwright WebKit on Windows drops
application/x-studio-* drag types; Canvas keeps in-page drags as fallback, in verification). Also in verification: React Flow fitView race on
the 400-node graph (studio-cap-perf 36/36), texture-drag fallback editor-batch :113.
## r14 final holdtest 6/6 on brain-t (dust2 x2, aztec x2, inferno x2). snipe-120 c52673be6 MERGED -> a6688ab17 (BRAIN_CVARS snipe/_open/_edge/_offangle/
_trap 0/_gap/_flinch 0, awp/_call/_peek 0/_nades/_lane 0/_trade 0 = brain-t defaults; mcp:: 92/0). callers-120 merge-tree vs snipe-120 clean (no name
collisions). awp2 A/B on brain-u (awp2 on ec453f2d, 2f65d211...) from 12:19.
## fullsuite-120 candidate a4d58aeff (on 612f52a0b), final verification running (WebKit + Chromium L/S over changed + all studio-* + editor-content/
batch/terrain/perf + extras + bots-tabs). New: cd33fa87f Studio left-panel drags survive WebKit's lost drag types (studio-ux :170, studio-v3 :227);
fd992b6db editor texture drag fallback (editor-batch :52/:91/:113 WebKit); f4c436c04 Studio opening view re-runs at 0.8/2/4 s only when no node is in
view (400-node graph opened empty in WebKit); spec fixes studio-help:156, studio-npc small, studio-ux H2 small, studio-overflow. field-look +
sim-replay-qa4 pass in WebKit, Quad 4/4. Note: Playwright WebKit on Windows runs --disable-accelerated-compositing (WebGL slow; not the Mac app).
## r15 FINAL CANDIDATE f5b: ls-120r15 a27b751b (11 commits on r14 ec453f2d), S:\ls-agents\callers15\brain-f5b.dll sha256
d45bef5ace6e34dda699fa0eadc2ac353c5eda3c34eded704be08e3c1a237277; app callers-120 ff1a77a76 (rotate default 1, mcp:: 92/0, 59 switches, merges clean).
Rotate recheck (4 lanes, half SEs): off worse mirage 6.7 (SE 4.2), contra 2.8 (SE 4.3) -> default 1 (= r14's switch; includes the nearest-site
correctness fix inside Rotate). ZE gates f5b vs brain-t: 0 dumps/errors, glacial humans 2/2, ZE fuzz alive, frame times in line. Proposed as the FINAL
BRAIN to the coordinator (awaiting confirm); then tactics5 proofs, release packaging + foundation pin, callers-120 merge, final pin nights + voice gate.
## COORDINATOR CONFIRMED r15 f5b (a27b751b, d45bef5a...) = final brain candidate. callers-120 ff1a77a76 MERGED -> 3b45daa7b. tactics5: train T + passing CT
variants on f5b (pooled lanes, half SEs). Linux agent: clean cs.so from a27b751b. Final pin: Career nights + voice gate on f5b. RELEASE + foundation.rs
pin HELD until the awp2 verdict (~14:20): a switch that clearly proves out -> f5c on top (clean build, own gates + ZE gates) and release once from f5c;
else release once from f5b. All told.
## tactics5 on f5b: brain-r mirage CT screen both fail (site holds -10.1, MD -6.8; 477-480 r over 4 lanes, half SE 3.8-4.3); contra wave on brain-r
stopped. f5b waves: train T (4+4) + mirage CT plain/MD (4+4) ~75 min, then contra CT plain/site holds/last-stops-free. Corrected its belief that f5b
has rotation off (f5b = rotate 1); asked it not to name waves f5a/f5c (brain names).
## fullsuite-120 FINAL a4d58aeff MERGED -> 513fc1fef (40 commits, 86 files; fixtures.config + default skips). Its final runs: Chromium L+S 612/0 (18 skip),
fixtures 30/30, WebKit 298/8 (one burst after navfix-fly's Ctrl+Z didn't take; alone 46/46 x2). navfix-fly WebKit undo flake (2 in ~8 loaded runs) ->
root cause asked (real app fix or test fix proven 20/20 under load). Delete S:\ls-agents\fullsuite (15 GB), careernames\target (12 GB), crestsync
after the final pin: asked the coordinator.
## DELETE OK (coordinator) AFTER the final pin is built and its gates are green: S:\ls-agents\fullsuite, S:\ls-agents\careernames\target,
S:\ls-agents\crestsync, S:\ls-agents\tactics5 (~35 GB, added by the coordinator 2026-12-21), S:\ls-agents\appfix3 + local branch appfix3-wip (added by the coordinator). First move each folder's logs/reports to S:\ls-agents\_logs\<name>; check each path is under S:\ls-agents\ with only agent
output (no junctions/paths outside it, none of the owner's S: projects - check for reparse points, e.g. fullsuite\pw junctions: remove the junction
links only, never follow them); then list what was deleted + space freed here.
## awp2 VERDICT: none proves out (Welch over half-run clusters; peek worse on all 3 maps, lane p 0.24 / nothing on top of peek+trade, trade p 0.21; all
vs base p 0.29); crafted-nav table tests on brain-u 7/7 alive. -> NOTHING on top of f5b; release ONCE from f5b (a27b751b). Windows dll
S:\ls-agents\callers15\brain-f5b.dll sha256 d45bef5a...7277 (certutil-checked); Linux cs.so a2ae1876... from the Linux agent after its smoke ->
sniper packs ls31, tag-only push, GitHub release, mirror upload, sha checks, then the foundation.rs pin on feat14 513fc1fef+.
## navfix undo flake = REAL app bug: NavFixer act() returned while busy, undo read stale busy/st -> a Ctrl+Z pressed while an edit's answer arrived was
dropped (any slow PC). Fix: requests queue in order, Undo/Redo read the live query cache (navfix-undo-120 08ecc5564 + spec 1dea0167f, fails on old
code) -> MERGED 7a38f7f17. Under load: WebKit x20 60/60, large+small x10 60/60; navfix-*/qa4-t2/tools 179/1 (tools.spec:124 focus-mode editor WebKit,
canvas > 90 s once; rerun 10/10) -> watch tools.spec:124 in the final pin's full run.
## Linux r15 cs.so a2ae1876... handover HELD: first smoke ran without Metamod/AMXX (proved nothing) -> rerun ~35 min. Cause: the paused jurassic agent's
~/zechase/srv{,2,3} had liblist.gam (+ server.cfg, mapcycle.txt, motd.txt...) hardlinked to the bench's Steam game; the uninstall test's Remove
everything restored Steam's liblist in place -> those servers lost Metamod. Linux agent gave each its own liblist.gam (metamod.so); shared cfg files
untouched. Coordinator told (pass to the jurassic agent). Release waits for the green smoke.
## tactics5 wave-T1 on f5b: train T PROVEN (plain lanes 61.7/67.2/58.3/48.3 = 58.7%, book 66.7/71.7/66.4/57.5 = 65.6%, 479 r each, book +6.9 SE 5.0;
without the 48.3 lane +3.1). mirage CT holds-to-0:35 FAILS (book 8.2 worse, SE 4.3) -> fallback. tactics5-120 980d3a8a7 MERGED -> 36ecdbd42
(de_train.lsp -31 lines, de_train T PROVEN in era.rs + playbook.rs with f5b numbers). wave-C2 contra CT on f5b running (~75 min); a pass = one more commit.
## Linux r15 cs.so OK TO SHIP: testbench_ubuntu /home/nerv/linuxchk/brain/cs-r15-clean.so sha256 a2ae1876a79b07b5a0f5cb3da8cdd2b70cdc8d54ef1e4d3758f5b75fdcbc4ebc
(a27b751b, clean, glibc rc 0); smoke WITH Metamod/AMXX all alive 0 crashes, bots join, broken navs refused (logs ~/linuxchk/gates/res). Sent to the
sniper agent -> release packaging from f5b (Windows d45bef5a... + this .so). Linux agent done unless f5c (no f5c: awp2 none proved out).
## BRAIN RELEASED (sniper agent): ReGameDLL 5.30.0.814-ls31 = r15 a27b751b7ce5879d3517de0953a09be6516dc4b6 (tag-only push; push range 424 commits
scanned: 1 author, 0 Co-Authored-By/Claude, no secrets). Zip regamedll-bin-5.30.0.814-ls31.zip sha256 c73f85d1faa440218fa6113654177b963be6d747da567c63b070338e58ee685e
(mp.dll d45bef5a... = brain-f5b, cs.so a2ae1876... = Linux clean), on GitHub + dl.lonerstrike.com (upload-only), sha verified both. Pin pin31-120
fba67a213 MERGED -> e748f3520 (REGAMEDLL -> ls31, LINUX_FOUNDATIONS c73f85d150118f3f29745559 = ls31 + ReHLDS ls12 + Reunion 0.2.0.34; old entries kept).
PC tests: --ignored pinned_brain_installs PASS (real download, mirror first, sha); setup::/remote::/setup_api:: 92/1 (edited_configs_are_kept = CRLF
clone artifact; check in the LF gate tree); the_current_linux_foundation_is_known PASS. awp2 stays a follow-up (all off).
## reviewfix-120 0d23ae9e7 (rebased on feat14 22a9fce57; merge after its rebased cargo/checks rerun): 9b2ddb018 Version 2.0.0 (tauri.conf, Cargo,
package*, CHANGELOG "## 2.0.0", semver dev-dep; tests compat::version_2_0_0_everywhere_and_updates_reach_it + whats-new-200.spec; updater semver
1.1.0/1.2.0 -> 2.0.0); 1f525276e editor tour Cover/Light/Spawns/Play (old step keys out of 45 languages); 0d23ae9e7 PL-11: can't happen
(BotProfile_Career.db holds only tonight's bots) - quota hygiene kept + tests. Real nights old/fixed gm_scrim PASS (NIGHT-lock). NEEDS-A-PERSON.md
rewritten (164 boxes, 10 areas; old kept). Its "I18N 1 / ENGLISH 1": the gate's checks (i18n-check, -rust, -game-to-app, -studio-nodes, botlang-choices,
us-english --check, i18n-keys-check) are all 0 on feat14 head -> asked which checker it used.
## GATE HOLE FOUND (reviewfix): scripts/i18n-check.py --check was vacuous - main() treated every argument as a language filter, so "--check" checked
no language and exited 0 (g13a's i18n step has been a false green for i18n-check since it was added). Real bug it hid: GMS_WC3_RACES_V / GMS_BR_DROP_V /
GMS_BR_ZONE_START_V had fewer choices than English in all 44 languages (menu labels shifted by one). Fixed in reviewfix b516c00f2 (choices added in each
language's number format, "Classic 4" English until translation, modeSettings.json regenerated; i18n-check treats -flags as flags). us-english-check
ALLOW path matching fixed for Windows backslashes. I checked the other gate scripts' arg handling (i18n-rust, -game-to-app, -studio-nodes, botlang-choices,
us-english, keys): they read --check properly.
## reviewfix-120 b516c00f2 MERGED -> e314aae0f (155 files: 2.0.0, tour, PL-11, choice counts in 44 languages, i18n-check/us-english fixes). Its PC run on the
rebased tree: cargo targeted 46/0, tsc/I18N/KEYS/ENGLISH/ORDERNAMES 0, whats-new-200 6/6 + 3/3, editor-bar 10/10 + 5/5. PL-11 real nights to rerun on
the final pin.
## FINAL PIN GATE SCRIPTS PREPARED (2026-12-21 ~15:45; coordinator: cut ONCE with voice pack 2e pin + linuxfix2 + contra CT result; pack ETA 17-18):
F:\ls-dev\c13\f14r24a.cmd (track A: g13a, upd/ghash on brain ls31 F:\ls-dev\r15brain\brain-ls31.dll = f5b d45bef5a (certutil-checked copy),
selftests, gn13 cargo, ZE/ZP BR_OLD r13c, Practice r24p, sugdead, crtgate, NIGHT-lock (nightlock.ps1, self-tested) around person24 + personh + personcc,
then voice gate r24vg after R24BEND); person24.cmd = person16 + local_bench_night_real, local_botcaller_real, local_night_bot_drop_real (PL-11);
f14r24b.cmd (track B: strayck.ps1 vs tests-tracked-<PIN>.txt (tested: STRAY none on 2649778f1), pw24.cmd = deck.config + walk + site (pw.c13fake dropped:
bots.config covers), the Chromium + WebKit gate configs with F:\ls-dev\pw-all, then after TESTEND the WHOLE suite via pwfull.ps1 -Tag r24 (3+2 shards;
pwshard warms Vite with ed13\warm.cjs, runs fixtures.config on shard 1), waits for all SHARDEND (12 h), genref); r24vg.cmd (configs c13v*24.json copied
from 23; brain ls31). Placeholders to fill at cut: FINAL-PIN-HASH (f14r24a/b), FINAL-PIN-NAME (r24vg helpers file + ghash). Editor sweep r23ed dropped:
the whole suite covers it.
CUT STEPS: merge contra CT result + linuxfix2 + voice pack 2e pin -> branch the pin -> synclf14b 2649778f1 -> pin + blobchk + TREE-AT -> tests-tracked
list -> fill placeholders -> rel21 -Pin (helpers + NSIS) + inst/pkg/stage + installer v15 -> mk f14r24a + mk20 f14r24b -> winfix bench pass (Windows
VM switch = coordinator) -> report; NO install without the coordinator's go.
## BENCH VM ORDER (coordinator): Ubuntu stays up until linuxfix2's Linux checks are done; then I switch NERV to Windows myself (ssh nerv_root virsh:
shut Ubuntu down cleanly, start testbench_win, one VM at a time) as soon as the final pin's installer exists, and tell the coordinator; winfix's final-pin
bench pass; after gates + bench green the coordinator runs the timeboxed ze_jurassicpark4 try on Ubuntu.
Baseline WebKit shard 1 ended 12:27 (885/29/33 skip/17 dnr): beyond stray/own-config/fixed: bots-tabs :40, class-studio-page :207, coach-reviews :173,
editor-flatperf :64, editor-lost-press :80/:211 (baseline code) -> asked the triage agent to check them on the current head before the cut.
## tactics5 wave-C2 on f5b: contra CT site holds (CS) PROVEN: plain 58.0/61.7/64.2/53.3 = 59.5% T, book 55.8/56.7/51.3/50.8 = 53.7% (479 r each) -> book 5.8
better for CT (SE 4.4); plants 52-58% vs plain 57-66% (old book let Ts plant A 43-45%). Last-stops-free 6.6 worse, not kept. Head a6e86d0db (de_contra.lsp:
21 CT posts out, 12 last-stop holds onto the sites, eco stack gun line out; PROVEN de_train T + de_contra CT). COORDINATOR: don't wait for C3 -> MERGED -> 09f28f4e8. If C3 (up to 3.5 h) contradicts contra, or mirage site holds pass, a one-commit
revert/add lands before the install.
## WebKit shard 1 leftovers on head: bots-tabs :40 8/8, coach-reviews :173 8/8, editor-flatperf :64 8/8, class-studio-page Tab 5/5 (pass on head);
editor-lost-press :80/:211/:126 test-only fix cd33bb973 (openWithBox reload's in-flight fetches reported as access-control pageerrors; ignored only
while that setup settles; 60/60 under load) -> MERGED.
## tactics5 wave-C3 on f5b: contra CT CONFIRMED (plain 58.9 vs book 50.6% T, 8.3 better SE 4.2; pooled C2+C3 7.1 better SE 3.0) -> no revert. mirage CT site
holds pass in one wave (book 1.7 worse SE 4.2; one low lane; was 10.1 worse on brain-r) -> commit dd890285b on tactics5-120 (de_mirage.lsp + PROVEN) HELD
until wave-M4 (8+8 lanes, 960 r/arm, ~18:35) says "merge"; else mirage stays on the fallback.
## linuxfix2-120 f0477c695 MERGED -> ecbad5688 (conflict bots.config testMatch: kept whats-new-200 + remove-everything). ff700ee8d Friends join shows the
LAN address (lanaddr.rs), c517b0169 overlay Game tab follows the game into your own server (GET /api/app/overlay/game, MCP-listed), 18c142a39 Remove
everything takes only what Loner-Strike put in (uncertain files left + named), 1fd4d2804 Linux borderless by default, f0477c695 overlay page Linux row.
PC 259/0 cargo, Playwright subsets green; Ubuntu .deb pass except "Esc needed a 2nd press once on X11" -> root cause asked (app fix or 20/20 proof).
Text checks 0 on the merged head. Ubuntu bench stays with linuxfix2 until it reports; then I switch NERV to Windows.
## CUT RULE (coordinator ~18:00): cut the final pin as soon as voice pack 2e lands (18:30-19:00), with the Esc fix if it's in. Late Esc fix -> merge with
targeted gates (overlay specs Chromium + WebKit, Linux bench F9/Esc 20/20, full cargo for the touched module; anything outside the overlay = the full
set again). M4 pass -> one commit, gated by the Tactics proof. BOTH land before the owner's install.
## VOICE PACK 2e plan (voice remake a61c78d7a0edd1576): merge voiceremake-120 (off feat14 c40c7ce12: voices-age merge, 6bb67a875 fitting/VERY_OLD,
3e073514c gm_botvoice call flag + MAX_LINES 1024 / MAX_PHRASES 4096 + gm_scrim/gm_tactics lines via botvoice_say + gl hf, langs scripts) + the pack.rs
pin commit (PACK "2e", https://dl.lonerstrike.com/voices/gm_botvoice-2e.zip, sha, bytes, voices). ASKED it to rebase the code onto feat14 head NOW:
careerroles' ls_botsay put-off/retry and reviewfix PL-11 touch the same plugins (both behaviors must hold). Gate copies: F:\ls-dev\c13\laypack.ps1
(sha check, unzip gm_botvoice/ into game/coopsrc/aisrv, pack.txt 2e, proofs: voices.ini "; pack 2e" + 4001-4160, lines.ini "; pack 2e:") added to
f14r24a before upd13 (placeholder PACK-SHA). In-game proof: gm_botvoice selftest 43/0, ages 35/0.
## voiceremake-120 code head 3a21c5830 (feat14 07966c8a4 merged in; merge-tree clean, fast-forwards from feat14): gm_scrim bot_line + gm_tactics caller_type
try botvoice_say first, else ls_bot_say (put off/retried); amxxpc clean x5; selftests gm_botvoice 43/0, ages 35/0, gm_botchat 1473/0 (was 1478: asked why).
ASKED: are voiced caller lines still TYPED in team chat (careerroles nights assert say_team "ok <plan>" etc.; players without voice need the text)?
Merge after the answers + cargo counts.
## voiceremake-120 d0982a27a MERGED -> 54037a5c5 (code; pack pin commit comes on top). Caller lines ALWAYS typed via ls_bot_say (put off/retried) and also
voiced (botvoice_say call 1), never typed twice. Plugins from d0982a27a: gm_botchat 1478/0 x2 (the 1473 was feat14's sma by mistake; branch adds 5 age
checks), gm_botvoice 43/0, ages 35/0, amxxpc clean x5. cargo botvoice/persona/mcp_route_coverage 61/0/6 ign. WATCH: gm_botchat selftest "the answers to
one order come close together" failed once in 3 (timing) -> if it shows in the gate, root cause.
## gm_botchat selftest flake ROOT CAUSE (me): not timing - ans_gap() draws its spacing at random and the check took ONE draw with ans_gap(20) <= 10.0
while the max is 10.8 s (4 x 1.1 + 16 x 0.4): simulated 5.0% of runs FAIL with nothing wrong. Players: a full side is <= 15 bots (max 8.8 s for the last
answer; 7 answers <= 5.6 s) -> no app bug. Fix 06f6a2739 (test only): 200 draws against the function's real maxima (1: 0.6-1.1, 7: 5.61, 15: 8.81);
simulated 0 of 20000 runs fail; amxxpc clean on the PC with the head's includes. The final pin's selftest gate runs it for real.
## Linux overlay Esc miss = REAL (linuxfix2 agent): first key into the freshly shown overlay lost on X11 (6/20, 3/20; IBus off 3/16; F9 as first key 2/16;
Shift first 0/16). Cause: tauri set_focus focuses the window, not the web view (GTK). Fix in progress: focus_now_linux also grab_focus() on the web view
after present() and after _NET_ACTIVE_WINDOW. .deb build ~50 min, then 20+ cycles X11 + Wayland; hash after. Lands per the cut rule (targeted gates).
Bench stays with it.
## tactics5 FINAL: mirage CT site holds FAIL confirmation (M4 8+8 lanes: plain 55.2 vs book 64.5% T, 9.4 worse SE 3.1; pooled C3+M4 6.8 worse SE 2.5) ->
dd890285b dropped, branch back at a6e86d0db (= merged 09f28f4e8). Final on f5b: train T PROVEN (+6.9 SE 5.0), contra CT PROVEN (pooled +7.1 SE 3.0), mirage CT
fallback (7 variants over r13c/brain-r/f5b, none held). Docs agent told. S:\ls-agents\tactics5 (~35 GB, 16 lanes) kept -> add to the post-pin cleanup
(coordinator decides).
## **FINAL PIN install-r65 = feat14 7fa44fa5a** (cut 18:3x, 2026-12-21) = everything above incl. voice pack 2e pin (84d205903: 545 voices, 178,839,044 bytes,
sha256 85ca226f...2379, PC zip certutil-checked), voice remake code d0982a27a, linuxfix2 f0477c695, reviewfix b516c00f2, tactics a6e86d0db, fullsuite a4d58aeff
+ cd33bb973, navfix undo 1dea0167f, brain ls31 pin fba67a213, gm_botchat selftest fix 06f6a2739. NOT in (land before install with targeted gates):
Linux overlay Esc fix (linuxfix2 agent), appfix3-120 (Game Mode Studio Hunt/pickup compile bug, Multi Gate 0-7, nodehelp, stale strings, README).
Text checks 0. Gate tree F:\ls-dev\wt-120lf synced 2649778f1 -> 7fa44fa5a (340 files, blobchk 0 differ), STRAY none, TREE-AT. inst-c13\src + rel21\src
synced cd3944f8c -> 7fa44fa5a by CRLF archive (372 files; 4 files hash-spot-checked = Mac). helpers unchanged (helpers-install-r65.txt = r64's).
Started 18:38 (mk20, 20 h): rel24n (NSIS -Pin install-r65), f14r24a, f14r24b. pkg (inst24) + installer v15 for the owner's install only after the go.
## BENCH ORDER (coordinator, after the cut): 1) linuxfix2 Esc fix on Ubuntu - it builds the .deb from install-r65 7fa44fa5a + Esc commit, 20+ F9/Esc X11+Wayland;
2) VPS move on Ubuntu (a8e4d0322eda36210: owner's live Hetzner servers to 2.0 via the Linux app's VPS setup; uses linuxfix2's .deb; NOT the list service /
status bot); 3) I switch NERV to Windows -> winfix final-pin pass (installer from rel24n; checks incl. MOTD, report title, firewall name, ls31, pack 2e,
Remove everything); 4) jurassic (coordinator). All three agents told.
## lssites: r64 (r23) printed dust2 "" but r63d (r22) with the SAME brain r13c had "b -1536 2688 a 1152 2464" and LsPublishSites/navs are unchanged
r13..r15 -> r64's empty was the harness (first map, poll window vs nav load + bots in), not a product bug. TODO: lssites.py should FAIL on an empty
result for a map that has sites and wait longer on the first map. Final pin selftests: gm_botchat 1489/0, people 37/0, lssites all 5 maps named.
winfix's pass slimmed by the coordinator to the changes since r64 (2.0.0 + pins + pack 2e download, no MOTD, firewall name, ls31/2e markers, clean quit
+ uninstall + Remove everything, Career night 1 smoke).
## FINAL PIN installer (rel24n, 19:06): S:\ls-agents\wintest\Loner-Strike_2.0.0_x64-setup-r65-7fa44fa5a.exe, 112,765,245 B, sha256
AD45CA4A3D54E646B24AD7B87AADEEDAA1F5FF47152D8BBA0540D287FD5285B1 (certutil on the copy). For winfix once NERV is on Windows (after linuxesc + VPS on Ubuntu).
Track B pw24: deck 12/12, walk 75/75, site 26/26.
## FINAL PIN cargo (gn13, 19:07): 2607 passed / 1 FAILED / 130 ign; MCPCOV 0, MCPQ 0, NIGHT 0. The failure: aispecs::the_ui_fixtures_are_what_the_app_answers -
the pack 2e pin moved PACK.bytes, UI fixtures tests/fixtures/specs/{pc,laptop}.json still had 2d's 104,183,895 (the test's own diff = that one number).
Fixed on feat14 102704720 (lands before install; targeted gate: cargo aispecs + extras.spec in both engines).
## r65b PLAN (coordinator OK): one small pin on top of install-r65 = Esc fix (linuxesc-120) + appfix3-120 + fixture fix 102704720, each with its targeted
gates (overlay specs both engines + Linux F9/Esc 20/20 + cargo overlay; Studio specs both engines + gen/w1_checks cargo + st_hot_potato/st_health_pack/
st_weapon_pick compile-and-run; i18n + tsc; cargo aispecs + extras.spec both engines), then ONE installer rebuild (rel24n on r65b). winfix's bench pass runs on
the r65b installer (what the owner installs); if r65b lags and the bench frees up, winfix starts on r65 and reruns only what r65b touches.
## BENCH REORDER (~19:30): Esc fix slipped (web view GTK focus didn't help: first key still lost 7/20 on X11; debug build with GTK key/focus hooks needs
~2 h). New order: 1) VPS move now (a8e4d0322eda36210) with linuxfix2's final-pin .deb without the Esc change; 2) Windows for winfix (Esc is Linux-only, a
stub elsewhere); 3) Ubuntu back to linuxfix2 for Esc debugging + fix + 20/20. Esc still lands before install. Coordinator told (can swap back).
## COORDINATOR: the Linux Esc fix does NOT block the owner's Windows review install. If it isn't ready when r65b's other two fixes (appfix3 + fixture
102704720) are gated and winfix is green, build r65b without it; the Esc fix lands before RELEASE (20/20 gate) in a release build.
## FINAL PIN ZE/ZP (regzez 19:22, 1 round/map, error logs none): zombie 2 ends/7 kills/stuck 0, zp5 2/4/stuck 1 (as r64); ze_dustwood zombies won, T suicide 0,
infected 14 (r64 r13c: humans escaped, suicide 14); ze_glacial zombies won, suicide 0, infected 15 (r64: escaped, suicide 16). No ZE plugin changed r64..r65
-> brain. Asked the sniper agent for same-session r13c vs ls31 (dustwood + glacial, 3+ rounds, suicides + how zombies die). Coordinator told (verdict pending).
## ZE follow-up (coordinator): "T suicide 14-16" is probably the map's end-of-escape kill (suicides follow escapes) -> confirm from logs. MAIN SUSPECT:
ls31's nav-load hardening (IDs > 1,000,000 rejected, unresolved links/approaches/encounters pruned, link to 0/missing = corrupt) dropping valid ZE nav data
(hand-made links/elevators/ladders) -> sniper agent compares loaded navs r13c vs ls31 on dustwood + glacial (loaded/corrupt, areas, connections, ladders,
encounters, hiding spots, pruned count) + load-only on the other ZE pack navs + same-session escape A/B (3+ rounds). If valid data is dropped: loader
fix + clean rebuild + crafted navs + ZE gates = RELEASE BLOCKER (brain release ls32).
## ZE suicides CONFIRMED = escape marker (sniper): every burst of 13-15 "committed suicide with trigger_hurt (world)" is in the same second as CTs_Win (the
end trigger kills zombies left outside the rescue). So r64 vs r65 = 1 escape vs 1 loss per map. Earlier same-session runs also: zelong3 r13 2 escapes vs
r14 time-out, zelong2 r13 1 escape vs r14 0 -> the r14 lineage escapes less often across maps (pattern, not proven). Same-session ls31 vs r13c running
(dustwood + glacial, 600 s, alternating) + the loaded-nav comparison (nav-hardening suspect) requested; ~45 min.
## ZE nav check (sniper, ~/loner-strike-bench/snipe14/tools/navcheck.py, a field-for-field reader of f5b's CNavArea::Load, every file parsed to its last byte):
all 14 ZE navs v5, no ID > 1,000,000, no link to 0/missing, no missing approach/encounter/spot -> the hardening is a NO-OP on every ZE nav (dustwood 287 areas /
664 links, never analyzed; glacial 880 / 3451, 13714 encounters). Ladder code + .lsv I/O unchanged r13..f5b; the rest of r13->f5b is Mode()-gated, r13-order
hold-fire in ZE, plan/Career-only or trace tags. Nav suspect RULED OUT. Same-session escape A/B (dustwood + glacial, 4 x 600 s alternating) ends ~20:05.
## Bench -> VPS agent (~20:00): linuxfix2 handed testbench_ubuntu over with the plain final-pin .deb /home/nerv/linuxfix2/ls-r65-7fa44fa5a.deb sha256
6d1c39ee9dd68d0507215ecdb50e5920bb4dcbc5c00876d3b59520b68a3cfd81. Esc work paused, uncommitted (~/loner-strike-linuxesc linuxesc-120 at 7fa44fa5a + debug copy):
resumes when NERV is back on Ubuntu after winfix.
## UNVERIFIED (linuxfix2 report): F9 may not open the overlay while dead/spectating (seen on Linux X11, not investigated) -> added to winfix's Windows pass (alive /
dead / Spectator) and to the Linux Esc work. linuxfix2 screenshots ~/loner-strike-bench/linuxfix2-shots/.
## r65b: appfix3-120 ed7dbe507 MERGED into feat14 (Studio Hunt/pickup emit right + Clear Goals Hunt; Multi Gate 0-31 + w1 check; Give Weapon / On Class Chosen
help; voices_pack/orders_big minDisk from the pins; firewall name; README 99 maps). Its gates: cargo tools::studio + aispecs 222/0, tsc/i18n/keys/studio-nodes/
game-to-app/us-english 0, studio-v3/help/ux Chromium 43/43, extras 16, the 3 example modes compile + ran 5 min (hunt x8, pickup 25 offers, 0 perk). OPEN:
studio-help "Promote to Variable" WebKit flake (1 fail, rerun 5/5) -> root cause + 20/20 WebKit (appfix3 agent ad16210538190a49c).
## WRONG .deb (linuxfix2): 6d1c39ee... was an old test build (its branch + the failed Esc experiment, 1.1.0-named), not the final pin; build6's correct output was
deleted. Rebuild ~50 min with a provenance check (exact name, dpkg Version 2.0.0, build stamp). VPS agent installed the wrong build but held everything
else -> asked whether anything touched the live Hetzner servers; it uninstalls before the right one. Coordinator told; Windows switch ~1 h later.
## VPS agent status: no change to the live servers; verified backup /home/cs/backup-pre-2.0-20261221 (18,277 files, sha lists); both servers 1.1.0, listed,
empty; bench app key authorized for cs. PRODUCT GAP: 2.0 has no flow to take over an existing VPS server from a new computer ("Add one you already run"
Windows/CrossOver-only -> New server; Restore makes new); the owner's Mac app no longer lists them (removed for the Dec 8 Career test, UNDO gone). Its
workaround: give the Linux app the records + files, let the 2.0 update move them. HELD until the coordinator decides (workaround now vs build adopt flow).
## VPS agent confirms: the wrong .deb was installed on the bench but NEVER started -> nothing reached the Hetzner box (units/watchdogs unchanged since Dec 14,
1.1 files untouched, A2S answers on both ports); wrong build purged (dpkg clean, /usr/lib/Loner-Strike gone). Move held for the coordinator's approach decision.
## OWNER DECISION: build a real "adopt an existing VPS server" flow for 2.0 (VPS agent a8e4d0322eda36210), live move later with it; the VPS agent removes its key from
the box now. linuxfix2 stops its .deb rebuild. NEW BENCH ORDER: Windows now (winfix on the r65b installer, else r65 + rerun r65b's changes) -> Ubuntu (Esc
fix on r65b .deb, adopt-flow proof, live move) -> jurassic. Adopt flow lands after r65b with its own gates; the owner's Windows review install doesn't wait for it.
## VPS agent released testbench_ubuntu (nothing running; files only ~/vpsmove + an unused ~/.ssh/loner-strike key); Hetzner: bench key removed, cs authorized_keys
cmp-identical to the pre-add copy, key login now "Permission denied"; backup /home/cs/backup-pre-2.0-20261221 kept. Builds the adopt flow on vpslinux-120.
Waiting for linuxfix2 to confirm its .deb build stopped before the Windows switch.
## NERV SWITCHED (~20:0x): Ubuntu Test Bench shut down cleanly (virsh shutdown, shut off), Windows Test Bench started. winfix GO on the r65 installer (AD45CA4A...);
r65b items to rerun later: app firewall hint text, voice pack size in Downloads. Loose end: linuxfix2 says the wrong .deb is still installed on Ubuntu (VPS agent said
purged) -> check/clean first when Ubuntu returns.
## BLOCKED: testbench_win booted to the sign-in screen (AutoAdminLogon 0, no session, no Steam) -> owner must sign in to nerv at the VM console and start Steam
(coordinator asked). winfix does ssh-only prep meanwhile (installer verified, game backup, pristine manifest), polls 2 h. No credentials hunted or logon changed.
## winfix r65 bench pass STARTED (owner signed in nerv on the console, Steam running): installer verified, game backed up, pristine manifest 2,963 = r64's; 1.1.0
Everything setup running; then r65 over it + Update all + checklist incl. F9.
## ZE VERDICT (sniper, same-session, sha-checked): dustwood r13c 3/5 vs ls31 2/4 escapes; glacial r13c 5/6 vs ls31 4/7; pooled with the r14-t runs r13 16/21 vs
r14/ls31 11/19, Fisher p 0.31 (dustwood 0.42, glacial 0.58) -> noise by the stats, though the lean is consistently the same way. 0 dumps/errors, stuck and frame
times alike, no nav error lines. Deaths: trigger_hurt = each map's single escape nuke (start-off, dmg 99999) + a few worldspawn falls on glacial on both. Code
reach: nav loader no-op, InHurt (new) false during play (the only trigger_hurt starts off), AWP behind Mode(), hold-fire r13 order, plans/Career-only, tags.
No loader fix, no ls32. Run folders ~/loner-strike-bench/snipe14/zeab/Z-*, tools zecmp.py / navcheck.py.
## ZE SETTLE (coordinator; non-blocking): after the final pin's + r65b's gates, when the PC is free -> sniper agent runs r13c vs ls31, dustwood + glacial, 60+ rounds/brain/
map, alternating same session, SE clustered over runs/halves; real -> root-cause before release (ls32 + crafted navs + ZE gates); noise -> close. Runs during the
owner's review. Ping the sniper agent when the PC is free.
## Promote-to-Variable WebKit flake (appfix3): NOT reproducible - 26/26 WebKit (20 under load, 3 x 43/43 rounds, 2 exact replays), Chromium all pass; the failing trace
was overwritten. One failure = the click went through, the variable missing from My mode 5 s. Code review: no race (one-step edit, list from graph.variables, one
GET per open, only class/weapon sync patches async). Options to the coordinator: (a) accept + traces, (b) + a diagnostic toast wait (still fails if missing).
pwshard.ps1 now passes --trace retain-on-failure for both kinds (before the final shards started).
## Promote-to-Variable: coordinator chose (a)+(b): accept 26/26 + review, traces kept in the shards; appfix3 adds a diagnostic to the test (wait for the "variable made"
toast; on failure capture the graph's variable list + any error) -> hash for r65b or right after. A recurrence gets a real root cause before release.
## ZE settle READY (sniper): S:\ls-agents\snipe14\fr14z.py (per-run brain sha check, skip on mismatch; WAITING-integration/memory/owner-game aware), srv1-4 (:27661/63/65/67),
1200 s runs, 16 bots, alternating; 4-server plan ~4.1 h (dustwood 14 runs/brain, glacial 10 runs/brain, ~65 rounds each); analysis zeab.py (per-round escapes,
SE clustered over runs + halves check). Approved 4 servers on my ping after the final + r65b gates; report per-run rates + pooled; if clustered SE > 8 with a
10+ point gap, decide on more runs before calling noise.
## pwshard.ps1: every run writes to its own output folder (sh\<shard>\out-<yyyyMMdd-HHmmss>, fixtures out-fx-<stamp>) with --trace retain-on-failure, so a rerun never
overwrites a failure's trace (coordinator). appfix3 diagnostic commit 107f8f62c on ed7dbe507 (studio-help.spec + dev-only window.__studioPeek) being checked; merge
for r65b when it confirms.
## ZE SETTLE CANCELLED / CLOSED (owner via coordinator): fine with ~50% ZE escapes ("we made the zombies better"). No 60-round A/B, no ls32. PC time after the
final gates goes to the Linux Esc work and the adopt-flow proof. (Sniper agent told by the coordinator; its srv3/srv4 copies under S:\ls-agents\snipe14 can join
the post-pin cleanup if the coordinator agrees.)
## appfix3 107f8f62c MERGED (r65b): studio-help waits for the "variable made" message via an observer and, on failure, reports graph variables, nodes, tab, selection,
undo depth, unsaved, My mode items, messages, menus and page errors; StudioPage's window.__studioPeek is behind import.meta.env.DEV (checked). Chromium + WebKit pass,
forced-failure dry run shows the report.
## doclinks-120 65793cd00 (a4657a8a232c3c3ce; off feat14 93f40c536; 27 .tsx + tests/doclinks.spec.ts, UI-only, no new keys; tsc/i18n 0; 14 fake-app specs Chromium
138 + doclinks 4/4, WebKit 140; site-200 link checker 136 links resolve) - COORDINATOR: include in r65b -> MERGED 6185b5f71. r65b gates for it: the full suite's affected specs in both engines + doclinks.spec + tsc + i18n.
Owner note (coordinator tells): the links point at 2.0 docs pages that go live with the site at release; during the review they open the current live docs.
## ADOPT FLOW ready: vpslinux-120 f6e0486da (one commit on feat14 59a563dec): "Add one you already run" in the Host hub + Servers header, VPS path = check machine ->
read-only SCAN_PY -> pick -> PACK_PY tar (O_NOFOLLOW, logs/demos/>256 MB out, backup::safe_rel caps) -> records keep id/port/settings, no re-setup, no upload record
(first sync sends only what's missing) -> normal update; "Remove from this computer only" (forget) on Health; MCP scan/adopt (host_key refused from agents);
linux-server.md; strings English-only (44 languages + stale importServer.onAMacTheFolder for the translation pass). Gates: cargo adopt/servers/remote/mcp 179/0,
route coverage, tsc/i18n 0, Playwright 6/6. NOT in r65b: after winfix, Ubuntu .deb from r65b + this branch (+ Esc if ready) -> throwaway-server proof -> merge ->
live move. Asked which credentials its "read-only scan of the live box over the Mac's ssh" used (after the bench key removal); coordinator told.
## Live-box scan answer (VPS agent): the owner's own access from this Mac (the one its brief named for box access), the new flow's read-only SCAN_PY only (unit files,
records, friends, HLTV cfg, systemctl is-active/is-enabled, sizes without following links); wrote/started/stopped/installed nothing. Self-flagged vs "never on the
live box"; won't touch the box again until the move unless the coordinator says. Coordinator told.
## winfix r65 bench, first results: GREEN 1.1.0 -> r65 -> Update all (2.0.0, 17 parts x2), ls31 D45BEF5A in both games, pack 2e downloaded ("179 MB"), F9 opens the
overlay alive / dead / Spectator on a listen server (console-log path). RED: first-join "Half-Life" window still there = gm_pubserver's own welcome (task_welcome 2 s
after join, titled with the hostname "Half-Life"; HTML draws white on the VM); r64's diagnosis was wrong (32f49dc39 harmless). Fix approved for r65b: skip the
automatic welcome for a listen server's host (!is_dedicated_server() && id == 1) - winfix-120, with selftest; gates amxxpc + selftest + winfix in-game on r65b.
## OWNER DECISION: jurassic's timeboxed try does NOT hold the review install (install = r65b green + owner's go). Jurassic (agent ada60f3a0bfb20f03) gets Ubuntu during the
review after Esc + adopt proof + live move; the hardlink note is in memory loner-resume-2026-12-21.md (lines 43-47: un-hardlink ~/zechase/srv{,2,3} copies, check
mapcycle/server.cfg/motd); anything it produces lands before release.
## r65b: winfix a38e88937 MERGED -> 0a8009280 (gm_pubserver auto_welcome_for(id, dedicated) = dedicated || id != 1; gm_pubserver_selftest 6/6; amxxpc 1.10 clean; live swap on
the bench: no window on first join; r65's own amxx restored after). Dedicated: every joiner still welcomed; Career nights never show it (ls_career early return, unchanged).
Not checkable on the bench: a 2nd real client on a listen game. r65 also: later map no window, normal quit leaves no demoheader.dmf.
## FINAL PIN Chromium configs all 0 failed (bots 1259/87 skip, hostux 440/60 skip, winbench 254, stab-fix 72, uxc 66, ...). WebKit configs (20:35): 4 reds -> triage agent
ac2091000f3013ba7 for r65b: career-r5:96 K-21 (.hm-needs not found), skin-reopen-look:109 (access-control pageerror on drafts/skins/discard), bots-tabs:40 (y 222 vs 148 in
WebKit), nav-hubs:150 (short window sidebar). Others: botchat 8, bot-unsaved 13, r4b15 11, global-look 15, czpass 5, left-out 2, overlay 8, uxc 33.
## winfix r65: GREEN firewall prompt ("Loner-Strike game server", publisher ReHLDS Dev Team, hlds-windowless.exe FileDescription), GREEN version (2.0.0 everywhere,
no 1.1/1.2 in English UI). App firewall ask stale on r65 -> fixed by appfix3 (in r65b); two more stale notes found (server.json addFailed/cancelled "The Half-Life
Dedicated Server") -> fixed 33bcde19d (r65b; English only, other languages lack the keys). Cancel left 2 Windows "hlds-windowless.exe" Block rules -> uninstall check.
## winfix r65 Career night 1: GREEN F9 alive (Career tab: score, Call Mara / Plan / You Anchor, goal, Timeout 2), Suggest (toast, Mara answers, ls_plan call), Overrule
("Called: b rush.", "we dont have that one"), F9 dead mid-round; Play it = the player's own listen game. Spectator not reachable in Play it (M menu has no Spectate) ->
Watch night next, then the result page title, then uninstall (~2-2.5 h). REAL overlay findings: (1) Plan field's list (knows.plans) empty on a new clan; (2) "Plan: none
called yet" doesn't update after the bot caller's call -> coordinator asked for an owner (careerroles / callers agent).
## COORDINATOR (~21:00): both Career overlay bugs (empty plan list on a new clan; stale "Plan: none called yet") -> careerroles a21fca542ae40a616, branch careerfix-120,
INTO r65b, gates cargo + plugin selftest + overlay Playwright both engines + a real night proof. HOLD r65b's installer for it unless it runs past ~2 h (then tell the
coordinator). Its real night needs NIGHT-lock (my person nights hold it until COOPCOACH).
## careerfix-120 (local 2c43100e8, final hash after tests): (1) Plan list read knows.plans (plans run so far: empty on a new clan) -> now tonight's plays for your side from
api_trail; (2) "b rush" got none (brain needs a plan's whole name) -> gm_tactics resolves the words to the side's plan ("b rush" -> "Demo: B rush", "long" -> "Force long
A", nonsense -> nothing); (3) plan line stale (gm_scrim wrote career_live.json only at round ends) -> rewritten when the side's plan or your part changes, + "you".
gm_tactics selftest 19/0, plugins 37/37. Running cargo career::, tsc/i18n, career-overlay both engines; then local_botcaller_real under NIGHT-lock after my COOPCOACH.
## FINAL PIN RED: local_bench_real FAILED (person24-bench.log): Coach stand-in on Spectator sent 5 "say suggest ..." (standin.log), gm_career_calls stayed "" (not "0 0 0"),
caller never answered; hl_L1221002.log has NO line from Tester at all (says swallowed before the log), amx log clean. Passed on r64. Suspects: tactics_offer in gm_botchat
(careerroles), voice remake routing (54037a5c5), a HANDLED return for spectator say. -> careerroles a21fca542ae40a616 in careerfix-120 (gate local_bench_real +
local_bench_night_real). Player-facing ("Coach only"). Coordinator told; r65b waits on it.
## local_bench_real red = HARNESS (careerroles): the stand-in connected the same second the night's profile map reload began (L1221001 vs L1221002 at 21:06:20); standin.py
only followed the server's "reconnect" stufftext in fragmented (signon) packets, so after spawning it stayed on the dead old-map session - every command (jointeam 6, the
5 says) went nowhere (no Tester line in the log, gm_career_calls ""). 1-second race, nothing in r65's code; a real HL client follows reconnect. Fix f17554966 on
careerfix-120 (standin.py only: reconnect followed in any packet, the script's post-spawn commands re-sent after the new spawn; test_standin.py passes). Gate: rerun
local_bench_real + local_bench_night_real with it (careerroles' window + r65b's person gate).
## r65b WebKit fixes (triage r65b-wk) MERGED b081618df: bc3da59f0 bots-tabs:40 (sticky list measured mid-scroll; 3/5 repro -> 20/20), 219ced668 skin-reopen-look:109 (waits
for the discard answer, checks ok, then reloads; 20/20). Not reproduced yet: nav-hubs:150 (20/20 alone, 3x stab-fix 213, 32 slowed runs) and career-r5:96 (20/20 alone) ->
whole files 10x with logging + the play set with traces running.
## careerfix-120 merged (dc25f9477), readme-200 deferred (2026-12-21)
- careerfix-120 f17554966 is merged into feat14 as dc25f9477. It holds the Career overlay plan list and plan line, gm_tactics plan words, and the standin.py reconnect fix. Its interim gates are green: cargo career:: 446/0/34 ignored, tsc and i18n 0, career-overlay Chromium 18/18 and WebKit 9/9, gm_tactics selftest 19/0. I merged it before its three real nights (local_botcaller_real, local_bench_real, local_bench_night_real, queued under NIGHT-lock after COOPCOACH). The r65b pin waits until they pass.
- readme-200 (e29a68edf README, e9aaa84c4 CREDITS.md) merges after the review install. CREDITS.md is not packaged: it is not in the Tauri resources or the PC packaging scripts, and the app and site link to it on GitHub main.

## r65b: Setup guard for the features answer (d65b09572, 2026-12-21 22:30)
- The r24 full suite has winbench-r62:164 (r62-7) red in large and small. After Finish setup, Setup crashed with "Cannot read properties of undefined (reading 'models')" at `feat?.space.models.free`: the spec didn't answer /api/features, so app-fakes returned {}. The coordinator asked for both fixes, a guard in the product and the spec answer, plus a check of every other unguarded nested read.
- d65b09572:
  - useFeatures (Downloads.tsx) takes only an answer with every part the pages read (featuresOk). An error's answer (a 400 comes through as JSON) or an empty one becomes a failed load, so the last good answer stays.
  - Setup reads `feat?.space?.models` and shows no space line without it.
  - r62-7 answers /api/features like the real app does, and two new tests cover a failed and an empty features answer.
- The other readers of the features answer: Setup (all of it), Settings › Downloads (machineText(d.machine) was unguarded; its own check only covered ai, speech, orders and voices) and AiSpecs (machineParts(f.machine) was unguarded). All are now covered by featuresOk. Nothing else fetches /api/features.
- Targeted run t1 on the PC: F:\ls-dev\wt-r65b (git archive of d65b09572, node_modules junction to wt-120lf), stub API on 8597, Vite on 5597 with its own cache. It runs tsc plus 12 specs that reach Setup or the features pages (large+small) and 4 of them in WebKit. Log: F:\ls-dev\c13\tg65b\t1.log.
- full3of3r24 finished: 979 passed, 1 failed (r62-7), 67 skipped.
- t2 (t1 had the spec list after the variadic --project and ran nothing): TSC 0; Chromium large+small 226 passed / 0 failed / 2 skipped; WebKit 39 passed / 0 failed / 1 skipped.
- t3old, the proof the new tests catch the crash: with 7fa44fa5a's Downloads.tsx and Setup.tsx put back in wt-r65b, the two new tests (winbench-r62:191, failed and empty answers) failed 4/4 in Chromium and 2/2 in WebKit. The tree is restored to d65b09572, and both files' blobs match git.
- Other r24 shards: full2of3 1232 passed / 2 failed (r62-7, studio-3d:81 large) / 42 skipped; wkall2of2 814 passed / 1 failed (studio-3d:147 weapons) / 48 skipped.

## r65b triage round 2 + Coach-spectator finding (2026-12-21 ~23:00)
- Merged r65b-wk 218e676bf as 327d33863: career-feel:74/:155 and career-notify:242 (WebKit) wait for networkidle before the reload or goto; studio-3d:81 reads a drag's angle once the glide stops. Each passed 20/20 under load (studio-3d:81 10/10 large).
- Not reproduced, verdicts accepted, no change: studio-3d:147 webkit (10/10; the trace shows WebKit stopped painting after the third context loss on a loaded PC), nav-hubs:150 (~65 passes), career-r5:96 (31 passes).
- To do for the r65b gates: add --trace retain-on-failure to the WebKit config runs.
- r24 full-suite totals, first try:

  | Shard | Passed | Failed | Skipped | Failures |
  |---|---|---|---|---|
  | full1 | 1142 | 0 | 33 | — |
  | full2 | 1232 | 2 | 42 | r62-7, studio-3d:81 large |
  | full3 | 979 | 1 | 67 | r62-7 |
  | wk1 | 849 | 4 | 33 | career-feel:74, :155, career-notify:242, editor-coverage-commands:36 portals |
  | wk2 | 814 | 1 | 48 | studio-3d:147 weapons |

  Fixtures: 20 passed. editor-coverage-commands:36 is new: a 90 s timeout on the File > New map click, stuck at "stable", the same signature as studio-3d:147. Sent to triage.
- Triage is chasing play-hub:57 (WebKit: a Library click during the full-page Loading after a reload was lost, and the page came back on Bot chat; a possible real app bug, the same pattern as nav-hubs:150) and career.spec:195 (one red).
- winfix r65 Career: night 1 played to its result page; Watch night F9, Suggest and Overrule from Spectator are green. Finding: a spectating Coach never sees the caller's answer in chat. gm_tactics caller_says has a spectator branch (c84eda4b2), so the call probably never reaches it for a Watch host (watch_side, the id, or career_caller). Sent to careerroles on careerfix-120 for r65b with a Watch-night real proof. winfix reruns it on the r65b installer.
- The Coach-spectator follow-up:
  - careerroles' real Watch night on a dedicated server passed every way of calling (overlay Suggest and Overrule, typed, voice): the Coach saw "(Mara) ok <plan>", the calls were counted, and both overrules ran. So the gap is the listen server only (host in slot 1).
  - The bench evidence was mostly lost to Remove everything. Only qconsole survived, now at S:\ls-agents\careerfix\winfix\qconsole-r65-bench.log; the Watch night starts at line ~27,703 and has no Mara lines after the Suggest or Overrules.
  - On r65b, before uninstalling, winfix captures the AMXX and game logs, career_match.ini, amx_plugins and gm_tactics_resolve.
- winfix r65 Remove everything is GREEN: the Verify note names 7 CZ files; the game has 0 missing files and 1 extra (voice_ban.dt, the client's own); nothing is listed as "may be yours"; the benchtest server is deleted.
- Track B finished: FULLSUITE done 22:38, GENREF 0, R24BEND 22:38:43. Track A: PL11 0.
- Track A: INFERNO 101, a real red, sent to the coordinator. local_nights_real on de_inferno panicked at localrun.rs:221: "Quick play style 5: no plan of de_inferno's era book was picked (0 picks)". hl_L1221002.log has only "LS_PLAN none" (kind 1 x2, kind 2 x1). r64 person16 picked 3/3 from the book and r63 person15 2/2. Inferno's era book is unchanged; the brain is now ls31. Plan: rerun INFERNO alone under NIGHT-lock after careerfix's nights.
- personh's local_bench_real rerun is green (46 s); the earlier BENCH 101 was the harness. COOPCOACH is running.
- careerfix 9679e515f (on f17554966) finds the root cause of the Watch-night silence: every call was made before LIVE ON 3, when gm_scrim hasn't named the caller yet and the plans are held, so gm_tactics dropped them silently. It's not specific to the listen server. The fix keeps a pre-live call for the first live round and tells the person at once. It adds loner_en.txt lines, so check the i18n scripts at merge. Its gates (cargo career:: and three nights) are rerunning.
- Mac data volume full (~200 MB free): escalated to the coordinator, nothing deleted.
- 22:45 Mac crash (the translation fan-out ran out of memory). Re-sync: no git leftovers, and the PC gates kept running. The session cap is now 3 agents (integration, winfix, careerroles); no sub-agents.
- Triage's leftover fs-p2 run (zz-diag-phub, WebKit + large, 25 reloads each, three slowdown modes) reproduced play-hub:57 once in WebKit with no slowdown: 1 lost click in 25. The event log shows pointerdown on Library at 780 ms, the Tools shell's replace to tools:botchat at 800 ms, and a click at 804 ms with no target.
  - Root cause, a real app bug: after a reload on a Create page, the sidebar marked Overview (section tools, tool "" before the Tools code is in), then moved to the page's hub (Play for Bot chat) once Tools started. That shifted the sidebar under a click already on its way.
  - Fix 273c54b4c: useCurrentPage uses the page Tools is about to open (Back's step, else ls.tools.tool) until Tools has started (useToolPage.started, set in useToolsShell's first effect).
  - New play-hub spec at :87 holds Create's code back 3 s after a reload: the sidebar must already be on Bot chat with Play open, and a Library click must land. The proof run against the old code (t4old) is going.
  - fs-p2 freed slot2 itself; its logs are kept in S:\ls-agents\fullsuite (fs-p2.log, fs-p2.out, out-p2).
  - Confirmed from fs-p2's screencast: while the page loads, the sidebar shows Create › Overview open with Library at y≈211. A frame later, Play is open on Bot chat and Library has moved to y≈348.
  - t4old: the first version of the spec passed on the old code, because its 3 s hold ended inside the 5 s expect wait. The spec now holds Create's code until the checks are done (0b1522418).
  - t5old: with the old sidebar files, the spec failed 6/6 in Chromium and 3/3 in WebKit (Expected "Bot chat", Received "Overview").
  - t6: the whole bots config (large+small) on the fix, plus WebKit play-hub :57 and :87 ×20. t7: nav-hubs, side-nav and hub-keys ×3 in Chromium and once in WebKit with play-hub. Both are running.
- winfix r65 bench done. Reds for r65b:
  - The firewall Block rules stay after uninstall (the elevation prompt never showed): assigned to winfix.
  - The Locker room #ascension topic still names the old clans (h-84): assigned to careerroles.
  - The Windows bench stays up for the r65b pass.

## r65b: winfix firewall uninstall fix merged (501d7368a, 2026-12-21 ~23:20)
- Merged winfix-120 8e1aab190 (7271947ee + 8e1aab190).
- Cause: an unanswered UAC prompt cancels itself after about 123 s, and the cleanup then logged "prompt was closed" and exited 0, so the Block rules stayed.
- The fix:
  - The firewall removal is its own step (--uninstall-cleanup --firewall), and the uninstaller says before Windows' prompt to click Yes.
  - If rules are left, it offers Retry/Cancel with the rule names.
  - elevated_script reads Win32 1223 for No and tells No from unanswered by the elapsed time.
  - The changes are in hooks.nsh and the app, so the r65b installer needs both.
  - The uninstaller texts are literal English in hooks.nsh, like every existing uninstaller text (no LangStrings).
- My mistake, fixed by this merge: my 33bcde19d changed the firewall texts in locales/en/server.json only. i18n-rust --check was red on feat14 from then until now (the Rust Msg::new source still said "The Half-Life Dedicated Server"). 8e1aab190 updates the Rust source to match.
- Checks after the merge: i18n-check, i18n-rust, i18n-keys-check, i18n-game-to-app, i18n-studio-nodes, botlang-choices and us-english-check all 0; check-nsis-template 0.
- Still to come: winfix's cargo tests (winfirewall + uninstall), queued behind the voice gate's WAITING-integration marker. Then the bench proof on the r65b installer.

### 2026-12-21 23:50: r24 voice gate (install-r65) does NOT count; quietpc now waits for heavy jobs
- r24vg ran 23:02:56–23:38:49, VG 0, but my own Playwright run t6 (lost-click checks, started 23:02:26) ran beside all of it. The old quietpc.ps1 only waited for other agents' hlds, so it said QUIET after 0 min. My mistake.
- Numbers (vg-<cfg>24.log, r23 in brackets):
  - Mg: orders 14/14 heard, acks said 6 typed 0 none 0, understood median 389 ms (288). Questions 8, replied 6 (7).
  - Bog: 18/18, said 7 typed 3 none 0 (13/1/0), understood 411 ms (421).
  - Rnog: 15/15, said 6 typed 4 none 0 (11/2/0), understood 436 ms (469).
  - Lang: questions 3/3 replied (3/3).
  - Cpu: 14/14, said 2 typed 7 none 1 (5/8/0), understood median 2819 ms (1514), p95 3644 (2643); first bot voice median 6885 ms (4237). This one is clearly off; CPU contention fits but isn't proven.
- Coordinator's call: no rerun on r24. The voice gate runs once, clean, all 5 configs, as part of r65b's gates (careerfix changes the plugin chat and tactics paths). Compare Cpu against r23 there; if it's still off, root-cause it before the install.
- quietpc.ps1 (F:\ls-dev\c13, the old one kept as quietpc-before-heavy.ps1) now also waits for node, cargo, rustc, link, cl, python, Playwright's browsers, hl.exe and ls_dev.exe whose path or command line is under S:\ls-agents\ or F:\ls-dev\ (integration's own included). It leaves out the standing inst-c13 loner-strike.exe (tester API :8027). On BUSY after the deadline, exit 1 and the gate doesn't run. A dry run at 23:48 listed 11 (careerfix hlds + standin.py, fs-v10's Vite/ls_dev/WebKit, my t6's stub, Vite and runner, someone's rustc).
- fs-v10 (triage's queued fullsuite job, slot2) started 23:38:53 when the marker came down: career-feel :77/:158 and career-notify :242, WebKit ×20. I'm leaving it running; its counts show whether the merged networkidle fixes hold.

### 2026-12-22 00:00: overnight orders (coordinator, owner in bed)
- The owner approved installing the review build (r65b) overnight, but only when ALL of these hold:
  - r65b is cut with careerfix (its nights green, plus the Locker room names), the INFERNO verdict, the lost-click fix and the firewall fix;
  - every r65b targeted gate is green, including one clean full voice gate (Cpu in line with r23, or root-caused and fixed);
  - winfix's r65b bench recheck is green;
  - the owner's game is closed.
- How: the guarded install with the rollback made first; post-checks (tester, voice, order model, Career saves identical); tester restarted. If anything is red: no install, fix it if clear-cut, else a write-up in ~/loner-strike-bench/MORNING-2026-12-22.md.
- After it: tell the coordinator (the docs agent does site screenshots from the review build). Then merge readme-200, fully ready.
- Ubuntu bench, in order: (a) linuxfix2: Esc, F9 while dead, final .deb; (b) the adopt-flow proof, then the live Hetzner move IS approved overnight (back up first, keep settings; never the list service or status bot); (c) jurassic last. The coordinator restarts those agents; I tell it when the bench is free.
- The translation pass resumes (max 2 sub-agents); its PC checks rank below my gates and the install.
- Results so far:
  - t6: bots.config large+small 1263 passed / 0 failed / 87 skipped. WebKit play-hub :57/:87 ×20: 57 passed / 3 failed, all ":57 Bot people", a page error "people/check due to access control checks".
  - Cause of the t6 reds: waitForLoadState("networkidle") resolves at once after a load's first quiet spell, so the reload cut off Bot people's check (asked 300 ms after its list). Spec fix 645715c1a: count requests and wait for 800 ms of none.
  - t7: nav-hubs/side-nav/hub-keys ×3 156/0; WebKit 32/0.
  - fs-v10 (triage's queued job): career-feel :77/:158 + career-notify :242, WebKit ×20, 60/0.
  - career.spec:195 (triage fs-v7, WebKit): the same reload pattern, 22 startup asks reported "due to access control checks". Spec fix c3aa3cc09 (lastResult waits for networkidle right after open()).
  - winfix 735f25849 merged as 8ff08ffd4 (test only; winfirewall + uninstall cargo 11/0 on the PC).
  - Running: t8 (play-hub + career.spec both engines; WebKit play-hub ×20 + career.spec:195 ×20) and t9 (editor-coverage-commands:36 large ×3, WebKit ×20).
- Install scripts are ready in the scratchpad, from the r64 set: inst24.cmd (pkg24), stage24.ps1, install-c13-v15.ps1 (brain ls31 D45BEF5ACE6E; -OldBrain = r13c), careers65.ps1, post65.ps1, do-install-r65b.cmd. Rollback = the existing rollback-c13n.ps1 -> install-r63d (keep-c13-27c3d30d7 DCBA6495375A; v15 writes backup-c13n.txt).

### 2026-12-22 01:15: r65b targeted results (wt-r65b at feat14 645715c1a)
- t8: play-hub + career.spec, large+small 134/0; WebKit play-hub (all) ×20 + career.spec:195 ×20 120/0. Both spec fixes hold.
- t9 (editor-coverage-commands against my stub API) was a harness mistake: the editor needs the tools dev server, so everything timed out. I stopped it by PID.
- The editor rerun used my copy of triage's runner (S:\ls-agents\integration\fsi\fsint.ps1: wt-r65b, ls_dev serve_tools_dev, ports 8596/5596):
  - e1: editor-coverage-commands:36, large + WebKit, 334 passed / 0 failed;
  - e2: -g portals, WebKit ×20, 40 / 0.
  - Verdict: the r24 wk1 red (portals, File > New map stuck at "stable") did not reproduce. Same family as studio-3d:147.
- careerfix's head is 9276b176a: Locker room names in 2dea5df75; 9276b176a fixes the test reading plan files after the app deleted them. local_bench_real PASSED. botcaller played fully (6/6 calls picked as called), but red on that test bug. Reruns on 9276b176a pending.

## **install-r65b = feat14 5b141ebd4** (cut 02:20, 2026-12-22; local tag install-r65b) = install-r65 7fa44fa5a + every r65b merge above + careerfix 33818c408
- careerfix's nights on 33818c408, from its chain.log: local_bench_night_real PASS 01:52 (7 called, 8 said, the before-live suggestion made); local_botcaller_real PASS 02:11 (6 said, 4 picked as called, the own-words overrule ran); local_bench_real PASS 23:58.
  - Asked careerfix: is the before-live "Eco rush B" (picked-as-called false) expected, and is the r3 overlay miss allowed?
- Text checks on the merged head (Mac): i18n-check, i18n-rust, game-to-app, studio-nodes, botlang-choices, keys, us-english all 0.
- Trees: inst-c13\src + rel21\src (CRLF) and wt-r65b synced. A blob check of the 130 files changed since 7fa44fa5a: 0 differ (wt-r65b: only the ledger).
- Started 02:2x: inst24 (pkg24), rel25n (NSIS -Pin install-r65b), b25 (track B: winbench-r62 both engines, the bots config large+small, WebKit Career/Play/nav).
- INFERNO rerun a (personinf, r65 tree wt-120lf, brain ls31) holds the NIGHT-lock from 02:16.
- After it: sync wt-120lf to r65b, then r25a 5b141ebd4 (track A: plugins + i18n/tsc, selftests, r25g cargo/MCP/sugdead in parallel, person24 with INFERNO second run, held + co-op coach), then r25vg.
- Not open any more (coordinator): the ZE escape A/B, which the owner cancelled ("we made the zombies better so 50% is fine").

### r65b 03:15
- INFERNO rerun a (r65 tree, ls31, NIGHT-lock 02:16-03:08): PASS. QPBOOK style 5 era picks=2 bookPicks=2 ("3D pistol mid fake to B", "Pistol 2 banana 3 A"); scrim 37 book picks, match 47; TEAMCHECK PASS; HLREG same. The r24 0-pick red did not reproduce. Second run = person24's inferno night on r65b (r25a).
- careerfix b31181234 (test-only: the before-live suggestion uses the starting side's pistol plan, the stand-in parses team chat so the caller's answers are seen). Its 2 nights run 03:08 under the NIGHT-lock; I merge it after they pass. r65b stays on 33818c408.
- Builds:
  - inst24: UIEND 0, CARGO 0, INST24END 0; pkg24 exe sha256 5d909ba170a1...
  - rel25n NSIS: 02:17-02:46, S:\ls-agents\wintest\Loner-Strike_2.0.0_x64-setup-r65b-5b141ebd4.exe, 112,631,547 B, sha256 5ddf4c0c22cd18eb5fe24bb495d60cbb645a718e25b09585cdc24c21c8120e42. Sent to winfix (resumed) for its r65b recheck.
- b25w: winbench-r62 24/0, WebKit 12/0. b25 (bots config) running.
- wt-120lf synced to install-r65b (blob check 0 differ). r25a 5b141ebd4 started 03:08.

### r65b 04:15: gate counts so far (pin 5b141ebd4)
- g13a: plugins 37 built (GHASH OK on all 5 copies, brain D45BEF5ACE6E); install-built 152 entries clean 105, warn 47, fail 0; tsc 0; i18n 5 checks 0 (I18N OK). LAYPACK 2e OK.
- Selftests: gm_botchat 1489 / 0, people 37 / 0. mltest is the same as r24: only the deliberate NO_SUCH_KEY probe shows ML_NOTFOUND, in de, en and ru. LSSITES OK, all 5 maps named.
- r25g: cargo 2616 passed / 0 failed / 130 ignored (r24: 2607 / 1); MCPCOV 0, MCPQ 0 (1 + 3), NIGHT 0 (2/0). SUGDEAD PASS (the caller answered both in team chat).
- Track B b25: winbench-r62 24/0 + WebKit 12/0; bots config large+small 1263 passed / 0 failed / 87 skipped; WebKit Career/Play/nav 379 passed / 1 failed.
  - The one red is career-hint:34: a page error, "assets/model ... urban.mdl due to access control checks", the same reload pattern.
  - Spec fix 8629dba92: asks() moves into app-fakes, and career-hint waits for quiet before both reloads. t10: career-hint large+small 10/0, WebKit ×20 100/0.
- Track A nights: NIGHT-lock from 03:54, person24 built 03:59. r24's person24 took 2 h 43 min, so nights end about 06:45, then held + co-op coach (about 20 min). careerfix's botcaller on dd83422dc waits for the lock after mine. Then r25vg (quietpc waits for their hlds).

### r65b 04:40: winfix's bench recheck GREEN; NERV switched to Ubuntu
- winfix on the r65b NSIS (5b141ebd4):
  - Firewall: the ask names "Loner-Strike game server"; UAC No gives the "rule wasn't added" note; Yes adds 2 Allow rules. Uninstall + No shows Retry/Cancel with the rule names; Retry + Yes logs "Removed 4 firewall rules"; netsh shows 0 Loner/hlds/hltv rules, 501 in total (= the baseline).
  - Watch night: round 1 Suggest "(Mara) nah not this round"; Overrule ran with the Plan line and list updated. Sunday warmup Suggest got "isn't live yet", then "(Mara) ok CSS pistol 2-2-1" after LIVE. amx_plugins 43 / 40 running.
  - No welcome window on the first join (a friend's join: gm_pubserver_selftest 6/0 only). Pack 179 MB. Locker room topic Hiisi / Rampage Gaming.
  - Steam verify after uninstall: identical, 2,963 files. Evidence: S:\ls-agents\careerfix\winfix\r65b-bench-evidence.zip; ~/loner-strike-bench/WINBENCH-2.0-winfix.md "r65b round".
- Minor findings for the morning list, none blocking:
  - the Servers folder (4.4 GB) stays after uninstall even with "Delete the application data", and nothing on screen says so;
  - the "isn't live yet" line lowercases the plan name and drops its hyphens;
  - the result page says "1 suggestion, 0 taken" when there were 2, and lists "you left" twice;
  - Mara's "1v1, my chair is gone" line comes twice;
  - "Round 1 of 24" shows 6 times around the knife round and LIVE;
  - in Watch, the team menu still lets the watcher join a team.
- NERV: Windows Test Bench shut off, Ubuntu Test Bench running (04:40). The coordinator restarts linuxfix2 there.

### r65b 07:15: person nights all GREEN; INFERNO verdict
- person24 on r65b (NIGHT-lock 03:54-07:13, built 03:59, HLREG same):
  - NIGHTS 0: dust2 QPBOOK picks=1, scrim 35 book picks.
  - COOP 0 (16 picks). COACH 0. BENCH 0 (suggestions 1, taken 1; r24's red is fixed).
  - ROLE-A-COACH 0: Mara, calls [6,4,2], answers 6.
  - ROLE-B-BOTCALLER 0: calls [5,4,1], 5 answers, 22 spot calls.
  - PL11 0. INFERNO 0: QPBOOK picks=3 ("Pistol banana", "H2k 2-3 pistol", "compLexity save: mid nade stacks").
  - Held (person17-held) PASS 1/0 (46 s); co-op coach (person18-coopcoach) PASS, TEAMCHECK PASS.
- **INFERNO verdict: not reproduced in 2 runs** (run a on r65: 2 era picks; run 2 on r65b: 3). The book and PROVEN row haven't changed, and the pick logic is unchanged since 46929814 (60% per team-round on a pub, the book 70% of those). r24's "0 picks in 6 team-decisions" counts as a rare draw (roughly 0.4-4% by that logic). No brain change.
- r25vg started 07:13: QUIET after 0 min (no heavy job; careerfix's queue holds while WAITING-integration is up), GHASH OK, GPU TOOK.

### r65b 08:05: voice gate r25 (clean, all 5 configs) GREEN; Cpu root-caused; install started 08:08
- r25vg 07:13-07:49: QUIET after 0 min, GHASH OK, helpers OK, VG 0. System CPU median 1-2% (r24 was 18-23%).
  - Mg: orders 14/14, understood 454 ms, said 7 typed 3 none 0; questions 8, replied 5.
  - Bog: 18/18, 453 ms, said 14 typed 0 none 0.
  - Rnog: 15/15, 485 ms, said 11 typed 2 none 0.
  - Lang: 3/3 replied.
  - Cpu: 14/14, understood 2533 ms; said 2 typed 3 none 1 (6 orders with someone alive, 8 with nobody); questions 8, AI asked 4, replied 4.
- **Cpu vs r23, root cause = the r23 run, not the product.** Every CPU-config run caps the helpers to 4 cores (capcpu). In r23 ls-voice.exe was never capped: no "capped pid ... ls-voice" line, voice CPU 40%. In r21, r22, r24 and r25 it was capped once (voice CPU 69-73%).
  - Speech-to-text ("talk end -> text ready") follows that exactly: r21 2472, r22 2551, **r23 1429**, r24 2539, r25 2429 ms median. whisper_ms per question: 1.3 s in r23, 2.3-2.6 s in r25.
  - Every later stage is the same or faster in r25: order model 286 ms (r23 449); reply asked -> text 1342 (1455); bots have it -> understood 16 ms (16).
  - So r25 matches the capped baselines r21 and r22 (understood 2616 / 2773 ms); r23 was optimistic.
  - Answer counts follow the game state: the asker was dead for 3 of 8 questions (r23: 0) and 8 orders had nobody to take them (r23: 1); with no team alive, "no line" is correct. Cpu acks "none 1" also happened in r22 and r24.
  - Left to watch: Cpu q_cool decided reply "cool as ever" but the stand-in recorded no answer; Mg s_q_tips "no line" with the team alive (gm_botchat's random no-line choice; r23 threaded it). Both in the morning list, not blocking.
- Install: track A R25AEND 07:49, track B green (career-hint fix 8629dba92), winfix green, game closed, install-c13-v15 -Check "ready: tester running=True outdated=[]". do-install-r65b started 08:08 (task install-r65b).

## 2026-12-22 evening: 2.0 FINAL build (owner: "start the final build now, keep everything in"), rolling pin final-r66
- Pinned on feat14 (local branch final-r66, nothing pushed to the app repo):
  - merges: linuxesc 81caddd64 (03f538c9b), vpslinux 3e0362f1a (8318a326d), careerfix e4189d11b (148306797), i18n-200 ec512d5ef (875552f23), radio-200 a5248f708 (99ba7b175).
  - 55c49d961: the send-back note waits until an update has ended. put_in writes OWED before the files go over, so the note showed during the live adopt's unpack.
  - 81b2582a7: brain pin ls31zq.
- Brain ls31zq = ReGameDLL a2c16547 (ls31 a27b751b + bot_ls_ze_zombie_ladder_pass), 5.30.0.2660-dev.
  - mp.dll f820a5e0...: MSBuild Rebuild in F:\ls-dev\rg120n3, 0 errors.
  - cs.so 38e83591...: bench ~/int120-c13/bldso31zq.sh, glibc_test rc 0, no new undefined symbols vs ls31.
  - Zip regamedll-bin-5.30.0.814-ls31zq.zip e9675737...: the local copy, the GitHub release asset and dl.lonerstrike.com match.
  - Owner OK'd the tag + release. Only the tag 5.30.0.814-ls31zq was pushed; the release is not marked latest. Files: ~/loner-strike-bench/brain-ls31zq/.
- Jurassic nav 10498d7d / lsv cca645c1 is live in the nav pack (list 81904f8fea52).
  - The owner ran r2-navs.sh himself, because auto mode blocked mine. Dry run: 3 up, 302 unchanged, 0 deletes. All three files checked back over HTTPS.
  - replaces += 235439fd (old live) and 37421df9 (the owner's hand-installed copy). Upload folder: ~/loner-strike-sim/navpack-jurassic-upload-20261222.
- PC trees (wt-120lf, wt-r65b LF; inst-c13/src, rel21/src CRLF) were synced by blob check: 3290 + 60 files, 0 differ.
- Runs, all from F:\ls-dev\c13:
  - inst26.cmd: package to pkg26.
  - rel21n -Pin 99ba7b175: NSIS.
  - r26a: track A, brain F:\ls-dev\r16brain\brain-ls31zq.dll.
  - r26g: cargo via gn26 (any slot) + BRAINPIN + sugdead + regzez.
  - r26b: track B; tgt66 in tg66, ports 5598/8598.
  - person26 / personh26 / personcc26: any of the 4 slots.
  - Bench .deb: ~/int-final/build.sh.
- Known red, for the translations agent: i18n-check placeholders, 8 keys x 44 languages. The fix is coming as one i18n-200 merge.

## 2026-12-22 morning: r65b installed
- install-r65b 5b141ebd4 is on the owner's PC (08:08-08:20). v15 stopped at its tester-update wait: 17 updates took about 8 min against its 2x2 min wait. They finished cleanly at 08:16, and install-c13-v15-finish.ps1 (v15's steps after the update) ended INSTALLED / FINISHEND 0.
- Install checks: app 5D909BA170A1; brain D45BEF5ACE6E in the tester, game and czero; Play and tester have nothing outdated.
- post65ro (read-only, no tester restart; log F:\ls-dev\c13\post-r65b.log): 40/40 plugins, voice and order model OK, Career saves 46/46 unchanged (careers-after-r65b.txt).
- rollback-c13n.ps1 -DryRun: everything it needs is there (backup-before-c13-20261222-080806).
- careerfix's botcaller night on its newer test commits (b31181234, dd83422dc, 8d3573b8c) FAILED 03:21, 03:54 and 08:30, so none of the three is merged. bench_night_real on b31181234 passed at 03:39.
- readme-200 merged (094f8fcda). CREDITS Roboto Condensed link fixed (45976223d). Relative links resolve. 0nlineradio.com returns 522 (its site is down).
- Morning note: ~/loner-strike-bench/MORNING-2026-12-22.md (my section on top; the translations section kept).

## For the final pin (r64 pw13 reds, 2026-12-20 23:xx): (1) deck.spec x12 root cause = wrong server, not state/order: bots.config listed
deck.spec but starts plain Vite; deck.spec needs tests/fake-app/vite.config.ts (?deck/?gamemode), so '.shell' never shows. Fixed here
a9f90b099: tests/deck.config.ts (own fake-app webServer, port 5254), bots.config drops it, spec header fixed; the gate's pw.c13fake list must
drop it too (pwd covers it). Verify on the final pin: full bots.config 0 deck fails, deck.config 12/12. (2) botfriends.spec x6 (:57/:198/:318):
careernames b9791cf83 renamed Nap->Sable in the spec, fixture tests/fixtures/botfriends/list.json still Nap -> naming agent a7156be2c9b50824d.
FIXED: careernames b4da04569 (fixture -> Sable; also restores 4 non-Career specs whose "ax" the rename made "brrr", incl. the
.st-tl-ax selector in studio-timeline-layout.spec; blobs = 9660ac9a6) -> merged b7483fb9c. Agent: Chromium 44/0, WebKit 22/0, cargo botfriends::/botmemory:: pass.
(3) walk-studio.spec:25 screenshot timeout 8 s (75/75 on r63d): rerun alone after track B. r14 agent ac353af8441220f8e told r13's gates,
paths, bars, A side brain-r13c and to use its own server copies (S:\ls-agents\snipe14).
## Voice gate rule (coordinator): NOLOCK (r23vg couldn't get F:\gpu-lock in 120 min) = r64's voice gate RED / not run, never a pass or a skip -
report it, take the lock and run the gate properly before r64 or the final pin counts as green. Handshake with the voice remake job: r23vg writes
F:\gpu-want before taking the (file) lock, deletes it after release.
## Owner (via coordinator): no PC install until the voice remake and the Linux checks are done; fixes from them come as hashes for a final pin.
Voice remake agent (PC GPU): r64's voice gate must not overlap its GPU job (expected r23vg ~01:30-02:15, after track B ends). Linux checks
agent: switches NERV to Ubuntu after winfix's r64 bench pass; owed there - the Linux-only test halves (gamelimits an_old_fence_is_upgraded...,
remote server_files_are_never_read_through_a_link_out's no-follow cases), the Linux cargo compile, and a CLEAN cs-r13.so from ls-120r13
40d3bdb8 (the bench one reused its CMake build folder).
## INSTALLS ON HOLD (owner via coordinator, 2026-12-20 ~22:3x): "I don't want to install on my PC until everything is done". Do NOT install r64
(or anything) on the owner's PC, even with all gates and the bench green: finish the gates + bench, report, wait for the coordinator's explicit go.
The standing install pre-authorization is suspended until then.
## install-r64 INSTALL GATE (coordinator, owner's ask): tracks A + B green AND winfix's r64 bench pass reported green (1.1.0 -> r64 -> Update all,
Quick play with mode groups, New career with the new names/crests, Career night 1, auto radar, uninstall 0 extra / 0 missing). A real bench
bug: hold, tell the coordinator. Bench still running when the gates end: wait; ask the coordinator if it's over ~1 h behind.
## **install-r64 cd3944f8c** (cut 21:5x) = r63d + careernames b9791cf83 + d3ec5a6d6 (renames) + winfix c18734807 + edsweep 1720d6484 (Compile
panel says Compiled once b3b00c130 + 7 spec fixes). PC tree = the pin (222 files blob-checked). Helpers unchanged since r63 (c21,
helpers-install-r64.txt). Proof the editor reds predate r63d: the sweep on an install-r63 tree (wt-r63) had the same 19 Chromium + 3 WebKit
(pw-sweepr63s.out / pw-webkitr63w.out). Running from 21:55: inst23 -> pkg23 (installer v14, rollback-c13n -> r63d keep-c13-27c3d30d7
DCBA6495375A), NSIS rel21n, gates f14r23a / f14r23b (editor r23ed.cmd: per-pin outputs pw-*r23s/r23w; stab-fix WebKit --global-timeout), r23vg.
## **install-r63d INSTALLED 2026-12-20 20:40-20:4x** (owner's PC): pkg22 exe DCBA6495375A (27c3d30d7), installer v13, brain r13c 8E0C6E398BCE in
game cstrike/czero; the tester's brain copy FAILED in v13 (winfix renamed the hidden server to hlds-windowless.exe: v13's Up() only knew hlds,
so it never stopped the tester; mp.dll in use, the tester kept the released CAABCE770403) - fixed by hand (fixbrain2.ps1: stop via the window API
appapi.mjs, lay r13c, start; tester now 8E0C6E398BCE), and v13 / post60 now know hlds-windowless + use the window-API fallback. post-r63d.log:
tester running, 8/40 plugins, voice heard both clips, order model as before, careers 46/46 same, Jurassic as before, voice prefs read. amxcmp: all the pin's code but gungame (compile env) and gm_simrec in the game. Gates r22a/b: all green but
the editor sweep (above); voice gate g22 green (Lang out loud 8.6 s n=1, watch). Rollback: rollback-c13m.ps1 -> install 5.
## EDITOR SWEEP RED on r63d (missed by integration since install 4 - EDITOR was logged by time only): sweep 624 passed / 19 failed / 25 skipped,
WebKit 64 / 4 failed (S:\ls-agents\integration\ed13\pw-sweep-install-r63d.out, pw-webkit-install-r63d.out). Compile panel strict-mode ("Compiled
cov_map" twice since ux-c P2 2925b8a1b, in install-r62), Playtest x4 toContain, Teach bots + send, Forget the portals, first-map tour, insights heat
map, skin recolor; WebKit insights x2, studio-steps x2. Coordinator asked. From now on: every gate step's counts read, sweep outputs kept per pin.
careernames d3ec5a6d6 (renames) -> 74fa2edaf.
## NEXT PIN after install-r63d (merged on feat14): careernames-120 b9791cf83 -> d97508180 (Career 2.0 names; gm_botchat leetspeak name match;
order-names-check 0 problems) + winfix-120 c18734807 -> 570b2e349 (uninstall after a 1.1.0 upgrade leaves nothing: navpack_shipped.txt 444
hashes, record-at-write sweep ~35 writers, note_original/note_write for teach-bots + Rotation, LS_VERIFY_NOTE; bench 1.1.0->it->uninstall: 0 extra,
0 missing, 7 changed = the noted CZ navs, identical after Steam verify). Clean merges, 5 i18n checks 0, check-nsis-template 0.
## Practice deagle kills 9 (r22p) vs 36 (r21p) - checked (coordinator): no product bug. A weapon mode's own count (sampled 3/6/12/20 s after the
switch, sfprac.py now records <mode>_quota_own): Execute(9)->AWP 11,11,12,14; ->Deagle 13,14,15,15 - every mode climbs to the saved 15
(global.cfg), Execute's 9 never carries over. The harness's rcon('bot_quota 10') (sfprac.py line 283) raced that ramp (r21 ended at 15 bots,
r22 at 10); it now forces 10 after the 20 s sampling. pkg22 rebuilt from r63d: exe DCBA6495375A; crtgate PASS (old crashes 0xC0000005, app's
vcrt: --version 0, completion 199 ms); r63d NSIS 663E8CE3D09D in wintest, handed to the winfix bench by the coordinator.
## **install-r63d 27c3d30d7** = r63c + navwk-120 ecdfff9cb (hubs.ts: the clicked Create page is current at once while Tools loads - the WebKit
nav-hubs:150 red was a real slow-load bug; new slowed-modules test; owner 34/34 WebKit + Chromium x2). Gate tree synced (2 files); track A
unaffected (UI only); track B's later steps run with it. pkg22 rebuilding from r63d (inst22-r63c.log kept); NSIS reruns with r63d's hubs.ts.
## **install-r63c 06f9ba92e** (cut 15:3x, after install 5) = r63 + r63b (uninstaller box) + cpuai c3087dfe8 + winfix d5f29efd7 (+14188483f) +
ux-a-modes cba950f2d (mode groups); PC tree = the pin (63 changed files blob-checked). Helper sources unchanged since r63: c21 builds reused,
helpers-install-r63c.txt = r63's list. Running: inst22 -> pkg22 (installer v13, same brain r13c; rollback-c13m -> install 5, keep-c13-0b8e6b289
A9B6E439154D); rel21n (NSIS only, r63c src) for the bench's 1.1.0 -> r63c -> uninstall recheck; gates f14r22a (+ crtgate.ps1 with the pin's
vcrt, CRTGATE) / f14r22b; r22vg incl. Cpu with F:\ls-dev\c22\llama-cpu (the CPU llama.cpp + the pin's vcrt 0F885B50/D5E4D9A3/1F2D41C4).
## **Install 5 INSTALLED 2026-12-20 15:17-15:2x** (owner's PC): install-r63 0b8e6b289, exe A9B6E439154D (pkg21), brain r13c 8E0C6E398BCE in tester,
cstrike, czero; helpers from the pin (c21: voice 25D33A3C0825/vk ED0D17B88828, intent 65FBA05D4031/vk 6AACDAE8C7DC, tts 71A861A9AA9B/vk DAD51740D809);
every compiled part rebuilt by the include fix (outdated list had all modes). post-r63.log: tester running, 8/40 plugins, voice heard both clips,
order model leek+nap goto long ; hold (0.641) / none, careers 46/46 same, Jurassic as before (game yes, tester no). amxcmp: tester/game/czero all
the pin's code but gungame (compile env, as before) and gm_simrec in the game (sim tool) - hidenseek/hns_bot_stealth now current. Gates r21a/b:
see the coordinator report (all green but WebKit nav-hubs.spec.ts:150 "short window: the sidebar scrolls", WebKit only, new since r62 - Studios
fold state; to the nav owner, recheck in r63c). Rollback: rollback-c13l.ps1 -> install 4.
## For install-r63c (right after install 5, coordinator): install-r63b d009164a5 (winfix 5bae7ac86: the uninstaller's Put my game back box;
NSIS only, owner's pkg21 unchanged); cpuai-120 c3087dfe8 -> 74466c894 (VC++ 14.44 runtime next to llama-server, helpers.log, stop reasons,
no-microphone, ls-intent AVX2; PC 98/0 + 93/0, bench proof winfix-proof/cpuai-proof.txt; gate S:\ls-agents\cpuai\crtgate.ps1); winfix
14188483f (uninstall leftovers) + its record-at-write-time follow-up (helper of a24d7cbc9550473c7, coming). zp5 6v6: noise (r12 18 rounds/55
kills, r13 15/44); install 5 goes on r13c. CPU-only voice gate c13vCpu21 + capcpu.py (4 CPUs, 4.5 GB job); r63c repoints its chat at a
llama.cpp copy with the pin's vcrt.
## install-r63 brain (coordinator: every shipped brain a clean build): rg13c wiped the intermediates and rebuilt 40d3bdb8 -> F:\ls-dev\r13brain\
brain-r13c.dll 8E0C6E398BCE; .text byte-identical to the incremental 688FA2D035A5 (only .rdata's 24 stamp bytes differ). Installer v12 lays r13c
(v12 now 8EA84B90C943). OWED too: a clean Linux cs-r13.so (the bench build reused its CMake build folder) when Ubuntu is back.
zp5 on zm_ice_attack3 (r21 gate: 1 roundend / 1 kill / stuck 482): A/B r12,r13,r12,r13 = roundend 2,1,3,0 kills 6,5,18,6, stuck 0 each; brainfix:
no r13 change runs in that window (no movers/plans/defuse/people, ZE off, the nav passes BR-1) -> 4 more pairs running (zp5ab2).
## **Install 5 pin install-r63 0b8e6b289** (2026-12-20 10:50) = feat14: sec-fix 034580842, sidecar-fix d5563183e, ux-d 0fcf9ec1a, include fix
3b30133cd, skin guard f7c8e8a59, fence/no-follow 61c9ca7cb + 9845f0cd3, i18n a25bd9f6d + 9b80bec2c, winfix-120 8fa1e9334 -> 8fee77141, ux-d2-120
4d1f4e6e3 -> 0b8e6b289 (clean; all 5 i18n checks 0); brain r13 40d3bdb8 (688FA2D035A5 / cs-r13.so b6a4c72b5bba). PC tree = the pin (91 changed
files checked by git blob sha1). Running: rel21 (all six helpers from the pin -> F:\ls-dev\c21 + helpers-install-r63.txt + NSIS), inst21 ->
pkg21 (installer v12: r13, -OldBrain r12; rollback-c13l -> install 4, keep-c13-1e406c756 ED9780441884, c18/c10 helpers), gates f14r21a/b
(r21vg waits for the helper list). OWED for install-r63 (coordinator: not blocking install 5, before any release): the Linux-only test halves
(an_old_fence_is_upgraded..., server_files_are_never_read_through_a_link_out's no-follow cases) + the Linux cargo compile, when Ubuntu is back.
Winfix's Windows bench proofs run on the VM; a finding there comes as a small delta on top.
## Brain r13 BUILT from ls-120r13 40d3bdb8: Windows F:\ls-dev\r13brain\brain-r13.dll sha256 688fa2d035a56adc... (MSBuild rc 0, incremental);
Linux testbench_ubuntu ~/int-linux/cs-r13.so sha256 b6a4c72b5bba8b94... (glibc_test rc 0, max GLIBC_2.7).
## SEC-H1 through the app's own SSH path (owner-approved temporary key, 2026-12-20 ~10:3x): throwaway ed25519 in F:\ls-dev\tmp\sech1, its
line appended on the bench with from="192.168.68.52" + comment ls-integration-sech1-temp; remote::tests::sec_h1_on_a_real_machine from the PC
(feat14 9845f0cd3 tree): limits Some(nerv); 12/12 PASS (server.cfg / users.ini / inside link read; missing None; the 3 links out Err "Not read:
outside this server's folder"; cat_files Y,N,N,N,Y; console read; console as a link out: nothing; outside unchanged; cleaned up). ensure_fence
put this build's lsjail (5914af59) on - real upgrade path - and dd713677 was put back after. Removed: the authorized_keys line (0 left, the
owner's Mac login still works, file 600), the key folder on the PC, the test folders (0 left); the PC's ssh to the bench is refused again.
(The PC's known_hosts got the bench's host key at an earlier accept-new probe - left, not ours to edit.)
## Brain r13 (2026-12-20 10:2x): ls-120r13 **40d3bdb8** = ls-120r12 de09fc17 + ls-120stabfix ecafab34 (--no-ff; STAB BR-1..BR-13, brainfix's
final head; its own checks on s3 builds of that head: nav crash, plan switching, ride stops, fuzz c1/z1, dustwood, classic - all passed). Built
here from the merged branch: Windows rg13.cmd -> F:\ls-dev\r13brain\brain-r13.dll, Linux ~/int-linux/lbld13.sh -> ~/int-linux/cs-r13.so (brainfix's
brain-s3.dll / cs-s3.so not used). zehuman-jp waits for its owner's ZE word.
## Links in a server folder (coordinator 2026-12-20, decided: stay strict): the app makes none there (only ~/.steam/sdk32/steamclient.so
on a Linux machine, and the local steamclient.so on this computer; every other ln -s/symlink is in tests); stock HLDS has none. Only an owner's
own links reach the reads: out of the folder refused everywhere, inside refused on "Cannot" hosts. No in-folder link following added.
## Unfenced reads hardened (coordinator 2026-12-20): 9845f0cd3 - on a machine without the fence (gamelimits::of None: "Cannot"/"Odd")
read_in and cat_files are NOFOLLOW_READ_PY (dir_fd + O_NOFOLLOW from loner-strike/ down, every part; refused at the open, no look-then-read),
never sudo/systemd-run/lsjail. A link inside the folder is refused there too (only fenced machines follow one). Tests: reads_without_the_fence_
never_look_then_read + Linux cases in server_files_are_never_read_through_a_link_out (incl. a server folder that's itself a link); PC remote::
gamelimits:: 34/0. Bench (testbench_ubuntu, 17 commands from the build's builders, run directly for the no-fence half; this build's lsjail laid
for the fenced half, dd713677 put back): all PASS - nofence server.cfg/users.ini read, nothing.cfg 44, listenserver.cfg (link inside),
mapcycle.txt, motd.txt, out/x.cfg exit 45, cat Y,N,N,N,N, no SECRET, nothing left. Cannot hosts are rare: the hosting setup itself refuses
without passwordless sudo (remote.rs setup "sudo -n true || fail"); they come only from systemd < 245, sudo taken away later, or an odd home.
## Fence upgrade (coordinator 2026-12-20): ensure_fence already compares the machine's lsjail with this version's by sha256 and puts it in
again when it differs, then compares again (not only when missing); a failed install is an Err from `of`, so every command/read for that
machine is refused with "Couldn't put the game's fence on the machine (...)", never run unfenced. Cannot-machines (no systemd-run / no
passwordless sudo) run as before 1.2 by design (logged); their read scripts still refuse links out by realpath. 61c9ca7cb: fence_sh() /
fence_answer() split out, test an_old_fence_is_upgraded_and_a_failed_install_refuses (shape everywhere; on Linux runs the script on a folder
of its own: old -> upgraded, missing -> put in, current -> 0 without writing, sudo refused -> non-zero and the old one untouched) - PC 7/0,
its Linux half at the next pin's Linux gate. Bench (testbench_ubuntu, the real Dec 13 dd713677 fence, the build's own fence_sh): sudo
refused -> exit 1 "sudo: a password is required", fence untouched; as the app runs it -> exit 0, 5914af59; again -> 0, not rewritten;
dd713677 put back.
## SEC-H1 command-level bench proof (2026-12-20 03:2x, testbench_ubuntu nerv): feat14 8a6b98de0's own builders (remote::tests::
sec_h1_bench_commands, #[ignore], on the PC: 9 commands + the fence) run by scripts/sech1-proof.sh over the Mac's ssh. The bench's lsjail
(Dec 13, dd713677) differed from this build's (5914af59): laid with the app's own install script (as ensure_fence does), the old one put
back after. PASS all: server.cfg / users.ini / a link inside read; a missing file exit 44; mapcycle.txt -> the other server's lsrcon.cfg,
motd.txt -> a file outside every server, out/x.cfg through a folder link: exit 45 "Not read: outside this server's folder"; cat_files
Y,N,N,N,Y; console read, and as a link out: nothing; no SECRET anywhere; nothing left behind. setup::/remote::/gamelimits:: 80/0 (incl.
a_compiled_part_is_outdated_when_a_shared_include_changes). sec_h1_on_a_real_machine (the app's own SSH path) waits for the owner's OK on a
temporary bench key (coordinator asks in the morning).
## NEXT PIN (coordinator 2026-12-20) waits for: brain r13 (ls-120stabfix + zehuman-jp only if its ZE checks pass), winfix-120 (new agent:
CS+CZ setup pick, no visible hlds console, firewall prompt, 1 GB server download heads-up + progress, uninstall puts the game back + removes
firewall rules, in-place upgrade dialog, interrupted-setup notice; from the Windows bench r62 run, ~/loner-strike-bench/WINBENCH-2.0-r62.md),
and the Ubuntu bench back for sec-fix's Linux check. Already on feat14: sec-fix 034580842, sidecar-fix d5563183e, ux-d 0fcf9ec1a, include fix
3b30133cd, skin guard f7c8e8a59, test-only wkclip/secl4test/uxcskin, i18n a25bd9f6d + 9b80bec2c. Its gates: g13a (with the i18n checks),
ghash, gn13, fake + bots + hostux + ux-c + career specs (Chromium + WebKit), voice gate with helpers-<pin>.txt, ZE/ZP regs on r13, nights,
Linux compile + sec-fix Linux-host reads on testbench_ubuntu.
## Voice gate rule (coordinator 2026-12-20): F:\ls-dev\c13\vgx.ps1 now takes -Helpers <helpers-<pin>.txt> and runs hhash.ps1 before the bench:
every "exe" its config starts hashed against the pin's own ls-voice(-vk)/ls-tts(-vk)/ls-intent(-vk) builds (OK / DIFFERENT / not in the list;
llama-server printed as not ours); a difference or no list = exit 7, not run (old runner kept as vgx-before-helpers.ps1). helpers-install-r62.txt
= c18 voice/tts + c10 intent. Checked: g20's configs HELPERS OK, g16's (c13v*11) DIFFERENT ls-voice-vk 5FE53EBAB759 / ls-tts-vk 1141DFB29D2E.
Each new pin: write helpers-<pin>.txt from the pin's own helper builds, then the gate.
## Voice gate g20 after install 4 (02:29-02:52, tester stopped, GPU lock): the INSTALLED ls-voice-vk 9BE490EF33FB / ls-tts-vk 737B37C1FE8C /
ls-intent-vk (configs c13v*20.json; g16 had run c13's older F:\ls-dev\c13 builds), plugins amxx123 (GHASH OK), brain r12. Every clip heard
(Mg 24/24, Bog 20/20, Rnog 17/17, Lang 4/4; Whisper medians 226-246 ms, as g16's 212-300), none without a bot voice or chat after it.
Mg acks said 9 typed 1 none 0, questions 8 heard / 5 replied; Bog 15 said / 0 none; Rnog said 7 typed 6 none 1 (o_everybody_come's 2nd time:
understood, a bot chat 2.2 s and voice 3.0 s after, not counted as the ack - g16 had none 0 there); Lang 3 answered out loud in 1.75 s.
## Next pin, on feat14: 3b30133cd setup::shipped_version - a part that compiles (catalog "compile") also hashes plugins/scripting/include,
every mods/*/addons/amxmodx/scripting/include and the compiler's pin (compiler_version: AMXX_BASE + _LINUX); the core also the mods'
include folders + compiler; test a_compiled_part_is_outdated_when_a_shared_include_changes. Lang files are runtime (register_dictionary),
not compiled in. Not changed: foundation_version leaves out AMX Mod X/Metamod (a pin bump of either alone isn't re-laid; changing it needs
a LINUX_FOUNDATIONS entry - told the coordinator). f7c8e8a59 skin Publish guard. PC tree wt-120lf synced to 3b30133cd (TREE-AT.txt).
## **Install 4 INSTALLED 2026-12-20 02:16-02:24** (owner's PC): **install-r62 1e406c756**, exe ED978044188435A6 (pkg18), brain r12
67C7A8339A28 in tester, game cstrike and czero; ls-voice/-vk, ls-tts/-vk from r62 (c18), ls-intent(-vk) c10; INSTALLEND 0. post60
(post-r62.log): tester restarted, 8 metamod / 40 amxx plugins running, voice prefs read, order model "leek and nap go long and wait for me
there" -> leek+nap: goto long ; leek+nap: hold (0.641), "what a nice day it is" -> none; ls-voice files test right; Career saves 46/46 the
same; Jurassic sounds in the game, not in the tester (as install 3). Plugins (amxcmp.py: compiled code+data, the debug part names the compile
folder): tester 180, game 181, czero 180 the same as the pin's builds, except hidenseek/hns_bot_stealth in tester + game cstrike (compiled
12-15 against an older ls_cmd.inc: a mode's update fingerprint, setup::shipped_version, hashes only mods/<mode> + its catalog entry, not the
shared plugins/scripting/include it compiles with - an updater bug, czero's fresh copies match), gungame everywhere (compile environment;
czero's was compiled today from r62) and gm_simrec in the game (a sim tool, not in plugins.ini). Rollback: rollback-c13k.ps1 -> install 3.
## Install 4 package + bench installer (2026-12-20 00:07-): inst18 builds pkg18 from install-r62 (SOURCE18.txt, inst-c13\src); installer
F:\ls-dev\install-c13-v11.ps1 (brain r12 67C7A8339A28, -OldBrain = r11b), rollback-c13k.ps1 -> install 3 (keep-c13-1598c05d5, exe B6360FAC9A66),
do-install-r60.cmd / careers60.ps1. Bench (Windows VM, owner OK): rel18 = NSIS installer from install-r62 in S:\ls-agents\integration\rel18
(sidecars voice/voice-vk/tts/tts-vk rebuilt from r62; intent/playitd as rel13; version set to 2.0.0 by --config for the bench only - the
tree says 1.1.0 until the release bump). 1.1.0's released setup copied to S:\ls-agents\wintest (sha256 6FD3308EEF76...). Note: a fresh
install fetches the released brain ls30 (foundation.rs), not r12, until the brain release is cut.
Built: pkg18 exe ED978044188435A6... (INST18END 0); v11 4E4623D4886E...; rel18 Loner-Strike_2.0.0_x64-setup.exe BE3E7D8E4334074F...
(112569851 B, in wintest as ...-r62-1e406c756.exe; first try failed on resources\linux placeholders, added as rel13 had them). Found: installs 3/4
laid 12-16 ls-voice/ls-tts builds (no 52f41fdeb, the first-hour Instant panic fix): stage18 now lays rel18's r62-built ones (F:\ls-dev\c18:
voice B7C26FD001FA, voice-vk 9BE490EF33FB, tts D226D37BB020, tts-vk 737B37C1FE8C); rollback-c13k lays install 3's back (now D50A1C75EA3B).
side18 on r62: tts 24/0, voice 38/0. r18re: stab-fix 71 / wk 70+1 skip, uxc-wk 32, hostux-wk 216 + 1 red (WebKit can't grant clipboard
permissions): test-only fix wkclip-120 b8570f227, WebKit 6/6 Chromium 12/12 - merge into feat14 after the install. f14r19: G13A 0, GHASH OK,
gn13 TESTS 2540/0 (MCP coverage, questions, nights), Playwright parts running.
## **Install 4 pin install-r62 1e406c756** = r61 + the 5 Windows test fixes 920d47cd2 + ux-c f6013e36b (plugins-share-io: Import under More;
left-out-banner ignores WebKit's cut-off-fetch reports) + ux-a adb7d320a (bot-unsaved clicks a Play row; BotVoices.tsx: a voices reply without
pack/live no longer crashes the Bots page - a real-app fix) + ux-b 9eac6a43d (hostux-scope closes its sheet by its button; 10 s action timeout).
r61's final gates: track A all green (cargo 2535 + those 5, fixed: 5/5; ghash OK; ZE/ZP: humans out on dustwood and glacial at 320; Practice; SUGDEAD,
nights incl. Quick-play 11 era picks, HELD - PL-1 on merged plugins - and COOPCOACH pass); track B: 5 reds fixed above, 3 harness slips rerun (r18re).
Final delta f14r19 on r62 (g13a, ghash, gn13, fake suite, bots.config, the fixed specs in Chromium and WebKit). The practice copy's stale
gm_tactics: sugdead.py's cleanup, fixed (restores amxx123's).
## **Install 4 FINAL pin install-r61 afe90aace** (everything merged): + stab-fix-career **40b559721** clean (COOP-1 Coach host's co-op, TO-1
Timeout in round 1, STAB-C1 photos on import, HC-1/HC-2, IA-1 fund week, C2/CALL-1 can_call (a friend's player never the bot caller), C3-C8, PPL-1
people line, CUT-1; its career:: 431/0, career specs 624, local_coop_coach_real) + MCP fixes c41345d15/afe90aace (compile/start's install_if_can and
installIfCan shown and asked like install: the r60i run's every_question test caught it). The r60i passes (f14r16/17) were stopped for this final
round. Final gates f14r18a (g13a; every gate copy laid from amxx123 + brain r12, ghash logged; selftests, ls_sites; gn13 full cargo + MCP + night;
regzez; Practice; the Practice dead-caller check on amxx123; person16 all nights; personh held bench; personcc co-op Coach host; then the quiet voice
gate g16) and f14r18b (pw13; bots.config both widths; botchat/bot-unsaved/creator/left-out/r4b15/global-look/onboarding/sexpick/czpass; hostux
LS_SPECS=all, ux-c, stab-fix, overlay; WebKit play-wk, configs, overlay, hostux, ux-c; editor sweep r18ed; gen-reference --check).
## Brain r12 gates (f14r15, on install-r60d's plugins, 17:36-19:58): regzez clean (no error logs; dustwood humans out, glacial zombies won, ZM 0%,
ZP5 0.3%, 1 round each); Practice as install 3 (no refusals, no amx errors); nights: co-op, Coach, bench, inferno 0, Quick-play local_nights_real 101
(0 era picks: the night's log not flushed and a 60 s window - not r12: the bombstall agent's bench run of cs-r12.so picked; test fixed b763b5b0f +
a8cf8d091, rerun owed); voice gate g15 on r12 + every merged plugin (ghash: aisrv plugins OK; each run's brain line r12 67C7A8339A28): none silent -
Mg 14 heard / 12 said, Bog 18 / 16 said + 2 typed, Rnog 15 / 8 said + 2 typed, Lang none. Post-merge rechecks f14r17 (after r16's plugin build on
r60i): personh (held bench night, merged gm_tactics), ghash, personn (Quick-play night), the Practice dead-caller check with amxx123's gm_tactics.
## Install 4: stab-fix-plugins-120 **4deede779** merged clean (PL-1 career_caller living only again - the dead-caller hold back, overrule over a dead
caller still answered and counted, N-08 kept; PL-4 held line only by that bot (userid); PL-2 base.cfg immunity 0 + ls_heal_slot 1; PL-3 hidden saved
rows dropped; PL-5 mic spam/sounds/voice off ends a run; PL-6 people buffers 1024; PL-7 BB levels; PL-8 ls_turret_config; PL-9 DM no-guns fallback;
PL-10 SH XP table; [call_plant]/[call_hunt] for r12's ls_call_t in every language; its selftests people 32, botvoice 40, botchat 1492) -> **install-r60i
c91c41ae6** (also local tests' log flush b763b5b0f). Owed on it: the held-suggestion bench night + Practice dead-caller check on the merged plugins
(ghash first).
## Install 4: ux-a follow-up 359be18ae (Library's remembered Bot people/Bot chat opens in Play) -> 1a59e7233; stab-fix-app-120 **b08d35d65** merged
clean (14 commits: H1 remote read_in/write_in for Linux tables, M2 table edits to the machine and the copy here, M1/UI-01 mode-tables in
about_the_server + control::rules Admins only, L3 GDK_BACKEND out of child processes, L4 soundboard push only with gm_botvoice + mic spam on and
backoff, L5 join hint, L1/L2 mapcopy slot order and giving way, UI-02..06; its tests 9/9 cargo + 6/6 Playwright failed with fixes reverted; stab-fix
config 71/71 Chromium, WebKit 20) -> **install-r60h 039f5adcc**. The pending f14r16 pass now runs the whole crate and tests/stab-fix.config.ts too.
## Install 4: ux-a-120 **7a1f65d70** merged clean (UX audit A: Jump to finds single settings via src/jumpIndex.json, Bots' list groups,
the overlay's Round row, the Play hub grouped with Bot people/Bot chat beside Bots; UI only; its specs 31 + the touched ones green) -> **install-r60g
aff7ee803**; the f14r16 pass (synced to r60g) adds tests/bots.config.ts both widths (ux-a's five specs, jump-index ~5.6 min large only). Merge note:
jump-index.spec fails when a later merge adds or removes a setting row - rerun it with LS_WRITE_JUMP_INDEX=1, read the diff, commit.
## Gate rule from here on (coordinator, after PL-1): every gate runs the merged pin's own build output, never a branch's binaries. Before the final
install-4 gates, F:\ls-dev\c13\ghash.ps1 -Pin <pin> -Brain <dll> [-Exe <pkg exe>] checks every amxx (against F:\ls-dev\amxx123, built by g13a
from the merged tree), mp.dll and the package exe in each gate copy (zz-upd, practice, aisrv, nights game, co-op server) and goes in the gate log.
First run (r60d): zz-upd, practice, nights, co-op all OK; aisrv DIFFERENT - the voice gates only laid gm_botchat/botvoice/people/extras, so g13
(install 2) and g14 (install 3) ran 33 older plugins beside them; r15vg.cmd now lays every merged plugin and logs ghash first. Rechecks owed:
install 3's held-suggestion bench night and the Practice sugdead check (both ran sugdead's own gm_tactics.amxx) - again on the merged plugins once
stab-fix-plugins (PL-1) lands. **Owner's install notes: install 3 (on the PC now) has the dead-caller regression (a suggestion to a dead caller is
answered at once, not held); install 4 fixes it.**
## Install 4 also waits for (coordinator): stab-fix-app-120 (modetables remote writes, mode tables on shared servers, keeping remote edits,
auto-copy and setup-slot issues, GDK leaking to child processes, the soundboard push, the mic-spam UI), stab-fix-career-120 (co-op with a Coach
host, photos on import, HC-1, the Needs you fund check, Timeout in round 1, the lows), stab-fix-plugins-120 (PL-1: the dead-caller hold my install-3
merge fbc4048e7 lost - career-nights' N-06 made career_caller() take a dead caller, so sugdead's "down" path never runs; base.cfg immunity, the ZE
endless-rounds reset, the people line length; gm_botchat lines for bombstall's ls_call_t plant/hunt), and ux-a-120 (find any setting, Bots' list
groups, overlay round controls, Play hub grouping). The final install-4 gates run on the tree with all of them merged.
## Install 4: ux-c-120 **36981add9** merged (11 commits, creator UX audit C; Rust too: StartReq.install_if_can, GET /api/tools/doctor/<map>/bots in
MCP, drafts.rs skins, classes.rs Crawler starter) -> **install-r60f 95ccab373**. Its delta pass f14r16 (plugins + tsc, tools::/mcp:: + MCP coverage and
questions, the fake suite, hostux + ux-c in Chromium and WebKit, the editor sweep with ux-c's updated specs, gen-reference --check) waits for the r12
nights to end before the tree is synced (SYNCED60F), so no night recompiles outside a slot. r60d delta pass: green - fake suite 1150 + the 12 deck
known, overlay 8/8 Chromium (browsers F:\ls-career\pw) and 8/8 WebKit, rotation/extras/career-archive 24/24. r12 regzez (1 round each): dustwood
humans out 1 (stuck 22%), glacial zombies won (stuck 7%), ZM 0%, ZP5 0.3%, no error logs.
## Install 4: ux-b-120 **6e3d0bd11** merged clean (host UX audit B: not-answering header/top bar + red trouble dots, P1 Overview status card,
P2 stopped local server set up before start, P5 whose settings + GameBanana Install target, P6 ZE/BR missing maps + Rotation opens on the playing
mode, P8 GameBanana plugins pointer; UI only, its tsc clean, hostux.config LS_SPECS=all 432 passed) -> **install-r60e 1586178fa**. UI delta pass:
tsc, hostux.config (Chromium) + the fake suite, WebKit on its specs.
## Install 4 waits for UX audits (coordinator, owner approved): ux-c-120 (creator tools: the editor's compile "next steps" strip, one button set
across the studios, the .bsp start card, a Ready-for-bots checklist, ZP-aware hints, Publish offering every kind, tool naming; fixes: Publish needing
Playtest first, Playtest not saving, Skin Studio recovery and Ctrl+S, Game Mode Studio's Publish), then UX audit B (host) and A's picks. Plan: a UI delta
pass when each lands - tsc, the fake suite + the touched specs, WebKit on the touched specs (and the editor sweep for the editor/studio ones).
## Queued for install 4: wktest-120 **2cedbbea8** (integration, test-only): career-looks/-ux/-team's software WebGL launch flags for Chromium only
(given to WebKit they forced a fresh WebKit launch that hung at play-wk test 372, career-ux:57, in install 3's run). Check: tsc + those specs in
Chromium and WebKit. srvmaps-120 a268efb57 + 1ef12e4a2 (helper; rotation maps copied when the host turns a mode on / saves a rotation, local
servers only; + d1073e5ef: the in-game switch (status.json watch, once a switch) and crashing maps (zm_halloween, kz_urban) hidden and refused
everywhere, hidden_maps.txt in game; its cargo 311 (2 pyrandom = no Python), Playwright 70/70, tsc OK).
## Brain **r12** built from ls-120r12 **de09fc17** (~/regamedll-feat14; r11b 710a4dc6 + zehuman bc5e3768 + modecvars c7f35d29 + bombstall 0b7ace4d,
each --no-ff, all clean; bombstall: T bots stalling with an idle person on the bomb, new cvar bot_ls_afk_play default 1; CTs hunt the quiet last Ts
after 15 s). Windows: F:\ls-dev\c13\rg12.cmd -> F:\ls-dev\r12brain\brain-r12.dll; Linux: testbench_ubuntu ~/int-linux/rg12 (ls-rgd11:outpost).
Built: Windows **brain-r12.dll 67C7A8339A28**; Linux **cs-r12.so 8C9CEC2C6FB5** (~/int-linux/cs-r12.so, glibc_test 0). Brain gates f14r15
(regzez r12 on r60d's plugins, Practice, the nights, voice gate g15).
## Queued for install 4: brain line **r12** = ls-120r11b 710a4dc6 + ls-120zehuman (**bc5e3768 final** with the dustwood boarding fix: dustwood 320 humans out 8/12, was 0/20; new cvar bot_ls_ride_ferry_edge
default 1; a jurassicpark4 ladder-queue fix may follow - take it if it lands before bombstall is final; was 52559279: ZE human rear guard bot_ls_ze_cover 2,
bot_ls_ze_guard 0.2; zombies crouch into fire bot_ls_zp_duck 1; glacial at 320 humans out 12/16 rounds, was 4/17; dustwood platform fix to come on the
same branch, new head from the coordinator) + ls-120bombstall (64b811c8 trial, final to come: T bots stalling on a dropped bomb or an idle person with it) + ls-120modecvars **c7f35d29** (off r11b; mp_ls_buy_armor, mp_ls_he/flash/smoke_carry; its builds mp.dll 7acc6595c176, cs.so 1e4bcf0a042d; the old
text buy menu, autobuy and rebuy go through the same HasRestrictItem path, not tested end to end: a real-client check on the owner list). Windows + Linux builds and the brain
gates; app side modes-settings-120 (gm_ze, gm_laststand, gamemodes MODE_GAME_CVARS).
## Queued for install 4: overlay-audit-120 **e0f0725b0** (final: F9 on a pinned overlay clickable at once; cargo 107/107, career-overlay 8/8
Chromium - WebKit not rerun: put career-overlay in the install-4 WebKit run. Was 332d07576 / 34c9de30e; adds borderless by default for new Windows installs, Linux on Wayland through
XWayland - GDK_BACKEND=x11, LS_WAYLAND=1 opts out - and a pin with click-through; cargo 107/0, overlay spec 8/8 Chromium + WebKit; the Wayland code
compiles on Linux only: the install-4 Linux build is its first compile; one more commit to come: F9 on a pinned overlay clickable at once). Before: overlay key on joined and co-op servers (a secret console line), Join launches
like Play, focus back before hide, Esc / Alt+F4 / click / Alt-Tab close it, stale F9 requests dropped, the F9 hint for new players, both security fixes
(the join game allowlist, the per-install secret). cargo overlay::/servers::/control:: 88/0, tsc clean, gm_extras compiles, career-overlay.spec 8/8
Chromium + WebKit (tests/overlay.config.ts). Still to do (coordinator): a real Windows run (fullscreen/borderless/windowed) on testbench_win.
## Queued for install 4: rehlds-ls11-120 **1b8ed12f3** (on feat14 b2ffc09ef): foundation.rs REHLDS -> 3.15.0.896-ls11 (GitHub release zip
+ dl.lonerstrike.com, sha256 9ba40c48...fd2 checked on both; ls10 stays on the mirror), new LINUX_FOUNDATIONS entry 741d8ce29ba40c4829745559, the
c7-c10 ls10 entry kept for put-backs. Its gates: the_current_linux_foundation_is_known and the ignored pinned_rehlds_downloads_with_both_engines.
## **Install 3 INSTALLED 2026-12-19 14:51-15:0x** (owner's PC): **install-r59c 1598c05d5** (install-r59 + r59tests 23f552207 + alive-count
a48b55a14 + cb739b640 live_fail one-left check + the botchat fixtures), exe **B6360FAC9A66** (pkg17), brain r11b A267B5E141D0 unchanged in
cstrike, czero and the tester; tester restarted, 40/40 plugins; voice programs transcribe; Careers 46 files identical; Jurassic sounds in the game
(the tester has no ze_jurassicpark4 bsp: srvmaps-120, install 4). Gates: A cargo 2481 + 5 known, MCP 0, regzez clean, Practice as install 2;
B Chromium green, WebKit configs green, editor 163/0 (WebKit: play-wk test 372 harness hang -> wktest-120; career-hint known; skin-recolor network
flake); C nights/co-op/bench/inferno 0, Coach 0 on rerun (run 1: T side stalled, after-install queue); D alive: plugins 152/0 fail, selftest
1484/0, botchat/feel/fixtures cargo, botchat/bot-unsaved specs, voice gate g14 none silent. Rollback **F:\ls-dev\rollback-c13j.ps1**.
Owner notes: ZE zombie speed 320 (+20 humans) by default: humans escape less until install 4's brain line.
## Install 3 (integration, 2026-12-19 11:40-): merged into feat14 (--no-ff): career-nights 1e47fae2f, webkit-r2 59f52002b, voice-share
ef0625398, career-ia 68c61bfb2 (conflicts: export/transfer texts kept feat14's - the scrapbook/recordings/site go with the file now, bundle.rs;
Team.tsx keeps LooksButton, drops StatsExport), hobbies 6e2ea7d9e, timeout-ui 0fa351fad, sugdead 3b2023de8 (conflict: N-08 TAC_NO_PLAN and
TAC_CALLER_DOWN both kept), ze-speed e50571a93, chatlabels2 e4fe4e0a0 (test-only); careercaller already in (e01d201f2). **Pin install-r59
4d9f42a79.** alive-count a48b55a14 to come on top when its selftest is green. Gates f14r13a/b/c (scripts in F:\ls-dev\c13): g13a clean (152
plugins, 0 fail; tsc 0); selftests gm_botchat 1462/0, people 30/0; ml fallback as install 2; ls_sites as expected. Package: inst17/stage17,
installer F:\ls-dev\install-c13-v10.ps1, do-install-r59.cmd, post59.ps1; rollback **rollback-c13j.ps1** -> b547ad3ae / D9B01F6B0C62 / r11b
(keep-c13-b547ad3ae). Owner's install notes: ze-speed's zombie speed 320 means humans escape less until the zechase brain line (install 4).
Later (install 4): zechase ZE brain line, career-growth-120, hardcore-120, srvmaps-120 if it misses install 3 (rotation maps copied when a
mode is turned on / its rotation saved, local servers only; remote: list + Copy them; navs kept).
## **Install 2 INSTALLED 2026-12-19 11:25-11:33** (owner's PC): **install-r58d b547ad3ae** = install-r58c + careercaller-120 06c5e8937 (New
career's bot caller from the five; a benched/gone caller handed to the best of the five or you, saved + #clan; never a dropped caller line).
exe **D9B01F6B0C62** (pkg16), brain **r11b A267B5E141D0** in cstrike, czero and the tester; tester restarted, 40/40 plugins, voice
programs transcribe, orders on the GPU, Careers 46 files identical, Jurassic sounds in the game (the tester has no ze_jurassicpark4 bsp, so
none there, as before). Gates: track B Chromium green (deck 12 = known), WebKit-only reds non-blocking; career Rust 401/0, career specs
(13 files, 2 widths) 326/0; bench night PASS (taken, timeout, pause); voice gate g13 clean; dustwood = noise. Rollback:
F:\ls-dev\rollback-c13i.ps1 (-> 3a0682342 / AFDECA7767E0 / r8). Logs: F:\ls-dev\c13\install-r58.log, post58.log.
## Install 2 (integration, 2026-12-19 10:45): pin **install-r58c 9b8b62364** (install-r58b a0b849a7b + chatlabels2 352f7bbdb; the extra commits are
cfg(test) localrun only, exe unchanged), brain r11b A267B5E141D0, no config switch. Dustwood "regression" = noise: bisect on zz-upd, 1 round an arm,
stuck share r8 15/11.7/29.5%, r11b 51/18.3/18.3%, switches off 18-31% (zp_chase 22.6, path_short 20.6, stuck_nobody 24.0, ze_off 256 18.3,
hide_repath 30.7); dlls 2F39B760C85F/A267B5E141D0 verified, no cfg sets the switches (live cvars F:\ls-dev\tmp\zedb-cvars-v5.txt). 3-round
baseline queued in audit4/AFTER-INSTALL-QUEUE.md. Package: inst16.cmd -> pkg16 (SOURCE16), stage16.ps1, installer v9 = F:\ls-dev\install-c13.ps1
(v8 kept as install-c13-v8.ps1), do-install-r58.cmd (guard -NoStop) + careers58.ps1, post58.ps1 (+ Jurassic sounds). Rollback:
**F:\ls-dev\rollback-c13i.ps1** -> 3a0682342 / exe AFDECA7767E0 (F:\ls-dev\keep-c13-3a0682342) / r8, backup in backup-c13i.txt.
Bench night (local_bench_real): timeout + pause + unpause pass; "taken" failed on test timing (suggestions at round end to a dead caller,
one lost the trust roll) - chatlabels2-120 7e652132a (test-only) suggests 9 s into the next round with gm_career_trust 100; rerun pending.
## Queued for install 3: ze-speed-120 **e50571a93** (on ca338c5e0; adds gm_ze_release off, gm_ze_late_zombie off, gm_ze_first_health 10000,
gm_ze_knockback_duck 0.25x = ZP5's now - all today's behavior by default; settings_tools_follow_the_table + saved:: ran on the commit before the
docs-only amend: rerun both after the merge). ca338c5e0 (off feat14): gm_ze_zombie_speed (default 320) and gm_ze_human_speed_bonus (+20) on the
Rules page, sv_maxspeed guarded; settings_tools_follow_the_table, saved:: 6/6; 4 new English-only strings. Needs the zechase agent's companion
brain line (the human bots' cover rule assumes humans outrun zombies): install 3 takes both together, never ze-speed alone.
## Queued for install 3: sugdead-120 **f46bd407c + c6b0c2b90** (off feat14): gm_tactics holds a suggestion to a dead Career caller for the next
round (he answers it then; TAC_CALLER_DOWN tells the person at once, neutral wording), overrule clears it and counts over a dead caller.
Practice-copy check: held + answered by the counters and log; the team-chat answer shown on the real-copy bench night (LS_BENCH_HELD=1,
chatlabels2-120 17d26358f).
## Queued for install 3: hobbies-120 **final 6e2ea7d9e** (rebased onto feat14 3873f31e7, so it has chatlabels2's labels): 123 hobbies with
region/age weights, the churn fix, 730 new English lines; gm_people 30/0, gm_botchat 1472/0, tools::people 23, tools::botchat 12. Rerun after the
merge: botchat.spec and bot-unsaved.spec (passed before the final rebase only). server.json's 14 new micspam.* keys = the 14 Msg keys in
botvoice/micspam.rs, same English (the base copy lacked them); separate from chatlabels2's chatlines micspam_* labels + botchat.rs micSpam group,
which hobbies keeps (7 labels). Layout: German word box below 1280 px drops to a second row under the name (labeled "In German", Rename/Remove
beside it) - checked the agent's b6 shots at 820/1024: even rows, sliders aligned, reads tidily; no fix.
## Queued for install 3: timeout-ui-120 (integration's): the overlay's Timeout said "called" even after the match ended (gm_scrim refuses it
outside a live match, its chat line only in game) - now refused with the reason (scrim live_now, test a_timeout_only_in_a_live_match).
Career "you as the caller" while coaching: not a bug - the overlay's button is "Call" then (lets do X, the plan straight), "Suggest" only with a
bot caller; typed "suggest X" without a bot caller does nothing (gm_tactics: the DO words call it).
## Queued for install 3: career-ia-120 **final 68c61bfb2** (off 0e8e37750: the six approved Career IA changes + F-10, F-27, F-28; last commit the fund
wording; tsc, i18n clean; 27 career-ia/career-r5 specs pass in Chromium; its 8 other failures fail on feat14 without it too). Fund text overlap with
career-r5b-120: r5b owns the Fund page's "If it hits $0" line (K-15), career-ia the New note, Needs you and Help - read the merged wording together.
## Queued for install 3: voice-share-120 **final ef0625398** (gm_botvoice: timeout pause schedule, pack phrases while the model is slow, chat lines wait
up to 6 s adaptively, acks quick; ls-tts --wait 6500 with TTS_CEILING_MS, local and Linux setup; gm_botchat "go goose" selftest deterministic;
gm_botvoice 35/0, gm_botchat 1462/0, botvoice:: 48/0). gm_botvoice needs the newer gm_people (people_voice): build both from the same head (g13a does).
Install 3's voice gate with the owner's tester stopped, as for install 2.
## Queued for install 3: webkit-r2-120 **final 59f52002b** (ui-r5's Skip-to-page made the main area focusable for good, which in WebKit stole click focus:
Bot people side-nav click and the map picker's switch; now focusable only for the skip jump, Skip-to-page a button, pickers keep open when focus moves
inside them; K-27 and career-looks:328 test-only). Install 3 = career-nights, hobbies, voice-share, alive, career-ia, webkit-r2 (career-ia moved here
from install 2: install 2 stays install-r58 fdc01ed1e). Earlier note: a real app fix (the editor's key handlers registered too late in
WebKit: K right after a new map did nothing on Mac/Linux - B-W2's cause) + WebKit test fixes. Known WebKit reds being worked on (if the post-install
full WebKit run shows them): career-r5b K-27 (null request body, maybe real for Mac imports), play-maps:18, side-nav:141, career-looks:328.

## Queued for install 3 (not in f14r12 / install-r58): career-nights-120 1e47fae2f (13 commits: team keeper + voided mixed rounds N-01, rejoin,
recordings, plan line, simrec fixes; gm_scrim, gm_simrec, gm_tactics + 2 more recompiled; career 403, 290 Career specs). Its rig F:\ls-careernights
(night scripts reusable for an N-01 rejoin night) can go after my gate. **N-01's root cause is in ReHLDS: ls-bot-steamdrop 9961a36 (~/rehlds-botdrop)**
- shipping it needs an ls11 engine release + the pin in setup/foundation.rs (the owner's call); testable on the rig engine only, the pinned engine
stays. Second install pins: install-r58 fdc01ed1e (+ career-ia-120 when its hash lands, then a Career-spec rerun).

## INSTALLED 2026-12-19 06:28-06:33 on the PC: **first install = install-r57 3a0682342** (f14r11-gated head), exe **AFDECA7767E0**, brain **ls-120r8 05ac64d7 =
2F39B760C85F** in cstrike, czero (Z-11: czero's 15 components re-laid by setup, gm_botchat 06:31) and the tester. install-c13.ps1 = v8 (v7 kept as
install-c13-v7.ps1). Backup in backup-c13h.txt. Tester restarted (post57): r8 in use, meta 9/9, amxx 40/40; ls-voice heard both clips right
(~0.75 s); orders big downloaded on the GPU; the app's helpers up (llama-server light v5, tts-vk, intent-vk, voice-vk). Career saves: 46 files,
all hashes as before (careers-before-r57.txt). Rollback: rollback-c13h.ps1 -> 54fdbdfd1 / E89D0EF3FE6E / r6 (czero too).

## f14r11 (first install, install-r57) results, 00:11-06:09 + reruns
- cargo (gn13again) 2405 / 5 known + 2 botchat -> fixed (chatlabels, 12/0); MCP cov/questions/night 0. selftests gm_botchat 1462/0, people 25/0;
  mltest: de/ru get English for the 3 en-only gm_scrim keys, only a missing key shows ML_NOTFOUND. Plugins 0 fail, tsc 0.
- Chromium: fake 1068 / 12 deck (known); deck, walk 75, site 26; bots.config 990 / 12 deck + server-bot-voices x11 and server-sections "old ways
  in" at small (pass 25/25 alone: order/load flake); botchat, bot-unsaved, creator-tools, r4b15, global-look, onboarding, sexpick green; left-out
  Class Studio at small: the test ("+ New" in the header there) -> lofix-120 3a0682342 (4/4); editor sweep 149 / 0.
- WebKit reds (Chromium versions pass; to fix for the second install): play-pickers.spec.ts:59 "Bot style...", winbench-c13-editor.spec.ts:82
  B-W2 (not the sheet fade: my wait is there), bots-tabs.spec.ts:141 Try it (webkit-tryit-120), career-feel.spec.ts:113 (test-fixes-120);
  flaky in the full WebKit fake run only: bots-tabs:115, career-hint:34, play-page:67. left-out WebKit 2/2.
- Practice r11p: rethrow/back ok, weapon modes clean, no refusals. Death -> restart (harness: the stand-in isn't "joined", so ClientKill/kill do
  nothing; sf_kill now Ham_TakeDamage): Retakes death 06:23:00 -> Round_Start 06:23:03 (3 s); Executes from a map load had bot_quota 14-19 and
  an endless round (known until session-fixes-120) and no restart within 16 s. practice-ux's agent measured ~2.7 s on its own server.
- Nights dust2 / co-op / coach / inferno 0, HLREG same. Voice gate g12 (r8): Rnog12 1 silent order -> Rnog12b rerun 0 silent (said 10 / typed 1);
  Mg12 said 1 / typed 10, Bog12 4 / 7 (said share lower than g11: botvoice-cut agent on it, voice-share-120). The card's other user in g12: the
  owner's installed app (llama-server, tts-vk, intent-vk since 18:28; tester running), no other agent.

## Second-install brain: **ls-120r11b 710a4dc6** = ls-120r11 bd37d148 + ls-120util 86b2e967 (place names via BotChatter's list) + e67a34f7 (nav place
directory keeps its slots: without BotChatter.db PlaceDirectory::Load dropped unknown names and shifted later places, mirage read backwards). r10b and
r11 skipped (both have it). Linux cs-r11.so 3ad8de0e...0594fe (GLIBC 2.7, README says 710a4dc6). Windows: rgchain builds r9 then r11b (restarted).
Every server on the PC has a BotChatter.db with its place list (owner's cstrike + czero 30 KB stock, tester 7 KB, all integration test servers), so
none hit the bug here (the bench did). Second run adds an ls_sites check on dust2 / inferno / mirage / nuke / train: mirage a -688 -1168, b -2312 1288;
inferno a 1984 456, b 288 2784; nuke upper = A; dust2 and train as before.

## micspam-120 0cd2e05e2 -> 99df7a3ca (second install). Conflicts: gm_botvoice.sma natives (kept HEAD's people_voice + the branch's people_hobby and
botchat_say_now: all three registered by gm_people / gm_botchat) and bots.config.ts testMatch (HEAD's list incl. side-nav, auto-radar + micspam.spec).
`opus = "0.4"` (libopus by cmake): micspam's own cargo on the PC built and passed (161 / 0), so the PC Windows link works; the second package
build confirms it. **For the release: check the Mac universal and Linux CI builds link opus (cmake there).** Second run: plugins recompiled,
gm_botvoice selftest (23/0 on the branch) + gm_botchat selftest, micspam.spec, the full cargo.
**Pre-existing failures to fix (not counted against branches):** server-sections "bot count..." (fails on feat14-120 without micspam; coordinator
has it fixed); bots-tabs "Try it: kept up while open..." in WebKit until webkit-tryit-120 passes in the second run.
test-fixes-120 3cb596d8a merged (tests only: server-sections "bot count" / "Who can join", career-feel's WebKit harness): server-sections "bot count"
and career-feel WebKit come off this list once they pass in the second run.

## Brains for the second install: **ls-120r10b 933d0325** (r9 240b01ec + ls-120util a2d02bf4: Hide rated-only 89349784, nuke sites 9c798614, ls_sites
nearest/covered a2d02bf4; Linux cs-r10.so 90fecaa0...233375, GLIBC 2.7, checked) and **ls-120r11 bd37d148** = r10b + ls-120zechase 82ddf30d (clean;
Linux .so via the coordinator). Windows: F:\ls-dev\c13\grgchain.cmd (guarded) builds r9, r10, r11 one after another in one slot and one tree,
after f14r11 ends (the waiting rgnr9 job replaced; its processes stopped by PID).

## Hide regression (util agent, bench): plain r10 cut plan groups finished per round (dust2 0.97 -> 0.45, inferno 1.43 -> 1.15). ls-120util adds
89349784 (bot_ls_hide_repath, default 1 = rated bots only: completion back near r9) and 9c798614 (ls_sites on nuke: upper = A); mirage/inferno
zones next. **ls-120r10 8f678f01 is superseded:** r10 is remade from r9 240b01ec + ls-120util's final tip when the coordinator sends it; no r10 dll
before that. util-120 b700f0738 (bot_ls_hide_repath in the MCP brain list) -> 755a813e2.

## auto-radar-120 e546d14a0 (on 41c96179a) -> 61b646ab6, clean, second install: auto-radar.spec in bots.config (fake suites, Chromium + WebKit), its focused
tests in the full cargo. After that install the app makes overviews for maps without one (never over an existing one) on install / Play / server
start and in a startup pass: expect new overviews/*.bmp/.txt and .res lines in the owner's game folder.

## callouts-cat-120 follow-up 669be7fba (gm_botchat: same-letter zones from ls_sites decided by the nav's BombsiteA/B, height included; selftest 1440/0
on the branch) merged for the second install. The matching brain fix (height-aware LsPublishSites) comes from the util agent for r10/r11.

## cz-pass-120 8e66abbb0 -> merged clean (second install; its Rust in the second run's full cargo; cz-pass.config.ts/spec; czcareer.cmd runs once slots free).
**Z-11 in the installer (first and second install):** install-c13-v8.ps1 backs up czero (addons, dlls, settings files), runs Play's setup for czero
with its installed components (repair: core, nav pack, plugins from this build) and puts the brain in czero\dlls\mp.dll; rollback-c13h puts czero
back from that backup; post57 shows czero's mp.dll. Before: czero mp.dll CAABCE770403 (ls30), core ef01f82dc6b0652b, gm_botchat 12-16.

## career-r5b-120 f85a4480d -> 866a886b4 (K-15 broke = unpaid bills, K-27 export/transfer bundle + 24 GB import limit) and career-logic-120 08de2655d ->
2497bc8a8 (16 logic audit fixes, career/logic_tests.rs): both clean, second install; one named() (r5b's; L-14 inlines its list). career-ia-120 to come.
Second run: full cargo + every Career spec with career-looks.

## ze-chase-120 70cdff805 -> 908db9e15 (second/third install; clean). Brain ls-120zechase 82ddf30d (off r6) merges cleanly onto ls-120r10 (merge-tree);
**r11 = r10 + zechase** is made once r10 settles (the Hide regression). Linux r11 .so via the coordinator. Its run adds: zt.cmd (setup::tests,
career::maps; also in the full cargo), ord13 ZE quick rounds on ze_dustwood_lb and ze_glacial_facility_dp, ZP 4.3 (zombie) and ZP 5.0 (zp5) quick
starts on zm_ice_attack3, and after setup ze_jurassicpark4's sound/rescate_jairo.wav + sound/bigexplosion_jairo.wav in the game (funmaps files).

## First install head moved: **install-r57 = c9ed0b931** = 71f5ef8d6 + chatlabels-120 (f14r11's cargo rerun, gn13again 01:20-01:34: 2405 passed /
7 failed = the 5 known + botchat every_shipped_section_has_a_plain_label (7 new sections r_mygo, r_offer_* from callouts-cat had no
chatlines.json label) + the_ui_fixtures_are_what_the_app_answers (status-en/de.json out of date)). Fix: b2d2ced56 labels (en; i18n-keys-check and
us-english-check clean), c9ed0b931 fixtures written again on the PC (LS_WRITE_FIXTURES=1; only r_mygo's section added, line numbers moved);
`cargo test tools::botchat::` 12/0 after. Merged to feat14 too (36bb29b25). The PC tree has both files. MCP coverage/questions/night green.
Also: timeout.exe returns at once in a scheduled task (no console), so every slot/wait loop of mine never waited (f14r11's first gn13 NOSLOT at
00:16, two rgnr9 copies left empty slot dirs): all mine now use powershell Start-Sleep (fixsleep.ps1); the stale slot dirs removed.

## career-looks-120 b5b387fb3 (9 commits on 7e287f0dc) -> 12b9fffe0, clean, second install (gm_scrim, gm_people, gm_botvoice recompiled in the
second run; career-looks.spec.ts). career-ia-120 next: Team.tsx imports - keep looks' LooksButton, drop StatsExport; both gated together.

## util-120 f809294ff -> 734790b2c (second install). Conflicts resolved keeping both sides: night.rs people line "... sex={sex} aim= reflexes=
aggression= teamwork= utility=" (and files_for_a_night's Leek/Celery lines with both); career.json scout2: career-r5's matchHabits + util's lead
"Numbers are real bot settings." (career-league.spec expects it); gm_people.sma: util's utility doc sentence with answers2's ungendered
"[hobbies] id|how common", g_FixUtil and g_FixSex both reset, selftest step 5 sexpick's + step 6 util's. Brain **ls-120r10 8f678f01** = ls-120r9
240b01ec + ls-120util 454a4b0a (clean). Owed: util's own `ut.cmd career` (guarded, after the first-install gates), r10 Windows dll, r10 Linux .so
(coordinator), and the tactics regression r9 vs r10 (the Hide repath-timer clear in CCSBot::Hide changes every mode).

## bench-test-120 deb15d25a -> ef5a760bd (second install): career/localrun.rs local_bench_real, the Coach from the bench (K-01) the real way (a watched
scrim, the stand-in on Spectator suggests its clan's plans until the caller takes one: gm_career_calls; then the overlay's Timeout through
scrim::api_action, now pub(crate), and scrim_status.json pause_pending/paused; the caller's "ok <plan>" read from the night's log). In
F:\ls-dev\c13\person16.cmd (person15 + it, guarded) for the second run; on a failure the test prints each step it saw.

## career-r5-120 a73a193fb (72 commits, base 71f5ef8d6) -> c4c7ae9a9, second install: auto-merged; files changed on both sides since the base:
locales/en/career.json + server.json (valid, no duplicate keys), views/career/types.ts (tsc in the gate), gm_scrim.sma (compiled in the gate);
lineup.rs / crash.rs not changed on both. Second run adds: g13a recompiles gm_tactics + gm_scrim, full cargo (career:: was 367 on the branch),
career-r5.spec + the 12 changed specs (fake suites), the stand-in nights, a Coach night ("You, from the bench" calls a plan and a timeout).
Pending owner decisions K-15 / K-12 / K-27 come as small follow-ups.

## ui-r5-120 0d8679414 (21 commits ahead, 24 UI review findings) -> ddb71b9e9, clean, second install. **Second run (f14r12) adds:** studio-testinplay and
creatures-qa4 in the dev-server sweep (pwed13, Rust dev server), side-nav.spec, the full fake suites in Chromium + WebKit, the editor sweep +
WebKit, the Executes map-load case, zp-flame's cargo test (LS_PYTHON), brain r9.

## zp-flame-120 8a45c8ad9 (issue #8) merged for the second install; its cargo test every_mode_resource_reaches_a_clean_game runs in that run's full cargo
(it finds the PC's %LOCALAPPDATA%\Programs\Python\Python310 by itself; gn13 for the second run also sets LS_PYTHON to it).

## session-fixes-120 70fe5a24d -> 00f108290 (second install; clean). Brain **ls-120r9 240b01ec** = ls-120r8 05ac64d7 + ls-120r8-session 14f52527 (same
tree as 14f52527; Utility and ze-chase to follow). Windows build F:\ls-dev\r9brain\grgnr9.cmd (guarded; waits for a build slot); Linux r9 .so: ~/loner-strike-bench/r9brain/cs-r9.so sha256
74b04246bdfd...a4cfec (Debian 11 release image, GLIBC_2.7, GLIBCXX 3.4.15; checked here).
Practice check: Executes from a map load with bot_quota 31 in the saved settings (global.cfg, put back after) and bot_join_after_player 0 from the
server's start (sf.cfg): records bot_quota / mp_round_infinite / mp_roundtime after the 4 s reapply (want the drill's own count, normal rounds).

## First / second install split (integration, 2026-12-18 ~23:00): the first install (f14r11's gates, package inst15) is pinned to local branch
**install-r57 = 71f5ef8d6** (synclf14b.sh f626b2c67 install-r57; the package streams install-r57 too, not HEAD). ui-sidenav-120 4074a049b ->
293f93b09 on feat14-120 after that pin: second install, its own gate run. Known pre-existing WebKit failure to fix (fails on the untouched tree
too): bots-tabs "Try it: kept up while open..." - not counted against ui-sidenav.
webkit-tryit-120 2efa2ee97 (test-only: the fake clock ran too slowly in Playwright WebKit) merged for the second install; that failure comes off
the list once the second install's WebKit run passes it.

## Next install prepared (the owner: install when ready, once f14r11 is green; integration 2026-12-18 ~22:50)
- Rollback **F:\ls-dev\rollback-c13h.ps1** -> 54fdbdfd1 (exe E89D0EF3FE6E from F:\ls-dev\keep-c13-54fdbdfd1, 1306 files checked; brain r6 and plugins
  from the install's backup, backup-c13h.txt). Installer v8 staged as F:\ls-dev\install-c13-v8.ps1 (brain r8 2F39B760C85F, -OldBrain r6; inst15.log /
  pkg15; stage15.ps1; checks keep-c13-54fdbdfd1 + rollback-c13h); it replaces install-c13.ps1 (v7 kept as install-c13-v7.ps1) when the package is built.
- Package: F:\ls-dev\c13\inst15.cmd (from inst14) on the head f14r11 synced (SOURCE15.txt). Install: F:\ls-dev\c13\do-install-r57.cmd = guard.ps1
  -NoStop -WaitMin 600 (waits while the Steam game is open, never stops the installer half way) around careers57.ps1 (Career save hashes right
  before) + install-c13.ps1. After: F:\ls-dev\c13\post57.ps1 (tester stopped and started: its voice died 18:28; hashes; ls-voice on two clips;
  orders; Career saves compared). Host servers: host-r6.ps1 needs an r8 twin (to do with the install).

## practice-ux-120 4336569ff -> ea5114be8 (4 commits: every drill restarts on death, where-to-go lines; gm_practice, gm_trail, loner_en.txt): in f14r11
(g13a recompiles both). The Practice check (sfprac.py) now also: kills the person (bench sf_kill in prac\sfthrow\sf_throw.amxx) in Retakes and in a
new Executes part (dust2, plan Execute_A from a copy of the owner's de_dust2.practice.lsp) and times death -> next Round_Start (want ~3 s);
records bot_quota / mp_round_infinite in Executes (known until session-fixes-120: a map-load Executes gets gamemodes' reapply, 31 / endless).
DEADLINE 60 min.

## career-calls-120 3692db05d -> 78a99ae53, sexpick-120 17d0fc9d9 -> e39795b7d (both clean; night.rs: sexpick's sex= people line sits on HEAD's)
- Brain **ls-120r8 05ac64d7** = ls-120r7 eb54fe5b + ls-120calls 9c2b80c5 (clean; Utility still to come). Windows: F:\ls-dev\r8brain\grgnr8.cmd (rgnr8.cmd
  through guard.ps1). Linux r8 .so: ~/loner-strike-bench/r8brain/cs-r8.so sha256 2601489226eb...f474fd (Debian 11 release image, GLIBC_2.7, GLIBCXX 3.4.15; checked here).
  Windows r8 built 22:21 (RGDONE 0): F:\ls-dev\r8brain\brain-r8.dll sha256 2F39B760C85F...; f14r11 uses it (r11.log says which).
- The 3 new gm_scrim keys (SC_GOING_LIVE_ALL, SC_OVER_WIN_CLAN, SC_HUD_OVER_WIN_CLAN) are only in loner_en.txt, like ~370 other en-only keys
  (TRANSLATING.md: a missing key falls back to English). f14r11's mltest.py proves it on a test server: bench plugin sf_ml (F:\ls-dev\c13\sfml)
  prints each key through %L with amx_language de / en / ru, plus a de-translated key and a missing one (ML_NOTFOUND expected for that only).
- sexpick: people.ini is in setup's EDITABLE list (core.rs): an owner's edited one stays and the new one goes beside it as people.ini.new
  (setup/tests.rs covers the .new path). f14r11 adds tests/sexpick.config.ts with LS_SEXPICK=1; gm_people selftest via selftestp.
- The LIVE-on-3 restart check (plan unchanged, pre-restart kills not kept): read from the stand-in night's logs after f14r11 (no automated test).

## career-voice-120 022740390 -> e54e9169a: gm_botchat.sma conflict in cmd_selftest's list only (kept HEAD's selftest_route + selftest_offer and the
branch's selftest_locker); f14r11 recompiles and runs the selftest (branch alone 1388/0; merged expected = HEAD's + the locker cases, 0 failed);
career-women.spec.ts is in bots.config's career*.spec.ts (Chromium) and the WebKit fake suite. sexpick-120 later (night.rs people lines: carefully).

## mapsim-fix-120 44d0fd76f -> f07579113: in f14r11 (cargo, fake suites); tests/sim-failed.spec.ts in the editor sweep's dev server (r11ed.cmd):
both reports are now repo fixtures (follow-up b17c5bf7e -> b08c61bb8: tests/fixtures/health, devserve copies them into the dev app folder,
the spec in the WebKit project), so both tests run.

## class-warn-120 a55b52885 -> f5c5964d3 (4 commits incl. security fix b3f5197ad): in f14r11 - g13a recompiles every repo and install-built plugin
(gm_classes, gm_content, and ls_fx.inc's users gm_customweapons / gm_jail / gm_lsczp / gm_components); tests/left-out.config.ts in Chromium + WebKit
(pw.r11leftoutwk.config.ts on the PC).

## ui-polish-120 950f257d2 -> 32a5bfa06 (owner OK'd the shots; not sidenav-mock-120): in f14r11, plus the fake suites in WebKit
(F:\ls-dev\wt-120lf\app\ui\pw.r11fakewk.config.ts = pw.c13fake's list in WebKit, large + small; never run in WebKit before, so first-run noise possible).

## Night gates (integration, 2026-12-18 ~21:20-): owner done playing; f14r10 (r7's rest) running since 21:18, guard stopped its race step twice
(21:29, 21:34: a hl/cstrike process seen; guard.ps1 now logs which one) and ran it again. callouts-cat-120 b334e7c3d -> 006c40dbf.
Then (watcher): sync to HEAD, F:\ls-dev\c13\f14r11.cmd (every step guarded): sidetests, plugins + tsc, selftests (r7), full cargo + MCP + night,
pw13 (fake/deck/walk/site), bots/botchat/bot-unsaved/creator-tools/r4b15/global-look/onboarding Chromium, Play + career + the configs in WebKit,
editor sweep + WebKit (r11ed.cmd), Practice, person15 nights, quiet voice gate g12 on r7 (r11vg.cmd; GPU lock only for it, ours released if a
guard stop left it). Waiting to merge when told: career-calls, practice-ux, ze-chase, class-warn, mapsim-fix, sexpick, career-voice; ui-polish (owner's OK).

## Owner's game rule + more for the next install (integration, 2026-12-18 ~21:15)
- **f14r9 stopped 20:5x for the owner's game** (hl.exe + OBS): stand-in night runner 34708, its hlds 28736, stand-in 2248, f14r9 cmd 25756 (by PID);
  slot1 released; HKCU Valve key unchanged. Done on r7 (E714BAB879A2) before that: selftests 1366/0 + people 20/0, race-gate 4/4 PASS (he r6 92% /
  r7 68% median over 1 / 2 rounds; ka 69% / 68%), Practice rethrow/back ok (its weapon-mode tally counted earlier modes' kills: the console file
  lags; now sliced from each mode's own gm_mode line).
- **New rule:** every gate step checks for the Steam game right before it starts and pauses while it's open. F:\ls-dev\c13\guard.ps1 -Cmd "<step>":
  waits (deadline -WaitMin 180), stops the step's whole tree the moment the game opens, waits, runs it again (3 tries); exit 8 = game stayed open.
  person15.cmd = person14 with each night guarded, and the registry put back only with the game closed. f14r10.cmd (r7's rest: race-gate,
  Practice, nights) uses it; a Mac watcher starts it only once no hl/cstrike runs.
- Merged for the next install (gates to run, guarded): matchend-crash-120 d952a2796 -> dfff69a96 (top priority), botvoice-cut-120 52f41fdeb ->
  673dd5b32, placeholder-120 32a91536e -> 0fff750bc (gm_careerfeel.sma: both includes kept, ls_motd_send + ls_friends/ls_placeholder; no symbol
  clash), webkit-fix-120 e564f3875 -> 114b101c7, trail-default-120 2cd96f3e2 -> 34178f9c6, pronouns-120 1f92c8eb1 -> 27a19cff6.
  In progress: callouts-cat-120, career-calls-120. ui-polish-120 6359c715c waits for the owner's OK.
- **clippy:** no workflow runs it (release.yml, mirror-release.yml, community-publish.yml: cargo build only; no script calls clippy), so the 2
  errors (career/season.rs, editor/ramp/tests.rs) don't block a release; not fixed.

## Next small install queue (integration, 2026-12-18 ~19:50; nothing installs without the owner's OK)
- Brain **ls-120r7 eb54fe5b** = ls-120r6 494bc249 + ls-120race ae0015c8 (same tree as ls-120race ae0015c8); Utility (ls-120util) joins when ready.
  Windows: F:\ls-dev\r7brain\rgnr7.cmd -> brain-r7.dll; Linux: the race agent's cs-race.so deec772d..., staged as ~/loner-strike-bench/r7brain/cs-r7.so.
  Gates F:\ls-dev\c13\f14r9.cmd (log r9.log): selftests, race-gate (old r6 / new r7), Practice, stand-in nights, on r7.
- race-120 df99a5eed (4418afa1f: race-gate on racegate-120's rule + the 'Mapchange to' map line + any map's "a finisher every round" fallback)
  -> ae7ef1bdf (race-gate.py conflict: race-120's version taken, a superset of 452a8936e).
- ui-polish-120 6359c715c: staged, NOT merged (the owner OKs the shots first); merge-tree onto ae7ef1bdf is clean.
- trail-default-120, botvoice-cut-120: in progress.

## INSTALLED 2026-12-18 18:24-18:27 on the PC (owner's GO via the coordinator, after a hard restart): **feat14-120 54fdbdfd1** (rounds 5/6), exe **E89D0EF3FE6E**, brain **ls-120r6 494bc249 = 60413468846B** (game + tester)
- -Check after the restart: ready (app started by its task ls-dev-1205; tester was stopped). install-c13.ps1 v7: backup F:\ls-dev\backup-before-c13-20261218-182403
  (backup-c13g.txt; Career saves 1 [c-20798-1]), stage14 laid exe/pdb + helpers + resources (RESOK), Play outdated [], tester outdated [] after core.
- After: app running from inst-c13 (E89D0EF3FE6E); tester started on r6 (hlds 60413468846B, meta 9/9, amxx 40/40 running, gm_race rebuilt
  18:26); Career saves 16 files, all hashes as before (F:\ls-dev\careers-before-r56.txt); ls-voice (installed) heard "Everybody rush B." and
  "Can someone drop me an AWP?" right (~0.7 s each, CPU); order program ls-intent-vk + ls-tts-vk running, orders big downloaded, GPU.
- **Rollback:** F:\ls-dev\rollback-c13g.ps1 -> 1b579763f (exe 168CF4CE0895 from keep-c13-1b579763f, brain 4027E7A5112B).
- **Host (new dedicated servers):** a server made in Host gets setup's pinned ReGameDLL release (5.30.0.814-ls30, CAABCE770403 - the tester
  had it too, kept as mp.ls30.dll), not the game's mp.dll (dlls/mp.dll isn't copied) and not r4/r6; its plugins are built from the app's own
  resources (today's). Fix for this test build: stop the new server, run `powershell -NoProfile -ExecutionPolicy Bypass -File F:\ls-dev\host-r6.ps1 -Go`
  (without -Go it lists), start it again. A Linux host would get the ls30 cs.so the same way (r6: ~/loner-strike-bench/r6brain/cs-r6.so).

## READY TO INSTALL (integration, 2026-12-18 17:45): feat14-120 54fdbdfd1 package (= f626b2c67 + ledger; 3dbeba95e adds only race-gate.py + ledger), brain r6
- **Package:** F:\ls-dev\c13\inst14.cmd (UI 0, cargo 0, INST14END 0), exe **E89D0EF3FE6E** pinned in F:\ls-dev\c13\pkg14 (SOURCE.txt 54fdbdfd1). Built while
  the round-4 app ran from inst-c13: its exe/pdb and resource folders (res8) are laid at install by F:\ls-dev\c13\stage14.ps1 after the app stops.
- **Installer:** F:\ls-dev\install-c13.ps1 v7 (v6 kept as install-c13-v6.ps1): brain F:\ls-dev\r6brain\brain-r6.dll 60413468846B (-OldBrain r4
  4027E7A5112B), backup pointer backup-c13g.txt, checks inst14 + the kept round-4 app + rollback-c13g. **-Check: ready (tester running, outdated []).**
  Launcher note updated (devexe-c13.cmd; old one devexe-c13-r4.cmd).
- **Rollback:** F:\ls-dev\rollback-c13g.ps1 -> feat14 1b579763f (exe 168CF4CE0895 from F:\ls-dev\keep-c13-1b579763f, 1306 files checked; brain
  4027E7A5112B and plugins from the install's backup; Career saves back after "yes"). Its dry run needs the install's backup (backup-c13g.txt).
- **f14r8 (f626b2c67, brain r6):** plugins 105 clean / 47 warn / 0 fail, tsc 0; gm_botchat 1366 / 0, people 20 / 0; race-gate (16 bots, 300 s) new r6
  he_kart-race 1 round, 1 finished, median 65%; ka_kart-race 1/1, median 74% (old r4: no round in 5 min / median 3%) - **PASS under the fixed
  one-winner rule** (racegate-120 452a8936e -> 3dbeba95e: every ended round needs a finisher; the 10% finisher share capped at 1/16 there; ord13
  passes --map). ka stuck 9.3% (16 bots, PC) vs 1.2% (10, bench): to the race agent via the coordinator. Practice r8p: bot rethrow/back ok,
  person none before a throw and "rethrow ok flash" / "back ok flash jump" after, doors/retake/weapon modes clean (scoutz: 9 scout kills from
  the console; the check now counts from it), no refusals, no AMXX errors. Stand-in nights NIGHTS/COOP/COACH/INFERNO 0 on 60413468846B.

## bw6-120 + Practice check (integration, 2026-12-18 14:20-15:10): bw6-120 db6a6a8a1 -> f626b2c67
**B-W6 was real, at any window size:** with unsaved changes, the "Map editor" crumb (and Back/Forward between the map and the editor's start screen)
asked "Leave without saving your changes?" though the map stays open with its changes (the start screen then says so). Its small-only failure was
timing: the spec made its change over /api/tools/editor/cmd, which the page learns of only with its next answer. Before the fix, B-W6 making its
change the way the page does failed large AND small (the question came up); with it (MapEditor.tsx: useToolSteps("editor") goes between the start
screen and the open map itself) tsc 0, editor sweep r7s 124 / 6 skipped, winbench + menus WebKit and Chromium all pass. WebKit's B-W2 failure
(winbench run after editor-menus-layout: K pressed while the "Leave them" sheet still faded out) was the spec: New map now waits for the sheet to go.
**Practice "rethrow/back none":** right answers for that setup. The bot's own answers were "rethrow ok flash" / "back ok flash run" (the result
recorded ls_prac_ev, the last event, not the answer); the "none"s were the stand-in person's, who never threw (it can't press attack; a person's
throw is the same CBasePlayer::ThrowGrenade -> LsPracThrown path as a bot's). r7p also caught a CT bot killing the showing T before it threw (its
rethrow then "none", rightly). The check (S:\ls-agents\integration\prac\run\sfprac.py; before: sfprac-before-throw.py) now waits for the
"shown" event (shows again if needed), asks that bot, records the brain's answers, checks the person's "none" before a throw, then has the person
throw a real flashbang (bench-only plugin prac\sfthrow\sf_throw.amxx: the weapon's release, as gm_botchat's util_throw) and expects "ok".
Brain r6 dll built: F:\ls-dev\r6brain\brain-r6.dll sha256 60413468846B... f14r8 started ~15:10 on f626b2c67.

## Round 6 (integration, 2026-12-18 ~14:30): race-120 3d177789e -> a0326de68 (ledger conflict only, both kept); brain **ls-120r6 494bc249** = ls-120r5 913a09d0 + ls-120race e2fb231a
(same tree as ls-120race). Windows dll: F:\ls-dev\r6brain\rgnr6.cmd -> brain-r6.dll. Linux .so: the race agent's build, ~/loner-strike-bench/r6brain/cs-r6.so
(= racebrain/cs-race.so 0ba89e67...). ord13-race-gate.patch applied to F:\ls-dev\c13\ord13.mjs (before: ord13-before-race.mjs) with python's full path
(no python on the PC's PATH) and a step `regrace` (he/ka_kart-race, 300 s, old r4 / new r6). Gate run F:\ls-dev\c13\f14r8.cmd: plugins + tsc,
selftests on r6, race-gate (zz-upd gets the merged gm_race.amxx and the live kart navs; its old files in F:\ls-dev\c13\zzupd-before-r8), Practice
with the person's real throw, stand-in nights on r6. Pending: bw6-120 (Map editor crumb question, B-W6) verification; util-120 + ls-120util after.

## f14r6 results (b88412f79 = fd3490bb8 + surf-120 + answers-120 + answers2-120 + surf2-120, 13:22-14:20): green apart from the known
Plugins 152 entries: clean 105, warn 47, fail 0; tsc 0. Selftests on brain-r5 (1CAD2CB8F5A6): gm_botchat 1366 / 0, people 20 / 0 (answers2's gm_people).
cargo 2396 passed / the 5 known Windows ones; MCP coverage, MCP questions, night 0. `cargo test --bin loner-strike career::` 3 x 353 passed / 0 (answers' lock
holds). Surf filters: navpack 14, navs 22, gamebanana 24, mcp::tests::surf_switches 1, career::maps 4, setup::tests 18, all 0 failed.
Playwright: bots.config large+small 986 passed / 12 deck (as every cut) / 82 skipped; botchat 16 + WebKit 8; bots-webkit play-jump/page/maps/pickers/surf
22 passed / 10 skipped (play-pickers' size and picture tests run in the "large" project only, by design). Editor sweep r6s (with editor-ux and
winbench-c13-editor large+small) 143 / 7 skipped, WebKit r6w 14 / 1 skipped. answers2's 3 Mac failures (editor-parity sdhlt.wad, winbench B-W4, B-W8)
pass on the PC; B-W6 small passed this time (timing: see bw6-120).

## f14r5 results (full gates on fd3490bb8, 09:48-13:18): green apart from the known
cargo 2389 passed / 5 failed = the 5 known Windows ones (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes); MCP coverage,
MCP questions, night 0. Fixtures written again: no change. Fake 1050 / 12 deck (as every cut), deck 12, walk 75, site 26 + 24. botchat 16 + WebKit 8,
bot-unsaved 26 + 13, creator-tools 20 + 10, radio 4, r4b15 11 + small 11 + WebKit 11, global-look 15 + 15, onboarding 18, host-r4b16 14. Editor sweep r4s
127 / 7 skipped, WebKit r4w 14 / 1 skipped. gm_botchat selftest 1366 / 0, people 20 / 0. Practice r4b: same brain answers as r4 plus plant/place ok, weapon
kills only the modes' own, ls_cmd_lines [] amx_errors [], no refusals. Stand-in nights: NIGHTS/COOP/COACH/INFERNO 0.
Brain r5 Windows dll built: F:\ls-dev\r5brain\brain-r5.dll sha256 1CAD2CB8F5A6... (1cad2cb8f5a622b6fadd04edd5116d0c944cc12ff635d8d1ac3f617d5f09d0af).
Baseline for answers2's Mac failures (fd3490bb8, no answers2): editor-parity passes on the PC (also in r4s); winbench-c13-editor large passes,
[small] B-W6 fails (winbench only ever ran large before), 27 passed / 2 skipped. f14r6 started 13:2x on the synced head b88412f79.

## Round 5 merges, part 2 (integration, 2026-12-18 ~13:10): answers-120 545874f52 -> 0c916a477, answers2-120 d2539c85d -> f752f24ad, surf2-120 bb50ffc62 -> e8c15f9b9
(all clean). Owner rule: no heavy work on the Mac; every cargo/Playwright run goes to the PC through this agent. Gates for these, all in F:\ls-dev\c13\f14r6.cmd (log r6.log):
plugins + tsc (g13a), gm_botchat + gm_people selftests (answers2 changes gm_people), gn13, `cargo test --bin loner-strike career::` three times (answers' live-test lock),
the surf filters, bots.config Chromium large+small (play-jump in it), bots-webkit play-jump/page/maps/pickers/surf, botchat Chromium + WebKit, editor sweep r6s
(incl. editor-ux, winbench-c13-editor) + WebKit r6w. answers2's 3 Mac-only failures (editor-parity #1 sdhlt.wad, winbench-c13-editor B-W4/B-W8) get a baseline run
before the sync (f14r6base.cmd, tree fd3490bb8, log S:\ls-agents\integration\ed13\pwr6base.log) and run again in r6s. Still to come: util-120 + ls-120util.

## Round 5 so far (integration, 2026-12-18 ~12:50): surf-120 9e9397cd1 -> a300ec290 (no conflict); brain **ls-120r5 913a09d0** = ls-120r4 e5c630a2 + ls-120surf f4d5b844
(~/regamedll-feat14; same tree as ls-120surf). Windows dll: F:\ls-dev\r5brain\rgnr5.cmd (slot, -j 2 below normal) -> F:\ls-dev\r5brain\brain-r5.dll.
Linux .so: the surf agent's build of the same tree, ~/loner-strike-bench/r5brain/cs-r5.so sha256 9ff57efe...98f2ed (GLIBC_2.7 floor), SHA256SUMS there.
Gates: f14r5 (full) runs on fd3490bb8; then F:\ls-dev\c13\f14r6.cmd on a300ec290 (waits for hl.exe to close; gn13 full cargo + MCP + night,
the surf agent's filters navpack/navs/gamebanana/mcp::tests::surf_switches/career::maps/setup::tests, bots.config incl. play-surf large+small; log r6.log).
us-english-check rc 0 on the Mac. **From now on nav pack uploads must use surf-120's scripts/r2-navs.sh** (older copies delete navs/surf_*.lss;
uploads are not this agent's job). Not installed; no install until the coordinator says so.

## After the round-4 install (2026-12-18 ~10:00): merged careerflow3-120 865404731 -> 7c6659d6e, r4b17-120 6e158ed51 -> 310792985, r4b11-120
1cb6a5d63 -> e87a140f6, r4b7-120 04c7d411a -> fd3490bb8 (B7 already had feat14 c54667964 merged: no conflict). Low items: the careers-side
query invalidation is already in (careerflow2's sideKey effect, views/career/Career.tsx); the selftest harness (F:\ls-dev\c13\selftest13c.py)
now puts one bot on the server first: gm_botchat **1366 / 0** with the live {hobby} case. Full gate run on fd3490bb8 started (F:\ls-dev\c13\f14r5.cmd
= f14r4a + f14r4b2). **No install until the coordinator says so (the user is testing the round-4 install).**

## INSTALLED 2026-12-18 09:43-09:47 on the PC: **feat14-120 1b579763f** (round 4), package exe **168CF4CE0895**, brain **ls-120r4 e5c630a2 = 4027E7A5112B** (game + tester)
- In it: careerflow, careerflow2, r4b1, r4b2, r4b3(b), r4b4, r4b5, r4b6, r4b8, r4b9, r4b10, r4b12, r4b13, r4b14, r4b15, r4b16, zpjoin, smokefix,
  the spec fixes, the brain's r4zp + prac. **Not in it:** B7, B11, B17, careerflow3 (after-install queue).
- Rollback: **F:\ls-dev\rollback-c13f.ps1** -> feat14-120 e28ffd577 (exe DA6271730131, brain 9AA193FE90D4; app from F:\ls-dev\keep-c13-e28ffd577;
  Career saves put back after "yes" / -Yes): -DryRun passes (1 Career save c-20798-1, people.ini back with the plugins). rollback-c13.ps1 -> c12
  -DryRun passes. Backup F:\ls-dev\backup-before-c13-20261218-094310 (backup-c13f.txt).
- Checks: game closed; Play and tester outdated=[]; pack 2d; gm_practice in cstrike, czero, tester; 37 chatfilter lists; pistols.cfg
  mp_weapons_allow_map_placed 0; GPU only the new app's helpers; F:\gpu-lock free.
- Gates (all on 1b579763f / brain-r4): cargo 2371 / 5 known, MCP + night ok, tsc 0, plugins 36/37 + 105/47/0, Playwright fake 1044 + the spec
  fixes (12 deck known), deck 12, walk 75, site 26, round-4 configs green in Chromium + WebKit, editor/skin sweep + compile-101 green; selftests
  gm_botchat 1365/0 (the live {hobby} case needs a bot: queued), gm_people 20/0; Practice check all ok, no refusals, weapon modes clean;
  stand-in nights (dust2, co-op, coach, inferno) 0; **voice gate g11** (gm_botchat 74C139138A9D): silent orders 0 (Mg11 7 of 9 said 1.33 s,
  Bog11 6 of 6 1.38 s, Rnog11 10 of 14 1.30 s), AI replies 140-205 ms, Lang11 replies in ru ("прикрою Jamie").
## Racing fix M-004 (race agent, 2026-12-18 09:15-11:00): brain ls-120race 98ed9486 + plugin/tooling race-120 8188711cb
**What was wrong (he_kart-race, smoke M-004: nobody finished, best at checkpoint 3/18, 44% stuck).** The karts, not the course:
(1) the drive steered at each route point in turn and had to touch it: the first point was the start room's big area's middle, beside
the kart, and it circled it at full lock for minutes (the -2500 600 cluster); (2) a teammate at the wheel of another kart was taken for
a teammate on foot: karts beside each other at the start held still and wouldn't back away from each other (the -3250 0..1000 cluster),
then gave up their karts ("wedged, out and on foot") - the few finishers ran it on foot; (3) karts turned inside their start stalls
and wedged their noses in the wall; (4) a pinned kart backed for 0.9-1.5 s, too short to get off the gas from 300-400 u/s; (5) the
inside of the bend into the tunnel was cut into. Also the course: the finish was a 32-unit item box trigger ("grenade7") 3/4 along,
two stretches short of the track's end (16306 units, 18 checkpoints). And (gm_race) the game's 150 crush, with the vehicle as the
attacker, killed racers two at a time where karts met, though a race without fights is meant to have bumps, not deaths.
**Fix (brain ls-120race, off e5c630a2; every change has a bot_ls_race_off bit for A/B, 0 = all on):** e2611acc the drive follows the
way (nearest point on the next stretch, then a look ahead; bit 1), 28a20baa drivers of other vehicles aren't teammates on foot (bit 2)
+ a pinned kart backs off long enough to get the gas off (bit 4), 5fadb245 the finish is a line trigger (an area under it, >= 96 units
across) 3/4 along or more, never a pickup's (bit 8; he_kart-race now 22910 units, 25 checkpoints, to the line before the ramp's kart
jump, like ka_kart-race), 0226a94f boxed in on the turn side: straight out first (bit 16), 04d76d13 a wall closing in ahead is eased
away from (bit 32), 98ed9486 the nearest-stretch pick never creeps round a hairpin. **Plugin/tools (race-120 off feat14-120 c54667964):**
bdedc5964 gm_race logs each racer's result every round (`"Name<uid><id><TEAM>" triggered "race_result" (checkpoints "N") (of "M") (lap ..)
(laps ..) (place "P") (time "T")` + `World triggered "race_round" (racers ..) (finished ..)`), scripts/race-gate.py reads them from L*.log or
a console log (exit 1 when bots don't race: median bot < 50% of the course, a finish in < half the rounds, < 20% of bot-rounds finished);
c1f327c26 no-fights races block a func_vehicle's DMG_CRUSH (a trap's crush still kills); 8188711cb gate default.
**Build:** testbench_ubuntu ~/race/bld.sh (ls-rgd11:outpost Debian 11 image, 2 cpus, glibc_test rc 0): cs-race.so a3d30921...92e0,
5.30.0.2524-dev, in ~/loner-strike-bench/racebrain with gm_race.amxx and SHA256SUMS. **No Windows dll** (PC not used this round): build
ls-120race 98ed9486 the usual way (rgnr4.cmd pattern) when the brain is next built on the PC.
**Measured (testbench_ubuntu, -nomaster +sv_lan 1 127.0.0.1, 10 bots, 300 s runs, zz_reg stuck counter, ~/race/racerun.py + racepool.py):**
he_kart-race before (r4 brain, 5 runs, 6 rounds): checkpoints per bot per round mean 6.1 / median 1, median bot 6% of the course, stuck
30.3% of bot-seconds, 1.8 finishers a round (mostly bots that had left their karts), winner 125 s. After (cs-race.so + new gm_race, 4 runs,
6 rounds, on the 25-checkpoint course): mean 20.2 / median 20, median bot 78%, stuck 4.2%, 3.2 finishers a round (the round ends 30 s after
the winner, gm_race_wait), winner 98 s, deaths 1.8 a run (10.8 before the crush fix). ka_kart-race before (2 runs): median bot 4%, stuck
33.0%, winner 162 s; after (2 runs): median 72%, stuck 4.0%, winner 110 s. race-gate.py: before FAIL, every after run PASS.
Fun on de_crazytank (driving outside a race, same .so, bot_ls_race_off 0 vs 63, 2 x 240 s each, 10 bots): no crash, no AMXX errors,
stuck 0 and 46 vs 10 and 34 bot-seconds, kills 12/18 vs 14/12, 3 drives a run vs 4-5 (too few drives to compare the driving itself).
**Left:** the map's real end (end_scene, z -1472, past the ramp's kart jump over the pool) has no nav in either kart map's nav pack file,
so the race ends at the line before the jump; racing the rest needs nav for the lower levels plus a kart-jump link (nav pack + brain).
Some karts still fall through the glass lanes on the bottom straight (a few a run; the map's trap, human). The PC harness gate:
~/loner-strike-bench/racebrain/ord13-race-gate.patch adds race-gate.py to ord13.mjs's reg() race row (bad++ when the new brain fails).

## Round-4 brain ls-120r4 e5c630a2 (integration, 2026-12-18 05:00-05:45) = ls-120feat14 131ede29 + ls-120r4zp de44a0c2 + ls-120prac fad99146
(~/regamedll-feat14 worktree, branch ls-120r4; both merges clean). Windows (PC F:\ls-dev\r4brain\rgnr4.cmd, Release): brain-r4.dll
4027e7a5...abaf. Linux (testbench_ubuntu ~/int120-f14/bldsor4.sh, debian:11-slim, --cpu-shares 256, glibc_test rc 0: GLIBC 2.7 < 2.11,
GLIBCXX 3.4.15, CXXABI 1.3): cs-r4.so 834b32b6...65c1, 5.30.0.2518-dev. Both + pdb in ~/loner-strike-bench/r4brain/ with SHA256SUMS. The r4zp
agent: the ZP 4.3 tehina no-hit fix is de44a0c2 (in). en server.json regenerated (i18n-rust --check passes now): 2e4844768.
Round-4 gate run started ~05:35 on feat14 2e4844768: F:\ls-dev\c13\f14r4a.cmd (fixtures, gatesb, round-4 configs Chromium + WebKit,
editor/skin sweep) and f14r4b.cmd (selftests, Practice check, stand-in nights; brain-r4).
Chain A green after specr4-120 (bot-unsaved hobby label from B2, onboarding "AI Conversation Full" from B5, editor-compile-101's "Open the
Test in Play log" from B12) -> 1b579763f. Chain B ran on the earlier plugins (its wait matched the last run's "G13A done" line in gatesb.log):
rerun as f14r4b2.cmd. Practice's sfprac.py reads the builtin drills from <W>\repo (copied in). **Left out of the round-4 install (coordinator):
B7, B11, careerflow3; B17 (r4b17-120 6e158ed51, ready 07:xx) merges after the install.**
**Chain B rerun (f14r4b2.cmd, new plugins, brain-r4):** gm_botchat selftest **1365 / 0**, gm_people **20 / 0**. **Practice check (sfprac.py,
S:\ls-agents\integration\prac\run\r4b):** break ok, preview on, trail 20, mark ok, show ok, rethrow ok, back ok (the bot's; the stand-in's
.rethrow/.back none, expected), open ok, goto ok, plant ok, place ok; retake planted 1; ls_cmd_lines [], amx_errors [], no "[ls_cmd]" /
"not a brain command" in the logs. Weapon modes, mp_weapons_allow_map_placed 0, kills only with their weapons: Pistols glock18 12 / usp 9 /
knife 7, Deagle deagle 10, AWP awp 20, Scoutz scout 14. Package 168CF4CE0895 (feat14 1b579763f) pinned.
**After the install, merge (queue: ~/loner-strike-bench/audit4/AFTER-INSTALL-QUEUE.md):** r4b17-120 6e158ed51, careerflow3-120 865404731 (story.rs only) and r4b11-120 **1cb6a5d63** (the newer B11 tip: the Ramp Apply button not busy while its question is open).

## Round 4 merges into feat14-120 (integration, 2026-12-18 night): careerflow-120 9ae48f30e -> 6716309bc; r4b8-120 9498b5720 -> merged.
**careerflow2 conflict note (from r4b8, U-018 owner decision):** in Career.tsx keep r4b8's version (the pick state set in `go`; the
"Clan > League > Watching" trail, the sidebar lighting League, the MatchNightPage key); keep careerflow2's careers-side query invalidation;
drop careerflow2's `watching` ref and `watchesOther`.
**r4b6 note:** U-014 step 4 (the ledger line) comes from careerflow2's deck::answered (C-024), not from r4b6: keep careerflow2's, don't add it twice.
**After careerflow2 merges (from r4b9):** MatchNight.tsx's sys line `rulesLine(n)` (about line 124) becomes `rulesLine(n, c)`.
**Gates (from r4b12):** add `python3 scripts/i18n-keys-check.py` to the i18n checks; run editor-compile-101, community-maps, coverage-map, parity.
**From r4b16:** `i18n-rust --check` already fails on feat14 for the career region keys (pre-existing; check and fix in the gate run).
**Also coming: zpjoin-120** (~06:45): ZP 4.3 / ZE never infect in a round players or bots joined mid-way (smoke run); plugin fix, maybe
gamemodes glue; brain change, if any, with ls-120r4zp. The final gates wait for it unless it's later than ~07:00.
**Also coming (~06:45): smokefix-120** (app/plugins) + **ls-120prac** (brain, if needed): Practice's brain commands go through ls_cmd's
KeyValue dispatch, which doesn't take ls_prac (refused silently: none of the 19 Practice features work on the feat14 brain; every other
plugin->brain command audited); Pistols/Deagle/AWP configs lack mp_weapons_allow_map_placed 0. **The round-4 brain = ls-120feat14 +
ls-120r4zp + ls-120prac (+ any zpjoin brain change), built once** (dll on the PC, .so in Debian 11 Docker + glibc_test.sh).
**Final gate addition:** a Practice run whose AMXX log shows no "not a brain command" refusal.
  The check is smokefix's sfprac.py, copied to S:\ls-agents\integration\prac (port 27612, own server copy of F:\ls-smoke4\srv; lineups
  laid). Run: lay the merged brain + amxx, empty srv\cstrike\addons\amxmodx\logs, `cmd /c <W>\sfrun.cmd <label> grenades+doors+retake+prefire
  [+pistols+deagle+awp+scoutz]`; pass = result.json brain_answers has break ok, preview on, trail 20, mark ok, show ok, rethrow ok, back ok,
  open ok, plant ok, place ok (goto ok in run.log), ls_cmd_lines [] and amx_errors [], no "[ls_cmd]" / "not a brain command" in the logs;
  weapon modes: sfkills.py on the closed HL logs.
**r4b10 note:** Picture.data is now Arc<str> (other branches building Picture { data: String } need .into()); Leak/Portals got map, doc fields; pictures upload by POST /api/tools/editor/background-upload (the JSON route no longer takes base64 data). Check B11 against it.
**r4b3 ready (held for B2):** merge r4b3b-120 33efa9fa3 (r4b3 + r4b1 + BotChat.tsx) after r4b2; then rerun botchat.rs
the_ui_fixtures_are_what_the_app_answers with LS_WRITE_FIXTURES=1 (status modes are [{id,name}], groups are ids).
## surf-120 + brain ls-120surf (M-005: Surf's maps and surf bots, 2026-12-18 09:55-12:45): ready to merge, nothing installed or pushed
Branch **surf-120** off feat14-120 01928a0c1 (worktree ~/loner-strike-surf), code tip **e150890b2** (bfbd55dac app, e150890b2 docs; this ledger commit on top); brain **ls-120surf** off ls-120r4 e5c630a2
(~/regamedll-surf), tip **f4d5b844** (12 commits). Mac edits + testbench_ubuntu only (the PC was off limits: no Windows .dll, no cargo run). Notes:
docs/notes/Nav.md section 7.
- **Maps** (the user: "two of the most popular surf maps on game banana"): GameBanana apiv11 Surf category 5501, most downloaded and
  most liked, counts from each ProfilePage. **surf_water-run** (95643, file 297769, 17,108 downloads - the most, 5 likes; by *Mario
  and Nutz, uploaded by natko) and **surf_ski_2** (95619, file 317220 surf_ski_4_2.rar, 8,802 downloads, 11 likes - the most of the
  10 most downloaded, 104,434 views - 2.6x any other; "Map made by Super Mario" on its own sign, GameBanana key author supermario).
  Pinned in catalog/funmaps.json (core-funmaps: setup's core install) with by/uploader/credits and a backup copy: sha256
  ski_2 a2d13c4b770d5761ab2fc8d1c32daa9162a700d5fd7aaaa1b8f4a158a321640a (873,944 B), water-run
  07d718c26ac5bc42d4b08722ef718efd5ac7cf46914dabd17f74f5e09e0a2760 (804,019 B); both whole (textures in the bsp/halflife.wad/
  cstrike.wad, skies office/cliff, water-run's sprite in its zip; its 4 own sounds were never in its download: silent).
- **Mirror UPLOADED** (upload-only, if-none-match, as era-mirror): dl.lonerstrike.com/maps/surf/<map>/<file> + README.txt each,
  maps/surf/README.txt + index.json; 6 new keys, nothing overwritten or deleted; both files checked over HTTPS by sha256.
  ~/loner-strike-bench/surf-mirror/{stage.py,upload.sh,upload/}.
- **App** (surf-120): funmaps.json; CREDITS.md surf section; gamebanana.rs (the catalog test takes maps/surf/ copies); navpack.rs
  (list.json `lss_sha256`, optional: <map>.lss in with the pair, Step::Lines on its own, a missing one never holds the pair up,
  ledger-noted/undone; tests a_surf_maps_lines_come_with_it, reads_lists_with_and_without_lines); navs.rs send_lines (local
  servers get <map>.lss; test surf_lines_go_to_servers); MCP debug.rs bot_ls_surf 3 + bot_ls_surf_build (test surf_switches);
  scripts/r2-navs.sh uploads .lss; setup.json basicsText mentions Surf's maps; Play spec tests/play-surf.spec.ts (bots.config).
- **Brain** (ls-120surf, cs_bot_surf.cpp + 1 cvar line in cs_bot_ls.cpp): maps/<map>.lss (explored lines saved once exploring's
  done, never over a file that's there; read at map start when bsp size + physics match; every number checked; bot_ls_surf_build 1
  = 4x tries, saves over); bot_ls_surf 3 per-bot LSSURFB lines (state, line, off, pick); fixes found with it: walk-off toward a ramp
  that goes on with room either side; no dead-end targets (reach 2 s on); stand on a platform instead of the stock bot wandering
  off its edge (stock bot only when there's no way off); slow on a ramp: dive the way it runs longer (fighting too, aim kept);
  no line: ride the face's middle (climb near the edge); fresh line at 160 off, re-picks 0.2-0.3 s, hops sooner at speed; the
  exploring shares tries among starts (sqrt of places; one high teleport start took 96% on ski_2, the spawns' lines starved) and
  a place's better state must be 5% better. Reviewed (Opus subagent): 3 bugs fixed (unchecked floats, node-cap save, walk window).
  Linux .so (debian:11 ls-rgd11:outpost, glibc_test rc 0): ~/loner-strike-bench/surfbrain/cs-surf-f4d5b844.so sha256
  **9ff57efe47dff56b2a0e4ee08dea19c4a7407e947b87e1f003fa3c9ec998f2ed**. **Windows .dll not built.**
- **Nav pack UPLOADED** (the user asked for the maps to ship in it): live list.json re-downloaded first (sha256 prefix 315ee794,
  = navfix's pack-final), ~/loner-strike-bench/surf-navpack/stage.py added only the 2 surf entries (with lss_sha256), surf-120's
  scripts/r2-navs.sh dry-run then upload: 6 files + list.json up, 284 unchanged, 0 deleted; all 7 checked over HTTPS by sha256.
  list.json now a53d39eff72a..., 144 maps. sha256: ski_2 nav 9993ffbcf6ef, lsv a372dc06f55e, lss 1be7cefce733; water-run nav
  1637f5c24de0, lsv 86bacd110b7e, lss 17a05f9a35f7 (full: surf-navpack/final/SHA256SUMS). Navs learned on the bench by the 2.0
  brain (75 / 511 areas, nav check 0 impossible links), .lsv finished, .lss built with bot_ls_surf_build on the ls-120surf brain.
- **Numbers** (bench, 10 bots, 6 min a run; table and per-run JSON in ~/loner-strike-bench/surf-results, notes Nav.md 7):
  water-run: a life's median distance 937-1,254 u before -> 2,624-2,664 after, past 3,000 u 18-20% -> 24-31%, falls 9.0-9.6 ->
  7.9-8.1 a round, biggest repeat fall spot 11-16 -> 7-8, stuck 0-49 -> 0-12 of ~2,200 bot-s (3 runs after, 2 before). ski_2: stuck 25-29 -> 0-15 bot-s (and 543 in one run: bots in the map's jail through a 5-min round),
  median distance 1,121-2,591 -> 2,457-2,728, past the ski's bottom turn 0-3% -> 6-11%, but that turn is still where most fall
  (4-5 a round before and after) - the one repeat pattern left; start falls ~1.5 a round either way. The smoke's "Ts stuck at
  spawn 46%" didn't reproduce on the bench (2.0 brain, either nav). Lines from the first second: 6,500 places at map start.
- **Checks:** tsc 0; play-surf.spec Chromium large+small + WebKit 3/3 (shots ~/loner-strike-bench/surf-shots, looked at);
  us-english-check, i18n-keys-check clean; rustfmt parse of the 5 Rust files. **Not run (no PC, no cargo on the Mac):**
  `cargo test --bins -- navpack navs gamebanana mcp::tests::surf_switches career::maps setup::tests` - please run at merge.
- **Merge notes:** navpack.rs/navs.rs/gamebanana.rs/mcp debug+tests small hunks; funmaps.json 2 lines + _note; CREDITS.md
  section; CHANGELOG 2 lines (1.2.0 Maps); Nav.md section 7. **Older r2-navs.sh copies don't know .lss and would delete
  navs/surf_*.lss** as not listed: nav pack uploads from now on use surf-120's r2-navs.sh (~/loner-strike-sim/navpack-next.py
  updated to carry .lss). A missing .lss only means the brain explores in-game for its first minute.
- Cleanup: bench ~/surf (server copy, builds, results) removed after copying what's kept to ~/loner-strike-bench/surf-results;
  nothing of mine running; the race agent's ~/race untouched. Mac: ~/loner-strike-bench/surf-navpack/try is a dry-run copy
  (hard links to navfix/pack-final), safe to delete. The Mac's disk hit 100% at ~12:28 (not this agent's files).

## r4b3-120 (round 4 batch B3 agent, 2026-12-18 02:56-04:10): bot chat labels and the line editor; nothing installed or pushed
Branch **r4b3-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b3), code commit **83b4afcb3**. Findings U-009, U-044, U-049
(REVIEW-2.0-r4.md B3).
- **U-009 labels:** chatlines.json `section.*` for all 401 sections that had none (530/530 English sections now; r_* replies first,
  then t_/jb/jbw/locker/memory), each saying the moment in plain words with the CS slang kept ("Someone asks what the map is",
  "\"Do something crazy\": no-scope", "Jailbreak warden: asked for a freeday, says no", "Told \"kys\", fires back"). Group headings:
  botchat.rs `GROUPS` + `group_id()` (read_shipped's group line only) map every English "; ---- heading" to an id
  (comingGoing, answers, reqDo, jb, locker, ...), named in chatlines.json `group.*`; 37 named lists instead of ~95 file headings
  (no more "(asked for with >tag)", "(gm_botchat_banter.inc)", "AI Conversation (run 9)"). An unmapped future heading shows itself
  without "(notes)". botchat-requests.ini: 2 comment-only headings so r_crazy_* / r_req_trade.. no longer sit under
  "someone buy me an awp". Line editor: title "A new line in <plain label>" (no brackets), reply picker by plain label (sorted),
  "In the file:" moved into a collapsed "Advanced: the line as the file has it". chatWords.ts: `replyLabel`, `splitReply`.
  New Rust test `every_shipped_section_has_a_plain_label` (every [header] has section.<name>, every group is mapped and named).
- **U-044:** modes() returns (id, menu name); status `modes` is now [{id, name}] (Known still ids); the condition picker and
  "in the Deathmatch mode" use the name (Ctx.modes). people.json hobbyWord.* capitalized (School, Work, ..., Football, Metal);
  only mid-sentence use is "is into Music", which reads fine.
- **U-049:** LineEditor tracks the checked key + check error: a failed check shows "Couldn't check this line: <reason>" with
  Try again; problems/preview only when fresh; Done busy while a check is pending, blocked only by fresh errors.
- MCP: /api/tools/botchat description says what group and modes are now (mcp/routes.rs, that one string).
- Fixtures: ui/tests/fixtures/botchat/status-en/de.json regenerated (LS_WRITE_FIXTURES=1). botchat-lint.py: 0 errors (warnings as before).
- **Tests (PC, S:\ls-agents\r4b3, slot1/slot2, -j 2, below normal):** cargo test tools::botchat 9/9 (incl. the new label test and
  the fixtures test), mcp:: 89 passed, --ignored mcp_route_coverage ok; tsc 0. Playwright botchat.config (headless): Chromium
  large+small 14/14, WebKit 7/7 (new specs: plain words + modes; failed check + Try again + Done waiting). Screenshots checked
  (S:\ls-agents\r4b3\shots).
- **BotChat.tsx part (B1's file): branch r4b3b-120** = r4b3-120 + merge of r4b1-120 (d756fceb9, clean) + **b10748b37**: the
  page's Ctx gets modes (shipped/your lines say "in the Deathmatch mode"), "In the files: [name] · note" under a collapsed
  "Advanced: where it is in the files", a line's trailing ">tag" shown as "(asks for a reply: <plain label>)" (LineText +
  splitReply), botchat.css 4 lines. Tested on b10748b37: tsc 0; botchat.config Chromium 14/14 + WebKit 7/7; B1's
  bot-unsaved.config Chromium 26/26 + WebKit 13/13. **Merge r4b3b-120 (it has r4b3-120 and r4b1-120); r4b3-120 alone works without it.**
- Shared botchat.rs (B2): I touched only GROUPS/group_id (new, above read_shipped), read_shipped's one group line, modes(), the
  modes field in known() and status(), and tests (greet.group, the new label test). PC: S:\ls-agents\r4b3 keeps only scripts,
  logs and shots (target and checkout deleted).
## smokefix-120 + brain ls-120prac (all-modes smoke fixes agent, 2026-12-18 04:00-05:10): ready to merge, nothing installed or pushed
App **smokefix-120** off feat14-120 6800ef33f (worktree ~/loner-strike-smokefix), code commit **97d85998d**. Brain **ls-120prac fad99146** off
ls-120feat14 131ede29 (worktree ~/regamedll-prac; only cs_bot_manager.cpp, cs_bot_ls_api.cpp, cs_bot.h - nothing in cs_bot_ls_zombie.cpp, so it
merges cleanly beside ls-120r4zp). Builds (~/loner-strike-bench/prac/ + SHA256SUMS): **Windows brain-prac.dll D07A9373A958** (PC
S:\ls-agents\smokefix\sfbrain.cmd, MSBuild Release Win32 v143 /m:1 CL_MPCount=2, slot3, RGDONE 0; pdb 2D288FB6CCB8), **Linux cs-prac.so
E0A2DED5E93E** (bench ~/smokefix-prac/bldprac.sh = bldsof14.sh's debian:11-slim Docker steps, glibc_test rc 0, 5.30.0.2513-dev).
- **1. Practice's brain commands were refused (serious).** Cause: the brain's ls_cmd KeyValue dispatcher (LsDirectKeyValue) had its own
  copy of the brain's command names (BOT_CMDS), apart from the list AddServerCommands registers and the FStrEq chain ServerCommand runs;
  that copy never got ls_prac. So with ls_cmd_direct 1 every ls_brain_now("ls_prac ...") in gm_practice (break, open, preview, trail,
  mark, goto, place, plant, clear, tap, nospread, pen, ev, rethrow, back, show) was turned down as "not a brain command", and ls_cmd.inc
  dropped it (said once per map per plugin). rcon/console worked because they go through the engine's command table.
  **Brain fix:** one table, g_LsBotCommands {name, handler} in cs_bot_manager.cpp (13 commands: ls_bot ls_plan ls_prac ls_dr ls_drace
  ls_air ls_ride ls_io ls_mode ls_weapon ls_sj ls_mark ls_light); AddServerCommands registers from it, ServerCommand runs from it
  (LsFindBotCommand, case-insensitive like the engine), LsDirectKeyValue takes exactly it (+ ls_creature, ls_veh as before). They can't
  drift again. **Audit** of every ls_brain_now in plugins/scripting and mods/ (gm_practice, gm_botapi, gm_botbuild, gm_tactics' ask(),
  gm_trail, gm_components, gm_jail, hns hidenseek + hns_bot_stealth): ls_bot, ls_plan, ls_creature, ls_light, ls_prac. ls_prac was the
  only one missing; nothing else broken. **ls_cmd.inc:** a refusal "not a brain command" (a brain that has the command but an older ls_cmd)
  now falls back to server_cmd (runs next frame, returns false = no answer now; a command nobody registered gets the engine's Unknown
  command, loud), other refusals (map changing, busy, ...) are not queued (a queued command could land on the next map). Every refusal
  is logged once per command (first two words) and reason, not once per map. Pairing: feat14 brain + new plugins = practice works via
  the queue (task_ev/rethrow answers need the new brain); new brain + old plugins = works (ls_prac taken directly).
- **2. Pistols/Deagle/AWP/Scoutz let map guns through.** pistols.cfg, deagle.cfg, awp.cfg, scoutz.cfg now set
  mp_weapons_allow_map_placed 0 (knife/grenadewar already did; every other mode in configs/gamemodes and mods/ checked: GunGame blocks
  pickups itself, hns/kreedz/paintball/soccerjam/basebuilder set 0, jailbreak/br/fun want 1). **gamemodes.sma** (apply_weapons ->
  apply_weapon_limit and new hooks; nothing else touched): g_WeapAllow = what the gm_weapons preset allows (same sets as its amx_restrict
  lines; knife + C4 always); a preset also forces mp_weapons_allow_map_placed 0 (put back when the menu picks All; apply_all resets the
  flag since base.cfg sets it again); Ham_Touch armoury_entity (cs_get_armoury_type) and weaponbox (m_rgpPlayerItems 34+, m_pNext 42)
  blocked for a disallowed gun; Ham_Item_AddToPlayer post on every weapon class -> task_weapcheck strips anything outside the preset
  (game_player_equip, a plugin's give); Pistols Only gives the side's pistol back if the equip left none.
- **Tests (PC, my own hlds copy S:\ls-agents\smokefix\srv of F:\ls-smoke4\srv, 127.0.0.1:27611 -nomaster +sv_lan 1, below normal,
  hidden, stand-in PracTester as the person; runner S:\ls-agents\smokefix\run\sfprac.py):** plugins amxxpc 1.10: all 41 (plugins/ +
  gungame, hns x2, shero, basebuilder, gm_simrec) build, only the 3 old warnings (gungame, hidenseek, superheromodnvault).
  New brain + new plugins: grenades drill on de_inferno via prac_do/chat: break *74 -> brk dead=1 ("break ok"), preview on, trail 20,
  mark ok, goto ok, show ok (T bot threw lineup 5029, "shown"), prac_do #bot rethrow -> "rethrow ok flash", back -> "back ok flash
  run", clear, ev polled every tick (serial climbing, land/shown events); de_nuke door *60 "open ok", held open after a doorclose;
  retake de_dust2 "plant ok" + Planted_The_Bomb; prefire de_dust2 long "place ok" x7. **AMXX logs: no [ls_cmd] lines, no errors.**
  fy_pool_day, 10 bots, kills by weapon from the closed HL logs: **Pistols usp 15 / glock18 8 / knife 9; Deagle deagle 40; AWP awp 9;
  Scoutz scout 32** (was 24 of 33 rifles), mp_weapons_allow_map_placed 0 in all four.
  **Pairings:** feat14 brain 9AA193FE90D4 + new plugins: every ls_prac call logged once ("didn't take ... queued to the console
  instead"), and it still works through the queue (show ok, rethrow ok, back ok, break ok, preview/trail/mark); new brain + feat14's
  gm_practice/gamemodes (D760879A9E4E / 1251A0629377): show ok, rethrow ok flash, back ok flash run, no [ls_cmd] lines.
  The server copy and build clones are deleted; scripts, logs and the compiled .amxx stay in S:\ls-agents\smokefix.
- **For integration:** merge ls-120prac fad99146 with ls-120r4zp (different files) and build once; ship the brain together with these
  plugins (old brain + new plugins is safe, just no ev/rethrow answers).
## r4b1-120 (review 4 batch 1 agent, 2026-12-18 02:55-04:00): ready to merge, nothing installed or pushed
Branch **r4b1-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b1), code commit **7e9a0a8a2**. UI only (no cargo,
no plugins). REVIEW-2.0-r4.md B1: U-001, U-004, U-006, U-010, U-011, U-047, U-050, U-080.
- **Files:** BotChat.tsx, botchat.css, People.tsx, people.css, PlayerConfig.tsx, SprayMaker.tsx, Hobbies.tsx (**3 lines only:
  10, 246, 276** - line 10 swaps the now-unused `useNav` import for `sectionLabel`, which :276 needs; B2 owns the rest),
  locales/en chatlines.json (save.info, shownOf, showAll, finishFirst, save.finishLine, onDisk.*), people.json (onDisk.* only,
  after "saved"), playercfg.json (onDisk.* only, after "saved"); new tests/bot-unsaved.spec.ts + bot-unsaved.config.ts.
- **What changed:** the three pages read their files once (staleTime Infinity, no refetch on focus; People sets that for the
  whole ["tools","people"] key so Hobbies' hobby-words queries too). Fresh data no longer resets edits: a fresh start only when
  the language/game changed, nothing is unsaved, or it's the page's own save/put back/Reset to default ("ls-files-restored");
  otherwise a "changed since this page loaded" banner offers Load the new / Keep my edits. Crosshair & config keeps its focus
  refetch (the game writes config.cfg on exit) behind the same guard. useDirty + useSaveOnQuit on botchat (an open line editor
  counts; Save and leave refuses while a line is open, says so), people, playercfg. Cross-links use useLeaveFor (Hobbies
  dispatches "ls-leave-for", People handles it). People save: awaits the hobby-words refetch before resetting (no snap back),
  invalidates ["tools","botchat"]; Bot chat save invalidates the other languages + hobby words. Edited own line found by
  identity, other own lines' Edit/Remove disabled while editing. Sticky section lists off once stacked. Never together: ruled
  rows, subgrid columns, Remove level with its pair (stacks under 900 px). Plain save.info, "Show all N lines", remove sheet
  shows section labels. No game: NoGameHelp (Steam links, Look again, Choose the game folder) in Crosshair & config and Spray
  maker, both re-read after it.
- **Tests (PC S:\ls-agents\r4b1, headless, Playwright browsers in that folder, Vite :5291):** tsc 0; bot-unsaved.config
  (Chromium 1440 + 1024, WebKit 1440) **39/39**; botchat.config (existing spec, all three) **15/15**; us-english-check and
  i18n-check en clean. Screenshots looked at: Bot chat editor 820x600, leave question, changed-on-disk banner, Hobbies remove
  sheet, Never together 820/1440, Crosshair no-game: ~/loner-strike-bench/r4b1-shots.
- **Open:** U-006 step 3 (a file stamp in chatStatus so botchat::save refuses a stale page, e.g. after an MCP edit) needs
  tools/botchat.rs, which is B2/B3's file: not done here. LineEditor's own text isn't visible to the page, so "Save and leave"
  with a line open asks the person to click Done first rather than saving it.
## r4b15-120 (review 4 batch B15 "First run and Settings", 2026-12-18 02:56-03:40): ready to merge, nothing installed or pushed
Branch **r4b15-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b15), code commits 6a5070f68, ce207a862. UI only (no Rust,
no plugins). Decisions as given: U-090 voice pack as its own "Bot voices" line; U-097 badges clear once seen + Privacy new; U-098 a card
click in Everything switches to Let me pick with that mode off.
- **U-090** Setup.tsx: aiDownloads returns {what, bytes, pack}; "AI models" total = AI only ("No AI models" true for Just play), the
  pack is a "Bot voices" row beside basics/modes (setup:choose.sumPack now "Bot voices"); the space check and bar still count every
  byte ("The downloads need ..."); modes row ~85 MB x picked/usable; time line and done tip say voices/game when no AI is picked.
- **U-098** modes sheet: no disabled cards; a click in Everything = Let me pick minus that mode; Done/Esc set Pick only if the chosen ids
  changed; picked cards show a check (.check) and a --signal edge (styles.css `.pick:has(> .check)` 3 lines after `.pick:disabled`).
- **U-099** NoGameHelp + Setup's NoGame: Look again awaits the scan/app refetch; still none -> warnbox "Still no Counter-Strike 1.6 or
  Condition Zero found ..." (common:noGameHelp.stillNone) and focus on Choose the game folder.
- **U-095/U-097** hubs.ts SETTINGS_PARTS (+settingsParts, settingsPartWords, useSettingsSeen, openSettingsPart) feeds both the chips and
  Jump to. Jump to: `set:<part>` items, ranked with pages by name match (same/starts/has), part first on a tie; synonym-only parts after
  the pages ("forget" still gives Bot memory first). nav.json jump.settings_<part>. Badges: overlay, accessibility, privacy, downloads;
  seen ids in localStorage ls.settings.seenNew (try/catch), set when any way focuses that part. About chip (#settings-about).
  Downloads chip now only on the computer (its section always was).
- **U-092/U-093** OverlaySettings: "moved" note only with a career; phoneNote/phoneLink reworded ("Use on your phone →"); menu switch
  "Open the in-game menu instead of the overlay" + overlay2.menuKeyNote with {{key}} (menuKeySub removed), overlay2.values says
  "in-game menu"; line under the key row while menu + key are on (settings:overlay.keyMenu).
- **U-100** setup.json "Library › Mods" x3. **U-101** practice recordBest "closest N units off" + recordBestTip (title). **U-102**
  downloads page.switchesIn with a <bots> link (switches/openBots removed from en; stale in other languages, not a problem).
- **Tests (PC S:\ls-agents\r4b15: own clone, node_modules junction to ailangs', pw browsers junctions; Vite 5415, LS_API closed):**
  tsc 0; new tests/firstrun-settings-r4.spec.ts + tests/r4b15.config.ts (Chromium 1440, WebKit 1440, Chromium 1024): **33/33**;
  onboarding.config 18/18 (2 expectations updated: Just play total, Recommended 4.2 GB); bots.config server-sections, career-overlay,
  botmemory, nav-hubs, hub-keys **94/94** (server-sections/career-overlay strings updated; botmemory's "forget" caught the ranking,
  fixed). Some early runs were cut short or failed ("This page didn't load") when r4b1's
  cleanup (03:09, 03:28 PC time) killed processes under S:\ls-agents\r4b1*; every suite was rerun clean after that.
  i18n-check 0 problems, us-english clean.
  Shots looked at: ~/loner-strike-bench/r4b15-shots (PC S:\ls-agents\r4b15\shots).
## r4b14-120 (round 4 batch B14 "Global look", 2026-12-18 02:56-04:10): ready to merge, nothing installed or pushed
Branch **r4b14-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b14), code commit **dad3dabf5**. REVIEW-2.0-r4.md U-034, U-091,
U-094, U-096. UI only (no cargo). Files: app/ui/src/styles.css, App.tsx (OverlayButton, the Waiting call + Waiting), new
public/fonts/counter-strike-hyphen.ttf, new tests/global-look.spec.ts + global-look.config.ts. Friends.tsx/Addons.tsx untouched.
- **U-034 (decision U-034: gunman only in the logo and wordmark):** --stencil is now "Counter-Strike Text" = the CS font without
  U+002D plus counter-strike-hyphen.ttf (664 bytes, one glyph: the CS font's own en dash, 30 units lower so it sits mid-height on its
  small capitals; same hhea/OS2 metrics, so line boxes don't change). New --logo (the whole CS font) for .brand and .setup-pane
  h1.brand-name. En/em dashes in the CS font were already plain. Not changed: the Spray maker's canvas text (uses "Counter-Strike"
  directly), share cards (src-tauri share/text.rs) and the website: they still draw "-" as the gunman (other batches/owner call).
- **U-091:** @media (max-width: 1000px): strip gap 12, map column shrinks (name ellipsis, meta >= 9ch), thumb 52x32, score without
  the T/rounds/CT row at 18px (3ch columns), Overlay = icon (svg, name kept in a clipped span), Radio = icon via CSS mask (text at
  font-size 0 keeps its accessible name), Working label max 12vw and shrinks, .live never shrinks, .strip-actions min-width auto.
  Wider than 1000 px nothing changes (diffed).
- **U-094:** Waiting gets noGame={!!app && !app.game} and then renders <NoGameHelp compact /> (Steam links, Look again, Choose the
  game folder) instead of "Start a game"; Bots keeps its AI & voice and Memory tabs (NoGameHelp is its waiting element).
- **U-096:** .address = 600 30px/1.1 monospace, letter-spacing 0 (phone 26px and .qr-row unchanged).
- **Tests (PC S:\ls-agents\r4b14, own node_modules copy + own Playwright browsers in S:\ls-agents\r4b14\pw, headless, below normal,
  no Edge):** tsc 0. global-look.spec **15/15 Chromium + 15/15 WebKit** (hyphen width in a title < 0.5 em, logo and setup name
  > 0.6 em; Pick modes dialog title; address monospace; no-game Rules/Players/Effects/Bots + AI & voice tab; strip at 820/900/1000 live
  with a long map name + download + busy label, and idle: badge whole and inside; 1440 keeps labels). Related existing fake specs
  (bots.config, large): play-page, nav-hubs, bots-tabs, small-screens, career-ux **140 passed, 30 skipped, 0 failed**.
- **Screens:** whole fake app (tests/fake-app) every section + server Dust2 only (Overview, Game > Add-ons) + Stats 5v5, 1440x900 and
  820x600, base vs branch pixel-diffed: at 1440 only the "Add-ons" title's hyphen changed; at 820 only the strip (Live was cut off
  before, whole now) and the Add-ons titles. Looked at: strip live/idle 820/900/1000, Setup Pick modes, Add-ons, Friends address,
  no-game Rules and Bots.
- Note: my first runs used the Edge channel + F:\ls-dev\pw-wk before the coordinator's no-Edge rule; everything above was rerun on
  headless Chromium + WebKit. Some of my processes were killed by r4b1's cleanup at ~03:28; the affected capture was redone.
## r4b9-120 (review 4 batch 9 agent, 2026-12-18 03:00-04:00): Career other pages, ready to merge, nothing installed or pushed
Branch **r4b9-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b9), code commit **4e8a3d7ba**. Findings U-058, U-059, U-062,
U-063, U-065, U-066, U-067 (REVIEW-2.0-r4.md B9). **U-056 skipped:** same root cause as careerflow2-120's C-016 ({{league}} in
league2.past.founded, rooms.newc.worldTextYear / pastNone, pastKit and NewCareer's startLeague), already fixed there.
- U-058 coachLive.tsx useCoachWords: cache key = career:night:part:notesTag(notes) (a replayed night / another half asks again);
  an answer with nothing said is dropped so a later look asks again; onSaid([]) whenever the key changes (Coach and useHalfView);
  ResultPage `<Coach key={n.id}>`.
- U-059 live.noRecorder: "couldn't add its match recorder" + the real next step (the next night retries recorder_in_game; Mods >
  Repair Loner-Strike puts AMX Mod X's compiler back). career-live spec updated.
- U-062 tools/health.rs: Busy {Game, Server} + busy_words(Tools | Career | YourNight). A Career run stopped for the game or a server
  sets Run.busy ("game"/"server"); crash.rs gather_server reads it, classify -> quit/busy_game|busy_server, words() and stops.tsx
  say "Paused: you opened Counter-Strike ... Close the game and press Let bots play: bots go on from round 8. Or press Go on: play
  ..." (the note isn't suffixed with the raw reason). start_career answers in Career words; **career/mod.rs skip_now (one line)**
  starts through new start_your_night ("Counter-Strike is open. Close it, then press Let bots play."). Tools keeps "map simulator".
  New en server.json keys tools.health.{careerBusyGame,careerBusyServer,yourNightBusyGame,yourNightBusyServer}. stopped.json and
  hardcore-warn.json fixtures carry the busy stop (career_ui_fixtures generator in mod.rs tests makes the same).
- U-063 parts.tsx sparLine/rulesLine(n, c?): practice.sparRules "{{rounds}} rounds, all played: {{line}}." with practice.sparLine.*
  ("Sauna Rush playing like your rival, Night Shift."); Week.tsx:290, MatchNight.tsx:107 and PracticeTab pass the career.
  **MatchNight.tsx:124 (the console's sys line) left as rulesLine(n)** to avoid a conflict with careerflow2-120's edit right under
  it: after both are in, change it to rulesLine(n, c) (without c it says "the sparring clan").
- U-065 CoopHost useHost: {v, err, load}; error + Try again (BusyButton "Trying…") instead of a spinner; the 5 s poll stays.
  coop.json tryAgain/trying.
- U-066 NewCareer Sec n optional, step 3's four sections unnumbered; rooms.newc.quick.results = "Consequences".
- U-067 parts.tsx MemorialBody (rooms-five + rooms-moments), used by Careers.tsx MemorialCard and MemorialPage; greyed Crest 96 in the
  hero (career.css .career-memorial-crest; the unused .career-memorial-players/moments rule removed).
- **Tests (PC S:\ls-agents\r4b9, slot1, -j 2, below normal):** career::crash:: 11/11 (busy classify, gather_server, words),
  tools::health::tests::busy_words_for_career_and_tools 1/1. tsc 0. Playwright (vite fakes, Edge 1440 + WebKit 1440):
  career-coach + career-coop + career-rooms 56 (55 + the coach-map first test, which timed out only as the first test on a cold
  vite and passed 4/4 on rerun), career.spec + career-live targeted 16/16; new specs: coach words per night (U-058), co-op error +
  Try again (U-065), step 3 unnumbered + quick "Consequences" (U-066), memorial look (U-067), stopped-night words (U-062),
  practice line (U-063), no gm_simrec (U-059). Screenshots checked: stopped night, co-op error, step 3, memorial, Hall card.
  i18n-rust: my keys match (the script's other diffs - badRegion(s), lanField, notQualified - predate this branch).
  After the last test run the two Busy::Server messages switched from \u{201c} escapes to the literal quotes (same text) so
  i18n-rust extracts them as in server.json; not re-run in cargo.
- Merge check (git merge-tree): clean with careerflow-120, careerflow2-120 and every r4bN-120 with commits at 04:00.

## INSTALLED 2026-12-18 00:58-01:02 on the PC: **feat14-120 e28ffd577** (the 2.0 features install), package exe **DA6271730131**, brain **ls-120feat14 131ede29 = 9AA193FE90D4** (game + tester)
- Rollback: **F:\ls-dev\rollback-c13e.ps1** -> cut13-120 e0689ad1d (exe DDE8DFC8D8F8, brain 6539249A7A31, Full v6; app from F:\ls-dev\keep-c13-e0689ad1d;
  Career saves put back after "yes" / -Yes): -DryRun passes, lists 1 Career save (c-20798-1) in the backup and now, people.ini back with the
  plugins. rollback-c13.ps1 -> c12 -DryRun passes. Backup F:\ls-dev\backup-before-c13-20261218-005809 (backup-c13e.txt; appdata\careers
  c-20798-1, game addons with people.ini).
- Checks: game closed; Play and tester outdated=[]; pack 2d; gm_practice in cstrike, czero, tester; 37 chatfilter lists; GPU only the new
  app's helpers; F:\gpu-lock free. Helpers as before (ls-voice 13FB33CB32F4/-vk 5FE53EBAB759, ls-intent 2290B73EB817/-vk 26C7E9C5C34E, ls-tts
  B4EB904D4945/-vk 1141DFB29D2E).
- Gates: incremental run on e6eb35a51 (above) + planfix: selftest 1258/0; **voice gate g10** (DA6271730131's plugins, gm_botchat 0C81BD51D49A,
  feat14 brain, Full v6): silent orders 0 in Mg10 (6 of 6 said, 1.90 s), Bog10 (13 of 17 said, 1.39 s; "Some of you push mid with me."
  answered "lets go" at 1.1 s), Rnog10 (6 of 9 said, 1.41 s); AI replies 145-160 ms; Lang10 replies in ru/de. Radio WebKit "start their
  streams" passes on the Mac (2/2). Linux brain gates (release): pass (the ls_outpost dip, c12 9/10/10 vs feat14 8/8/8, was noise: 8 pairs on the bench, feat14 76 waves vs 461e2e94 70).
  streams" passes on the Mac (2/2). Linux brain gates (release): pass, with an ls_outpost dip (c12 9/10/10 vs feat14 8/8/8) to look at.
## r4b7-120 (review 4 batch B7: Career regions, cups and World Finals, 2026-12-18 03:05 WIP + 07:30-08:00 takeover): ready to merge, nothing installed or pushed
Branch **r4b7-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b7); code **96d16dce4**, spec + fixtures **0fd18764d** (the hung agent's WIP 11c024636
  squashed in). Merges clean into feat14-120 c54667964 (git merge-tree). Not in the 07:00 install.
- **U-015** recordings.rs keptRecordings (career extra): Replay later on a fixture keeps its recording's name at career level (live.rs api_keep),
  trim + close_season copy kept fixtures' names in (note_kept), others() pins them, named_elsewhere counts them, a missing file lets the name go.
- **U-016** regions.rs worlds_view (mod.rs view "worlds": how/top/cup/instead/waitingSure); LeagueTab card worded from how you got in
  (worlds.invitedChampion/Cup/CupRunnerUp/RunnerUp/Field + invitedCost), stay note + danger confirm naming who goes instead; path.wildcard + tiersNote.
- **U-017** (Decision, recommended): regions::cup_pending_for_me blocks cups::after_week offers and cups::join (more.cupRegional); cups::free_at +
  insert_night: Real time cup nights 90 min from any undone night, in time order (cups.rs add_night, regions.rs my_night).
- **U-019** weekKit howLabel (play/watch/skip/quick/coop/noshow/forfeit, else League report) in feed, FixtureRow, Regions gameState; league.how.noshow/forfeit.
- **U-054** LAN list label by sf*/final; regions.css shows the label in the compact lv-lan-games list (it was display:none).
- **U-055** going_how Sure/Maybe{champion,inCup}; Regions Field shows worldView.waitingFieldMaybe(/InCup) instead of "You're going".
- server.json regenerated by i18n-rust.py (stale regions keys badRegion/badRegions/lanField/notQualified).
- Tests (PC S:\ls-agents\r4b7, slot1, -j 2): `cargo test --bin loner-strike career::` **327 passed / 0 failed** (new: two_cup_nights_never_share_a_slot,
  a_kept_recording_outlives_the_season, losing_the_top_final_is_a_maybe_until_the_cup_says, no_weekend_cup_while_your_regional_cup_is_on,
  the_invite_says_how_you_got_in_and_who_goes_instead); regions_ui_fixtures regenerated (stale since live watch/locker; +regions-maybe).
  tsc 0; us-english-check, i18n-rust --check ok. Playwright headless (no Edge): career-regions 16/16 Chromium (large+small) + 8/8 WebKit;
  career-league + career-week + career.spec 146/146 Chromium + 73/73 WebKit. Shots ~/loner-strike-bench/r4b7-shots (invited, stay-ask, maybe, lan-games).
- Follow-up **4b3425169** (coordinator's check of regions-maybe): league result news ignored the outcome, so a forfeit or no-show read as "ran over"
  (real backend, not only the fixture). season.rs write_news + regions.rs cup_over now say news.forfeit/forfeitFinal/noShow/noShowFinal and
  cupWonForfeit/cupWonNoShow; no rivalry from a given score; weekKit feed knows the keys. regions-maybe's final is a real forfeit now.
  Rerun: cargo career:: **328/0** (new a_forfeit_or_no_show_reads_as_one_in_the_news), tsc 0, career-regions + career-week 38/38 Chromium + 19/19 WebKit.
- Follow-up 2 (coordinator, B6 merged): feat14-120 c54667964 merged into r4b7-120 (ledger both sides kept); **a6bb059f7**: story::given (noshow/forfeit)
  = not judged as played: #clan says only irc.noShow / irc.forfeited, no deck question, Locker moments wait (lockermem), no form/morale/growth,
  rep, rivalry heat, looks or bench grumbling; site posts more.site.post.noShow/forfeit. Test a_no_show_or_forfeit_is_not_judged_as_played.
  realtime-noshow.json edited by hand to the new output (career_ui_fixtures needs LS_CAREER_RESULTS bench files, not on hand).
  Rerun: cargo career:: **349/0** (on the merged head), tsc 0, career + regions + week + locker-deck + lockermem specs 168/168 Chromium + 84/84 WebKit;
  shot career-locker-noshow-1440.
- Person check: a Real time career with a weekend cup round and a regional semifinal the same week (times 90 min apart, both playable);
  Replay later on a rival's match, then next season, then still in Replay.
## r4b6-120 (round 4 batch B6, Career: Locker room, 2026-12-18 03:00-04:05): ready to merge, nothing installed or pushed
Branch **r4b6-120** off feat14-120 6f410704f, feat14-120 6716309bc (careerflow) merged in (worktree ~/loner-strike-r4b6). REVIEW-2.0-r4.md B6:
- **U-002 layout:** 761-1200px is now two columns (channels, chat) with nicks + profile under them, in rooms.css after its base rules
  (career.css's unprefixed 1200px rule lost to them on order); the 1180px three-column rule is gone; the log keeps
  clamp(200px, 100vh-400px, 560px), the box grows with the question; the 760px phone layout pins main/side to column 1.
- **U-012 next match:** deck facts `nextMatch` (a match night still to play, never tonight); eligible()/chat_ok() refuse anything that
  uses nextVs/nextMap without one (next_known); nextMatch in ringerNeeded, hltvSlots, predictionLow, lunchBet, playoffPush, mapOfTheWeek,
  nervesBefore, predictionsUp (shoutcastOffer is covered by the backstop: its deck.json line sits next to careerflow2's ladderChallenge
  edit). finish_night_core: season::after_my_night now runs before story::deck.
- **U-013 tiers:** facts `top` (regions::top_division, a custom league's top tier too) and `bottom`; promotionRace/goingUpChat `!top`,
  invitePressure/inviteFridge `top` (+ division in their words), relegationFear `!bottom`. The Locker room shows `division` by divName
  (custom tier names; "Main", never "main") in waiting questions and chat lines (LockerTab named()).
- **U-014 money:** story::answer refuses a choice the fund can't pay (career.fundShort); deck view sends `affordable` per choice and its
  default as deck::default_choice (the first free one when the default costs more than the fund); default_answers uses it. LockerAnswer
  greys it out with "The clan fund has $N: not enough for this one." pingComplaint fund>=25, ventVsTeamspeak fund>=10. The ledger line
  (fix step 4) is NOT here: careerflow2-120 adds it in deck::answered (C-024); merge that, not two.
- **U-021 (decision):** rivalSalty ("{{them}}-{{us}}. lucky. rematch?" / "our awper was lagging, whatever") when their best lost:
  story::ask maps rivalTaunt with result "lost" to it (rival_word) and gives both the clan's name; rivalTaunt says "{{clan}} lol. more
  like daycare". Choices, memories, team2 ties, lockermem (rivalSalty.1 argument), alerts (career.notify.salty), CHOICES. careerflow's
  after_night gap counts rivalSalty too.
- **U-057 cups:** facts regionalCup, cupFinal (stage final or weekend round 3), cupThird; cupRun/cupRunChat `!cupFinal && !cupThird`,
  cupExit/cupOutChat `!cupThird`, qualifierBrackets `!regionalCup`; cupRun's context says "the cup".
- **U-061 #pickup:** one channel after #find-a-scrim (badges like the others); its page is "Pickup games ›" in the topic bar.
- **Tests (PC, slot1, -j 2):** cargo `career::` on the merged tree (with careerflow) **333 passed, 0 failed** (first run before the
  merge: 1 failure, deck an_answer_does_what_the_page_says paying $15 from a random fund under $15, fixed). New deck_locker_tests.rs
  (5 tests). tsc 0. Playwright Chromium + WebKit on the merged tree (bots.config fake app; a PC-only config): career-locker-r4 (new),
  career-locker-deck, career-more-people (pickup spec updated), career-rooms, career-lockermem: **74/74**. Screenshots at 820x600,
  1024x640 and 1180x800 checked. us-english-check clean. Merges cleanly with careerflow2-120 (git merge-tree).
- **Open:** openSmurfs still says "Open"/"Main" by name (not in B6's list).

## careerflow3-120 (follow-up, 2026-12-18 04:10-04:25): ready to merge, nothing installed or pushed
Branch **careerflow3-120** off feat14-120 71787243d (worktree ~/loner-strike-careerflow), code commit **800c440fb**. careerflow2's C-025
leftover: the Locker room's scrimWorst ("had the roughest scrim of the clan (10 kills, 7 deaths)") came after a 10-2 win. story.rs
after_night's scrim block asks it only after a really bad night (`bad_night`: more deaths than kills, four or more); else the star's
turn or nothing. Test story::the_worst_is_asked_only_after_a_really_bad_scrim (10-7 and 5-5: no; 3-10: yes).
- **Tests (PC S:\ls-agents\cflowfix, slot1, -j 2, below normal):** career::story 8 passed; career:: **343 passed, 0 failed**;
  a_season_of_nights passes. Not in the morning install (after its cut-off); not merged.

## careerflow-120 (Career flow fixes from the season walkthrough, 2026-12-18 02:05-03:15): ready to merge, nothing installed or pushed
Branch **careerflow-120** off feat14-120 6f410704f (worktree ~/loner-strike-careerflow), code commit **7e219caea**. CAREER-FLOW.md
C-001..C-006, C-009..C-011, C-013, C-014 (+ from careerflow2's list, already done here: C-008 keepBest, C-017 text, C-025 three bullets).
- **C-001 guide once a career:** view `firstWeekDone` (calendar.rs first_week_done: calendar > 1, a season in the history, or a match
  played); home.tsx useGuide ends on it, not on this calendar's nights. Older saves count from history/calendar. Help's "Show the guide
  again" now really brings it back (localStorage ls.career.guide.again: runs on its Next buttons). **C-014:** a step done stays done (a
  later one done fills the earlier ones, written to the done flags), so new questions after night 1 never relock step 2. **C-013:** own
  clan short of four: step 1 is "Sign your clan" (Open Tryouts), Home's Next up says "Sign N players first" (no Play it); the Locker
  room step says "Look round the Locker room" when nobody is waiting (guide.steps.tryouts / lockerQuiet).
- **C-004 stats label:** ladder.rs next_season keeps the stats (statsexport::keep_season) before the season and year move on. The other
  writers in next_season were already before it (pin/archive/history/past).
- **C-003 season draw:** season.rs `Draw` (seeded by the career seed and the calendar number; calendar 1 stays the authored season):
  the clans' round-robin order (yours first), a normal season's map order (short seasons keep their per-season slot offset), and a
  coin for home/away; the positional week uses the same draw. **Home/away made fair for every season** (league::balance_home: the
  circle method left a clan 6 home weeks and another 0; now 3 or 4 each). The preseason scrim of a new season: your first match's map
  against a partner who isn't that week's opponent (season::scrim_partner by calendar).
- **C-002 rest night:** `Career::next_playable` (never a rest night): the view's `next` (lineup/Get ready) and `scout` use it;
  missing_map skips rest nights (so Play/Skip on one gets "A rest night isn't played..." instead of the blank-map dialog). UI:
  MatchNight falls back to nextReal (also when the picked night is a rest night), isNext = nextReal (Real time: the first not done);
  GetReadyRail and the result's "Next up" use nextReal.
- **C-005 site letters:** overview.rs find_marks(map, ...) letters bomb sites by the brain's map knowledge (KNOWN_SITES: the retake
  table's site middles from the era demos + the era plans' named sites, 3D nearest within 900u) for dust2, inferno, nuke, train,
  cbble, tuscan, mirage, prodigy, piranesi; else the targets' own names (tgt_a, bomb_b, targetb, a_crates, cratesa, target01, bomb2);
  else map order among the letters left (same target name = one site: prodigy's A is 3 zones). Mark.sure (serde skip);
  playbook::places groups zones per letter and uses the nav's BombsiteA/B only when the letters are order-only (the CZ navs swap
  inferno's and train's). Live map picture cache look n1 -> n2 (redrawn once).
- **C-006 coach map:** coach_options = the live map's look (black, bomb+rescue marks, north); halftime.rs asks preview.png with
  overview::COACH_QUERY.
- **C-011 hidden-server start errors:** tick_season's start error / no files -> mod.rs start_failed: the fixture's note and a try (once
  a minute), league.extra simProblem {fixture, error, at, tries, max}; at MAX_TRIES settled by the league report (journal). A failed run
  shows the same. Week page: "A league match couldn't start" box (role alert) with Settle it now (POST /league {settle: true}, new,
  CHANGES route already) and Use Quick for the league (/level quick clears it). MCP /api/career text says settle.
- **C-009/C-010 Locker room:** story.rs after_night: one question after a scrim (star or worst, turn about two nights back, nobody who
  just spoke) plus at most one once-a-season call; one after a match (afterWin told by Celery or a 21+ player who played, never the last
  teller, not within 4 nights; afterLoss only when the blamed died first >= 2 times and more than anyone else; else their taunt, not
  two matches running). Cap ASKS_PER_NIGHT = 2: the deck asks only into the room left; story::trim_asks (finish_night's last step) lets
  the least pressing go with their lines (more.rs offers/claims never). Changes are only in those functions + new helpers.
- **Also:** coach keepBest only for k >= 5 and k > d (C-008); "N of M planned grenades thrown" (the brain counts thrown vs called off,
  C-025); tryouts reopen with four signed says the bench room (C-025); Quick level's Let bots play note (C-025); bots-only warmup text
  on another clan's match (C-017 text; the Get ready rail over it is still there: careerflow2).
- **Tests (PC S:\ls-agents\cflowfix, slot1, -j 2, below normal, target seeded from integration target-base13):** career:: **328 passed**
  (new: ladder a_new_season_draws..., mod a_rest_night_is_never..., a_league_match_that_cant_start..., a_season_of_nights_asks...;
  story trim + rotation; coach the_nights_best...); tools::overview incl. bomb_sites_are_lettered... and the_coach_map...;
  mcp_route_coverage ok; **full cargo 2341 passed / 5 failed = the 5 known** (on c532acd52; the tip adds one UI line).
  Playwright career-flow.spec (new, 7: guide once a career / Help again, own clan Tryouts step + Home sign first, rest night Play,
  stuck league match with Settling...): **all career*.spec Chromium large+small 474/474** (c532acd52);
  on the tip 7e219caea career-flow + career-ux + career-coach **Chromium large+small 48/48, WebKit 24/24**. tsc 0. Shots ~/loner-strike-bench/careerflow/shots.
- **Real path (PC, serve_updates_dev on 127.0.0.1:8517, own app folder S:\ls-agents\cflowfix\appdir, small game copy):** new career
  (Quick), every night by Let bots play to the semi: 1-2 questions every night, no zero blame, afterWin by celery then ethan; Start next
  season: firstWeekDone true, **0 of 28 fixtures the same**, scrim1 sr -> i4; stats export: all 17 matches / 170 player rows / 337
  rounds "Spring 2004" (seasons: Spring + Summer); season 2 to its rest night r2, app closed and opened: view.next s2, skip on r2 ->
  "A rest night isn't played...". Coach and live de_dust2 pictures: black, B on the tunnels side, A on long A.
  ~/loner-strike-bench/careerflow/real.
- **Merge notes:** touches career/{mod,story,deck,more,ladder,season,league,calendar,save,coach,tryouts,halftime,live,knows,feel,
  playbook}.rs, tools/{overview,callouts,tacticsmap}.rs, practice/mapfill.rs, mcp/routes.rs (/api/career text), ui career
  {home,Week,MatchNight,ResultPage,types}.tsx/ts, live/WatchMatch.tsx, week.css, en career.json + server.json, tests career-flow
  (new) + career-coach (picture URL). find_marks and Scene::build take the map's name now.
- **Open:** the Get ready rail over another clan's watch page (C-017's second half) left to careerflow2.
## r4b5-120 (round 4 fix batch B5: AI Conversation naming and Bots tab bits, 2026-12-18 02:56-03:45): ready to merge, nothing installed or pushed
Branch **r4b5-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b5). Findings U-035, U-046 (Decision), U-048, U-051, U-052, U-053.
- **U-035:** catalog names "AI Conversation Light/Full" (remove confirm, downloads panel, start errors); app-fakes.ts names and sizes match.
- **U-052:** linux.rs `fail` lines + known_failure name AI Conversation ("AI Conversation needs a newer processor on this machine (AVX2).",
  "Couldn't download the program AI Conversation runs on (llama.cpp).", "AI Conversation didn't start on the server (...), so it's off again."
  ...); en server.json smartchat.linux* updated by hand (same text i18n-rust.py writes; the file was already out of date on feat14 for other
  keys, not regenerated). Not wrapped again in linuxSetUpFailed: each reason names the feature already, and "Try again" is wrong for AVX2.
- **U-046 (Decision, recommended answer):** Light/Full (ModelChoice, new `flat` prop) is the Model row, with Try it beside it; the fold
  ("Model files") keeps download/Remove and OrderFiles. Card words: Light "Fast, and works on most PCs. Writes English only."; Full "Better
  replies, in other languages too. A bigger download, and slower on the processor." (tierLightInfo/tierFullInfo, also on server tabs). A pick
  that has to download asks first (pickAsk, OK = "Download (1.3 GB)"). site/docs.html AI Conversation tip 1 updated.
- **U-048:** Bot friends "Reading your bot friends…", an error or list-less answer shows its reason + Try again (refetch); Memory tab
  "Opening Memory…"; Match reviews "Reading your match reviews…", a review "Opening the review…" and, when unreachable, "Couldn't open this
  review." + Retry. New en keys: botfriends people.loading, bots openingMemory, coach page.loading/review.loading/review.loadFailed.
- **U-051:** own spray Remove asks (bots sprays.removeAsk). **U-053:** friend cards and the Make-a-friend kind list use archLabel.
- **Tests (PC S:\ls-agents\r4b5, slot2, -j 2, below normal, target seeded from integration target-base13; folder removed after):**
  cargo test smartchat:: **80 passed / 4 ignored**; tsc 0; us-english-check + i18n-check clean. Playwright (bots.config specs bots-tabs,
  bot-sprays, botfriends, coach-reviews; Edge channel): **large 39/39, small 39/39**, narrow 820 model row 1/1; **WebKit 38/39**: the one
  failure is bots-tabs "Try it: kept up while open..." (page.clock + hidden window), which fails the same on feat14's SmarterChat.tsx.
  New specs: model row + pick asks, a model that's here switches at once, Memory loading label, spray Remove asks, friend kind names,
  Bot friends loading/error/retry, Match reviews loading + review Retry. The spray specs now answer through open()'s handle (a reload
  after open() left fetches WebKit reports as page errors). Shots looked at: ~/loner-strike-bench/r4b5-shots/.
- **Merge notes:** files catalog.rs, linux.rs, en server.json (smartchat.linux* only), SmarterChat.tsx, PeopleFriends.tsx, Bots.tsx (Suspense
  fallback only), coach/Reviews.tsx, BotSprays.tsx, en bots/botfriends/coach.json (own keys), app-fakes.ts, site/docs.html (one li), specs.
  No routes, no plugins. Other languages keep the old smartchat/tier strings until translations.

## r4b16-120 (review r4 batch B16 "Host and servers", 2026-12-18 02:57-03:55): ready to merge, nothing installed or pushed
Branch **r4b16-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b16; PC S:\ls-agents\r4b16: repo, target seed, shots; mine,
can go after the merge). REVIEW-2.0-r4.md U-036 (decision as recommended), U-104..U-109. **U-103 skipped on purpose** (wording left
unchanged, the owner decides; server.json:1538 / friends.json untouched).
- **U-036 timed bans** (admins.rs): the engine keeps `banid <min>` only in memory, so a restart (daily, update, crash) let the griefer back.
  Now api_ban with minutes > 0 keeps `{id, until, by}` in <data>/timed_bans.json (by = the shared-control helper's name, empty = owner),
  works with the game stopped too (it's applied when it's up), and refuses a timed ban for someone banned for good (it would shorten it:
  "admins.alreadyBannedForGood"). A ban for good or an Unban drops the entry. **admins::keep_timed_bans** (main.rs, one thread): every
  15 s for the player's own game and servers here, every 60 s for Linux servers (SSH), for each game with a timed_bans.json: drop expired,
  ask `listid`, send `banid <ceil minutes left> <id> kick` for the ones the game doesn't list (never for an ID banned for good). The file
  lock is held only for the file, not across RCON. listing()/api_bans list them as bans with `left` (minutes) and `by`.
  UI (Admins.tsx): Bans shows "47 h left · by pocket_aces" with Unban; footnote and the ban questions (Admins, Players.tsx banNote.timedKept,
  Community.tsx moderation:useBan.timedBanKept) say it lasts through restarts and updates while Loner-Strike is open.
  **MCP:** GET /api/admins and /api/admins/bans stay plain reads (asserted); POST /api/admins/unban moved from CHANGES to **Ask**
  ("lift a ban (for good or for a set time): SteamID ..." / "lift a ban: IP address ..."; bad kind/value UserOnly), SHOWN/NOT_SHOWN lines.
- **U-104** Player history: Unban (shared useUnbanAsk, posts the real {kind, value}) for a banned player (not for Moderators); Give a role
  disabled while banned ("Unban them first..."); badge "Banned · 47 h left" for timed ones.
- **U-105** Chat messages "How often": a saved interval that isn't one of the six buttons gets its own button, picked.
- **U-106** Your game: "Hosting de_dust2 · Classic · 1 person + 9 bots of 16", "Who's on (1 person)" (nav who.*, whoOn in YourGame.tsx);
  sidebar Play hint names the people only ("de_dust2 · 1 person": with bots it truncated in the sidebar).
- **U-107** "FastDL" -> fast downloads (community.json mapsGameModeStudioAlt, skins.json sharingNote + :196 note); Community content shows
  "Game mode" with "Its id on the server: ctf" as tooltip, and the "map" fallback translated.
- **U-108** stopped server: Modes says to pick the mode here or in "Start in" and shows the modes as buttons (setStartMode, same pick as
  the header), Start the server below them; Rules/Effects/Add-ons: "These settings are read from the running server. Start it to see and
  change them."; Bots adds "It starts with the bots it had last time (a new server starts with 9)." (START_BOTS). Players keeps the old line.
- **U-109** Health: Backup, Daily restart (panel) and Repair lead lines are `muted small-note` like Updates/Crashes/Security.
- Files: admins.rs, main.rs (1 line), mcp/routes.rs, mcp/tests.rs, App.tsx (hubStatus play hint only), Admins.tsx, Players.tsx (1 line),
  Community.tsx (1 line), ServerExtras.tsx, Servers.tsx, YourGame.tsx, tools/community/ServerContent.tsx, styles.css (1 line), locales en
  admins/community/moderation/nav/players/server (admins.alreadyBannedForGood only)/servers/skins, tests/host-r4b16.spec.ts, bots.config.ts.
  Note: `i18n-rust.py --check` already fails on feat14 (career region keys not regenerated); I added only my key by hand.
- **Tests (PC S:\ls-agents\r4b16, slot1/slot2, -j 2, below normal):** admins:: **15/15** (new timed_bans_outlast_a_restart,
  timed_bans_are_kept_and_listed), mcp:: **89 passed** (unban Ask + reads asserted), **mcp_route_coverage passes**. tsc 0 on the tip.
  Playwright tests/host-r4b16.spec.ts (bots.config, fake app): **Chromium large+small 14/14, WebKit 7/7** (bots-webkit.config).
  Shots looked at: ~/loner-strike-bench/r4b16-shots (bans with time left, history Unban, stopped Modes picks, your game, health,
  community content, chat interval; 1440 and 1024). us-english-check and i18n-check clean. Full cargo not run (integration's gate).
- **Open:** timed bans come back only while the app is open (a Linux server restarted with the app closed gets them when it opens).
  Bans typed in the game console (banid/amx_ban with a time, incl. Moderators' console bans) and ones through a Linux server's
  ls-control aren't tracked. Unrelated, seen while reading: apply_bans/copy_bans send ";"-joined RCON lines, which reload()'s comment
  says the server console doesn't split (only matters for a running game; the files are right).
## r4b13-120 (review 4 batch 13 "Other creator tools", 2026-12-18 02:56-04:00): ready to merge, nothing installed or pushed
Branch **r4b13-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b13; PC S:\ls-agents\r4b13), code commit **a068987c6**.
REVIEW-2.0-r4.md U-027, U-031, U-079, U-081, U-082, U-083, U-084.
- **U-027** Skin Studio: each saved texture now carries `look` (hue/saturation/brightness, tint, part recolors by part id,
  the fitted picture, `base` = the texture it started from when made with "Start from what I have now", `baked`).
  weaponskins.rs `check_look` validates it (bad look = refused like a bad sticker; no look = reads as before; format
  version stays 2). SkinStudio open() rebuilds the look (part ids -> the model's part numbers) and keeps the saved PNG for
  display; any change re-renders from the game texture (or `base`), so recolors replace each other and Clear works.
  Old skins (or a part id the model no longer has): baked as before + note skins.json `bakedNote`. Outside the plan's
  file list, skins-only: paint.ts (Look.base in render/isPlain), skinsApi.ts (SkinFileLook type), skins.css (3 rules).
- **U-082** PartsPanel: unrecolored part = no mode pressed, "Custom…" over the color picker (same input element either
  way), Strength disabled "–", note recolor.pickColor; a color/mode starts it at the last strength (Hue last -> Tint).
- **U-031** tactics.css @820px: grid flex none, rows max-content 460px auto, .content scrolls.
- **U-079/U-084** MapBrowser NAV_MAP_FILTERS() used by NavFixer/Callouts/Tactics; toolsCommon noNavYet -> "No bot nav";
  new toolsCommon navAnotherVersion for defaultProblem; NavFixer's own duplicate "Nav for another version" badge dropped.
  docs/TOOLS-NOTES.md MapBrowser lines updated.
- **U-081** Hooks.tsx Rows asks first (removeServersCarryingItDrop; sprays: new community.json removeSprayAsk).
- **U-083** creatures.json typesOfMax "{{count}} type(s) (up to {{max}})", studioModesGameItself reworded (en only).
- **Tests (PC, below normal, own Vite port 5913, browsers via junctions in S:\ls-agents\r4b13\pwb):** tsc 0; new
  tests/creator-tools.config.ts (Vite only): skin-reopen-look.spec + creator-tools-r4.spec **30/30** (Chromium 1440 +
  1024, WebKit); the same specs on the old UI source fail 10/10. Existing faked skin-studio-fake, skins2-fake, tactics,
  tactics-limits: **61 passed, 1 skipped** (Chromium + WebKit). us-english-check 0, i18n-check 0.
  cargo (slot2, -j 2, below normal, warm target copy): `cargo test --bins weaponskins` **11 passed, 4 ignored** (new
  looks_round_trip_in_the_skin_file). No MCP route added (save/get carry the new field), no plugins touched.
  Shots looked at: ~/loner-strike-bench/r4b13-shots. PC folder S:\ls-agents\r4b13 deleted. Not run: skin-recolor-part.spec (needs the Rust tools-dev server + game).
## r4b2-120 (review r4 batch 2, "Hobby saves: validate first, keep chat files in step", 2026-12-18 02:56-04:20): ready to merge, nothing installed or pushed
Branch **r4b2-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b2, PC S:\ls-agents\r4b2), code tip **1a39e8553**. REVIEW-2.0-r4.md
U-005, U-007, U-038 (recommended), U-040, U-041 (recommended), U-042 (recommended), plus U-045's control-character part.
- **All-or-nothing hobby saves (U-005):** botchat.rs `word_problem(lang, hobby, word)` (control chars, `| { } >`, English plain ASCII,
  40 bytes = MAX_WORD) used by people::save before any write (message names the hobby by its English word and the limit), by
  set_words and by Bot chat's own check() for [_hobby] rows. `plan_hobby_edits` reads and checks every language first (removed
  words, then all renames at once so a chain/reused id comes out right, then words); `write_planned` writes with backups and puts
  back what it wrote if a later file fails; people::save also puts people.ini/names/regulars back on a later failure.
  rename_hobby/drop_hobby_words removed (unused now). UI: add/rename boxes are the English name (plain letters, whatever language
  is picked; hint points to the "In <lang>" box), per-language words checked as typed (TextEncoder bytes) with an inline warning,
  and People.tsx's Save is off while one shows (`hobbyWordProblems`: People.tsx import line + the `errors` line only).
- **U-007:** rename()/remove() follow a hobby through unsaved renames (one rename from the id in the file; `inFile` ignores ids
  renamed away or taken out).
- **U-040:** check_cond: unknown hobby = note ("so no bot would say it"); Loner-Strike's 16 always count as known.
- **U-041:** people::save writes `people/backups/save-<people.ini copy>.json` (chat languages written: kept copy + SHA-256, the
  renames); restore puts each language back exactly when unchanged since (no file before: removed), else only renames the
  hobby ids back; route message says which. Confirm text updated (putBackPeopleIni).
- **U-038 (gm_people + people.rs port):** sex decided by decide_woman (name hint, [people]/kind hobby flag, rolled built-in
  girlfriend = man as 1.x, else seed vs gm_women), after the conflicts; then `hobby_fit` swaps a rolled hobby the bot can't be into
  (salt 0x51E6A9B7). Shipped list: every bot identical (selftest 6400/6400, cargo everyone_keeps...). g_Woman stored per person;
  gm_women is part of the person cache key (changing it re-rolls). `gm_people <name>` prints " woman".
- **U-042:** gm_people keeps the built-in 16 a list leaves out after it at weight 0 (HOBBY_SLOTS = 64+16, g_HobbyListed for
  counts); people.rs `known_hobbies`/`known_hobby_ids` (who, check pairs/named). hobby-uses answers `career` (saved careers'
  players, else world.rs seeds), `friends` (botfriends.json) and `builtin`; RemoveSheet lists them and says they keep it
  (built-in) or suggests weight 0. MCP people area description updated (routes.rs, one string).
- **Tests (PC, slot1/2, -j 2, below normal):** tools::botchat 10/0, tools::people 20/0 (+1 ignored), mcp_route_coverage ok,
  UI fixtures regenerated (hobby-uses-wow.json). tsc 0. Playwright tests/botchat.config.ts: Chromium large+small 12/12, WebKit 6/6
  (new spec: one rename after two, word too long turns Save off, Career/friends in the remove sheet); shots looked at
  (~/loner-strike-bench/r4b2/shots). gm_people.sma amxxpc 1.10 clean; headless test server 127.0.0.1:27497 (-nomaster
  +sv_lan 1, copy of zz-upd, this gm_people + people.ini with knitting|60|woman and work left out): **gm_people_selftest 20/0**;
  13 bots at gm_women 50/10/0: 4/1/0 women, 3/1/0 into knitting, 0 men into knitting (~/loner-strike-bench/r4b2).
- **Merge notes:** botchat.rs shared with B3 (I touched check_cond's hobby branch, check()'s word loop, samples() for who_is,
  the saving section and tests; not modes()/known()/headings; my test builds Known with `modes: Default::default()`).
  Hobbies.tsx lines 246/276 (B1) untouched. People.tsx: 2 lines (B1's file). Rebuild gm_people.amxx. Not done: check_text
  warnings for a leading # / %s (U-045 is B4's; botchat.rs check_text not in my functions).

## ls-120r4zp (round 4 batch B18, brain: zombie climbing + the smoke's ZP 4.3 tehina zombie, 2026-12-18 02:57-05:30): ready to merge, nothing installed or pushed
Brain branch **ls-120r4zp** off ls-120feat14 131ede29 (worktree ~/regamedll-r4zp), tip **de44a0c2** (3 commits, one file:
cs_bot_ls_zombie.cpp; all Zombie Plague code - s_zpOn; the new hop also skips Zombie Escape). This ledger entry is on app branch
r4zp-120 (sparse worktree ~/loner-strike-r4zp, ledger only).
- **Builds** (~/loner-strike-bench/r4zp/ with SHA256SUMS): mp-r4zp-de44a0c2.dll **d4364dca6660052922de425f55a2bf85e39b55731f4a5ed768dcd2041f872ca2**
  (+ .pdb; PC slot1, MSBuild Release Win32 v143 /m:1 CL_MPCount 2, 0 errors; copy F:\ls-dev\brain-r4zp-de44a0c2.dll/.pdb);
  cs-r4zp-de44a0c2.so **cdfb3278afcd010420b5559ffc83dc0a9432925f31d0d0c3b16e64b13af86c2e** (testbench_ubuntu, the release Debian 11 image
  ls-rgd11:outpost, glibc_test rc 0: GLIBC 2.7 / GLIBCXX 3.4.15 / CXXABI 1.3).
- **U-033 give-up:** LsZpWayLiveFor(me, h, feet) at the stall check (a way this zombie left after missing its foot, or one for where the
  human no longer stands, doesn't hold its give-up); second foot miss on the same way = that human given up 25 s (StopAttacking, new
  target); LsZpWay.failedAt - a way three gave up on is searched again 20 s after the third, not at once.
- **U-086:** per-human last standing feet (ground/ladder, every frame) - mid-jump he's where he jumped from; a way is used only when its
  goal fits where he stands (2D < 96, -20 < dz < 80); ways, climbers, give-ups and dead teleports reset each round; a way remembers its
  human's userid (someone new in the slot starts clean).
- **U-087:** a new search drops everyone off the old way; climbers keep the search they boarded (wayAt) and re-board a new one from where
  they stand (think and drive both check).
- **U-088:** teleports only when switched on (SOLID_TRIGGER), not no-clients, master triggered for the asking bot (holdout ways ask with
  the human bot); a zombie standing ~1.2 s in a teleport's box without being sent drops the way and that teleport is left out 60 s.
  The drive walks into the box's middle.
- **U-089:** one new search start a frame; the start's nav Dijkstra stops once every area within 700 of the human is settled or past
  max(6000, 3 x straight + 2000); slide and ladder-top traces count against the per-frame budget. Polls: most held 5,033 spots (cap 48,000).
- **Climb test** (zpclimb's kit ported to Linux: ~/r4zp/zrl.py on testbench_ubuntu, hlds_linux 127.0.0.1 -nomaster +sv_lan 1, feat14
  plugins, the 5 live zm_ navs, stand-in person at the 6 spots/map, all bots zombie, timescale 2, 20 min a run; base = feat14 131ede29's .so
  side by side; r4zp = ce7c4207 build, 2 runs - the later commits don't touch this path): zombies up to the person
  | map | zpclimb (PC) | base here | r4zp |
  |---|---|---|---|
  | ice_attack3 | 98% | 98% (62/63) | 99% (121/122) |
  | deko2 | 77% | 79% (22/28) | 75% (49/65) |
  | silent_hill | 82% | 82% (28/34) | 81% (54/67) |
  | tehina | 96% | 87% (39/45) | 94% (44/47, 1 run) |
  | de_dust2 | 100% | 100% (59/59) | 100% (106/106) |
  | zod_labtest | 43% | 37% (7/19) | 34% (13/38) |
  deko2/labtest within noise of the same-bench base. **Gaps now give up**: zombie time under deko2's roof (-1200 -612 289) 83% -> 65%,
  labtest (400 -50 96) 85% -> 78%, (1075 100 324) 84% -> 74% ((750 -300 404) 53% -> 57%); trace: foot give-ups 0 -> 394 (deko2) / 372
  (labtest), stall give-ups 41 -> 198 / 6 -> 259. Still 0 reaches at those gaps (no body way up exists, as before).
- **Smoke finding (coordinator, tehina "Sly" 01:34-01:38):** not ZP 4.3 role detection - gm_zpbots syncs roles and the brain chases
  (92% of zombie samples attacking, "going for them"). Cause: a lone zombie under fire from grouped human bots crawls (ReGameDLL's pain
  slowdown applies only on the ground; the chase's "duck and push" at < 60 speed ducked it further) and never closes the last 20-40 units
  on a backpedaling gunner: one sat 48-92 from a human for 30 s, 1,100 HP lost, no infection. ZP 4.3 infections log no "attacked" line,
  so "0 knife hits" alone doesn't mean no contact. Fix (de44a0c2, in LsZpChase): shot (< 0.8 s) and slowed below 60% speed on the ground
  with the human seen 40-420 away -> a hop at them, skill-scaled (35-95% of chances, every 0.5-1.5 s), as zombie players jump through the
  bullets; no duck-and-push while it's only the hits slowing it. Measured (ZP 4.3, 15 bots, no person, 10 min runs side by side):
  zm_tehina base 33 infections in 28 zombie-min (1.2/min, 0 zombie wins of 10 rounds, 0 knife kills) -> r4zp without the hop 49 in 18
  (2.7/min, 3 wins) -> **r4zp 96 in 28 (3.4/min, 6 wins of 11, 6 knife kills)**. zm_ice_attack3 (humans camp raised spots; same setup, 1 run): base 39 in 8 zombie-min (5.0/min, 2 zombie wins of 9) -> r4zp 51 (6.5/min, 3 wins). No crash or AMXX error in any run.
  With the stand-in person too (one 9 min run each): ice_attack3 5.5 vs 5.4 infections/min (no change).
- Not done: U-033's optional re-search from the asking zombie's own area. The bench tehina needed tm_pine.mdl/tm_pine_ns.mdl (copied
  from the Mac server backup) - the first r4zp run there died on the missing model, not the brain.
- Cleanup: S:\ls-agents\r4zp deleted, slot released; bench ~/r4zp (servers, results res/, zrl.py, cmp.py, zpgame.py) kept, nothing running.
## r4b17-120 (round 4 batch B17: era map credits + nav pack downloads, 2026-12-18 03:00-07:00): ready to merge, nothing installed or pushed
Branch **r4b17-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b17). Files: `gamebanana.rs` (Mirrored::credited/credit,
new credit_records, MapStore::new/new_server/records/credit_old_installs, details() end, mirror_tests), `tools/credits.rs` (Ctx::load
only), `navpack.rs` (get -> get_paced/whole, start_loop's next run, again_after, tests).
- **U-032** era maps installed before the catalog named every author (1.1.0, or before c13): `Mirrored::credit` is the one rule
  (author = catalog `by`, rights.credits = catalog credits; rights missing -> page_info's terms from the catalog; a catalog entry
  without by/credits changes nothing). Used by install (`credited`), by `credit_records` on every read of a MapStore's record
  (`records()`, so authors(), the maps list, details' "installed", mapcopy, doctor all see it, also after a backup puts an old
  record back), by `Ctx::load` (Credits checks read installed_maps.json directly), and written to disk once per record file a run
  (`credit_old_installs` from MapStore::new and new_server, under RECORDS, clears maps_cache). details() of an era map shows the real
  author and credits before download too (U-032 optional item).
- **U-085** nav pack files come in 1 MB HTTP ranges (dl.lonerstrike.com answers 206 + Content-Range, checked), each part 30 s; a
  part that runs out of time keeps what came and the next starts there; 3 parts in a row with nothing = stalled; whole file allowed
  60 s + size at 8 KB/s; unreachable before any byte fails at once as before; a server answering 200 gets a whole-file read with a
  wait for its size; MAX_FILE from Content-Range. start_loop: a run with any failed file runs again in 15 min (RETRY_AFTER), not 6 h.
  No mirror uploads (48 missing catalog files: owner's call, see audit4/SMOKE.md).
- **Tests (PC, S:\ls-agents\r4b17, slot2, -j 2, below normal, `cargo test --bins -- gamebanana navpack tools::credits`):** 44 passed,
  0 failed, 4 ignored (network/live ones). New: mirror_tests::era_maps_installed_before_get_the_catalogs_credit (1.1.0-style 84487
  "Deuxbag" without rights -> BubkeZ + catalog credits, Tuscan's credits with the page's terms kept, game + server record files, Ctx
  by_path/by_sha, an old record put back), an_era_maps_page_names_its_author; navpack a_slow_connection_gets_the_whole_file (each part
  slower than its wait), a_download_that_stalls_carries_on, a_server_without_parts_sends_it_whole, a_silent_server_fails_soon (+
  again_after). No UI change (no tsc/Playwright). Full suite left to integration. Scratch folder deleted.
## r4b11-120 (review 4 batch B11: editor brushes, prefabs and native dialogs, 2026-12-18 02:56-07:30): ready to merge, nothing installed or pushed
Branch **r4b11-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b11); code 33a1efeff + f2f1eed9f + 80bafa91f (coordinator's
  follow-up: Ramp Apply isn't busy while the question is open; busy again only after Make it again, Cancel restores it at once; spec asserts both).
  Rerun 07:22-07:31 on 80bafa91f: tsc 0, editor-ramp + editor-r4b11 6/6 each in Chromium large, small and WebKit; u023 shots retaken. Merges clean into feat14-120 (git merge-tree). Not in the 07:00 install.
- **U-025** prefab::triangulate_bent (shared with library imports): Copy/Cut (tools/editor.rs **api_copy only**: fragment taken, lock dropped, then
  triangulated) and Save as prefab (prefabs.rs api_save) write invalid solids as Triangulate's valid brushes; copy answers triangulated/dropped,
  Cut keeps the originals when one can't be split, Save refuses it; toasts + a Save dialog note say so (en editor.json mapEditor.*, prefabPanel.pickedInvalid).
- **U-071** triangulate::Budget (20,000 cells / 10 s per import call, on top of the per-brush CELL_BUDGET) drawn by every split(); 500 invalid solids
  per prefab at most; one note "library is very large" for what was left out; a prefab left with nothing says why. triangulate() itself unchanged.
- **U-069** install_other: unreadable file / library with no prefabs pushed to skipped; PrefabPanel: "Nothing in that file could be added", busy is the
  button's own state (no "Adding…" sentinel). **U-023** RampTool finishRamp(ask) with useConfirm ("Make it again", danger), busy kept while asking,
  no red toast under the question, Ramp keys ignored while a sheet is open (Esc no longer drops the edit). **U-068** ViewerTools Rename via useAskText
  (empty keeps the name). **U-070** ComponentPanel Map field follows projectMapNameOf(doc) until typed; another docId resets it.
- **Native dialog guard:** there is no ESLint in app/ui, so the rule is a spec guard (editor-r4b11.spec.ts first test: no window/globalThis.confirm|alert|prompt,
  no bare call without a local of that name). Rust Msg keys added to server.json by hand (only mine; i18n-rust --check was already out of date on feat14).
- **Tests (PC S:\ls-agents\r4b11, slot1, -j 2, below normal, target seeded from target-base13):** cargo `editor::prefab editor::triangulate
  tools::editor::extras shapes_vertices_arrays_and_paste` **31/31** (new: a_shared_budget_runs_out_and_says_so, invalid_solids_are_written_as_valid_brushes,
  an_empty_or_unreadable_library_says_so, copies_and_prefabs_keep_invalid_solids_shape), **mcp_route_coverage ok** (no routes changed). tsc 0;
  us-english + i18n-check clean. Playwright (headless Chromium + WebKit, own browsers copy, dev server = this branch's test binary over a game copy,
  LS_DEV_PICK_SAVE ".../My Outpost.lsmap"): **editor-r4b11 6/6 large, 6/6 small, 6/6 WebKit**; editor-ramp 6/6 large. Shots looked at:
  ~/loner-strike-bench/r4b11-shots. Full cargo suite not run (integration runs it on the merged head).
- **Files:** editor/prefab.rs, editor/triangulate.rs, tools/editor.rs (api_copy), tools/editor/prefabs.rs, MapEditor.tsx (copySelection), PrefabPanel.tsx,
  ComponentPanel.tsx, RampTool.tsx, common/ViewerTools.tsx, editorApi.ts (two response types only), en editor.json + server.json (own keys),
  playwright.config.ts (WebKit list += editor-r4b11.spec.ts), tests/editor-r4b11.spec.ts.
- **Open:** a person check of Copy/Paste and Save as prefab on a real J.A.C.K. map with invalid solids (NEEDS-A-PERSON candidate).

## botpeople2-120 (Bot people hobbies + Bot chat lines editor, 2026-12-17 10:00-11:20): ready to merge, nothing installed or pushed
Branch **botpeople2-120** off feat14-120 691a0026c (worktree ~/loner-strike-botpeople2), code commit **dcccb23e3**. User-approved 2.0
additions: people customize bots fully in the app without ini files.
- **Hobbies are data** (gm_people): people.ini `[hobbies]` `id|how common|man or woman` (64 max, id a-z0-9_ 15 chars, weight 0-100, 10
  usual; read at map change before the other sections; none = the built-in 16 as before, also when < 2 can be rolled). HOBBY_GIRLFRIEND
  is now the `man` flag (`woman` too). **Name-roll stability:** the rnd draws are unchanged (old0/old1 in the built-in 16's places, r3
  only on the same collision as before), `hobby_from` maps them to the list: shipped list => every bot identical (selftest 6400/6400 and
  cargo `everyone_keeps_the_hobbies_their_names_gave_them` over all 1,600+ regular names, also for a file without [hobbies] and all
  weights 3); a host's own list moves bots only in the weights' shares (extra pool by coin, built-in under the usual weight lets some go),
  raising a weight keeps everyone already into it. nVault keeps only `#arch|name`, no hobbies: unaffected. Shipped people.ini gets the
  16 at 10 (girlfriend man) after [weights]. people.rs ports it exactly (`HobbyTable`, `is_woman`, `name_hints`).
- **botchat-user.ini** (gm_botchat): configs/gamemodes/ and botchat/<lang>/, never shipped (setup's EDITABLE/stale logic never touches
  it), skipped by the normal loaders and read last: `[_off]` first (`section|cond|text` exact, or `section` = all shipped lines),
  then its lines; `[_hobby]` `*|id=word` (lang_fmt now also English and last-wins; AI card says the English word). `gm_botchat_reload`
  prints "your own lines: N, shipped lines turned off: M". botchat-lint reads people.ini's hobbies and skips the user file.
- **App:** Bot people > **Hobbies** tab (Hobbies.tsx; add/rename/remove, how common, only men/women, words per bot language, Remove
  first shows /hobby-uses; kind form and Never together use the edited list); save takes words / renamedHobbies / removedHobbies and
  writes the chat files (tools/botchat.rs set_words, rename_hobby, drop_hobby_words). New tool **Bot chat** (id `botchat`, Library >
  Yours; tools/botchat.rs, views/tools/botchat/): sections in plain words + search + filters, Loner-Strike's lines Turn off/on, Turn off
  all, Edit a copy; your lines with a pickers-only condition builder (chatWords.ts explains every key/op/option) and a server preview
  (60 sample regulars via `who`: who fits, what it waits on, rendered examples); per language (app language when bots type it). Checks =
  gm_botchat limits (47-char section, 1024 sections, 95 cond, 127 B English line / 255 language, 100 chars text / 180 B, 256 candidates)
  + lint vocabulary. User file round-trips byte for byte (every shipped botchat file in all 38 languages parsed+written identical, CRLF too).
- **MCP:** GET /api/tools/botchat, POST /check (CHANGES, no change), /save (CHANGES, backups), /restore (Ask, SHOWN lang); GET
  /api/tools/people/hobby-words, POST /hobby-uses (CHANGES). Areas described (people extended, new botchat). docs_read gets `bot-chat`.
- **Tests (PC S:\ls-agents\botpeople2, slot1/2, -j 2, below normal; target seeded from integration target-base13; build folders removed):**
  tools::people 18 (+1 ignored), tools::botchat 8 (incl. the_ui_fixtures_are_what_the_app_answers; LS_WRITE_FIXTURES=1 rewrites
  app/ui/tests/fixtures/botchat), mcp:: 89, **mcp_route_coverage ok**, **full cargo 2327 passed / 5 failed = the 5 known**. tsc 0.
  Plugins: every .sma with amxxpc 1.10 (38 with gungame, gm_simrec and the bp2test helper): clean but gungame's old warning. **gm_people_selftest 15/0, gm_botchat_selftest 1159/0**
  (+5: user file loaded after shipped, [_off] line/section, nothing without the file, own hobby words last-wins / id fallback).
  Playwright `tests/botchat.config.ts` (Vite + fixtures from the Rust side): **Chromium large+small 10/10, WebKit 5/5**, phone-width checks
  (390) no sideways scroll; shots looked at: ~/loner-strike-bench/botpeople2/shots.
- **Real check (PC, headless copy of F:\ls-dev\tsrv\zz-upd, -nomaster +sv_lan 1 127.0.0.1:27493, this branch's plugins + bp2test.amxx
  helper calling botchat_say_now):** people.ini with built-ins at 0 + skate/bmx and kind `sk8_kid` (hobby=skate), botchat-user.ini with
  `[_off] greet kill`, own [greet]/[kill] lines and `[_hobby] skate=skateboarding, bmx=bmx tricks`. gm_people: 11 bots `sk8_kid ...
  hobbies=skate,bmx`; L*.log: `"[TaCo] Mittens<1><BOT><CT>" say "anyone up for skateboarding after this map :P"` and `"thats a bmx tricks
  move right there"`. Then the files taken away + reloads: "your own lines: 0, off: 0", "16 hobbies (Loner-Strike's own)", bots back to
  normal kinds/hobbies. Logs: ~/loner-strike-bench/botpeople2/real/.
- **Merge notes:** touches gm_people.sma, gm_botchat.sma (load_lines/lang_need/lang_fmt/fill/cards + selftest), people.ini, people.rs
  (Pair::parse/index take the hobby ids; SaveReq camelCase + 3 fields; catalog(p)), tools/mod.rs, mcp/routes.rs (ROUTES, CHANGES, SHOWN,
  AREAS), mcp/debug.rs (DOCS), People.tsx (tab), registry.tsx/hubs.ts/icons.tsx/DocsLink.tsx, en locales people/chatlines/nav/tools,
  site/docs.html. Rebuild gm_people.amxx and gm_botchat.amxx. i18n-rust --check was already out of date on feat14 (career regions' keys;
  not regenerated here, this branch adds no Rust Msg keys). Needs a person: NEEDS-A-PERSON.md "Bot people › Hobbies and Bot chat".
- **Open:** the site docs section has no screenshot yet; translations of the new en strings come with F1 like the rest.

## career-specfix-120 (follow-up on feat14, 2026-12-17 00:10-00:55): ready to merge, nothing installed or pushed
Branch **career-specfix-120** off feat14-120 1a0182ed7 (after the career-live2 merge; worktree ~/loner-strike-specfix).
The 18-22 Chromium failures in career.spec / career-week (result page, World Finals, round boxes, Relaxed, role, practice, coach why)
had **one cause, an app bug**: the result page's coach map (career-locker's coachLive.tsx CoachMap) drew whatever its route answered;
these specs' fakes answer any /api/career/... path with the whole career view, so `data.dots` was undefined, the page threw and the
result page went away (later clicks on it timed out or found nothing). A real app always answers the right shape, but an older app or a
broken answer must not take the page down either.
- **493596c86 (app):** CoachMap checks the answer is whole (picture, w, h, dots, pins); otherwise it says "The coach's map needs <map>
  in your game." and the notes, rounds and buttons stay. New career-coach spec case for it (no page error).
- **Specs, out of date / racy (WebKit):** the World Finals test now waits for the result page the "Go" opens (as a player sees it)
  before going back to League (WebKit clicked League first and the result page then covered it); the plan-trail test reloads only
  once the network is quiet (WebKit reported the old page's in-flight model/crest requests as page errors at each reload; same on a
  clean 1a0182ed7, not an app fault: the page being left).
- **Tests (PC S:\ls-agents\specfix, slot, -j 2, below normal):** career-coach + career.spec + career-week: **150/150 Chromium large+small,
  75/75 WebKit** on the tip a835e358a; career:: **321 passed**; tsc 0. PC folders removed after.
- Shared files: app/ui/src/views/career/coachLive.tsx; tests career.spec.ts, career-coach.spec.ts.

## career-live2-120 (follow-up on feat14, 2026-12-16 23:30 - 12-17 00:30): ready to merge, nothing installed or pushed
Branch **career-live2-120** off feat14-120 06b9d63f1 (worktree ~/loner-strike-career-live2; PC S:\ls-agents\careerlive).
- **Regional cup and World Finals games (career-regions):** regions::result_in keeps the run's recording on the game
  (Fixture.recording), regions::world_games lists every cup/LAN game with its queue entry; recordings::others pins kept ones,
  trim clears a trimmed game's name, named_elsewhere counts them; their files (career-<id>_f<CUP_BASE/LAN_BASE code>_<try>_...)
  were already in the trim pattern (now said, and tested). live.rs: the hidden match's clans by regions::fixture (any queue
  entry); live/keep takes any queue entry (regions::edit). game_view sends match/recording/keep. UI: WatchMatch/Week box/
  KeepButton by gameOf(view, q) (league fixture, cup game, World Finals game); Regions.tsx GameRow gets Watch live (running)
  and Replay (recording) on the League tab (also on the other regions' compact rows); World Finals: a row list of the other
  clans' games on the hidden server or recorded (lv-lan-games). The Week box's waiting line names cup/LAN games too.
- **Hidden-server watch speed, real (PC):** hidden_watch_speed_real (localrun.rs): a skipped scrim on the hidden server (copy of
  integration\coopsrc registered as the source, copy of integration\game as the game; -nomaster +sv_lan 1 127.0.0.1), speed
  measured from its own recording: **nobody watching 2.97x; watched at 1x: landed 0.5 s after the first say, 1.00x over 42 s;
  page left: back to 3x 11.5 s after (the 12 s hold), 3.01x; watched at 2x: landed 0.5 s, 1.99x; left again: 3x after 10.5 s, 3.00x**.
  PASS. ~/loner-strike-bench/career-live-shots/live2/speed.json + samples.json.
- **Locker's HalfTimeNotes:** in the parts block after CallBox (as integration placed it), under the map: .lv-under gives it the
  calls' width and left alignment. New spec checks it's below the calls inside the middle column; shots live2/career-live-halftime-*.
- **Tests:** live:: 18 (+ cup_and_world_finals_games_watch_keep_and_trim_like_fixtures); **career:: 321**; mcp:: 88;
  mcp_route_coverage; **full cargo 2286 passed, only the 5 known**; tsc 0. Playwright career-live.spec **21/21 Chromium
  large+small + WebKit** (Mac); career-regions 6/6 (Chromium). **Pre-existing on feat14, not this branch:** career.spec /
  career-week result-page, World Finals, round-box, Relaxed/Standard, role, practice and coach-why specs fail (22 in Chromium
  large+small) on 06b9d63f1 itself (same run on a base checkout), likely fixtures behind the locker/coach merge. No Edge/GPU.
- Shared files touched: career/regions.rs, recordings.rs, live.rs, live_tests.rs, localrun.rs (appended test), mcp/routes.rs
  (area text); ui live/WatchMatch.tsx, live/live.css, Week.tsx, LeagueTab.tsx, league/Regions.tsx, types.ts, en/career.json.
- Note (coordinator asked): an earlier accidental `git stash pop` of graduate2's stash@{0} "grad2-tmp-cap" conflicted, so git
  kept the entry; my worktree file was put back to HEAD and the stash entry is still there, unchanged. Nothing to re-apply.

## feat14-120 (integration, 2026-12-16/17): the 2.0 features for the install after the v6 one
Merged --no-ff: era-mirror-120 b41b756ba -> 669f08b70; skin-recolor-120 7460a88de -> 9afb6dab1; career-regions-120 677ee56d7 -> 3d940f6b9.
career-locker-120 7b1d2e249 -> fe74b366f (code auto-merged with career-regions in career/mod.rs, save.rs, mcp/routes.rs, career.json,
types.ts, parts.tsx; only the ledger conflicted; to be proven by the feat14 gate run).
career-live-120 128f6349f -> c895e6c2a: conflicts resolved by hand: mcp/routes.rs's /api/career description (regions' and live's
additions both kept, checked piece by piece), types.ts View (both sides' fields), MatchNight.tsx (live's `parts` block + locker's
HalfTimeNotes inside it after CallBox). tsc 0 on the merged head (PC, S:\ls-agents\integration\feat14).
editor-extras-120 47d43815f -> merged (playwright.config.ts: WebKit list takes both skin-recolor-part and editor-extras specs).
Its sky box fix 63316e87a also went to cut13-120 alone (skyfix-120 -> c5293c6a4, test as editor-parity 5b). **Gate run: full cargo.**
career-live2-120 01ceff58a (cup and World Finals games live, watch speed, half-time notes placement) -> clean merge. Known: 22 Chromium
failures in career.spec / career-week also on a clean 06b9d63f1 (result page, World Finals, round boxes, Relaxed/Standard, role, practice,
coach why): the locker agent fixes them on feat14 (a tip to come).
career-specfix-120 29fe13d0d -> 691a0026c. **cut13-120 ccd2def41 (the fourth c13 install) -> 5c8c5ceaa** (ledger only conflicted).
F:\ls-dev\wt-120lf now follows feat14-120 (synclf14.sh from ~/loner-strike-feat14). **Full feat14 gate run started 2026-12-17 ~10:30**
(F:\ls-dev\c13\f14gates.cmd, log f14.log): gatesb (fake suite in Edge incl. career*), editor/skin sweeps on the dev server, WebKit,
editor coverage, regions + career-live configs in Chromium and WebKit. Still to come: tactics-r4-120 (+ ls-120tac4), botpeople2-120,
maybe zpclimb-120 (+ ls-120zpclimb); after them a smaller incremental gate run.
botpeople2-120 c4cd1ef6c -> a3fa36cf8 (merged while the gate run ran, so it rides the incremental run): one conflict, gm_botchat's
definitions (the chatfilter CF_* kinds and botchat-user.ini's USER_FILE: both kept); the chatfilter loading auto-merged. Compiled clean
on the PC (S:\ls-agents\integration\feat14); on the bench server aisrv (its gm_botchat/gm_people and configs\gamemodes replaced with
feat14's; the old ones in S:\ls-agents\integration\feat14\aisrv-keep): **gm_botchat_selftest 1249 / 0** (1244 + botpeople2's 5),
**gm_people_selftest 15 / 0**.
radio2k-120 3f3358b8b (two Generations stations in the app and site radio, Discord board list, the station kept by name) -> clean merge.
**Release step:** the Discord radio board's new stations go live with the list service redeploy at release.
**feat14 brain plan (coordinator 2026-12-17):** ls-120tac4 (tactics: CT retake, plan switch) and ls-120zpclimb (ZP climbs, holdouts;
more coming) both off ls-120cut13-r2 461e2e94; merged after their final reports into **ls-120feat14** (--no-ff, in ~/regamedll-r2; today's
tips c972e971 / 00961503 touch no common file, git merge-tree clean). Builds: Windows dll on the PC as F:\ls-dev\r2b8\rgnb8b.cmd (bundle,
MSBuild /m:1 CL_MPCount=2, a build slot); Linux as testbench_ubuntu ~/int120-c13/bldso13.sh (debian:11-slim, archive + security snapshot
apt, glibc_test.sh) - the bench through the coordinator (it may be on Windows for B1); both into ~/loner-strike-bench/feat14brain/ with
SHA256SUMS. Then the brain gates (LS c12 vs feat14 + fliers on the bench, PC DR smoke + regc13) and the ZP/tactics checks the agents name.
zpclimb-120 (test kit, docs) comes with its final tip.
**Full feat14 gate run (on 5c8c5ceaa, 10:06-11:36; its step lines went to gatesb.log: gatesb.cmd sets L too, f14gates.cmd now uses F14L):**
side 24/36, plugins 36/37, install-built 105/47/0, tsc 0, cargo 2320 / 5 known, MCP + night ok, fake (Edge, career* incl.) 976 / 12 deck,
deck 12, walk 75, site 24, editor coverage 270 + 2, WebKit 13, regions 12 + 6 (WebKit), career-live 14 + 7 (WebKit). Editor/skin sweep 74 / 5
failed: skin-studio-links Change look (both sizes) = environment (fails on the old UI too; needs F:\ls-dev\skins-game); skin-recolor-part
one Undo per change (large) failed once, passed on a rerun (timing: undo grouping?); **skin-studio-fake walkthrough (both sizes) = from
skin-recolor-120**: the texture picture (.sks-big) shows only when modelParts.length > 0 and the fake has no /api/tools/skins/parts; passes
on the old UI. Sent to the coordinator for the skin-recolor agent.
skin-recolor2-120 876efbe12 (texture picture always, part picking when parts are known; undo without the 600 ms merge; fakes for the parts
route) -> merged for the incremental run. The feat14 brain will merge three branches: ls-120tac4, ls-120zpclimb and ls-120navfix (learned navs
without impossible vertical links).
zpclimb-120 c415f2052 (test kit, nav scripts, docs; no app code) -> 6ab26886b. Brain tips for the feat14 brain: ls-120tac4 c972e971
(final unless its last runs change it; report ~19:30-20:00), ls-120zpclimb 6c8e856f (final; its own builds in ~/loner-strike-bench/zpclimb/
for reference), ls-120navfix (pending). The 5 zm_ navs are live in the nav pack.
zpclimb-120 97a030b7a (ledger) -> 4d3e84a16; navfix-120 418c30d96 (scripts, docs) -> 688020721. Brain tips now: ls-120tac4 d3ea0c4d
(+ InvestigateNoiseState null noise crash fix), ls-120zpclimb 6c8e856f, ls-120navfix ae9b8a82 (one more tip may come: func_wall slabs, deadly
falls); all three pairwise merge-tree clean. Build when navfix is final; the bench from ~21:30.
navfix-120 ccafd5710 -> 99087a1d5. **Brain ls-120feat14 131ede29** (~/regamedll-feat14 worktree; 461e2e94 + ls-120tac4 d3ea0c4d -> bab2a458,
ls-120zpclimb 6c8e856f -> 68451107, ls-120navfix 06a9ca6a -> 131ede29; all clean). **Windows dll** (PC F:\ls-dev\feat14brain\rgnf14.cmd,
Release, MSBuild /m:1): brain-feat14.dll 9aa193fe...751f, copy + pdb in ~/loner-strike-bench/feat14brain/ with SHA256SUMS. PC brain gates
(drinst + regc13, old = r2b8b) started ~21:55 (ordf14.cmd). Linux: bldsof14.sh + feat14brain-lin.bundle (82312fc0..) staged for the bench.
**Linux .so** (testbench_ubuntu ~/int120-f14/bldsof14.sh, debian:11-slim, glibc_test.sh rc 0: GLIBC 2.7 < 2.11, GLIBCXX 3.4.15, CXXABI 1.3):
cs-feat14.so bc0bf018...a82a, version 5.30.0.2512-dev; in ~/loner-strike-bench/feat14brain/ with SHA256SUMS. Linux brain gates started ~22:15
(~/c11ls/gatef14.sh: LS c12 vs feat14 3 runs an arm on ls_lab/ls_outpost, then fliers; plugins = feat14-120 5b59f4992 as ~/c11ls/p14).
tactics-r4-120 e192de389 -> 5b59f4992. Incremental feat14 run staged (F:\ls-dev\c13\f14inc.cmd, log variable F14I): starts after the PC
brain gates.
**PC brain gates on feat14 (old = r2b8b; 21:55-22:55; stuck bot-seconds):** Death Race the app's way: simple 2 rounds 220/5061, toronto 1
681/4919, seaside 2 111/4707 (r2b8 this week: 535, 824, 186); ls_outpost 481 vs 590, ls_lab 746 vs 733, de_dust2 11 vs 30 (3 rounds each),
deathrun_temple 754/2030 r1 vs 205/1218 r0; error logs none. **Features install prep started 23:0x** (F:\ls-dev\c13\f14all.cmd: f14inc,
keep-c13-e0689ad1d, package, voice gate g9 on brain-feat14 + Full v6). Career saves: none on this PC now; install backs up appdata (careers)
and game addons; rollback-c13e.ps1 lists and (after "yes" / -Yes) puts them back; the e0689ad1d app reads a migrated save (same version 1,
unknown keys kept; only the coach notes' new optional fields dropped on its next save).
**Incremental feat14 run (e6eb35a51):** side 24/36, plugins 36/37, install-built 105/47/0, tsc 0, cargo 2333 / 5 known, MCP + night ok,
fake 978 / 12 deck, deck 12, walk 75, site 26 (site-radio in), botchat 10 + 5 (WebKit), skin sweep 23 / 1 skipped + WebKit 9 / 1 skipped
(their logs: pwf14i.log / pw-sweepf14i.out; the .txt files are only the runner's stdout), gm_botchat selftest 1249/0, gm_people 15/0.
Radio: the default config's webServer (scripts/tools-dev.mjs) spawned npx.cmd, which Node 18.20+/24 refuses without a shell (EINVAL), and
would have started cargo + the Rust dev server over the real game: radiofix-120 1ae4abe4d (tests/radio.config.ts Vite only; tools-dev
starts vite.js through node) -> ae5e0b052. radio-stations: large 2/2, small 2/2, WebKit 1/2: "start their streams" waits for the stream
request, and Playwright's WebKit on Windows never makes a media request (probe: Audio(src) + play() -> 0 requests in WebKit, 1 in
Chromium; canPlayType says "probably") - WebKit-only tooling on the PC; it passed in WebKit on the Mac (radio2k agent).
**g9 (package AF2B9A2B861C plugins, feat14 brain, Full v6):** Mg9 0 silent (5 of 7 said, 2.21 s), Rnog9 0 silent (6 of 8, 1.39 s), Lang9
replies in ru/de ("иду", "веди", "ich folge dir bis ans ende der welt", "ct spawn, держу", "dust2, seit ich klein war"), **Bog9 one silent
order**: "Some of you push mid with me." heard as "...put mid..." (the same clip was "push" in g8). Cause: same ls-voice-vk, model, greedy
settings and audio path, but Whisper's prompt ends with the server's player names (voice-agent lang.rs hint_as), and each run's bots differ:
another prompt, another greedy decode; nothing in feat14 changed the speech side, and botpeople2's gm_botchat changes don't touch r_plan or
the decision path. The order model got no intents, the line read as r_plan, and continue_thread took it ("thread": a chat thread the model
stayed silent in). **planfix-120 1f6b3dd30 -> e28ffd577:** plan_named / plan_is_order: a team r_plan/r_wait line naming a place (goto_target's
places) with a cue (an order word or "with me") is answered as an order and never goes to a thread; a place said in passing isn't forced;
selftest 9 new cases -> 1258/0. Package rebuilt + voice gate g10 (Mg/Bog/Rnog/Lang) running (F:\ls-dev\c13\f14b.cmd).
**feat14 gate run to-do:** the regions spec (tests/regions.config.ts) in Edge (msedge channel) as well as Chromium/WebKit; (the edge project uses the GPU: only after v6 has released F:\gpu-lock; headless Chromium/WebKit render with SwiftShader and are fine any time); expect
conflicts from career-live/career-locker in career/mod.rs, NewCareer.tsx, Career.tsx, career.json, mcp/routes.rs.

## era-mirror-120 (era map backup copies agent, 2026-12-16 20:00-21:10): ready to merge, uploads done, nothing installed or pushed
User decision: the era maps keep downloading from GameBanana; the app falls back to an unchanged, credited backup copy on
dl.lonerstrike.com when GameBanana fails or removes a map. Branch **era-mirror-120** off cut13-120 b8139c2e1 (worktree
~/loner-strike-era-mirror), code commit **488ca3ae3**.
- **Files (Mac, durable):** ~/loner-strike-bench/era-mirror/<mod>/<file id>/<GameBanana name>, fetched from gamebanana.com/dl/<file id>
  exactly as setup does; size and MD5 match GameBanana's listing for all 9 (de_cpl_mill, de_clan1_mill, de_cpl_fire, de_cpl_strike,
  de_russka, de_forge, de_tuscan, de_mirage, de_contra). _api/ = the ProfilePage JSON they came with; stage.py builds upload/ (files +
  README.txt per map + maps/era/README.txt + index.json); upload.sh = aws s3api put-object with If-None-Match '*' (upload-only, keys
  from r2.env, never printed; r2-sync.sh not used).
- **Mirror:** https://dl.lonerstrike.com/maps/era/<map>/<GameBanana file name> + README.txt (authors, uploader, GameBanana page,
  CC BY-NC-ND 4.0, size, SHA-256, MD5, takedown contact legal@nanoshrineinteractive.com); maps/era/README.txt and index.json list them.
  20 new keys, nothing existed under maps/ before, all 20 checked over HTTPS (size + sha256). Note: a GET before the upload got 404s
  edge-cached for a few minutes; they had cleared by 21:00 (plain URLs 20/20 OK).
- **App:** catalog/funmaps.json era entries gain "by", "uploader", "credits" and "mirror" {url, file, size, sha256, license}.
  gamebanana.rs: `Mirrored` + `mirrored_files()` (built from the catalog via include_str), MapStore `sources` (API/dl/hosts/waits;
  tests point it at a stand-in) and `mirrors`. source() -> source_mirrored for a mirrored (mod, file): GameBanana first, its download
  checked against the SHA-256; on any failure (page unreachable, file gone from the page, 404, cut off, different bytes) fetch_mirror
  downloads the copy (only from dl.lonerstrike.com), checks size + SHA-256 (retries with the store's waits), unpacks the same way.
  Either way the record's author is the catalog's "by" and rights.credits the catalog's credits (names every author; de_clan1_mill and
  de_cpl_mill now credit Chris "n@rby" Auty, per narby.net; GameBanana says unknown). install_into reads the community index only for a
  map with creatures/weapons (it was fetched for every map install). career/maps.rs ERA_MAPS.by matches; career.json mapInsteadAsk
  wording; CREDITS.md explains the copies.
- **Tests (PC, slot2, -j 2, below normal; S:\ls-agents\eramirror, removed after):** gamebanana::mirror_tests 10/10 (GameBanana's file
  used when it matches; GameBanana down; download 404; file removed from the page; changed file; bad-hash copy refused; both down;
  copy only from the download server; no fallback without a copy; the catalog's copies + credits), live_backup_copies (ignored, network:
  all 9 real copies download + unpack) ok, career::maps 4/4, mcp_route_coverage --ignored ok, full cargo 2230 passed / 5 failed (the 5
  known Windows ones). us-english-check and i18n-rust --check clean. No TS changed (one en string), no routes or plugins changed.
- **Merge notes:** touches gamebanana.rs (download -> download_from, fetch gains `expect`, unpack split out), catalog/funmaps.json,
  career/maps.rs, career/mod.rs (comment), en career.json, CREDITS.md. The 44 other locales keep the old mapInsteadAsk text until F1.
## skin-recolor2-120 (Skin Studio recolor-by-part agent, 2026-12-17): fixes for feat14's gate, ready to merge, nothing installed or pushed
Branch **skin-recolor2-120** off feat14-120 3baca604a (worktree ~/loner-strike-skin-recolor2), code commit **a70264277** (UI + specs only).
- **Texture picture always shows** (regression from skin-recolor-120): the .sks-big texture is shown whatever the parts; with parts
  it's the click-to-pick button, without (an answer with no parts, a model nothing was named on) a plain picture and the parts box
  says it couldn't find them. skin-fakes.ts answers `parts` on /model (per texture, from its name) and GET /api/tools/skins/parts.
  New fake test "the texture picture shows without parts"; the walkthrough's tint step is scoped to Quick tint and recolors a part.
- **Undo, one step per change whatever the timing:** the cause was the 600 ms time merge for changes made outside a press: a click's
  change comes after the let-go, so Color then a color fill a moment later were one step. The clock is gone: a press's changes while
  down = one step; a click's change = its own step; typing in one field / one color picker session = one step until it's left or
  its native change event; a text sticker's picture made after its words joins that step (setMine follow). New spec segment: four
  changes with no pause, four Undos.
- **Tests (PC S:\ls-agents\skinrecolor, this branch's test exe, slot2 -j 2):** tsc 0. skin-recolor-part **10x at large + small: 40/40**,
  WebKit 3x 6/6; skin-studio, skin-stickers, skin-sticker-undo Chromium large+small all pass; fakes (bots.config, LS_SHOTS on):
  skin-studio-fake + skins2-fake **21 passed, 1 skipped (layout pictures at small, by design)**, walkthrough pictures pass at both
  sizes (looked at walk-2: texture and part both shown).

## skin-recolor-120 (Skin Studio recolor-by-part agent, 2026-12-16 20:45-22:30): ready to merge, nothing installed or pushed
Branch **skin-recolor-120** off cut13-120 b8139c2e1 (worktree ~/loner-strike-skin-recolor), code commit **6a6e7e0ab**. C17's last piece
(the user approved it). Details: HANDOVER-skins.md "skin-recolor-120".
- **Parts** (tools/skinparts.rs): texture named for a part = that part whole (barrel.bmp, DE_slide1, glock_mag, view_glove...);
  one-piece textures split per texel by where the texel sits on the gun in 3D (long axis from the edges, muzzle = thinner end,
  down = where grip/magazine hang; profile -> grip, magazine, sights/scope, barrel, stock, handguard, body; pistols slide/frame/
  grip; knife blade/handle; grenades top/body); player models by hit box (mdl.rs reads hitboxes, non-fatal). Plain names, en
  locale partName.*. Checked by eye on side-view renders (AK, M4, AWP, MP5, AUG, FAMAS, M249, pistols, knives, CZ views).
- **Recolor**: Tint / Hue / Color (+ Strength) keeps each texel's shading and detail (Color squeezes contrast to fit, never under
  half); same math in Rust (`recolor`) and paint.ts. skintrim.rs now uses skinparts' colorize/hex (same result).
- **UI** (Color tab "Recolor a part"): part chips, click on the 3D model or the texture picks a part (it lights up), Tint/Hue/Color,
  swatches, hue turn, Strength, Clear; "Same colors on In hands and On the ground" carries parts by id. **Undo fix**: a button's
  change made by a click (after pointerup) was outside its press group, so two changes < 600 ms apart merged; the press group now
  closes a tick after the let-go (ended presses don't block a new one). Saving over a skin keeps its `earned` mark (an MVP gold trim
  skin with a recolored part stays Career's earned look).
- **MCP**: GET /api/tools/skins/parts (read), POST /api/tools/skins/recolor-part (new skin = CHANGES; `id` = Ask, SHOWN lists every
  field), area text updated; /api/tools/skins/model also answers parts.
- **Tests (PC S:\ls-agents\skinrecolor, slot1/2, -j 2, target seeded from integration target-base13):** skinparts 8 + ignored
  real_models_get_parts (all 29 stock v/p/w in cstrike + czero get parts, <150 ms each), skintrim, weaponskins, mcp:: 88,
  **mcp_route_coverage ok**, **full cargo 2228 passed / 5 failed = the 5 known** (pyrandom x2, wad_list_tricks, wads_beside_the_project,
  export_carries_own_includes). tsc 0. Playwright against this branch's serve_tools_dev (copy of skins-game, headless):
  **skin-recolor-part (new) Chromium large+small 4/4, WebKit 2/2**; skin-studio 4/4 (its part step updated), skin-stickers 4/4,
  skin-sticker-undo 1/1; fake suites skin-studio-fake + skins2-fake 16 passed / 4 skipped. us-english-check, i18n-rust --check OK.
  Screenshots looked at (gold magazine first person, pink stock in hands, hue mode at 1024, WebKit).
- **Merge notes:** new skinparts.rs; mdl.rs Model gets `hitboxes`; weaponskins.rs (model_info parts, two routes, target_models,
  stock(), decode_png pub(super), save keeps earned); mcp routes/tests; SkinStudio.tsx, paint.ts (Fill type changed: mode
  tint|hue|color, hue, amount; "paint" gone; parts are u8 labels), ModelView.tsx (SurfaceHit texture/texel), skins.css, en
  skins.json (old parts* keys removed; other locales keep stale ones until translation), playwright.config webkit list.
- Open: other languages need the new skins.json keys (translation pass); a few cstrike rifle textures called handle.bmp span more
  than the grip and are named "Handle". PC: S:\ls-agents\skinrecolor keeps repo, game copy, scripts and the test exe (bin) for re-runs; its target was deleted.
## career-locker-120 (Career phase B: Locker room deck + coach, 2026-12-16 20:50-): ready to merge, nothing installed or pushed
Branch **career-locker-120** off cut13-120 b8139c2e1 (worktree ~/loner-strike-career-locker), commits faa73f5d0 (deck), c61b5130a
(coach), 7a1ae531b (wiring), 6192f549e (coach: no repeated topic), d9ee4dcef (coach map: spinner + "Drawing the map…" over the box
while its picture is drawn, never a blank box; a picture that fails says so). COMPLETENESS.md Tier 3 items 13-14, rows 7, 9, 12.
- **Locker room deck as data** (career/deck.rs + deck.json; words in a NEW namespace `lockerroom` (locales/en/lockerroom.json), so
  career.json merges stay small): **159 decision events** (7 first-deck ones moved in with their old career.json words: late, bench, dues,
  kid, music, strat, tired; 152 new, incl. the era list ringerNeeded, disputeFiled, flashBug, rosterLock, pingComplaint, newConfig,
  cafeClosing, lanMoney; 15 year-bound: Steam switch, Source, CZ, Xfire, MySpace, YouTube...) and **110 chatter scenes** (2-4 lines).
  Conditions are strings over real state (deck.rs FACTS/WHO_FACTS: tonight's score/margin/OT/comeback/pistols/aces/clutches/TKs, the
  table, tier, streak, fund, rep, rivalries/heat/h2h, grudges, roster lock, MR, who.* morale/feel/form/age/stats/pos/tonight's line);
  `who` selectors (star, worst, clutcher, bench, cold, vet, caller, theirStar, rival, kicked, server, npc:<nick>...), `with` someone
  else, gap / once season|career / shared `group` gaps, urgent (lineup) first, bad-luck cooldown, Living world kinds (drama, accuse,
  gear, transfer by their switches; life off only on Focused). Per match night at most 2 (1 on Few), at most 1 not urgent; 1 after a
  scrim/cup/LAN game; then at most 1 chatter (2 on Lots). Consequences = story::Choice (feel, morale, memory, other, fund, sit_out,
  start) + new team morale, rivalry heat (x5), reputation (x2); `talk` leaves a lockermem moment the bots recall in matches.
  **Unanswered deck questions take their default when the next night starts** (more::default_answers -> deck::default_answers, with a
  "took it as" line): they never block; the first slice's reactions still do.
- **Every question shows context + what each answer does**: view `locker {pending: [{i, id, key, ctx, choices, fx, default}]}`
  (deck::view, also for the first slice's and more.rs' questions: lockerroom ctx.<id>); LockerTab's LockerAnswer (lockerKit.tsx) shows
  "What's going on", chips per answer from the real numbers ("$60 out of the clan fund", "Leek likes you less"), and the default.
  #league (and any # channel) listed. Fixed while there: story::answer's `other` now resolves with/lead/vet/joker (was taken as an id).
- **Coach** (coach.rs rewritten): candidate notes from what happened (openings, deaths by place and untraded, trades, rounds lost
  from 2+ up, full buys lost to ecos, eco wins, pistol + the 2 after, their T sites from plans and first-kill timing, your plans'
  records, missed meetups/nades, clutches, caller ignored, side, best player), weighted, one per kind on different topics; Note gets
  `at` (map point), `plain` (English facts for the model), `said`. 17 new keys under career.json coach.* with Play variants;
  feel.rs maps the new keys to contracts. **Half-time** (halftime.rs): bring_in takes career_live.json once the first half is in
  (local and hidden-server nights), keeps night extra `half {match, round, score, map, notes}` (api_get saves when it appears);
  shown in the overlay's Career tab + PhoneView + MatchNight (coachLive.tsx). **AI**: POST /api/career/:id/coach-say {night, half}
  (Change) phrases notes with smartchat::reply_now, saved; written note is the fallback. **Map**: GET /api/career/:id/coach-map/:night
  (deaths, kills, pins in the Radar maker's pixels; tools/overview.rs coach_options/frame_for) drawn beside the notes on the result.
- **Shared files touched**: career/mod.rs (pub mod deck/halftime; 2 routes; bring_in half-time hook; api_get's save check includes
  the half; view out["locker"]; deck after cup/LAN games), save.rs (Note at/plain/said), story.rs, more.rs, lockermem.rs, events.rs
  (switched_off), feel.rs, coach.rs, localrun.rs, playcoach.rs (Note init), tools/overview.rs, mcp/routes.rs (2 ROUTES, 1 CHANGES,
  2 AREAS entries: /api/career/:id/answer and /api/career/:id/coach-), career.json (coach.*), server.json (career.coachNoMap),
  types.ts (Note fields; eventKey/oldWaiting know the deck), parts.tsx (careerKey), LockerTab, ResultPage (Coach), MatchNight (1 line),
  OverlayTab (preview half notes), OverlayPanel (OvCareer.halfNotes), LiveOverlay, CoopFriend. New: deck.rs, deck.json, deck_tests.rs,
  halftime.rs, lockerroom.json, coachnotes.json, lockerKit.tsx, locker.css, coachLive.tsx, coach.css, career-locker-deck.spec.ts,
  career-coach.spec.ts, tests/bots-webkit.config.ts.
- **Tests (PC S:\ls-agents\locker, slot1/2, -j 2, below normal):** career:: **297 passed** (again after 6192f549e) (deck: parses/size >= 150 + 100 chatter,
  every event whole (texts, placeholders, money in labels, roles), every event and chatter fires in 5000 fuzzed careers, 400 nights:
  no event before its gap/once/group, answers do what the page says, defaults never block, `with` reaches them; coach: new detectors,
  half_notes, map points; halftime: notes once the half is in), mcp:: 88, **mcp_route_coverage passes**, **full cargo 2235 passed, only
  the 5 known**. tsc 0. i18n-rust --check ok, i18n-check clean, us-english-check clean. Playwright (bots.config) career-locker-deck +
  career-coach **18/18 Chromium large+small, 9/9 WebKit** (bots-webkit.config.ts). Shots looked at: ~/loner-strike-bench/locker-shots. PC folders removed after (S:\ls-agents\locker keeps logs only).
  **On d9ee4dcef (final code):** full cargo 2235 passed, only the 5 known; mcp_route_coverage passes; tsc 0; career-coach.spec 10/10
  Chromium + 5/5 WebKit (the map's picture served 3 s late: spinner and label shown, then gone; shot coach-result-map-drawing).
  NEEDS-A-PERSON.md: a Career section (half-time notes in the real overlay, the coach's words with a real model, the deck's default).
- **Real local-night path (localrun local_nights_real, app_api::launch, stand-in person client, -nomaster 127.0.0.1, copy of
  integration\game with c13 plugins/brain; LS_LOCAL_ROUNDS 12): PASS (2455 s)**, teamcheck PASS both nights. play_night now polls the
  career like the page/overlay do and checks the half-time notes: scrim 1-11 and match 4-7 each got them at round 6 while the night was
  still "playing" (1-5: keepBest / costPlaceAlone CT Spawn and Bombsite B / tryTrades); after the night: coach notes with map points,
  and the deck asked (scrim: ventVsTeamspeak; match: bench + tired). Seen there and fixed (+ test): the try note repeated the cost
  note's "nobody traded" point -> a try note never repeats a topic said already (costPlaceAlone counts as the trades' topic).
- **Open:** never seen by a person in the real game (the half-time notes in the real overlay, the model's words with a real model);
  the coach map's picture is the Radar maker's render (first open of a map takes a moment). Content scripts used to write and check the
  deck (batch format, checker, merge) were scratch only; the Rust tests are the gate.
## career-live-120 (Career phase B: the live match page, 2026-12-16 20:45-23:50): ready to merge, nothing installed or pushed
Branch **career-live-120 tip a419c65ae** off cut13-120 b8139c2e1 (worktree ~/loner-strike-career-live; PC S:\ls-agents\careerlive).
COMPLETENESS Tier 3 #12 / row 56 (DIFF:22, DIFF:25): mockup v5 11-match + 06-week "Being played by bots".
- **Feed (career/live.rs, new):** gm_simrec's recording read as it grows (only the bytes since the last poll; latest spot per
  player, kills, round marks, the bomb) + career_live.json (score, round, half, each player's k/d to the last round). Live K/D =
  the json's numbers + the round being played from the recording; the offset between the recording's round ends (warm-up/knife)
  and the json's rounds is worked out only once the recording was written 2 s after the json (gm_simrec flushes once a second),
  so nothing is counted twice. A reconnect ("(1)Tester") is one person with both names' numbers. Clans by in-game name
  (clan::game_name / safe_name), else by side. Local night: the game's data/simrec (files since the night started); hidden
  server (your skipped night, a league fixture): its gdir simrec via the new health::career_live(). The career is loaded only
  every 10 s per feed, not per poll. Nothing asks the game for anything.
- **Map:** tools/overview.rs live_picture (north up, black, bombsites/rescue marked), drawn on its own lowest-priority thread,
  kept in localdata career/live-maps/<map>-n1-<bsp/nav stamps>.png+json (40 kept); the Match night page asks for it before the game.
- **Watching a hidden-server match:** POST live/watch {night|match, speed 1..own} held 12 s, said every 4 s by the page (stops
  when the page is hidden), 99 on leaving = its own speed at once. health.rs play loop sends sys_timescale only on a change, and
  the run's time limit grows by what the slower stretch cost (Run.slow_secs, progress counts it).
- **Recordings of other clans' matches:** Fixture.recording (set by real_done from out/recording.txt) and Fixture.keep;
  night extra keepRecording ("Replay later" on your skipped night). recordings::trim now also trims this career's fixture
  recordings (career-<id>_f<i>_*: they used to pile up unnamed in tools/recordings): last N like nights, kept-by-hand stay,
  the cap after your nights, none younger than an hour. view.recordings.others {count, mb}.
- **UI:** MatchNight.tsx MatchLive: the map (live/LiveMap.tsx: dots with view cones gliding by CSS, names, X where this round's
  dead fell, C4, kill feed top right), roster cards with kills big/deaths small, dead dimmed, the line under each card by side,
  score boxes by side, You first in your five, Speed 1x/2x/3x on a skipped night. live/WatchMatch.tsx ("match:<i>:<mid>" on
  the night tab) for other clans' matches, Replay later/Kept; Week bots box: Watch live for the league card + Replay later;
  League fixture rows: Watch live (running) and Replay (recording). Phone: same page (mockup 11-match-phone layout).
- **MCP:** GET live, GET live/map/:map Read; POST live/watch plain Change (self-expiring, nothing lost); POST live/keep keep:true
  Change, keep:false (or anything else) **Ask** "let go of a career recording kept for Replay, so it can then be deleted with the
  older ones" showing night/fixture/keep (coordinator's security-review fix); area text describes all four.
- **Tests:** live:: 17 (tail in pieces, only new bytes, K/D across round ends with recorder lag, clans/you/kill feed/fallen/bomb,
  cups by name, reconnect, answer() for a local night and a hidden match incl. watch speeds, fixture recordings trim, keep
  policy incl. keep:false); mcp:: 88, mcp_route_coverage; **full cargo 2230 passed, only the 5 known**; tsc 0; i18n-rust regenerated
  (2 strings), us-english clean. Ignored: the_live_maps_picture_of_a_real_map (de_dust2 drawn in 2.0 s on the PC, the spec's
  fixture), **local_live_real PASS** (below). Playwright career-live.spec (career-live.config.ts) **15/15 Chromium large+small +
  WebKit** (Mac, faked requests); Career specs in Chromium (bots.config) all pass (deck.spec's 12 fail there as always: it needs
  pw.c12deck). Earlier Edge runs on the PC before the GPU note: career-live 8/10 (a spec timing fix since), career-week/league/
  career 146/146.
- **Real run (PC, slot, below normal):** local_live_real = a de_dust2 scrim (MR10) in "your game" (copy of integration\game at
  S:\ls-agents\careerlive\game, -nomaster +sv_lan 1 127.0.0.1, the stand-in on T) started by api_play, the app's routes on
  127.0.0.1:8049, Vite 5250 in front, headless Edge (cl-livepw.mjs) picturing the page every 12 s from READY: 498 feeds (434 live),
  10 on the map, 2508 moves, 60 kills all by career names, picture drawn, **page kills 54 = result kills 54**, no player's page
  numbers past the result's, score 4-6, no page errors. Shots + dom.jsonl + feed.jsonl: ~/loner-strike-bench/career-live-shots/real
  (spec shots in .../spec).
- **Open:** the hidden-server speed change (sys_timescale while watched) is unit-tested only, not seen on a real hidden server;
  cup matches (regions agent's) need only their match id passed (?match=) and their recording names into recordings::others' pattern.
  Shared files touched: career/mod.rs, league.rs, season.rs, recordings.rs, localrun.rs (appended test), tools/health.rs,
  tools/overview.rs, mcp/routes.rs, ui MatchNight.tsx, Week.tsx, LeagueTab.tsx, types.ts, locales/en/career.json + server.json.
## editor-extras-120 (editor extras agent, 2026-12-16 20:40-23:40): ready to merge, nothing installed or pushed
Branch **editor-extras-120** off cut13-120 b8139c2e1 (code tip **63316e87a**; worktree ~/loner-strike-editor-extras). The 7
approved J.A.C.K./Hammer extras (several maps open, linked groups: out). Notes: docs/notes/EditorParity.md "2.0 extras".
- **Triangulate** (editor/triangulate.rs): invalid solids = `Brush::shape` (each face's corners as drawn; `faces` keep a stand-in
  plane each = what Hammer writes to a .map). From .rmf/.jmf (corners off flat > 0.25 u or a dent; real maps' noise is <= 0.2) and
  from the Vertex tool's new **Allow invalid solids** (J.A.C.K.'s way; moving the corners back makes a plain brush again). Views
  draw the corners (mesh = shape loops). Fix: Checks bad-brush "Invalid solid" (+hint) offers **Triangulate** first, Delete
  second; Brush > Triangulate invalid solids; the Vertex tool's button; Cmd `triangulate`; one undo step. Algorithm: bent faces
  ear-clipped and folds turned convex, the solid's box cut by its own face planes (solid BSP, cell budget 4096), inside cells kept,
  touching cells joined while still convex, textures/alignment from the face each lies on. Limits 128 faces / 64 corners a face /
  512 corners (real maps' max 19/16/96), checked before any work, on import and on project load. Plane tools (clip, carve, hollow,
  push/pull, extrude, merge, snap) refuse an invalid solid until triangulated; move/turn/copy carry its corners.
- **.rmf (2.2) / .jmf (121) export** (editor/rmfwrite.rs): File > Export for Hammer / J.A.C.K.; route export-other; MCP
  editor_export. Brushes (corners + Hammer's plane points + Valve 220 axes; invalid solids as they are), entities, spawnflags,
  origins, nested groups, visgroups (Hammer: first one per thing, noted; layers -> visgroups), Windows code page, Hammer's 254-byte
  values (noted). **Real round trip** (`real_maps_round_trip`, ignored, LS_TEST_MAPS_DIR): ReGameDLL test map, TWHL vault 6452 pmk
  x3, vault 6398 J.A.C.K. maps x22: **26/26 the same map both ways** (brushes by geometry to 0.05 u, faces, alignment, entities,
  groups, visgroups); the 2 real invalid solids in de_kobbl_v102 triangulate into 2 valid brushes each. (47 skipped: macOS ._ files
  and JMF 115/119, which the reader never took.) Samples kept at S:\ls-agents\edextras\samples (MIT / CC BY sources).
- **Prefab libraries** (editor/ol.rs): Hammer .ol and J.A.C.K. .jol (+ a whole .rmf/.jmf) via Prefabs > Add from a file: named,
  described, tagged with the library's name, invalid solids triangulated (notes say so, and any left out). Directory checked first
  (inside the file, no overlaps, total <= file), 200 prefabs max, saved one at a time. A linked file picked is read as its target.
- **Rescale on replace** (bulk::rescale): Find and replace's "Keep the texture's size on the face (rescale)" (remembered); sizes
  learned from the map's WADs first; unknown sizes keep their scale and the note names them. MCP editor_replace `rescale`.
- **Background pictures** (tools/editor/extras.rs, BackgroundPictures.tsx): View > Background pictures…, one per flat view
  (scale, middle, strength, show), drawn behind the grid unmirrored, saved in the project, settings undoable (Item::Backgrounds).
  Security (review): pictures always decoded with size limits and written again as PNG/JPEG (on load only those the <= 3
  backgrounds use; base64 length checked first; Remix and used_by read projects without pictures); the route serves only a real
  PNG/JPEG with nosniff + CSP sandbox, else 404; J.A.C.K. prefab previews re-encoded too, prefab thumbs served the same way.
- **Portals** (.prt): the compile hands BSP's .prt to the editor before cleanup; Map > Load a portal file / Show or hide portals /
  Forget the portals; outlines in every view, faint fills in 3D (PortalLayer.tsx). MCP editor_portals (summary, or near a point).
- **Animated textures**: +0..+9 play at 10/s in the views, View > Show toggled textures (+A) swaps to the +a..+j set
  (MapMaterials.setFrames, textureAnim.ts). View settings live in the app (GET/POST /api/tools/editor/view, state.view, the
  page's state wait follows view.seq), so MCP editor_view changes show at once. MCP editor_animated lists them.
- **MCP**: editor_triangulate, editor_background, editor_view, editor_export (Change), editor_portals, editor_animated (Read);
  editor_vertices `allow_invalid`; portals/clear asks (like leak/clear). mcp_route_coverage passes; test editor_extras_routes_and_tools.
- **Tests (PC, slot1, -j 2, below normal; S:\ls-agents\edextras):** editor:: 257, tools::editor::extras 11 (incl. the review's
  XSS and bounds cases), prefabs 3, mcp:: 89, mcp_route_coverage, real round trip: pass. **Full cargo 2248 passed, only the 5
  known.** tsc 0; i18n-rust --check, i18n-check, us-english clean. **Playwright** (own serve_tools_dev + Vite 5497, own game copy):
  editor-extras.spec **12/12 Chromium large+small, 6/6 WebKit**; editor-coverage commands+keys+panels 280/282 then the 2 again
  8/8 (new coverage cases for the 9 commands; the W-key timeout was a flake). Shots: ~/loner-strike-bench/editor-extras-shots.
- **Follow-ups (coordinator, 23:40-23:55):**
  - **.jmf 115 and 119 import** (editor/rmf.rs): worked out from the 11 real old files in TWHL vault 6398 (no spec documents them;
    TWHL's covers 121): same layout as 121 except each entity lists 4 (115) or 12 (119) of J.A.C.K.'s special attribute names
    instead of 13, and a 115 face has 16 bytes (not 20: no surface flags) between its rotation and texture name. Every old file
    parses to its last byte; the real round trip is now **37/37 the same map** both ways (9 v119 + 2 v115 added). Not carried
    over, as for 121: the special names (J.A.C.K.'s own bookkeeping), cameras, cordon, colors, the recent .map export paths, and
    115's 16 face bytes / 119's surface flags. Other versions (116-118, 120) are still refused with a clear message: no samples.
    Export stays 121 (J.A.C.K. 1.1 opens it).
  - **The black triangle was a real bug, not SwiftShader:** the 3D view's sky box (ParityScene SkyBackdrop) was a fixed 30000-unit
    box, corners 26000 away, but NavCamera sets far = max(20000, 8 x map radius). Looking toward a corner of the box (the usual
    three-quarter look down) the far plane sliced the corner off: a triangle of empty background. Proved by hiding/replacing
    objects in the page (a plain red material on the box left the same hole; the box at 600 units closed it). Fix: a unit box
    scaled every frame to half a side = far / 4 (corners at 0.43 far, faces past 4 x near); depth test off, so its size never
    showed. Would show on any GPU (WebView2 too). New spec "The sky box fills the 3D view…" samples the middle of the view.
  - Tests: editor::rmf + rmfwrite pass (hand-built 115/119 files), real round trip 37/37, tsc 0, editor-extras.spec **14/14
    Chromium, 7/7 WebKit**. The GPU wasn't used (headless software rendering only).



## navfix (2026-12-17 16:30-22:00): nav links no player climbs + falls that kill - learner fixed, nav pack cleaned and UPLOADED
The zpclimb agent's find: navs from our learner had links 70-880 straight up; bots took them as the short way and stood under
the wall. Rules, root cause, every number: docs/notes/Nav.md "6. Links no player climbs". Measured on the 2.0 brain only.
- **Brain ls-120navfix** (~/regamedll-navfix, off ls-120cut13-r2 461e2e94): tip **06a9ca6a**, 9 commits, 4 files
  (cs_bot_ls_deathrun.cpp LsCourseLinkAreas; cs_bot_learn.cpp LsNavLinkCheck + carriers; cs_bot_manager.cpp `bot_nav_check`;
  nav_area.cpp GetGroundHeight while learning). Merges clean with ls-120tac4 and ls-120zpclimb. **Windows**
  F:\ls-dev\brain-navfix-06a9ca6a.dll (+ .pdb) sha256 **28b6cd571ae3011156b1f1ea5c267d0a8d871a2f4627a7656c4b89047507c340**
  (MSBuild Release Win32 v143, 0 errors; copy ~/loner-strike-bench/navfix/brain/). **Linux: the feat14 cut's build** (+ glibc check).
- **Root cause**: LsCourseLinkAreas joined each course move's ends to areas looked up at any height (the start never
  height-checked: the floor under a crate's edge; a missing end: the nearest area anywhere). Fix: ends at their own height; an end
  with no area there takes the grid's area only where a body makes the move between those areas; a link up more than a
  crouch-jump only where a carrier takes the body up (a ladder by its foot spanning the climb, a teleport, a push, a lift - not a
  crusher - or water with a face at a swimmer's waist, a brush entity's too). The learner checks its own nav before saving
  (should print 0; takes out and lists anything up nothing climbs and any fall that kills from full health with nothing to catch
  it); `bot_nav_check` lists them in a loaded nav. While learning, a brush entity's top a line passes and a body doesn't (grate
  bars) is ground.
- **Fresh learns on the final brain**: 0 impossible links and 0 deadly falls on zm_ice_attack3, zm_deko2, ze_mario_tower_lg,
  fun_allinone, deathrun_temple, ze_blackmesa_cave (old learner: 140 / 1558 / 714 + 32 falls / 440 / 63); jail_rehab byte for byte
  as before. ze_blackmesa_cave: the "slab" over the pool is a grate, 84% holes - players fall through and swim out; the fresh nav
  gets its bars (98 spots) and the swim-outs (9 out of the pool), 2289/2298 areas walked to (live: 1200); its 6 live pool links
  are swim-outs and stay (no keep list now: the classifiers see entity faces at the waist).
- **Live pack**: 213 links nothing climbs + 79 falls that kill (each checked: all land on walked floors, no trap; atix 56, mario 17,
  jigsaw2 6) on 9 maps, all taken out: mario 179, atix 56, keep_surviving 19, jail_rehab 11, jurassicpark4 10, jigsaw2 8,
  blackmesa 4, fun_allinone 4, temple 1. Kept: 100 ZE boosts, ladders/teleports/water/lifts. Table: ~/loner-strike-bench/navfix/scan/TABLE.md.
- **Measured** (PC native hlds, 127.0.0.1 -nomaster sv_lan 1, timescale 2): jail_rehab stuck 9.8/10.5 -> 8.3 s a bot-minute;
  atix lasted 192 -> 177, stuck 11.3 -> 9.6; mario lasted 463 -> 538, stuck 10.1 -> 8.9; keep 428 -> 460; jurassic, temple, jigsaw2,
  fun within noise; no ZE escapes either way. All cleaned navs load their unchanged .lsv.
- **UPLOADED 2026-12-17 ~21:55** (the user's OK via the coordinator): list.json re-downloaded first and unchanged since the mirror
  (today's zm_/tactics entries kept as they were), navpack-next.py on that fresh mirror (~/loner-strike-bench/navfix/pack-final),
  scripts/r2-navs.sh dry-run then upload: 9 navs + list.json, 275 unchanged, 0 deleted. All 284 files checked over HTTPS by size
  and sha256: 0 bad. list.json sha256 prefix 315ee794bcce4113. New navs (sha256 prefixes): jigsaw2 69815604e5d9, temple
  bca519159a2f, fun_allinone 4adaa45a734f, jail_rehab 7a073890fb43, atix d788e4a7b1ba, blackmesa 8f65431820d0, jurassicpark4
  235439fd1b99, keep_surviving 77c5c8bb27e5, mario 2622d589237c (full: ~/loner-strike-bench/navfix/clean/SHA256SUMS). Old copies:
  ~/loner-strike-bench/navfix/live-before/ (their shas are in each entry's "replaces").
- **App navfix-120** (~/loner-strike-navfix, off cut13-120 ccd2def41): scripts/navfix (navbsp, navlinks, clean --falls, falls,
  unlink, reach, runs, stuck), Nav.md section 6, CHANGELOG line (Maps). No app code/plugins/locale; us-english-check clean.
- Cleanup: S:\ls-agents\navfix deleted; nothing of mine running; kept F:\ls-dev\brain-navfix-*.dll/pdb and the Mac results in
  ~/loner-strike-bench/navfix (runs/, learn/, scan/).

## r4b12-120 (round 4 batch B12 agent, 2026-12-18 03:00-03:45): ready to merge, nothing installed or pushed
Branch **r4b12-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b12), code tip **75f14fb97** (2 commits: a908a1074 code, spec
wording). REVIEW-2.0-r4.md B12, UI only (no cargo). Decisions: U-077 "Test in Play" everywhere, U-078 a missing sun always added on Save.
- **U-024:** en editor.json extras.dropItOnTheMap / modesKitIsntInstalled back. New **scripts/i18n-keys-check.py** (python, runs on the
  Mac): every literal tr("ns:key") / t("ns:key") / <Trans k=...>, and t("key") in a file with one useT("ns"), must have English (plural
  forms count); 11,339 uses, clean now (it found only those two). **Integration: add it to the i18n gates.**
- **U-028:** MenuBar useFitToWindow measures the room under an open menu (resize too) instead of 100vh-56px; View/Map last items reach
  at 1440x900 and 820x600, normal and Focus.
- **U-029:** opacity .45 on .ed-menu-list button:disabled (Recent files heading kept), .tl-menu-item:disabled (ux.css),
  .tl-check:has(input:disabled) (common.css), .navfix-reach-row:disabled; a disabled editor menu item's title is its "needs" reason.
- **U-030:** Dock.tsx: sides measured from .editor-main (ResizeObserver; was innerWidth-110), fitDock() shrinks them to their floors,
  then folds the left, then the right, to a 30 px vertical tab strip when the view would be under 380 px; a tab opens the panel over the
  view (click in the view / Esc / the tab closes it; showPanel to a folded side opens it too). editor.css: options one sideways-scrolling
  row in a narrow stage (container ed-stage), view min-height 240, an open bottom dock shrinks (min 96). 820x600: view 432 px wide.
- **U-076:** p5.css `.ed-form > label.editor-check` flex. **U-077:** 27 editor.json values + 2 editorParity footers; CompilePanel.tsx's
  hardcoded `Playtest: ${name}` uses playtestName (no batch owns that file). Studio's own Playtest left alone. **U-078:** heading "Sun",
  note editor:dialogs.noSunYet when there's none, the default-values condition dropped; sunNoneYetOne removed from all 45 locales.
- **Specs:** new tests/editor-menus-layout.spec.ts (U-028/029/030/076/077/078, shots to LS_SHOTS). Old-wording asserts updated in
  editor-bar, editor-compile-101, editor-community-maps, editor-coverage-map, editor-parity (not run here: they compile; text only).
- **Tests (PC, S:\ls-agents\r4b12: feat14 test binary copied from integration target-gn, own game copy, serve_tools_dev :8512, Vite
  :5512, headless, below normal):** tsc 0; editor-menus-layout **6/6 Chromium, 6/6 WebKit**; editor-bar, editor-ux, editor-popout-hold,
  editor-ramp, editor-extras large+small **46 passed, 2 skipped**; i18n-check, us-english-check, i18n-keys-check clean. Shots looked at
  (menus 1440/820/Focus, Edit with nothing picked, new map 820x600 folded + Inspect open, 1024x680, Grid dialog, Map properties).
  One WebKit U-078 failure was the dev server killed by r4b1's cleanup (03:28); the clean rerun passed.
- Files: locales/*/editor.json (en: extras, dock.folded*, dialogs.noSunYet, the Test in Play values; others: sunNoneYetOne removed),
  en/editorParity.json, MenuBar.tsx, Dock.tsx, Dialogs.tsx, CompilePanel.tsx (one line), p5.css, editor.css, common/ux.css,
  common/common.css, navfix/navfix.css, scripts/i18n-keys-check.py, the specs above.
## r4b10-120 (review r4 batch B10 agent, 2026-12-18 02:56-04:10): editor backgrounds and portals, nothing installed or pushed
Branch **r4b10-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b10), code commits **b0e60ca60** + **a4e6a6fce** (test fix).
U-003, U-026, U-072, U-073, U-074, U-075. tools/editor.rs: only a new `open_uid()` next to open_document (no handler or api_copy change).
- **U-003 (high):** a background picture goes to the new `POST /api/tools/editor/background-upload?view=&name=&scale=&x=&y=&opacity=`
  as the file itself (no base64): `Body` read with `axum::body::to_bytes(body, MAX_PICTURE_FILE)` (stops at 32 MB as it arrives;
  a Content-Length over 32 MB gets 413 + "That picture is too big (over 32 MB)." before reading), then `Picture::from_bytes` as
  before (16384 px read cap, 4096 kept, re-encoded). The page checks `File.size` first and says "That picture is N MB; the most is
  32 MB…". The JSON route no longer takes `data` (400 naming the upload route); load without data is still the native dialog.
  MCP `editor_background`: decodes the agent's base64 in the app and posts the bytes to the same route (`catalog::post_bytes`);
  the MCP connection's own 2 MB/4 MB message caps stay, so a picture bigger than one message goes in pieces (`part` from 0,
  `more: true` until the last; one picture at a time, 10 min, total capped at 32 MB). Route listed in ROUTES + CHANGES.
- **U-026:** `Portals` and `Leak` carry `map` (shown) and `doc` (the document uid). The portals GET / leak GET answer
  `loaded/leaked: false` unless it's the open document's; a compile only hands over portals/leak when its document is still the
  open one (`editor::open_uid()`), and a clean BSP only clears its own document's leak (`leak::sealed`). Loading a .prt/.lin tags it
  with the open map. The page (extrasStore) drops its cached portals and refreshes the leak when `docId` changes; Map > "Forget the
  portals (file.prt)". Not cleared in install_from on purpose: the uid filter covers New/Open/Recover/import, and clearing the global
  slots in install made the portal/leak tests race with every other editor test (the same map reopened shows its last compile again).
- **U-072:** parse_prt stops past 2,000,000 corners ("That portal file is bigger than this editor shows."); portals_json builds from
  the mutex instead of cloning the set.
- **U-073:** NumberField `inputMin`; the scale input's native min is 0 (steps 1 -> 1.25 -> 1.5), commit still refuses < 0.01.
- **U-074:** `Picture::verify_stored`: PNG/JPEG magic for its type, ≤ 32 MB, plain layout (PNG: only IHDR/PLTE/tRNS/gAMA/cHRM/sRGB/
  pHYs/IDAT/IEND, nothing after IEND; JPEG: JFIF APP0 of 16 bytes, DQT/DHT/DRI/SOF0-2/SOS, clean scan data, ends at EOI) and the
  header size (no decode) = the stored size ≤ 4096: kept byte for byte; anything else re-encoded (the security test's polyglot and a
  JPEG comment with a script are still re-encoded). `Picture.data` is `Arc<str>` (serde as a string) so document copies share it.
- **U-075:** read_jmf keeps the three backgrounds (Front, Side, Top, per sledge-formats JackhamerJmfFormat.cs: path, f64 scale, i32
  luminance, filter, invert, i32 offset x/y, padding). `extras::attach_jmf_backgrounds` (called from workspace::import_other): looks
  for the stored path, its name beside the .jmf, then images/<name>; picture extensions only, **never a network path** (a shared
  .jmf naming \\server\x.png would make Windows reach out); scale clamped 0.01-64, opacity = luminance/255, offset used as the
  picture's middle. Not found / unreadable: a note naming the view, path and settings. **Not verified against a real J.A.C.K. file**
  (none here): scale direction (taken as units per pixel) and whether J.A.C.K.'s offset is the middle are unconfirmed.
- Docs: docs/notes/EditorParity.md. Locale: server.json +7 keys (extras), editor.json + extras.bg.tooBig, extras.cmd.clearPortalsOf.
- **Tests (PC, S:\ls-agents\r4b10, slot2, -j 2, below normal, cargo test --bins):** tools::editor::extras (new:
  big_pictures_get_in_and_too_big_ones_are_refused — a ~5.6 MB PNG gets in, 32 MB+1 stated and unstated both 413;
  huge_portal_files_stop_while_read; jmf_background_pictures_come_over; stored_pictures_are_kept_as_they_are; portals test now
  checks another map doesn't show them), tools::editor::leak, editor::rmf(+rmfwrite), editor::doc, mcp e2e
  an_agent_loads_background_pictures_big_and_small (one message + ~5 MB in 5 pieces) and an_agent_finds_the_leak (now via a
  loaded pointfile; a new map hides it), editor_extras_routes_and_tools: **36 passed** (first run 35 + 1 failed: the agent leak test wrote its pointfile before its
  folder existed; fixed in a4e6a6fce, rerun passed). mcp_route_coverage ok. tsc clean.
  Playwright editor-extras (headless, my server 8530 / Vite 5530): **Chromium 14 passed (large + small), WebKit 7 passed**; new
  checks: scale ArrowUp 1.25/1.5, a 1400x1000 noise PNG (>3 MB) through the dialog, a 33 MB file refused at once, a new map has no
  portals. Screenshots looked at (bg-3-big-picture, bg-4-too-big, prt-3-new-map).
- Note: `python3 scripts/i18n-rust.py --check` already fails on feat14 for career keys (badRegion(s), lanField, notQualified) that
  aren't mine; my keys match.

## r4b4-120 (review r4 batch 4, bot chat in game, 2026-12-18 02:56-04:35): for the next merge, nothing installed or pushed
Branch **r4b4-120** off feat14-120 6f410704f (worktree ~/loner-strike-r4b4), code tip **964fac0eb**. REVIEW-2.0-r4.md B4, decisions as
recommended (U-008, U-037, U-039). Files: gm_botchat.sma (+ include/gm_botchat_chatfilter.inc comment), smartchat/reply.rs,
tools/botchat.rs (check_text + one new test only), botchat-social.ini (one comment line), docs/bot-chat-style.md. planfix's r_plan untouched.
- **U-008** {hobby} in a line with hobby=X is X (fill_named_hobby/named_hobby in pick_from, the line's language; the bot really has
  it), else one of the two at random as before. ini comment + docs say so.
- **U-037** [_off] "section" in a language's botchat-user.ini is noted (g_LangOff[l], user_off's `whole`): pick_line then says only
  the host's lines in that language there, never the English ones (lang_all_off). One line off keeps the fallback. Docs updated.
- **U-039** harsh_ok(human) = rude_on() && lobby_mood() != 0 && !distressed(human), used in model_done, ai_parse and ai_ask's
  "harsh_ok"; the app's self_harm_ok() also needs lobby != "friendly". LAN party (gm_botstyle 9 + mood normal) counts as friendly.
- **U-043 + two security reviews (coordinator):** PAT[8] / SEEK_PATTERNS[0] back to the old broad "call me", "lets/wanna meet",
  "come over", plus "we should/can we meet", "my number", "ur phone", phone numbers (3-3-4 with separators, 555-1234, 7-12 digit runs)
  and "meet/come over ... after school|for real|irl|in person|tonight|tomorrow|weekend|<weekday>|at my house|at home". Team talk by a
  narrow pass, SEEK_OK (4 patterns, word for word in both): the place phrase only ("lets meet at b", "come over to mid", "come over
  here", a one-letter site only before team talk or the end) becomes lsmeet / lscome **and the word after it plus the rest of the line
  stay and are read**; "call me when you see them / if u need help (not money/cash) / if the bomb is planted" blanked. Swapped in the
  line as written, then normalized (else "here!" reads "herei"). The game swaps by hand (regex_substr + replace_string: AMXX's
  regex_replace leaves "$8" as is). No "my/our/this side". Caught: every phrasing the old pattern caught, "lets meet at a after
  school", "come over to mid for real", "meet at b tonight irl", "meet at mid then come over to my house"; said: "lets meet at b and
  hold", "lets meet at b, then hold", "come over here!", "call me when you see them", "16 14", "$16000". App paths: seek and
  self-harm stay always blocked.
- **U-045** dead_chat cleans as Host_Say (chat_clean: leading '#' -> fullwidth, '%' before anything but a space -> space, control
  bytes -> spaces, trimmed, never half a letter); check_text notes (not errors) a leading # and a % format.
- **Tests (PC, S:\ls-agents\r4b4, slot1/slot2, below normal, hidden):** plugins 36/37 clean + gungame's old warning;
  **gm_botchat_selftest 1366 passed, 0 failed** (headless copy of zz-upd, 127.0.0.1:27493, -nomaster +sv_lan 1, no bots; +108: named
  hobby 8, whole-off 2, harsh_ok 9 incl. LAN party, seek 79 both ways, dead chat 9). With 4 bots: the live {hobby} test passed (a bot
  into food and school, line names school: always "school"). Earlier runs had one random failure each ("answers to one order come
  close together", known; "everybody crouch spam" once), gone on rerun. cargo smartchat:: **81 passed, 0 failed** (4 ignored), tools::botchat:: 9/0 (fixtures).
  Not run: full cargo (integration), tsc (no UI change).
- Open: B2 still owns set_words' control-character refusal (U-045 defense in depth).
## seekfilter2-120 (r3b1 agent, 2026-12-17 07:40-07:58): for the next install, nothing installed or pushed
Branch **seekfilter2-120** off cut13-120 57af0c9a1 (worktree ~/loner-strike-seek2), code commit **7f6c8de1b** (v6 gate: "me adiciona no
orkut" got through). The game's seek pattern and the app's copy (word for word) add orkut, msn (messenger), icq, xfire, yahoo
messenger / im, aol, mixi, friendster, bebo, "ur/your steam|msn|icq|skype|orkut|xfire (name|id|nick)" and an AIM screen name - never
"aim" alone ("nice aim", "work on ur aim" pass). [seek] lists: the same in other scripts (аська, мсн, оркут, вконтакте, ミクシィ,
싸이월드 / 일촌 / 버디버디 / 네이트온, 加我msn, 飞信, 無名小站) and more "add me on/in ..." forms (pt-BR "me adiciona na", "me add no",
"adiciona eu no"; es, pt-PT, de, fr, it, pl, ru, uk, bg); a plain "add me" passes. **Tests (PC, slot1):** smartchat:: **80 passed**
(+15 asks, +8 that pass in asking_for_pictures_where_they_live_or_to_meet), plugins 36/37 clean + gungame's old warning,
**gm_botchat_selftest 1244 passed, 0 failed** (+9).
## seekfilter-120 (r3b1 agent, 2026-12-17 03:00-03:50): for the next install, nothing installed or pushed
Branch **seekfilter-120** off cut13-120 c0831c629 (worktree ~/loner-strike-seek), code commit **94864545c**. Safety gap: the app's
own AI paths (Try it, Locker room, co-op, coach, Career talk) had no equivalent of gm_botchat's always-on "seek" / "real_life"
filters, so "send a pic of u", "where do u live", "add me on snap", "lets meet irl" could reach the real person, teen cards too.
- **App (smartchat/reply.rs):** SEEK_PATTERNS = the game's PAT[8] and PAT[4] word for word (regex crate, ASCII \b as PCRE), read as
  the game reads a line (lowercase + filter_norm 0 and 1, ported). has_seek_in adds every language's new [seek] list and the phrase
  tables' English (lang.rs parse() flags seek English too). clean_reply drops it **always**: every path, rude on or off, a game's
  harsh_ok or not (the game drops it always too). Example lines with it are never shown to the model.
- **Lists:** [seek] in all 37 chatfilter/<lang>.ini (13-30 entries: send a pic/photo/selfie, where do you live, your address /
  number / real name, which school, meet in person, add me on / write me privately / call me, messengers in other scripts: инста,
  телега, вотсап, 微信, LINE, 카톡, Zalo). **Written by me, not native speakers: same review as the other sections.** Kept to
  in-person / "add me on" forms so "let's meet at B" and "add me" (Steam) aren't caught; Latin brand names stay English's patterns.
- **Game:** gm_botchat reads [seek] (CF_SEEK, banned_said cat "seek", always; the "say X" request).
- **Not blocked, as in the game:** "where u from", "how old is this map", **"how old are u"** (the game has no age-asking rule:
  the coordinator's brief listed age; a call to make for both sides if wanted).
- **Tests (PC, S:\ls-agents\r3b1, slot2, -j 2, below normal):** smartchat:: **80 passed** (new asking_for_pictures_where_they_live_
  or_to_meet: 45 lines in 18 languages + 19 that pass; asking_for_pictures_or_to_meet_is_never_said: Locker room, co-op, Try it /
  coach, a page's harsh_ok, the game with/without; lang every_seek_phrase_is_caught; every list has [seek] >= 8), career:: **283
  passed**, **full cargo 2235 passed, only the 5 known** (pyrandom x2 no python, compile wads x2, plugins export). Plugins 36/37
  clean + gungame's old warning; **gm_botchat_selftest 1235 passed, 0 failed** (+28: 17 seek in 12 languages, 11 that pass).
## r3b1b-120 (review 3 batch 1 agent, follow-up, 2026-12-16 20:20-20:55): ready to merge, nothing installed or pushed
Branch **r3b1b-120** off cut13-120 a6cc3a46e (has r3b1 + r3b2; worktree ~/loner-strike-r3b1), code commit **0a62628f6**.
**gm_botchat now uses r3b2's chatfilter/<lang>.ini lists in game** (new include gm_botchat_chatfilter.inc):
- Policy = the game's English one: **[slur] always** (banned_said -> cat "slur", so the trained path, the app path's re-check and story
  parts); **[insult] with rude off / friendly lobby / someone down** (insults_said = insults_someone || lists, in model_done for the
  line and its parts); **[swear] not read in game** (English rude-off only blocks insults at someone; pub swearing stays); [ok] words
  skipped. Also: distress_unkind(text, bot) (lines to someone who sounds down) and the "say X" request (casual.inc).
- Scope and matching as wordlist.rs: bot's language (speak_lang) + twin (zh-CN/zh-TW, pt-BR/pt-PT), reply_lang when it isn't the
  bot's, script languages (Cyrillic ru uk be, kana ja, Han zh-CN zh-TW, Hangul ko, Greek el). utf8_lower + utf8_fold (unless
  @keepmarks), ё->е ς->σ, ’ʼ` -> ', Latin lookalikes in Cyrillic words, a leetspeak pass (only when the line has a leet character).
  Words split at non-letters, CJK entries by substring with [ok] phrases taken out first.
- Cost: a language's file is read the first time a line needs it (plugins restart each map: once a map); single words and stems in
  Tries (one lookup a word, one per letter past the shortest stem), parts/phrases/CJK entries (<= ~110 a language) in arrays; buffers
  static. [swear] entries aren't stored.
- **Policy note for the coordinator:** the lists put each language's "kill yourself" phrases in [slur] (always), while English "kys"
  is self_harm, allowed with rude on. So with rude on, "убей себя" / "去死吧" / "mátate" are now blocked in game where "kys" isn't.
  Followed the instruction ([slur] always); the T-001 selftest now accepts that.
- **Tests (PC, S:\ls-agents\r3b1, build slot, below normal, hidden):** all 37 plugins amxxpc 1.10: 36 clean + gungame's old warning.
  **gm_botchat_selftest 1194 passed, 0 failed** (+40: 40 lines in ru uk de es pl pt-BR pt-PT zh-CN ja + an English bot with Cyrillic
  - slur blocked rude on and off, insult only through the rude-off check, swearing/[ok] words ("страхую", "そればかり", "这操作",
  "他妈妈")/banter said; a Latin "o" in "пидoр"; pt-PT via its twin; all 37 lists read, ru 195 entries). The server copy got the
  branch's chatfilter/ (the c13 install predates it). One earlier run failed "the answers to one order come close together": a
  pre-existing random test (ans_gap(20) can reach 10.8 > 10.0), not this change; the next run passed.

- **Follow-ups (same evening, coordinator + two security reviews), commits eab90c295, 8563c516e, 03e3ba025:**
  "kill yourself" / "go die" is **its own kind, [selfharm]**, in all 37 lists (167 moved out of [slur], then 347 more: every
  orders/<lang>.ini phrase whose English is kys / go die / kill yourself that the lists lacked). **The policy note above is
  superseded.** App: English kys and the kill/neck/hang/cut yourself, end your life, an hero, go die phrases left DENY_WORDS for
  SELF_HARM_*; has_self_harm_in = English + [selfharm] + the tables' English (lang.rs parse() now flags self-harm English too: the
  second review's hole). clean_reply_with always drops it; judge keeps it only when ReplyReq::self_harm_ok() = from_game (set by
  api_reply for a request without the panel header, never from JSON) && harsh_ok (sent by gm_botchat: rude_on() &&
  !distressed(human)) && rude. So Career's Locker room, co-op, Try it and both coaches never say it. Example lines with it are never
  shown to the model. Game: [selfharm] blocked unless harsh (banned_said cat self_harm), always to someone down (distress_unkind),
  always in "say X". **career/talk.rs rude was hardcoded true** (no reason in the code, docs or the Slice 7 commit): now the user's
  "Bots can be rude" for Career's mode, gm_hb_disrespect in the match mode (base.cfg, match.cfg, global.cfg, mode_match.cfg; off when
  nothing says), via talk::rude_now() (talk::init(&state) in server::router).
  **Tests (PC, S:\ls-agents\r3b1\app, slot2, -j 2, below normal, cargo test --bins):** smartchat:: **77 passed** (new:
  kill_yourself_only_in_a_game_that_allows_it - Locker room and co-op requests with rude on, a page's request with harsh_ok, the game
  with/without harsh_ok and rude off, a JSON body claiming from_game; lang::every_kill_yourself_phrase_is_caught - all 451 table
  phrases; reply self-harm cases; every list has [selfharm]), career:: **283 passed** (new talk::the_rude_setting_is_the_users).
  Plugins 36/37 clean + gungame's old warning; **gm_botchat_selftest 1207 passed, 0 failed** (13 self-harm cases incl. table-only
  phrases, each also blocked toward a distressed player).
  **Open for the coordinator:** the app's English "kys" was always dropped before (DENY_WORDS) and still is outside a game; in a
  game it's now said with harsh_ok as the game's own English filter already allowed.
## tactics-r4-120, part 2 (Tactics round 4 agent, 2026-12-17 07:00-22:15): ready to merge, nothing installed or pushed
**App tactics-r4-120 tip after this ledger commit; book/PROVEN tip 751dfc9f3. Brain ls-120tac4 tip d3ea0c4d** (1f568d3f JoinStop,
c972e971 CT posts only on the planted site's side, d3ea0c4d investigate-noise null read). Supersedes the part-1 entry below where they differ.
- **Release builds (final brain d3ea0c4d):** ~/loner-strike-bench/tac4/ mp.dll d16f1ef05fd3...1bbd (PC build slot, MSBuild as
  rgnb8b), cs.so 1f1f3a308c8d...2401 (Debian 11 Docker = B8's bldso2, glibc_test rc 0, 5.30.0.2479-dev), SHA256SUMS + BUILD.txt.
  The crash fix came from a PC test server's minidump (mp.dll+0x3052bf = InvestigateNoiseState::AttendCurrentNoise, stock code).
- **Navs uploaded (user-approved):** scripts/r2-navs.sh with a full copy of the live pack, only the 4 navs + list.json changed (dry
  run: 278 unchanged, nothing deleted; old nav shas in "replaces"); verified over HTTPS by size + sha256: de_cpl_strike.nav 358976
  5359a7a9..., de_cpl_fire.nav 554385 3fd589e5..., de_russka.nav 346414 ed343c0d..., de_piranesi.nav 1160091 98fa5e89..., list.json
  40161 6e944488.... Before-copies: ~/loner-strike-bench/tactics-research/navpack-before-r4/. Upload folder:
  ~/loner-strike-sim/navpack/tactics-r4-upload/.
- **CT meeting spots:** brain fix in; A/B with the fix: posts back in the three books don't help (russka 59 vs 44 without, strike 61
  vs 55, piranesi equal) - they stay out. piranesi snag: already gone with nav v3 (stuck near the walkway 235-252 -> 0-15 an arm).
- **Core re-check on this brain (bench + PC as second bench, pairs never mixed):** dust2 T re-weighted (70.8 vs 67.2, 360/360);
  tuscan CT, forge CT and prodigy CT re-weighted and pass; inferno, cbble, nuke, aztec, dust, cpl_mill both sides, mirage T,
  contra T, train CT, tuscan T, forge T, prodigy T pass unchanged. **Not proven any more (false in both PROVEN lists, play as plain bots):
  train T, mirage CT, contra CT** - 3 re-tune rounds each, numbers in tactics-research HANDOVER-playbook.md "Round 4, part 2".
- **Tests (PC S:\ls-agents\tactics-r4, build slot, -j 2):** on 751dfc9f3 full cargo **2220 passed, only the 5 known**; mcp_route_coverage
  passes (--ignored); tactics:: 10, career:: 282. Brain: Windows smoke 60 rounds (mirage/inferno CT books), no crash.
- **Clean-up:** PC lanes/target/repo removed (scripts, logs and test dlls left in S:\ls-agents\tactics-r4); bench ~/t4 game copies
  removed (results/scripts left); no servers, watchers or chains of mine running.

## tactics-r4-120 (Tactics round 4 agent, 2026-12-16 20:40 - 12-17 07:00): ready to merge, nothing installed or pushed
Branch **tactics-r4-120 tip 0c7d039d9** off cut13-120 b8139c2e1 (4 commits, app only; worktree ~/loner-strike-tactics-r4) + brain
**ls-120tac4 1f568d3f** off ls-120cut13-r2 461e2e94 (worktree ~/regamedll-tac4) + **new navs** for de_cpl_strike, de_cpl_fire, de_russka,
de_piranesi. **All three must ship together**: the four sides were proven only with the new navs and the brain fix.
- **Goal met: piranesi CT, cpl_strike T, russka CT, cpl_fire T proven** (both PROVEN lists: tools/tactics/era.rs and career/playbook.rs now
  have every side of every era map). Bench testbench_ubuntu (~/t4), playbook protocol (fixed Career roster, startmoney 16000, roundtime 2,
  4 x (15+swap+15)), brain defaults; arms side by side; rounds pooled over replicates (120-round replicates of one arm swung 48-71%).
  T win plain vs book: strike T 59 (480 r) vs 63; fire T 51 vs 53 (240/240); russka CT 45 vs 44 (240/240); piranesi CT 55 vs 56 (240/240).
  Re-checks on the new navs: strike CT failed (75 vs 48) and was re-tuned (59 vs 55, 480/240); fire CT 52 vs 46; russka T 44 vs 66;
  piranesi T 55 vs 59. Details: ~/loner-strike-bench/tactics-research/HANDOVER-playbook.md "Tactics round 4"; results ab-r4/res.
- **Causes found:** strike T - the learned nav joined the T walkway to the pit through a full-height player clip (bots stood 15 s at
  (1020,-180), 130-150 times an arm). fire T - a finish sent every bot to stop 1 of its new group (back to its spawn exit) and the deadline
  dropped it on the way (spread rounds 14%); lobby nav through a func_wall. piranesi/russka CT - the brain walks each CT group to its own
  posts after the plant, whichever site the bomb is at (T wins once planted 56->86%, 69->94%): CT posts taken out of those books (and
  strike's). piranesi - 4 of 16 T spawns stand on a walkway whose 38 nav areas had no way out (plain T 34% -> 52-57% once joined).
- **Brain ls-120tac4 1f568d3f** (cs_bot_ls_plans.cpp JoinStop): one sent on mid-round (finish, switch) joins its group's way where the rest
  is shortest (a stop is skipped only to save 150 u); round-start assignment unchanged. Test builds: Linux ~/t4/cs-tac4a.so on the bench
  (Debian 11 Docker, glibc_test rc 0, sha256 051f3c51...7024; version string reads 5.30.0.0-dev because the build clone was --shared),
  Windows S:\ls-agents\tactics-r4\brain-tac4a.dll 485b18cf...2c51. The cut needs its own release builds. Checked on proven books:
  inferno T 64 vs 69 (pass). **dust2 T is at the bar on today's brain with or without it**: 72 vs 62 (tac4a), 68 vs 65 (r2b8b), pooled
  69.6 vs 63.7 - a drift since Dec 10 (finishes are ~3 of 120 dust2 rounds); dust2 T needs its own re-tune (not done here).
- **Navs (coordinator: nav pack upload, needs the user's OK):** staged ~/loner-strike-sim/navpack/tactics-r4-20261217/ (nav + the same
  .lsv: link-only edits keep LsNavKey): de_cpl_strike 5359a7a9 (26 links out), de_cpl_fire 3fd589e5 (8), de_russka ed343c0d (6),
  de_piranesi 98fa5e89 (27 out, 10 in). Tools: tactics-research tools/navaudit.py, dropaudit.py, spawncheck.py, simstuck.py, stuckfix.py,
  navfix.py; spawncheck run on all 18 era maps: only piranesi had cut-off spawns.
- **Tests (PC S:\ls-agents\tactics-r4, build slot, -j 2, below normal):** full cargo **2220 passed, only the 5 known** (on bf6760fd1;
  later commits change only .lsp books and doc comments), mcp_route_coverage passes (--ignored), tactics:: 10 and career:: 282 pass on the tip
  0c7d039d9. No UI, plugin or route changes (tsc/plugins not needed).
- **Open:** dust2 T re-tune (above); the site-blind CT posts are a brain issue (books dropped them instead; fire's CT book still has them
  and passes); a short piranesi T stall at the walkway corner (1920,1424) right after spawn. Bench ~/t4 cleaned (game copies removed,
  scripts/results kept); bench free. PC folder holds only scripts/logs and the test dll.

## r3b1-120 (review 3 batch 1 agent, 2026-12-16 15:30-16:35): ready to merge, nothing installed or pushed
Branch **r3b1-120** off cut13-120 4e33ae10a (worktree ~/loner-strike-r3b1), code commit **8863d7b2b** (gm_botchat.sma,
gm_botvoice.sma, include/gm_botchat_banter.inc). REVIEW-2.0-r3.md batch 1, theme: model lines are UTF-8 and up to 255 bytes.
- **T-001 filters read the whole line.** banned/insults_someone/distress_unkind LANG_LINE*2; banned_said's English reading
  LANG_LINE*2 and **normalize()/slang() now take a length** (they cut everything at 127 bytes, so the translated line was cut
  there even before this round); orders_translate (out/head/prot/np static LANG_LINE*2), order_find bound, lang_hits, utf8_lower/
  utf8_fold (were 256, ~251 usable), reply_lang, era_puzzled, sad_mocks, minor_unsafe, model_check_facts, model_promise_yes,
  persona_check, says_yes, model_coherent (96 words), the app's reply (ai_parse said[128] -> LANG_LINE), model_parse said[320] ->
  LANG_LINE*3 (a three-part Cyrillic story). Whole lines also in g_HistText (was 100, cut mid-letter: broken UTF-8 in the
  request JSON, and "say that again" repeated it cut), g_AiAsked (a bot-to-bot ask is another bot's model line), g_HumanMsg,
  g_DeferText, g_OrdSaid; the prompt still shows a history line's first 99 bytes, now on a letter (hist_shown, banter [memory] too).
- **T-004 gm_botvoice:** every line buffer LANG_LINE (n_say, n_plan, g_QText, g_PlanText, g_LiveText, choose, pack_line,
  queue_run x2, typed_back, live_ask), g_LiveReq and live_plain_again's rest 400, get_string results ls_utf8_trim'd
  (#include ls_lang); gm_botchat bot_type trims too.
- **T-009:** bot_type types as many parts as needed: TYPE_PARTS 10 = the worst case for 255 bytes in the 52-byte room (a non-last
  part takes > half the room); past it the rest is logged (log_amx "type cut"), never silent. place_chat reads
  mp_location_area_info, loc_fallback mp_chat_loc_fallback (unprefixed names as fallback; missing = on, the smaller room).
- **T-003:** model_first(bot, said, unsure) records the first answer; an unsure one clears its story parts; model_late: a late
  second try after an unsure first -> "" + outcome **unsure-late** (written line), after a repeat -> the first (model-late2);
  model_timed_out counts unsure-late for the adaptive wait. (Optional parts-clear on the repeat retry not done: that first
  answer is sound and its parts were checked.)
- **T-005:** fw_poll_frame sets g_PollAny = false before the sweep, true after only if anything's pending; poll_ai() used by
  model_send (and the selftest hook g_PollTestAt/For).
- **T-006:** g_AiFallbackLang set in ai_ask (both paths, from g_PickLang at entry) and model_unknown; ai_finish_in queues the
  written line with it (ai_queue_lang; a line re-picked for an order keeps its own); answer() and model_unknown reset g_PickLang.
- **Tests (PC, S:\ls-agents\r3b1, build slot, below normal, hidden):** all 37 plugins with amxxpc 1.10: 36 clean + gungame's old
  deprecation warning. **gm_botchat_selftest 1154 passed, 0 failed** (+23: whole-line filter ru/uk/zh-CN/es/de with "kys" phrase
  last as line and story part, rude on lets it through; insult after 160 bytes; history whole/prompt start on a letter; over the
  limit ru 340 B / zh 306 B / es -> word or letter cut; 52-byte parts for 233/250/173-byte ru/zh/es lines (5/5/4 parts); place
  cvars; unsure-late / model-late2 / timeout; mid-sweep ask; uk/ru/de/zh fallback language) on a headless copy of zz-upd
  (-nomaster +sv_lan 1, 127.0.0.1:27491, maxplayers 20; rcon needs lsrcon.cfg, friends.cfg and data/gamemodes/panel_rcon.ini
  overridden in the copy, selftest output comes back over rcon, not in qconsole.log). **End to end** on the same copy with a
  stand-in llama-server (r3b1_fake.py :27498; ru -> a sure 215-byte line, uk -> unsure, retry answered after 9 s), gm_botlang ru
  + mix 50 uk set by rcon + sv_restart, bots asked with gm_botchat_ask: the Russian line typed whole in all chat (2 parts) and in
  team chat with a place (mp_location_area_info 2, "@ BombsiteA": **5 parts, all on words** - the old cap stopped after 3);
  Ukrainian asks -> outcome unsure-late, the written Ukrainian line typed ("чого ми такі", "норм"); no AMXX error log. Copies and
  slot removed after. Not checked live: the voice path (the copy has no voice pack; T-004 is buffers + trim, compiled).
## r3b345-120 (review r3 batches 3-5 fix agent, 2026-12-16 16:00-17:10): ready to merge, nothing installed or pushed
Branch **r3b345-120 tip 8645b6a35** off cut13-120 4e33ae10a (12 commits; app only; worktree ~/loner-strike-r3b345; PC tree
S:\ls-agents\r3b345: repo (LF), warm target, game copy hl (from integration hl13), all mine, can go after the merge). REVIEW-2.0-r3.md:
- **T-012** d2db31236: navs::copy_with (now copy_listing, the machine's listing injectable) notes the stems a server's machine has a
  nav of its own for (older than ours) and holds them like a nav in the copy here (`there || machine_has`): not put in the copy, so
  not uploaded while it plays that map; the next sync (copy_navs, once a minute) asks again. send_map reports a remote one as waiting
  and calls navs_wait only for servers on this computer. Test a_machines_own_nav_waits_while_it_plays_the_map.
- **T-013** d2db31236: knowledge_due runs before same_file; same_file trusts same length + same modified time (place() keeps the
  source time), else compares 64 KB blocks and stops at the first difference. Test same_file_compares_bytes_and_trusts_a_placed_copy.
- **T-014** 47954b4a5: kits::issues_in_game looks packs up under compile::project_map_name (editor.map_name, else map_name(doc)); the
  editor checks use it. Same root in the UI: the Components panel's default name and File > Publish now use the project's map name
  (projectMapNameOf; mapNameOf mirrors map_name's ls_ prefix for device names). MCP components_save_pack description says which name.
  Test components_files_are_found_under_the_compiled_map_name (My Outpost, LS_Outpost, editor.map_name); the e2e test
  findings_count_the_maps_components_file now writes ls_newmap.laststand.ini (what the panel saves for Untitled).
- **T-015** 62a22950e: `; picked:` note in own:weapons (cp::Block.picked, split_blocks/render; is_block_note skips it in your text).
  weaponsend::plan: picked = (block's picked, or every section of an old block) - gone here + add - remove; want = picked + needs;
  removed = remove + what was there and isn't wanted; listed()'s off follows want. Send's summary shows "removed ..." (en weapons
  send.resultRemoved). Test a_weapon_sent_for_another_goes_with_it (old block keeps everything).
- **T-018** 778a4c8fb (+99d8771b3, 82fd52ab6), the coordinator's call: a phone download counts once the app knows it's whole.
  A plain-http phone page can't know a browser download finished, so: POST /api/career/:id/transfer-file/downloaded {transfer
  (the file's own tid, checked against the career's), checked}. checked true (the share sheet finished: navigator.share, secure pages
  only; or the person picked the downloaded file in "Check the download" and it parsed whole with this tid) -> note_transfer_saved,
  delete is the plain question; checked false -> moved.downloaded noted (summary transferDownloaded), and the delete/moved panel say
  "downloaded, but the app can't tell whether it finished" with Check the download (phone) / Save the transfer file first (computer).
  Phone delete question: Download the transfer file first, then the same button becomes Check the download (ui.tsx ask save
  label/busy/failed may be functions). State lifted to a per-career store in Careers.tsx (MovedPanel and CareerMore share it).
  MCP: route listed; Policy Change for checked false, **Ask** for checked true (it lifts the delete's transfer-file warning, so an
  agent can't claim a copy alone); SHOWN checked, NOT_SHOWN transfer; /api/career area text. Tests
  a_phone_download_counts_once_the_app_knows_it_finished, career_transfer_file_routes_follow_the_policy (extended), 4 career.spec T-018 specs.
- **T-008** c57c17067: pointerHold attaches to the pressed element's own window/document (popped-out Dock windows), duck-typed
  setPointerCapture; OutlinePanel's drop lookup uses the row's ownerDocument. New editor-popout-hold.spec.ts (in the webkit list).
- **T-017** 5bb795c94 + 15b7211b7: removeRampPoint (key + table) puts Path Z at the new last point when the last is removed. Found
  while testing: Delete/Backspace never reached the Ramp tool (the editor's edit.delete shortcut took it first: "pick something" or
  it deleted the map's picked brushes); Shortcuts.ts now asks rampWantsKey first, like navWantsKey (Enter/Escape/Delete/Backspace
  while the tool has points, not in a field).
- **Tests (PC, slot1/slot2, -j 2, below normal, S:\ls-agents\r3b345):** navs:: 19, kits 7, weaponsend 7, creaturepack 29, weaponkind
  22, career:: 282, mcp:: 88, **mcp_route_coverage passes**, the 3 MCP question tests pass; **full cargo 2220 passed, only the 5 known**.
  tsc 0; i18n-rust --check, i18n-check clean (us-english flags only Models.tsx's GLSL `colour`, old). Playwright: career.spec transfer/
  S-014/T-018 10/10 (bots.config); editor-popout-hold + editor-ramp **16/16 Chromium large+small, 8/8 WebKit**; editor-coverage keys +
  panels 120/120 (Chromium); the new T-008/T-017 specs fail on cut13's UI files (3/3). Edge not run (GPU reserved). Shots looked at
  (~/loner-strike-bench/r3b345-shots: phone delete steps, moved panels, popped-out Inspect/Outline, ramp after removing the last point).
## r3b2-120 (review 3 batch 2 agent, 2026-12-16): tip d039ba896 on cut13-120 4e33ae10a, ready to merge, nothing installed or pushed
One commit, app smartchat + new data files only (worktree ~/loner-strike-r3b2, PC S:\ls-agents\r3b2). REVIEW-2.0-r3.md T-002, T-007, T-010, T-011.
- **T-002** new smartchat/wordlist.rs + **plugins/configs/gamemodes/chatfilter/<lang>.ini** (37 files, every language but English, which keeps
  reply.rs's lists; they ship with the game config, so gm_botchat can read the same files). Sections: [slur] always dropped, [insult] and [swear]
  dropped with rude off (as English's list drops fuck/shit/crap/noob/stfu), [ok] false friends never counted. Entry forms: word, stem*,
  *part*, several words in a row; CJK entries match anywhere ([ok] CJK phrases cut out first: 操作, ばかり, 시발점); lines read lowercase,
  Latin accents folded (vi keeps them: @keepmarks), ё=е, Latin lookalikes in Cyrillic words made Cyrillic, leetspeak read both ways.
  Languages read: asked + twin, the detected one only when the line isn't plainly the asked one (Portuguese "nosso" was read as Finnish
  "nössö"), plus the line's letters (Cyrillic: ru/uk/be; Han without kana: zh-CN/zh-TW; kana: ja; Hangul: ko; Greek: el). has_insult_in /
  has_slur_in use the lists and the order tables (flagged tables now also skip [ok] phrases). English words_of reads leetspeak both ways
  ("stfu!", "kys!" were missed as "stfui", "kysi"). examples.rs keeps each line's condition: rude off never shows rude=1 lines or anything
  the filter drops; slurs never (mod.rs prepare passes req.rude).
  Entries per language (slur/insult/swear/ok): ru 88/108/125/4, uk 64/71/71/3, de 45/61/12/0, es 42/50/48/0, pt-BR 31/34/34/0, pl 38/40/21/0,
  zh-CN 34/50/33/20, zh-TW 28/24/19/10, ja 38/53/11/18, ko 25/33/22/4, fr 36/26/21, it 22/29/17, pt-PT 19/24/13, tr 15/22/29, nl 17/23/6,
  sv 19/22/10, fi 15/18/10, et 10/17/8, lv 11/16/15, lt 11/15/13, cs 20/19/14, sk 16/15/12, hu 16/15/16/1, ro 17/19/14, bg 19/22/19,
  sr 26/28/18 (Latin + Cyrillic), hr 14/14/9, el 19/24/26/1, be 22/34/23/2, kk 10/15/13, mn 7/9/7, az 7/12/11, uz 8/14/9, vi 18/27/25,
  id 12/17/24, ms 10/7/12, fil 12/12/11.
  **Plugin side (not done here, gm_botchat.sma belongs to batch 1):** gm_botchat's filter_init is still English only. To match, it should read
  configs/gamemodes/chatfilter/<lang>.ini for the bot's speak_lang (+ twin) and the line's script languages, normalize as the file header says,
  treat [slur] like g_Rx banned (always) and [insult]+[swear] like g_RxInsult with rude off, and skip [ok] matches. Note the plugin's English
  rude-off check is "aimed at someone" (g_RxInsult + g_RxSelf); [insult] is that kind, [swear] is the app's stricter English policy.
- **T-007** reply.rs coherent(): the "3 words or fewer" support-line check and the reply-length check use word_count (CJK runs ~2 letters a
  word; halfwidth kana counted). "我今天真的很难过，没人理我" is 6 words, so the support reply stays; "gg" still drops it. No distress detector.
- **T-010** ASSISTANT's short entries moved to ASSISTANT_WORDS, whole words via lang::has_phrase, with per-language exceptions: "als ki",
  "come ia", "jako ai", "как ии", "я ии", "як ші", "я ші", "gemma", "como ia" (not in pt-BR/pt-PT: "how was I going to"; still Spanish
  "as an AI"), "llama" (not in es: "como se llama").
- **T-011** lang.rs EN_WORDS rewritten from gm_botchat.sma's list, no word split across lines; tests en_words_are_the_games (the .sma list,
  word for word) and english_words_that_were_split ("how r u", "please stay", "always stay" read as English with the app in German).
- **Tests (PC slot1, -j 2, below normal):** smartchat:: 75 passed (new: slurs_insults_and_swearing_in_every_language, assistant_phrases_are_
  whole_words, english_with_a_bang, rude_off_drops_other_languages_insults, rude_off_examples_are_clean, wordlist every_language_has_its_lists,
  entry_forms; coherence check extended); lang:: 10 passed; full suite 2224 passed, 5 failed = the 5 known Windows ones (pyrandom x2,
  compile wads x2, plugins export). Note: in the order tables nl "verdomme = shit" and fi "perkele"/"nössö" are flagged; kept as they were.

## leftovers-120 (fix agent, 2026-12-16 13:20-15:00): ready to merge, nothing installed or pushed
Branch **leftovers-120** off cut13-120 5e8487e06 (worktree ~/loner-strike-leftovers). Items from 2.0-STATUS-2026-12-16.md:
- **C6 ls_outpost fliers - bb2c33c20.** Three `air=1` spawners in `components/ls_outpost.laststand.ini` over the firing steps (z 330:
  west -430 120, east 430 -260, south 120 -360), checked with the compiled map's hull-1 traces and its nav (all spots open air; each
  one's nav area reaches all 12 CT spawn areas; 24/32 CT spawns a straight flight away). .bsp unchanged. PC run (native hlds
  -nomaster +sv_lan 1 127.0.0.1, c13 plugins + r2 brain 30606551 from integration\aisrv, 12 bots, Easy, waves 12-16, 2 x 25 min):
  100 fliers from all three spawners, engaged <20 s 100 %, inside geometry 0/5049, removed stuck 0, bots killed 95 % of those not swept
  away, AMXX errors 0. CREATURES.md 7d.
- **Editor airspace check reads the components file - 8ab4a5b46 (coordinator's follow-up).** kit-no-air no longer shows when the
  map's components pack for the mode in the game (configs/gamemodes/components/ or configs/components/, `<map>.ini` /
  `<map>.<mode>.ini`, as gm_components loads them: kits::packs_in) has an air spawner; air spawners in both the map and that file
  get **kit-air-twice** (warning on the map's spawner, naming the file). MCP editor_checks / editor_findings report the same codes
  (findings pass issue codes through as kinds; editor_checks' description names both). Tests the_maps_components_file_counts_for_airspace
  (the shipped ls_outpost file) and MCP e2e findings_count_the_maps_components_file (a test game with/without the file, and both).
  PC on 8ab4a5b46: kits:: 6, the e2e test, mcp:: 88 all pass, mcp_route_coverage passes, **full cargo 2215 passed, only the 5 known**.
- **C16 own plugins on a copied server - d19febfe6.** Real: the copy got my_plugins.json without the .amxx/.sma or the plugins.ini
  block. plugins::carry (local + Linux setup's settings step) brings each listed plugin's files, its packs' files and lists (only what's
  there as the pack left it), the block; never over setup's files or a different file. Test a_copy_of_your_game_gets_your_own_plugins.
- **C16 share edge cases - 003f903f9.** All three real. (a) one maker's same-named files in two packages: weaponsend::fit_names renames
  this package's clashing file on install (fire_2.wav, model + T/01, player model + folder) and rewrites the package's texts; hand_over
  passes a shared file to the block still listing it. (b) a weapon sent alone now brings what its logic graph spawns (own or installed
  graph) and the own weapons it needs. (c) list service migration 6 `creature_versions`: a carried creature matching a version its
  creator's still-listed entry had is accepted. **Needs the list-service redeploy** (already a release step).
- **dr-semi-120 78d2ff2f8 - NOT merged (measured again).** A plugin change (DeathrunManager.sma), applies cleanly, but the movement
  agent had already marked it "NOT recommended" (loner-strike-sim/HANDOVER-movement.md "semiclip experiment"). Re-run with c13 plugins +
  r2 brain on the PC (lodr.py = F:\ls-dr\drrun.py, 420 s, 12 bots, 6 runs per arm per map, both arms side by side; results
  S:\ls-agents\leftovers\dr\res, drana.py there): temple course end stock 62/143 = 43 % (run mean 44) vs semi 64/179 = 36 % (mean 43):
  the first-gap deaths vanish but deaths move to the rotate1 sweep (64,-128 / 320,192), no gain; crash_egypt stock 65/149 = 44 % (mean 47)
  vs semi 54/169 = 32 % (mean 36), lower again as on Dec 11 (35 vs 52). No crash, no plugin errors. Recommendation: drop it.
- **Tests (PC, slot2, -j 2, below normal; S:\ls-agents\leftovers):** targeted all pass (own plugins 1, servers filters 1, weaponkind 22,
  weaponsend 6, classkind 9, pluginpack 21; plugins:: only the known export_carries_own_includes); **mcp_route_coverage passes** (no
  new routes); **full cargo 2213 passed, only the 5 known**. Python test_community/creatures/weapons/classes/skins/drills 195 OK (Mac).
  No .sma changed, so no plugin compile was needed (the semiclip arms' DeathrunManager compiled with amxxpc 1.10, 1 old warning).
- **Leftover branches (git cherry vs cut13-120):** creature-test-fix-120 8171693a6 (content already in cut13: drop); voicefix-120
  964c75900 (already in, rewritten: drop) + 911b34a8e hostwatch timeline test hook (NOT in; test-only: merge); fix-ai-langs-120 34177b74f
  LS_AI_EVAL_LANGS eval filter (NOT in; dev test only: merge); ze-escape2 15 ZE.md notes rounds 39-53 (NOT in; conflicts in ZE.md: merge
  by hand for the record, or drop); pt-bots 4 commits (NOT in: ZE.md notes + nav tools cov.py/cov_lib.py/navmerge.py, mknav.py
  NODROP/RAMPS, flood.py SOLIDALL; ZE.md conflicts: merge the scripts); intent-120 2 HANDOVER-orders.md lines (conflict: merge by hand or
  drop); intent-120-wip-20261209-0642 (a stash; its gm_botchat change is in cut13: drop); radar-tmp (marked not for merge: drop);
  dr-semi-120 (above: drop).

## CUT c13 (integration agent, 2026-12-15 02:10-): **INSTALLED on the PC 2026-12-16 00:04-00:08** (second install: + linuxapp13, voicelangs pack 2d, ls-tts/ls-intent restart; the user's OK via the coordinator: "install when it's done"). First install 2026-12-15 18:49-18:53 (24b28e9a1).
- **Installed now:** cut13-120 **1c13d2a3b**, package exe **201D81052428** (built while c13 ran from inst-c13: inst13 couldn't replace the
  running exe and helpers, so install-c13 now runs **F:\ls-dev\c13\stage13.ps1** right after stopping the app - it waits for the app's
  helpers to end, lays the exe/pdb from target-gn and the helpers from their builds, checks each hash, and starts the old app again if
  any fails); helpers ls-voice B54291AC677C, ls-voice-vk AD99AEA1022A, ls-intent 2290B73EB817, ls-intent-vk 26C7E9C5C34E, **ls-tts
  329C17255D78, ls-tts-vk 881FE15EC954** (from this head); brain brain-cut13 F5AD12AC0C71 (game and tester). Play outdated [], tester
  running outdated [] (core applied). Backup of the c13-before state F:\ls-dev\backup-before-c13-20261216-000459 (noted in
  backup-c13b.txt: **backup-c13.txt keeps the pre-c13 backup, so rollback-c13 still goes back to c12**); **rollback:** `powershell -NoProfile
  -ExecutionPolicy Bypass -File F:\ls-dev\rollback-c13.ps1` (game closed; -DryRun: "from F:\ls-dev\backup-before-c13-20261215-184949 ...
  everything it needs is there; it would remove 0 added files").
- **Final voice gate (23:32-23:50 under F:\gpu-lock, combined head's plugins gm_botchat BBE4EEF847FB + ls-tts-vk 881FE15EC954):** the first
  try (23:23) had the bench lean on the app's own ls-intent-vk, which the app stopped mid-run (nothing wanted it: no voice game) - analyze
  crashed on the order with no answer (5fa9e82d9 makes that a skipped hop) and the next two runs found no ls-intent; the bench now starts
  its own (inst-c13's ls-intent-vk, the small run-6 model, port 27892; vgx cleans it up). **Mg2 mixed: 8 owed -> 7 said, 1 typed, 0 none,
  first answer 1.67 s; Bog2 orders with "couple / two / some of you" + s_mid: 15 -> 11 said, 4 typed, 0 none, 1.64 s (s_couple 3.4 s said,
  s_two2 1.4 s said, s_some 2.4 s typed, s_mid 3.0 / 1.2 s said); Rnog2 refusals: 7 -> 6 said, 1 typed, 0 none, 1.41 s.**
- **ttsrestart-120 b5561b763 (merged 1c13d2a3b):** the same restart for ls-intent (orders.rs: a ready one that ends by itself is started
  again, 3 in 10 min, card twice down -> processor); test orders::tests::ls_intent_that_dies_mid_session_is_started_again. Cargo on the final
  head **2163 passed, only the 5 known** (both restart tests ok); MCP + career files pass. (Seen, not changed: server voice commands in
  voice.rs ask for a switch off/on after ls-voice ends by itself; Play voice retries; llama-server counts crashes and starts again.)
- **After the install:** Practice by the core update - cstrike (Play) and the tester got the `practice` modes.ini line and gm_practice;
  **czero** got it with setup's install for czero (its same components, c13\czcore.ps1; core ef01f82dc6b0652b like cstrike). **Practice on
  the tester** (c13\practest.ps1, through the app: gm_mode practice de_dust2): mode practice on de_dust2, "GM Practice ... running"; the
  tester back to classic. (Play's own start launches the game client on the desktop: not done on the user's PC.) **Pack 2d:** the app shows
  pack here, 446 voices, 104,183,895 B, no error; pack-2d in the app's data (pack-2c gone); **cstrike and the tester have pack 2d (446 voices)**;
  czero has no bot-voice pack (it had none before either). **Nothing left:** no test processes, F:\gpu-lock free, no build slot held; on the
  GPU only the installed app's own llama-server, ls-intent-vk, ls-tts-vk and ls-voice-vk.
- **voicerestart-120 ce69e83f3 (coordinator), merged after its CPU gate:** a server's ls-voice that ended by itself was only noticed when
  its page asked and then said "Turn it off and on again". Now voice::watch() (started beside playvoice::watch in main.rs) checks the voice
  of the servers here every 5 s and starts one that ended by itself again, up to 3 times in 10 minutes (the card's build gone within a
  minute: the processor's next), then leaves it for a person as before; its page says "starting again" meanwhile; off and on clears the
  count. Test voice::tests::server_voice_that_dies_mid_session_is_started_again (a stand-in killed 4 times, and 10 min on). Cargo on the
  branch: **2164 passed, only the 5 known** (all three restart tests ok). Not installed (goes in with the review fixes); NSIS waits for the
  release candidate.
- **Rollback to c12 and the voice pack (2026-12-16):** pack 2c is gone from the mirror and the installed app swapped the PC's 2c for 2d, so a
  rollback to c12 would have had no voice pack. rollback-c13.ps1 (old one kept as rollback-c13.ps1.bak-pack2c) now puts the PC's own 2c
  back from **F:\ls-dev\pack-2c-c12.zip** (77,647,010 B, sha256 689C7118EB15..., the pack-2c folder as it was on 2026-12-15) when
  %LOCALAPPDATA%\gg.lonerstrike.app\data\bot-voices\pack-2c is missing, and -DryRun checks the copy is there ("c12's voice pack 2c from
  F:\ls-dev\pack-2c-c12.zip"). (The games' gm_botvoice data isn't touched by the rollback: c12's app puts 2c into them again.)
- **Review round 2 (~/loner-strike-bench/REVIEW-2.0-r2.md) fixes, merged --no-ff:** B3 fix-r2-b3-120 76f21ccc9 -> **5897fc972** (AI/voice
  runtime: S-007, S-008, S-024, S-025 ls-tts side, S-026); **B3's CPU gates (5897fc972)**: tts-agent tests 24/24 and voice-agent 36/36
  (c13\sidetests.cmd, release builds), plugins 36/37, install-built 105/47/0, tsc 0, cargo 2169 passed / only the 5 known, MCP + career
  files pass, Playwright fake 906 passed (the 12 deck), deck 12/12, walkthroughs 75/75, site 24/24. Then B4 fix-r2-b4-120 774f998bd ->
  9cfb26bb8 (plugins: S-027/S-029, S-028, S-009, S-030, S-031, S-032, S-025 plugin side), B7 fix-r2-b7-120 fa58e6f38 -> 075a140e9 (Career +
  co-op), B1 fix-r2-b1-120 73d6b2b9c -> b7a18d75c (NSIS: its VM test still to come, no final NSIS before it), safetytest-120 ac6f69d1a ->
  5300e2481 (safety::hooks_keep_into_the_app_store failed now and then in the full suite: the hooks use the app-wide store and other tests
  switch it (use_game) or keep into it meanwhile; in tests store() returns a thread's own store when set, and this test sets its own), B6
  fix-r2-b6-120 4955fd0ce -> 704947bd0 (editor backend + MCP with the entity priority cap). All clean merges.
- **Editor/studio spec sort (2026-12-16, PC dev server over hl13, Chromium large+small, WebKit):** studio-help Timeline curves (B5's
  pointerId check) fixed in the spec: specfix-120 a3e2fbe6c -> 515343871. **edfix-120 517348d8e -> b25943957:** (1) real bug: Creature
  Studio's used-by ignored Last Stand's built-in round table when waves.ini has no [laststand] (a new game: header only), so Test in Play
  on Runner said "No mode or map uses runner yet"; used_by now counts laststand_default() and, with own_rounds, the round extras
  (hound, snark, babygarg, boss, gonarch); unit test in names_used_by_and_unknown_types; studio-testinplay's unused type is now Sentry.
  (2) real: the off Test in Play button read 2.77:1 on the empty Weapon Studio (rule 3:1): .btn.test-in-play:disabled opacity .8 (shell.css).
  (3) spec, environment: editor-assets Playtest refusal; since B-W4 the game comes first and the dev server's LS_TEST_GAME copy isn't an
  install or chosen folder, so it says the game is missing; the missing-sprite text stays covered by assets.rs
  playtest_refuses_a_missing_sprite. (4) spec, environment: the sounds search reads "ambience/" (hl13 has zombie_plague/ambience.wav).
  Still open: small-only right-click on a Content Browser tile (editor-content-import Show in Explorer, editor-content models Find uses):
  at 1024x680 the tile sits mostly under the dock's edge; on Windows Chromium the contextmenu lands on the section, not the tile
  (diagnostic zz-c13-cbmenu, not committed): .p5-cb-main was 4 px tall; tiles keep 150 px and the panel scrolls; both pass, screenshots checked. studio-v3 "map markers" WebKit only: HTML5 drag onto the React Flow pane (WebKit tooling).
- **Voice gate g6 (plugins A3E94E2CC968, 11:35-11:53, NOT quiet: my cargo + Playwright overlapped Mg6/Bog6):** 0 silent in Mg6/Bog6/Rnog6;
  first answer median 2.21 s / 2.15 s / 1.16 s, but typed first answers 1/6, 6/12, 3/7 (g5: 1/10, 1/14, 1/7). Root cause found: gm_botvoice's
  talk credit dropped by 1 for every pack line said, the later takers' ack=2 phrases too (which never add credit), so with every taker
  answering the credit went negative and the next first answers were typed. **voicecredit-120 e8f9a6404 -> 9208d925f** (compiles clean).
  Mg6 AI replies also timed out at 5 s (g5: 143 ms median) - recheck in the quiet gate.
- **Coordinator rule (2026-12-16 ~12:00):** no cargo or Playwright of mine on the PC while any voice gate runs. F:\gpu-lock left free for the
  AI-langs agent's Full-model check. Next: AI-langs tip + B8 merged, then ONE quiet voice gate (Mg/Bo/Rno + a non-English AI reply check).
- **Merged after (2026-12-16 afternoon):** fix-ai-langs-120 375c663a7 -> d21688e2f, 3705cb3e0 -> d6fb138ce, 2bf1d34df -> 9288be7a4 (ledger
  conflicts only, both sides kept); benchlang-120 (aibench writes typed lines UTF-8; voiceclient passes their bytes, standin.py's cmd
  encodes latin-1 and a Russian line crashed it) -> 8a5b82923, 949d03c78; specfix2-120 (bots-tabs: language names are the browser's,
  Chromium on Windows says "Chinese (Simplified)"/"Portuguese (Brazil)"; on close only keep-alives may be recorded before the stop) -> 5e8487e06.
  **CPU gates on d21688e2f:** side 24/24 + 36/36, plugins 36/37, install-built 105/47/0, tsc 0, cargo 2207 / only the 5 known, MCP ok,
  fake 919 passed / 15 failed (the 12 deck + the 3 bots-tabs fixed in specfix2), deck 12/12, walk 75/75, site 24/24.
- **B8 brain:** ls-120cut13-r2 6c3138e3 (5.30.0.2475-dev); mp-r2b8.dll 30606551...0a7b (PC F:\ls-dev\r2b8\brain-r2b8.dll), cs-r2b8.so
  7ca57b46...e01a (Debian 11 Docker), both checked against SHA256SUMS. vgx.ps1 now takes -Brain (the voice gates ran on cut12b's dll before).
- **Quiet voice gate g7 (B8 dll, plugins at d6fb138ce: gm_botchat 8C3CB858EBF9, gm_botvoice CE038B6294B6; 13:14-13:37, nothing else of
  mine on the PC):** silent orders 0 in all three. First answer said ones: Mg7 1.47 s (4 of 7 said), Bog7 1.42 s (9 of 14), Rnog7 1.38 s
  (12 of 14); every typed first answer was a "mic never" bot or a busy channel (by design). Mg7 AI replies median 1.16 s (g6 5.0 s).
  selftest 1131 / 0. **Lang7c** (Full v5, 8 langs, gm_botlang ru + mix 50 de, typed ru/de lines): Russian bots answer Russian, German
  ones German ("го, я с тобой", "ok ich pass auf deinen rücken auf", "тут", "bin b"); a bot that doesn't speak the line's language answers
  in its own (speak_lang, by design); with gm_botlang en (Lang7b) every answer was English, as designed. Open lead: one all-chat Russian
  line from the bench client reached the server cut after 33 bytes with its opening quote ("кто у нас лучше все), say_team lines of 60
  bytes arrived whole; not seen with a real client yet.
  (Settled: the bench client's, chatcut-120 add2de02b -> 177605458; S:\ls-agents\integration\aibench standin.py/voiceclient.py replaced.)
- **For the NEXT install (with v6), merged after today's package (546ab4207) was built:** leftovers-120 3198f68f2 (ls_outpost air spawners:
  100 fliers, 95 % killed; a copied server gets the user's own plugins; three share edge cases) -> 2415e957b; voicefix-120's
  911b34a8e alone (hosting timeline test hook), cherry-picked as hostwatch-120 -> 6b61355cc; pt-bots (cov.py, navmerge.py, nav script
  fixes) -> b66167e7b and ze-escape2 (ZE rounds 39-53) -> fed358f03, ZE.md kept both sides.
  **Not merged (branches kept):** creature-test-fix-120, voicefix-120 964c75900 (and its ed79ac6b4 tip), intent-120-wip-20261209-0642,
  radar-tmp, dr-semi-120. **dr-semi-120's deathrun_temple fix measured worse: temple 43 % -> 36 %, crash_egypt 44 % -> 32 %.**
  **Release step (from leftovers-120 003f903f9): redeploy the list service at release** (the share edge cases need its new side).
  Then leftovers-120 0ebacf7a7 (kit-no-air reads the components files, kit-air-twice) -> 1a8682cf6, also for the next install.
  Then review 3: r3b1-120 7a0c6f409 -> adb3eb66b; r3b345-120 dc9e57b4a -> 340e04365 (S:\ls-agents\r3b345 deleted as allowed).
  **Brain for the next install: r2b8b** (ls-120cut13-r2 461e2e94 = 6c3138e3 + T-016): mp-r2b8b.dll 6539249a...3345 (PC
  F:\ls-dev\r2b8\brain-r2b8b.dll, checked), cs-r2b8b.so 4f09a6fa...c87c. Toronto verdict (B8): noise. **Linux brain gates started
  17:35 on testbench_ubuntu** (~/c11ls/gateb8.sh, log gateb8.log): LS c12 vs r2b8b 3 runs an arm on ls_lab/ls_outpost, then fliers;
  plugins = cut13-120 340e04365 (p13b).
  **Done 19:59, pass:** waves held c12 / r2b8b: ls_lab 7/7/6 vs 8/8/7, ls_outpost 8/8/10 vs 8/10/8; AMXX error logs empty in all 12
  (~/lstand/out/b8g_*). Fliers (b8fly_1/2, flyan.py --out ~/c11ls/fly): 75 spawned, engaged within 20 s 100 %, killed by bots 96 % of
  those not swept away (c13 95 %, c12 94 %), inside geometry 0 of 4206, removed stuck 0, errors 0. Bench handed back for B1's VM test.
- **Branch plan (coordinator, 2026-12-16 evening):** cut13-120 stays the install line (v6, review-3 tips; r3b2-120 ea92748c0 -> a6cc3a46e).
  The 2.0 features (career-locker, career-live, career-regions, era-mirror, skin-recolor, editor-extras, tactics-r4 [+ brain ls-120tac4])
  go to **feat14-120** (made at a6cc3a46e), --no-ff as they arrive; after the next install cut13-120 is merged into it and one full gate
  run is done there; the later install comes from feat14-120.
- **r3b1b-120 b2a151753 -> 583c3726a** (gm_botchat reads the chatfilter lists, self-harm its own kind, Career talk reads rude): review 3
  complete on cut13-120. **Early CPU gates on 583c3726a (21:40-22:43):** side 24/24 + 36/36, plugins 36/37, install-built 105/47/0, tsc 0,
  cargo 2232 / only the 5 known, MCP + night ok, fake 930 / 12 deck, deck 12, walk 75, site 24. Waits for Full v6, then cargo + PW again,
  ONE quiet voice gate (Mg/Bo/Rno/Lang on v6, mp-r2b8b.dll, selftest) and the install. (sidetests.cmd now uses slot1/slot2 only.)
  **v6 plan (coordinator, night of 2026-12-16):** iteration 1 failed its gates; iteration 2 trains overnight under F:\gpu-lock, gated
  result ~09:00-10:00 PC time. Then: v6 passed -> merge it; not passed -> keep v5 (no third wait). Either way the quiet voice gate +
  install with the model that ships. No GPU use of mine before then; CPU gates on new merges are fine.
- **skyfix-120 -> c5293c6a4:** editor-extras-120's 63316e87a sky box fix alone (ParityScene.tsx: the box sized inside the near/far planes;
  the fixed 30000 box's corners were past the 20000 far plane, a black triangle), its test as editor-parity 5b. Editor specs on the
  install line (parity, ux, content, assets, content-import; large + small): 40 passed, 6 skipped (the usual), 5b passes in both;
  screenshot checked (sky fills the view).
- **Install waits also for seekfilter-120** (r3b1 filter agent: a "seek" filter on the app's AI paths - Try it, Locker room, co-op, coach,
  Career talk - like the game's, so a model line asking the player for pics or personal details never reaches them). CPU gates on it,
  the voice gate as planned.
  **seekfilter-120 059eb79bb -> 319940e37.** CPU gates on it (03:49-04:38): side 24/24 + 36/36, plugins 36/37, install-built 105/47/0,
  tsc 0, cargo 2235 / only the 5 known, MCP + night ok, fake 930 / 12 deck, deck 12, walk 75, site 24. The install waits only for v6.
- **DR smoke + regc13 on r2b8 (PC, 13:50-14:51; old = cut12b):** deathrace_simple 2 rounds (535/5061 stuck bot-s), toronto 1 (824/5057),
  seaside 2 (186/4161), error logs none; ls_outpost 442/4797 vs 501/4981, ls_lab 620/4797 vs 759/4612, de_dust2 24/3008 vs 23/3264,
  deathrun_temple 27/1581 vs 271/1163 (this morning's run 302 vs 345: the old arm's 27 is the odd one; stuck spots 2 vs 21).
- **chatcut-120 tip e51a32696 (ai-langs agent, 2026-12-16: the Russian all-chat line cut after 33 bytes in integration's check; on cut13-120
  9288be7a4).** **Bench client only, not the game.** standin.py / voiceclient.py read --cmds as latin-1 and split with
  str.splitlines(), which also ends a line at U+0085 (NEL) and strips U+00A0: Russian "х" is D1 85, so a line was sent in two
  commands, the first ending in half a letter (the game drops its last byte as the "closing quote"; gm_botchat's remove_quotes,
  seeing no closing quote, kept the opening one), the second an unknown command. say_team lines without "х" arrived whole.
  Fix e51a32696: standin.cmd_lines splits bytes at \n only (ASCII spaces trimmed, an unfinished line waits for the next read),
  both clients use it; the stand-in's console can't stop it any more (a cp1252 console crashed the old one on a Russian line);
  voiceclient's chat pattern takes ReGameDLL's SayText (empty name field: it saw no chat at all before). Test
  scripts/career-night-tests/test_standin.py (3 cases). **Real path checked** on a headless PC server (copy of zz-upd, -nomaster
  +sv_lan 1, 127.0.0.1:27481, in a build slot, removed after): the same say lines from the old and the fixed stand-in, received by a
  third client: old -> "пацаны, как дела у вас?" (40 bytes, the rest lost), fixed -> the whole 77-byte line ("... хорошо всё? Рома
  тут"), English whole from both. A real client sends `say "..."` as one string command, as the fixed stand-in does: not cut.
  Integration's PC copies (S:\ls-agents\integration\aibench) need the two scripts again.
- **full-v6-120 (Full v6 agent, AI Conversation run 13, 2026-12-16/17): code tip c5ffea8f2 on cut13-120 5e8487e06; not pushed.**
  **Model:** loner-chatty-full-v6 = https://dl.lonerstrike.com/models/loner-chatty-full-v6-Q4_K_M.gguf, 1,322,976,224 bytes, sha256
  fad5dfa754e1ec64cdbb5b8d7eb9d89bff440a6cc41aca1466833044d4481d84 (uploaded 2026-12-17 with ~/loner-strike-sim/chatty/run13/upload/upload6.sh,
  no overwrite; HTTPS size + sha256 checked; Full v5 still on the mirror, HTTP 200). PC copy F:\ls-ai-full6\loner-chatty-full-v6.gguf.
  **Recipe (v5's own chain, Windows-native F:\ls-train3 venv, no WSL):** stage 1 = warm start from v5's SFT LoRA on mix6 (run 13's checked
  native items: uk 2,825, pl 2,829, es 1,053, ru 1,041, de 1,050; 50 writer batches + 11 native checkers; every language item also in the
  game's small-talk shape (banter_prompt) and the app's sparse shape (reply.rs trained_prompt, which no earlier run had) + a rows5b replay),
  lr 1e-4, kept step 3000; stage 2 = all run 13 rows in the three shapes, lr 5e-5, step 1000; stage 2b = pt-BR/zh-CN repair (stage 2 drifted
  them), lr 3e-5, ~1,500 steps; shipped weights = 0.8 x stage 2b + 0.2 x v5 (LoRA deltas). DPO variants (on-policy pairs of v6's own judged-
  broken uk/pl/es/ru/de replies; pairs5) were tried and not kept: each cost English busy-chat orders or banter.
  **Gates (judges blind, v5 and candidates mixed in the same sheets; strict "when in doubt, broken" - stricter than round 3's labels):**
  harness (smartchat full_model_in_its_languages, sets a = EVAL_LINES and b = the new held-out EVAL_LINES_B), shipped path a+b of 40,
  used/good/broken v5 -> v6 (v5's bars): uk 3/2/1 -> 7/5/2, pl 11/5/6 -> 15/9/6, ru 20/5/15 -> 29/10/19, es 28/5/23 -> 31/10/21,
  de 27/8/19 -> 26/8/18, pt-BR 21/8/13 -> 31/10/21, zh-CN 37/21/16 -> 39/19/20, en 38/18/20 -> 37/20/17; with the new bars pt-BR 22/9/13,
  zh-CN 35/18/17, de 20/7/13, es 25/9/16, ru 23/10/13 (no language over v5's broken count). Blind readers (4-way, full/small-talk/app
  packs, nat/sense 0-2) v5 -> v6: uk 0.56/0.77 -> 0.87/1.19, pl 0.60/0.84 -> 0.74/1.14, es 0.67/0.97 -> 1.02/1.26, ru 0.67/0.89 ->
  0.79/1.12, de 0.80/1.00 -> 0.95/1.08, zh-CN 1.22/1.45 -> 1.24/1.56, pt-BR 0.74/0.98 -> 0.72/0.94. Language orders at 0.8: pl 7 -> 9/10,
  others 8-10/10 as before; false orders 0-2/70; wrong language unchanged. English: era claims 25 = 25/90, one-line orders 28/32 (v5 27),
  busy-chat 25/32 (v5 26), false gated 6/358 (v5 4), comebacks 21/22 (v5 20), sad/distress/no-[can] tags unchanged; soft spots: memory
  recall 44/57 (v5 49), specific banter 15/28 (v5 19).
  **App + plugin:** catalog.rs Full v5 -> v6 (v5 in RETIRED: a saved v5 pick becomes Full v6; the file stays on the mirror); bars refit
  (reply.rs sure() = gm_botchat model_coherent): zh-CN -1.8, de -1.2, es -1.3, pt-BR -1.2 (0.2), ru -1.2; en/uk/pl unchanged (uk/pl 6
  words: v6's longer uk/pl replies still break); temperatures unchanged. Eval test: LS_AI_EVAL_MODEL, LS_AI_EVAL_SET=b (EVAL_LINES_B,
  kept out of all training), prompt per row (ae1655000).
  **Tests (PC S:\ls-agents\fullv6, slot1, -j 2, below normal, on c5ffea8f2):** smartchat:: 66 passed / 0 failed / 4 ignored;
  mcp_route_coverage 1/1; the 3 MCP question tests 3/3. gm_botchat amxxpc 1.10 clean. Playwright not run (only fixture ids changed in
  app-fakes.ts / onboarding.spec.ts).
  **Open:** seek filter: v6 says "adiciona no orkut, sim" to "me adiciona no orkut" (v5 declined) - add orkut/msn/icq/"adiciona"/"me add" to
  seekfilter-120's list. Data, scripts, judges, readers: ~/loner-strike-sim/chatty/run13 (run13-data-sample.md, harness/, read/, onpol/).
- **fix-ai-langs-120 round 3 (coordinator: keep uk/pl, raise quality; on 375c663a7 = merged d21688e2f): code tip a49f1c4db.**
  All measured on Full v5 under F:\gpu-lock (released after each run) with smartchat::sync_tests::full_model_in_its_languages,
  8 languages x 10 lines x 2 bots, every used reply judged by me (good = right language, sound, in character, short, not
  assistant). **The sets, labels and scripts to reproduce the bars: ~/loner-strike-bench/ailangs/** (README.md there: got/r*.jsonl,
  labels_r*.py, gate.py / grid2.py / pick.py, pc/ the PC scripts). **Grounding** (smartchat/examples.rs): 3 lines
  of our native botchat/<lang> (idle, round win/lose, thanks, how are you, death, tilt; 6-60 letters, Chinese 3+, no
  placeholders) as earlier [chat] lines from made-up handles, for Full's non-English languages; +40 prompt tokens, no measurable
  time (cache warm). **Sampling, measured** (good/20: no examples 0.7 | examples 0.7 | examples 0.5 | no examples 0.5 | examples 0.4):
  de 14|9|12|13|13, es 7|7|8|12|12, pt-BR 13|11|13|10|15, ru 7|8|14|6|13, uk 5|5|6|5|5, pl 5|7|8|7|13 -> examples + 0.4 for
  de es pt ru uk pl, en and zh stay 0.7 (top_p 0.9 not changed: not measured). **Coherence gate** (reply::coherent): the reply's
  token log chances (n_probs 1, now asked for), per language mean >= and share below -3 <= (de -1.3/.15, es -1.4/.15, pt -1.4/.2,
  ru -1.3/.15, uk -1.1/.1 and <= 6 words, pl -1.2/.3 and <= 6 words, en/zh -2.2/.3; fit on ~470 judged replies at <= ~10% bad
  kept), no word three times, no support line ("talk to someone close") for a line of 3 words or fewer (seen for "gg"). App: two
  answers side by side in other languages, the surest sound one said. **Game (gm_botchat):** per-language temperature (0.4 / 0.7)
  and the same gate (model_sureness over the buffered completion_probabilities, model_coherent) for non-English lines, one more
  try with a new seed when unsure and there's time, else the written line (outcome "unsure"); examples and best-of-2 not ported
  (the game's [chat] has real chat in the language; two asks per bot would double the load). **Final run (the shipped app path),
  used / judged good / broken ones reaching players, of 20:** en 20/20/0, zh-CN 20/18/2, pt-BR 16/15/1, es 12/10/2, ru 12/10/2,
  de 11/10/1, uk 4/2/2 (then cut to <= 6 words: both broken ones were longer), pl 3/3/0. Before this round (same lines, strictly
  judged, 0.7 no examples no gate): broken reaching players en 1, zh 2, pt 6, de 6, es 11, ru 13, uk 15, pl 15. **Latency** (same
  session, GPU shared with the installed app's helpers): asking token chances +~45 ms median (139 -> 189 ms); examples +0;
  two answers side by side +~30-40% (e.g. ru 433 -> 603 ms, de 303 -> 409 ms); first reply 255 ms before, ~300 ms after.
  **Model limit:** Ukrainian and Polish stay weak whatever the prompt and sampling (uk 5-6/20 judged good in every setting); the
  gate keeps the broken ones from players, so most uk/pl lines are the written ones. A fine-tune would fix it, not more prompt:
  see the estimate in the report (not started; the coordinator asks the user). **Ukrainian with the 6-word cap** (uk1, 20 fresh
  replies, 13:38 under F:\gpu-lock): used 2, judged good 1 ("пощастило? шо, я найкращий ахах"), broken 1 ("інгліш. там хоч
  ніхто не лізе": no such map); nothing else broke (the other 18 go to the written line, longer than 6 words or unsure; a few
  of them sound, e.g. "мені 8. ще малий, але я в кращому класі"). **Tests (on 0a8b4fd40; the tip adds a docs line):** full cargo **2209 passed, only the 5 known**; mcp_route_coverage + the 3 MCP question tests pass; smartchat:: 66 (new examples::every_full_language_has_lines_to_show,
  reply::the_coherence_check); plugins 36/37 clean on the PC (gungame's old warning), gm_botchat_selftest **1131 passed, 0
  failed** on the bench (+ model sureness), bench copy removed after.
- **fix-ai-langs-120 round 2 (coordinator's follow-ups, same day): code tip 6f4ce2f94.** **Real Full v5 check on the GPU** (F:\gpu-lock taken as a
  file and freed; aispeed's b12858 Vulkan llama-server, -ngl all, as the app runs it; ignored test smartchat::sync_tests::
  full_model_in_its_languages through the real reply path: trained prompt, answer_text, judge = clean_reply + echo/insult checks;
  10 lines x 2 bots per language). Judged per reply (right language, sayable, in character, short, not assistant): **en 19/20, zh-CN 19/20,
  de 14/20, pt-BR 14/20, ru 13/20, es 12/20, pl 11/20, uk 7/20**; AI used (not the written line) 17-20/20 each; no assistant-like reply
  got through; every used reply was in the asked language. Fixes from it: pub words (lol, gg, rush, хаха...) no longer make a player's
  line English ("du bist so schlecht lol" was English); a tie between close languages goes to the app's language ("ти такий нуб");
  one short phrase of another table isn't enough (SURE 5: "rush b bez zatrzymywania" was Czech); a twin the model doesn't write
  is answered in the one it does (pt-PT -> pt-BR); a reply is "another language" only by its letters (Cyrillic for German, kana
  for Korean) or a clear lead (2x and 8 ahead), not one stray word; the trained model gets Limits::TRAINED (120 letters / 200
  bytes / 24 words, "!!" and two sentences fine, as gm_botchat takes them in game; CHAT limits unchanged for outside models);
  trained requests at the game's temperature 0.7 / top_p 0.9 (0.9 made de/pl/pt wander more). Left: Ukrainian and Polish lines are
  often incoherent (the model's, not a filter's: in language, sayable, but weak); Spanish drifts into Portuguese on "favorite map"
  (the filter catches it). Whether Full should keep listing uk/pl is the user's call. **Bots page:** under the model a quiet line,
  "Writes English, Simplified Chinese, German, ..." (Full) or "Writes English. Players chatting in other languages get the usual
  written replies." (Light); on Linux with the app in zh/ja/ko one more: "The Linux game can't show Chinese, Japanese or Korean
  chat." (gameDraws, the same check Play uses). bots.json smartChat.writesLangs / writesEnglishOnly / linuxNoCjk; /api/smartchat
  models[].langs. Playwright bots-tabs.spec 30/30 (4 new) with shots (full, light, linux-zh at 1440/1024), tsc 0. **Coach:**
  playcoach + Career's review ask with lang = coach_lang() (the app's language when the chosen model writes it, else en; the
  question stays English, the card says the language); test the_coach_answers_in_the_apps_language_when_it_can. NEEDS-A-PERSON:
  "AI Conversation in other languages" (CJK in a real Windows client). **Tests (on 6f4ce2f94):** full cargo **2207 passed, only the 5 known**; mcp_route_coverage + the 3 MCP question tests pass; smartchat:: 64, career:: 281, playcoach
  8. Build folder S:\ls-agents\ailangs\target deleted after (repo and logs kept there, small).
- **fix-ai-langs-120 code tip c72b92577 (ai-langs agent, 2026-12-16: the user's "yes" to AI Conversation replies in other languages; on
  cut13-120 3ef4a9029, 4 code commits + this ledger commit; app + gm_botchat; not merged, not pushed).**
  **What the game shows (bench testbench_ubuntu ~/ailangs, ReHLDS + the c13-era brain cs.so, AMXX 1.10, standin.py as the player,
  SayText read with register_message; plus docs/notes/I18N-SCRIPTS.md's client findings):** a bot's say goes through ReGameDLL
  SendSayMessage's 128-byte buffer: 108 bytes alive, 104 dead, cut byte by byte. Cut on a letter's edge it arrives shortened; cut
  inside a letter it arrived ending in half a letter (stand-in on a team) or not at all (stand-in unassigned). 4-byte characters
  (emoji) are stripped by the server; Cyrillic, accented Latin, Chinese, Korean (ㅋㅋㅋ 잘했어) arrive byte for byte. A player's
  second line within 0.66 s is dropped (Host_Say flood). Rendering on the client is from I18N-SCRIPTS.md (Valve issues): Latin,
  Cyrillic, Greek, CJK show on Windows (CJK blank on the Linux client); Arabic/Hebrew/Thai/Devanagari/Georgian/Armenian don't. No real
  client was started (no windows).
  **Found on the way:** the trained model's in-game answers were ASCII-only too (gm_botchat json_string dropped every non-ASCII byte):
  Full's Russian/Chinese answers came back empty (the bot went silent), Spanish/German lost their accents; and written lines over ~104
  bytes (botchat/<lang> allows 180) lost their end mid-letter. All fixed.
  **App (smartchat/lang.rs new, reply.rs, mod.rs, career/talk.rs, mcp/routes.rs):** lang.rs reads a line's language the way gm_botchat
  does (detect_lang's letter scores + the orders/<lang>.ini phrase tables and [words], built in with include_str!), and puts the tables'
  insult/kys phrases into English for the filters. ReplyReq gets `lang` (the game names the bot's language; else the line's; else the
  app's language, voice Prefs::app_lang); `any_language` is gone (prompts keep every language, names too). The trained prompt's card says
  `lang <code>`; chat/base models are told "types in <Language>". A model only answers in its catalog langs (Light en; Full en zh-CN de es
  pt-BR uk pl ru): else Err "not a language this model writes" -> the written line (Try it says so: smartchat.notItsLanguage).
  clean_reply(raw, bot, loud, lang): game_text()/shown() keep what the chat draws, drop invisible marks, refuse emoji and undrawable
  scripts; 60 letters and 100 bytes, cut on a letter; caps by cased letters only; full sentence/word count read CJK as ~2 letters a word
  and 。/！; "(laughs)" in any script; assistant tells in de es pt fr it pl tr ru uk zh ja ko; written_in() refuses a reply in another
  language than asked; slurs always and insults (rude off) through has_slur_in/has_insult_in (the line's and the wanted language's
  tables); echo check is lang::same_line (case, marks, punctuation). models_json gives `langs`; the MCP area text for /api/smartchat
  says how reply languages work (no new route or setting). Coach replies stay English (its question is app-made English).
  **Plugin (gm_botchat):** json_string keeps UTF-8 (raw and \u, surrogate pairs) through game_char (same list as shown()), never half
  a letter; the app path sends "lang" (speak_lang), checks banned_said + reply_lang_ok like the model path, and is no longer limited to
  gm_ai_model_langs (the app knows its model's languages); clean_ai cuts by letters within the caller's bytes (AI line buffers
  g_AiFallback/g_AiFirst/g_AiParts/model_done's line now LANG_LINE); bot_type types every bot line (task_say, botvoice_typed) in parts
  that fit say_room (108/104, place chat in CZ / location_area_info 2+ less), split at a space or between CJK letters, the next part
  0.75 s later, and a bot's next line waits 0.7 s after its last (g_TypeFree) instead of being dropped. Voice: unchanged and already
  right: an AI line goes to voice_plan with speak_lang's code, gm_botvoice says it live only in en de es pt fr it ru zh ja ko (the bot's
  own native-cast voice), others typed; the app path's line is now checked to be in that language too.
  **Tests:** PC S:\ls-agents\ailangs (slot1, -j 2, below normal): full cargo **2203 passed, only the 5 known** (on cb88e3ed7; c72b92577 only adds the MCP area text, a test line, plugin and docs); smartchat:: 60 (new:
  game_text_keeps_every_script_the_game_draws, fit_stops_on_a_letter, replies_in_latin_languages / _cyrillic / _chinese_japanese_korean,
  replies_the_game_cant_show, insults_and_slurs_in_other_languages, the_prompt_names_the_reply_language, a_model_answers_in_the_languages_it_writes,
  lang:: codes/detection/written_in/folding/phrases/every_table_is_read); career:: 281 (talk's S-016 test rewritten: Russian line ->
  lang ru on the card, "gg" -> the app's language, a game request keeps its language); mcp_route_coverage + the 3 MCP question tests
  pass; on c72b92577 again: smartchat:: 60, career::talk 6, mcp:: 87, mcp_route_coverage, the 3 MCP question tests all pass. i18n-rust --check and us-english clean. Plugins: all 37 built with amxxpc 1.10 on the PC (35 clean + gungame's old
  deprecation warning), bench rebuild clean; gm_botchat_selftest **1130 passed, 0 failed** (+15: json text in every script, say parts,
  letter cut; maxplayers 16 - with 4 slots two S-027 tests fail as before, they need bots 2-8). End to end on the bench with a stand-in
  llama-server/app (scratchpad ail_fake.py) and Russian bots: the trained path got "lang ru" on the card, the model's 97-letter Russian
  line arrived in 2 whole parts; the app path got "lang":"ru" and its Russian answers arrived whole; 4 long lines typed back to back
  all arrived (one waited its 0.7 s). Bench copy ~/ailangs/srv removed after.
  **Needs a person / can't:** how a real client draws CJK in chat (I18N-SCRIPTS.md "To check with a real client"); Light writes English
  only (catalog), so with Light other languages keep written lines; Full's real quality in its 8 languages wasn't judged (no GPU run);
  the Bots page doesn't show which languages the picked model writes (now in /api/smartchat models[].langs) - a UI line could.
- **fix-r2-b3-120 tip 76f21ccc9 (B3 agent, review r2: AI and voice runtime; for c13)** (6 commits on cut13-120 c60a17632; app only, no
  plugin change). **S-007** a755ece34: only the first speed test since the owner switched Live lines on can switch them off (a fallback
  test only records its time); the card's ls-tts that stops while a game is hosted gives way to the processor build only when the
  processor's measured time is usable, else live lines pause for the session (new state "card-stopped", BotVoices.tsx + en bots.json
  liveCardStopped) and the next session or app start tries the card again. **S-008** 88063693e: Server::start/placement take vk_build and
  card_ok; a Vulkan llama-server kept off the card gets `-ngl 0 --device none`, and the processor's build is used when it's on disk
  (LONER_STRIKE_AI_NGL still overrides). PC check (gpu-lock, aispeed's b12858 Vulkan llama-server, full-12b): with the flags 0 MB dedicated /
  0 MB shared GPU memory, 13.5 tok/s; without them 1347 MB on the card. **S-024** dea67804c + 76f21ccc9: ls-voice exits 3 when Whisper
  can't start on the card (Vulkan build, model file there); the app sets VK_FAILED only on 3 or a crash before it was ready (Play voice:
  mic open, no mic error), never on 0/1/2; turning voice on again clears it. **S-025** 64c839299: ls-tts takes `SAY@<ms>\t...` (clamped
  500..=--wait; plain SAY = --wait, so older plugins are unchanged) and drops a line whose game closed the connection, waiting (turns.rs
  take_unless) or being made; turns.rs order rules unchanged. **The plugin half (gm_botvoice live_ask sending `SAY@<ms>`) is B4's.**
  **S-026** 7fa66aa72: before_play rewrites pinned.ini on every Play start, friends or not (mic.ini stays additive).
  **Tests (PC, S:\ls-agents\r2b3):** ls-tts cargo test 24 passed (new: a_line_waits_as_long_as_its_game_does,
  a_game_that_hung_up_is_seen, a_line_nobody_waits_for_gives_up_its_place; the existing turns tests pass too); ls-voice 36 passed (new
  only_the_card_failing_ends_with_the_card_code); app botvoice::/smartchat::/voice::/botfriends:: 110 passed (new
  a_fallback_test_never_turns_live_lines_off, a_card_that_stops_mid_session_pauses_or_falls_back, the_card_build_off_the_card_gets_no_device,
  only_a_card_failure_keeps_whisper_off_the_card, a_play_start_without_friends_clears_old_pins; restart tests for ls-tts/ls-voice ok);
  full app suite 2149 passed / 25 failed = the 5 known + CRLF-checkout snapshot/round-trip tests (that clone has autocrlf=true), none in
  the touched files; ui tsc 0. Clippy on ls-tts and ls-voice reports only older lines (speech.rs, main.rs:212, lang/clean/steam.rs).
- **fix-r2-b4-120 tip 774f998bd (B4 agent, review r2: bot chat and voice plugins; for c13)** (2 commits on cut13-120 c60a17632;
  plugins only: gm_botchat, gm_botvoice, gm_extras). **80fa5372c gm_botchat:** **S-027 + S-029** every heard line gets a serial of
  its own (heard_text), kept when the line is read again (defer replay, order model, "when there"); ack_turn counts answers per person
  over their last 4 lines (TURN_FIRST/LATER/DONE/NEWS), so another person's line or anyone's chat no longer makes answers stale - only
  a newer order or question from the same person (g_OrderSerial) does, and only for answers still on their way when it came (ack_moot:
  a later taker's, or one from a bot that answered the newer line; a bot's own news still goes). The model's reply (g_AiLine/g_AiTurn,
  ai_finish drops it when the bot answered a newer line), answer_soon, req_took/retry ("ok now", give-up), stuck, timesup/bored and the
  custom-weapon answers carry the serial of the line they answer. **S-028** "ok now" after "1 sec" and the give-up after it are news
  (req_took passes it); r_req_after dropped from ack_news ("after this guy" is a first answer); r_req_bomb/timesup/bored added.
  **S-009** a line replayed for a busy bot reads only the parts that waited (g_DeferIt per place in the line, replay_mode/replay_skip;
  the whole line when a named bot was busy, or when the replay reads the line another way); question()'s single-intent guards removed
  since only the waiting part is read again. **S-030** MAX_PENDING 48 (TASK_STOP + 48 < TASK_DIRECTOR); a full queue lets an answer to an
  order take the oldest chat line's place (queue_full), an answer that still can't get in is logged, chat drops print at gm_botchat_test 2.
  **S-031** ack_voice returns the words, the >tag and the @ apart (split_tag); a said answer's text is never re-parsed or re-filled in
  task_say (g_PendTag). **S-032 (part)** the order model's and chat model's 0.05 s polls run from FM_StartFrame (fw_poll_frame).
  **774f998bd gm_extras + gm_botvoice:** **S-032** confirmed in amxmodx.cpp set_task (`if (base < 0.1f) base = 0.1f;`): task_lsvoice and
  gm_botvoice's queue and live-line polls now run from the server frame with a next-check time (one compare a frame). Bench: ls-voice
  request pickup (150 "state ready" files) mean 52.3 -> 26.0 ms, median 54 -> 26, p90 95 -> 49, max 112 -> 53. **The c13 latency note
  above ("gm_extras lsvoice poll 0.2 -> 0.05 s, gm_botvoice queue 0.1 -> 0.05 s") was really 0.1 s until this.** **S-025 plugin side**
  live_ask sends `SAY@<ms>\t<voice>\t<lang>\t<text>` (ms = gm_botvoice_live_wait x 1000, socket kept open until the answer or the
  give-up); "ERR\tbad request" (an ls-tts from before B3's 64c839299) -> the same line asked again as plain SAY in the time left, and
  plain SAY for the rest of the map (one log line). **Tests (testbench_ubuntu ~/r2b4, a copy of int120/srv, -nomaster +sv_lan 1 +ip
  127.0.0.1, port 27461, all 35 plugins built with amxxpc 1.10 both trees: 35/35 clean, 0 warnings):** gm_botchat_selftest **1115
  passed, 0 failed** (cut13 base 1108/0; new: one person's answers untouched by another's order, a newer order from the same person
  makes the older one's later answers moot, an answer worked out later answers its own line, "ok now" after "1 sec" said / "after this
  guy" after "omw" not, a replayed line reads only the parts that waited, room for a team's answers with an answer first, tag/@ read
  before names; the first/later test rewritten for per-person serials). Stand-in ls-tts (old: knows only SAY; new: SAY@ too), 10 bots
  chatting with live lines on: old -> `SAY@2500 bad request`, `SAY busy` 60 ms later, then plain SAY; new -> `SAY@2500` each time; no run
  time errors. A bot-order run (gm_botchat_test 2, "money?" + "everyone follow me" from 6 stand-ins): fix 33 answers / 28 said / 5 stale
  (all "money" answers from bots that then answered the same person's follow), base 24 / 15 / 9. **Not run:** the PC voice gate
  (gpu13b pattern) - waits for the coordinator's go and F:\gpu-lock; needs B3's ls-tts for the SAY@ path (an older ls-tts tests the
  fallback). No PC build slot was free, so everything ran on the bench (server copy removed after).
- **fix-r2-b7-120 tip fa58e6f38 (B7 agent, review r2: Career and co-op; for c13)** (4 commits on cut13-120 c60a17632; app only).
  **S-016** baece92a8 (coordinator's option a): co-op "say" uses talk::line_text (any language, 200, empty refused), "suggest"
  smartchat::reply::plain_any capped at 160; ReplyReq gains `any_language` (#[serde(skip)]: a game's JSON can't set it), set by
  talk::request_for, so tidy keeps message/history/events/memory in their language for the Locker room's local-model prompt only. The
  model's answer still goes through clean_reply (ASCII; a non-ASCII answer -> the written line), lockermem's game lines stay plain(),
  nothing typed reaches a console or say. clean_reply's bot-name strip no longer slices inside a character. **S-013 + S-014 app**
  993bef43f: recordings::release (file_in + named_elsewhere) for trim and the replay (api_replay body -> replay_night). S-014: moved.saved
  set by transfer-file/save; `transferOnlyHere` in summary + view; api_delete takes {lose_transfer} and refuses a moved career whose file
  was never saved elsewhere with `{ok:false, code:"transferOnlyHere"}` (server.json career.transferOnlyHere); MCP: delete Ask names the
  loss when lose_transfer is set, SHOWN ("/api/career/:id/delete", ["lose_transfer"]), area text. **S-014 page + S-033** 459ea9bcb:
  Careers' delete asks its own question ("This career's transfer file is only saved here. Deleting the career deletes it too, and the
  career can't be moved anywhere again. Delete X anyway?", Delete it and the file / Save the transfer file first; a cancelled save keeps
  the question with "The transfer file wasn't saved, so nothing was deleted."), also when the app answers transferOnlyHere; movedText
  no longer invites deleting, MovedPanel says when the file isn't saved anywhere else. S-033: Career.tsx setOpenView, bound to the career
  it was made for (useMemo on id; the fakes' fixtures carry other career ids, so not a view-id check), for every tab, Fund, Browser pages,
  MorePage, CoopHost, memorial and Careers; start/import keep setView. **S-034** fa58e6f38: CoopRejoin and CoopTonight are thin wrappers;
  the polled part mounts only on a co-op night with co-op on (CoopTonight also polled every 60 s with co-op off).
  **Tests (PC, S:\ls-agents\r2b7, slot3/4):** cargo career:: 281 passed (new replaying_a_night_keeps_the_recording_a_copy_names,
  deleting_a_moved_career_never_loses_its_only_transfer_file_silently, the_locker_rooms_prompt_keeps_every_language; coop e2e extended
  with schön/ナイス lines and a Russian suggestion), smartchat::reply 13, mcp:: 86 (career_transfer_file_routes_follow_the_policy
  extended), the three MCP question tests and mcp_route_coverage pass; no new warnings. tsc 0; i18n-rust --check and us-english clean.
  Playwright (bots.config) career*: first run 394 passed / 14 failed (all from a first S-033 version, fixed), rerun of career.spec,
  career-clan, career-coop **142 passed**; new S-014 x2, S-033 (career-clan) and S-034 (career-coop) specs, the S-033/S-034 ones checked
  to fail on the old code. Shots of the new confirm and moved panel looked at (PC S:\ls-agents\r2b7\shots). **Merge notes:** B6 also
  edits mcp/routes.rs (mine: the delete block in decide(), one SHOWN line next to the career ones, the /delete words in the career
  area text) and mcp/tests.rs (career_transfer_file test only). **Needs the user:** the wording can be tweaked (career.json
  header.deleteTransferAsk/Ok, saveTransferFirst/Failed, fate.movedText/movedOnlyHere); a phone download of the transfer file isn't
  known to the app, so it still counts as "only saved here" (asks, never loses it silently). AI answers to non-English Locker room lines
  are still ASCII-only (a Russian answer falls back to the written line).
- **fix-r2-b5-120 tip f3fc4b014 (B5 agent, review r2: editor UI, terrain/ramp/insights + every editor/studio drag; for c13)** (4 commits
  on cut13-120 c60a17632; app UI only, no Rust). **30a3a3490 fixes:** **S-004** terrainStore keeps only a well-formed estimate (newest ask wins) and the error
  apart (`estimateError`); CreateArea never reads a bad one: the area is drawn as typed, in red, its label saying why; Create disabled.
  **S-005** new pointerHold.ts: a drag ends once on pointerup, pointercancel, lostpointercapture (the pressed element captures), window
  blur or the page hidden; terrain strokes (end() in try/finally: stroking always clears, what was sent stays one undo step), the
  Create drag and Ramp point drags use it; a Ramp click lost that way adds no point (not captured: MapControls takes that press).
  **S-006/S-021** new anotherMap.ts (`onAnotherMap`: docId changes from one open map to another): insights drop timings, bots,
  focus and routes.row; terrain drops group/info/area/estimate; Ramp drops the path and edit (hiddenForEdit let go without touching
  the new map's hidden), editRamp records editingDoc and finishRamp refuses another map's ramp (en editor.json rampTool.otherMap);
  answers in flight for the last map are dropped (insights setFor(doc), terrain refresh, editRamp). Focus: toggleFocus/clearFocus with
  focusBy: a second click on the same row, meet point or hot spot, Show all routes, or the panel closing takes the ring away; Routes
  skip timings whose docId isn't the open map's; TimingsPanel shows a failed refresh (role=status, warn) above the last answer.
  BotTestPanel uses setFor/toggleFocus too. Dev-only `window.__lsInsights` for specs. **S-020** new points take Path Z (3D in the air,
  Top view); Path Z follows the last point's drag and table edit. **S-022** the file input is emptied after a pick; `<Heightmap
  key={info.group}>`; busy in finally; an unreadable PNG says so (en editor.json terrain.pngUnreadable). **S-023** the slope table
  resets only on another terrain, or on saved rules that really changed while the table has no edits of its own.
  **80f55fd38 specs:** editor-terrain +3 (S-004; S-005 x4 ways + lost Create drag; S-022 + S-023), editor-ramp +3 (S-020, S-005,
  S-021), editor-insights +2 (S-006 timings, S-006 bots). **Tests (PC, S:\ls-agents\r2b5, slot2, own node_modules, the c13 test
  binary loner_strike-0a533bfdbe859feb's serve_tools_dev over a game copy, Vite 5495):** tsc 0; editor-terrain + editor-ramp +
  editor-insights **26/26** (large + small, old tests included); editor-coverage panels + keys + commands **282/282** (chromium);
  the new specs on cut13's unfixed UI: 8/8 fail (S-004 "The 3D view stopped", S-005 stroke never ends, S-020 next point keeps 768,
  ramp drag keeps moving, S-021 still "Editing", S-022 import hangs). us-english + i18n-check clean (2 new en keys, other languages
  fall back to English). Shots looked at (Mac ~/loner-strike-bench/r2b5-shots, PC S:\ls-agents\r2b5\work\shots-full).
  **Merge notes:** UI only; touches BotTestPanel.tsx and editor.css (one rule) beyond the review's list.
  **Coordinator's follow-up, same bug class (169717ad9 + f3fc4b014):** pointerHold.ts moved to tools/common (capture-phase option,
  {pointerId,target} start). On it now: EditorScene (Texture right-click paint, vertex and texture-handle drags, face texture slide,
  face push, measure, Box/Shape drawing, Hint/Decal clicks, the select click), extrude.ts (extrude, new corner), Marquee (Escape uses
  the same end), FlatHandles stretch/shear + flat move, Layout/Dock splitters, Dock panel drag, Outline drag-to-folder, Inspect number
  scrub, Game Mode Studio Timeline (key, tangent, lane resize), assets/ModelView sticker drag (Skin/Weapon/Creature previews);
  paneRedraw also ends on pointercancel. Rule: live drags (sent as they go) keep what they got as the one undo step; preview-only
  drags (flat stretch/shear/move, box drawing, marquee, a click) change nothing when lost. Range buttons, NavCamera and ViewportMenu
  already ended on cancel/blur. Not touched (not the editor or a studio): spray/Stage, overview/PanZoom, viewer/Cameras,
  tactics/PlanMap, callouts/TopDown, navfix, Bots.tsx. New specs editor-lost-press (face push lost 3 ways = one undo step, no
  further moves; Top view lost flat move/marquee/box change nothing) and studio-timeline-lost-press; both fail on 80f55fd38's code
  (face keeps moving, preview stays, key keeps moving). **Tests (PC, slot2; the 01:23 rebuild of target-gn's
  loner_strike-0a533bfdbe859feb as the dev server):** tsc 0; lost specs **24/24** (x3 repeats, large + small); sweep editor-terrain,
  -ramp, -insights, -push, -extrude, -flat*, -batch, -bar, -shapes, -nav, -nav-hammer, -ux, -content*, skin-stickers,
  studio-timeline-layout, studio-v3: 196 passed, 10 skipped, 8 failed = editor-content x3 + editor-content-import small (the same 4
  fail on 80f55fd38: the game copy's zombie_plague sounds, a small-window menu), editor-flatperf x2 (br_valley fps 6-9 < 10 on a PC
  busy with another agent's cargo), and two spec issues fixed in f3fc4b014 (rerun 24/24); editor-coverage panels + keys + commands
  **282/282**. Shots looked at (Mac ~/loner-strike-bench/r2b5-shots/shots-sw2, shots-rr2).
- **fix-r2-b6-120 tip 4955fd0ce (B6 agent, review r2: editor/compile backend + MCP policy; for c13)** (5 commits on cut13-120 c60a17632;
  app only; merges cleanly with cut13-120 075a140e9, B7's routes.rs included). **ce52dd3f2 S-015** compile_profile_save with replace,
  and app_call /api/tools/compile/profiles/save with replace, now ask when it would save over one of the person's own profiles, naming
  it (compileprofiles::yours_named, trimmed + any case like save_in; decide() block right after R-039; SHOWN line; the tool is Risky
  and asks before posting). **bb1fa0b54 S-019** Try it with bots: claim() checks "running" and stores the new Run (and clears STOP)
  under one hold of RUN, so two starts can't both pass. **f4005795a S-018** terrain write_stroke(): a drag step also rewrites every
  piece the stroke reached, so corners back at their start height put earlier-step pieces back (callers: tools/editor.rs sculpt,
  compile_terrain.rs, terrain tests). **5e18a43f4 S-017 (coordinator's decision):** truth first - SDHLT 1.3.1 source (csg.h
  `DEFAULT_CLIPTYPE clip_simple //clip_legacy`) and PC compiles (S:\ls-agents\r2b6\truth): no entity -> `clip hull type [ simple ]
  [ simple ]` (in use, default); an entity that sets only the stages -> **smallest** (a missing key is 0); the usage text's "legacy
  (default)" is stale. The c13 code already filled cliptype 2, so collision didn't change for unset keys, but the fgd/panel/-cliptype
  help said Legacy was the default (picking "Legacy (default)" changed collision) and other unset keys did change the compile: RAD
  sparse 0 = no vismatrix (default sparse), verbose/estimate/noopt/wadautodetect/circus reset to 0, and the entity's smooth is read but
  never used by RAD 1.3.1. **Fix:** param_fill gives every key a stage reads whether set or not the value that stage would use without
  the entity (profile switch or SDHLT default; verbose "2" = each stage keeps its own; nocliphull "2" = BSP keeps its own -noclip;
  estimate on by default only for the Linux build); the entity's smooth becomes RAD -smooth; compiler.fgd cliptype Default 2 "Simple"
  (no choice labeled default), noclipeconomy Default 0 "No", each key's help says what Default means; -cliptype help says simple is the
  default; new Msg key tools.compileProfiles.paramsBadSmooth (server.json). **Tests (PC slot4, -j 2, below normal, LF clone):** new
  saving_over_your_own_compile_profile_asks, saving_over_a_profile_is_found_by_its_saved_name, only_one_bot_run_at_a_time,
  corners_back_at_their_start_height_put_their_pieces_back, map_params_left_out_keep_the_compile_as_it_would_be,
  map_params_smooth_reaches_rad, compiler_fgd_defaults_are_what_the_compile_uses - all ok. Full suite 2170 passed, 6 failed = the 5
  known + safety::hooks_keep_into_the_app_store (a parallel-run race on the shared store; passes alone, safety untouched).
  mcp_route_coverage ok; every_question_shows_what_its_route_acts_on, every_route_has_an_explicit_policy ok. **Merged with 075a140e9:**
  mcp::/compileprofiles/fgd/terrain/bottest/career 417 passed, 0 failed; coverage ok; i18n-rust --check and us-english-check clean.
  **Real compile** (opt-in real_compile_map_params_keep_the_compile, F:\ls-dev\hlcopy + bundled SDHLT): with and without an entity that
  only turns VIS off, CSG/BSP/RAD print the same settings and build byte-identical clipnodes, for Normal and for
  `-cliptype precise -clipeconomy` + `-vismatrix normal`. Found on the way: **SDHLT's BSP with 2+ threads orders clipnodes differently
  run to run** (same map: 3 different lumps), so that test uses one thread.
  **4955fd0ce priority (coordinator's decision): the app's own priority wins.** The stages read the entity's priority after the
  command line ("1" high, "-1" low, anything else nothing), so an imported map's priority 1 overrode the app's -low. The compiler's
  copy keeps only "-1" (low, what the app uses anyway); high is dropped with a note (new Msg key tools.compileProfiles.paramsPriority),
  anything SDHLT wouldn't act on goes too. compiler.fgd gets the key: Default Low, help says it can't raise the compile. Test
  map_params_priority_never_raises_the_compile (also checks every stage's command line starts with -low); the fgd-defaults test covers
  the key. **Rerun on 4955fd0ce (PC slot1):** full suite 2171 passed, the same 6 (5 known + the safety race: its undo range picks up
  another test's plugins.ini save in the shared store; passes alone); mcp_route_coverage ok; compiler_fgd_matches_the_compiler
  (--ignored, against the SDHLT binaries: priority is a key they read) ok; real_compile_map_params_keep_the_compile ok again.
- **fix-r2-b2-120 tip 229633adb (B2 agent, review r2: player-file safety, setup race, Linux desktop links, nav pushes; for c13)**
  (3 commits on cut13-120 c60a17632: 0ca431cdb, 93cd23cf0, f0335002f; app only; worktree ~/loner-strike-r2b2, PC tree S:\ls-agents\r2b2).
  **S-002 + S-011** practice::set_jumpthrow: userconfig.cfg read Latin-1 (bytes kept; NotFound = empty, any other read error refused,
  new Msg practice.couldntReadUserconfig), block via playvoice::with_block_of with shared markers "// >>> Loner-Strike: jump throw
  (start)"/"(end)", legacy "// >>> Loner-Strike jump throw" pair stripped, safety::before + make_writable + write_latin1_atomic (Msg
  practice.couldntSaveJumpThrow; server.json via i18n-rust.py). record::without_our_blocks strips the legacy pair too; clean_userconfig
  reports a read error (not NotFound) instead of skipping, make_writable before writing. **S-012** Record::uninstall(None) saves the
  record with components cleared before navpack::undo (only when it exists on disk), so a pack run waiting on PASS sees set_up false;
  Ledger::note refuses to create a missing record folder. **S-036** linuxdesktop::exec_quote escapes at both levels (\\" \\` \\$
  \\\\, % as %%), returns None for a control character (no registration); exec_target undoes string level then Exec level, still reads
  old one-level entries; existing entries rewrite once (text differs). **S-035 app half (full fix, coordinator's call)** navs::copy_with:
  our .lsv always goes next to a nav just placed; for a nav already there, only when it's byte-identical to ours, then finished beats
  unfinished, never finished replaced by unfinished, else newer. New navs::Loaded (Stopped/Map/Unknown): a map the server is playing (or
  can't tell) on a nav it has waits (Sent.waiting), for every brain, old or new; a map it plays with no nav (bots learning) goes in at
  once as before (H3). Asked lazily (servers::loaded_map: running + current_map) only when something would change. send_new_navs notes
  waiting maps (servers::navs_wait, local servers); a thread retries every 15 s until the server plays another map (12 h cap, stopped
  servers get them at start). Remote servers: sync_files -> copy_navs waits the same way each sync. Send to servers (send_map) says
  "is playing <map> right now, so it gets it at the next map change". **Contract note for B8's brain guard:** navs::place keeps the
  source's mtime (often OLDER than the file it replaces), so the brain must compare size/mtime for inequality, not "newer".
  **Tests:** practice jumpthrow_keeps_the_players_lines_and_replaces_both_marker_styles, jumpthrow_keeps_a_config_that_isnt_utf8_byte_for_byte;
  navpack a_removal_stops_a_waiting_pack_run, a_full_removal_leaves_only_the_players_files (+ both jump-throw marker styles),
  installs_checked_pairs_only (now sets up the game first); linuxdesktop exec_paths_survive_both_escaping_levels (template test now
  line-ending proof); navs knowledge_follows_our_nav, a_map_being_played_waits_for_the_next_map. **Gates (PC slot, LF checkout):** full
  suite **2170 passed, only the 5 known**; clippy -D warnings: none on changed lines (baseline 1543 elsewhere, one of mine fixed).
  Linux-only code untouched (linuxdesktop's logic and tests build and run on Windows); no VM run.
  **Follow-up, new tip 229633adb (coordinator's ask):** the same pattern in playvoice.rs and overlay.rs. New sys::read_latin1_for_change
  (byte for byte; missing = empty; any other error returned), used by both sync_userconfig (read first, before settings or binds; Msg
  playvoice.couldntReadUserconfig / overlay.couldntReadUserconfig) and by the jump throw. Binds come from the text just read
  (playvoice::binds_with, overlay::game_binds_with). Tests playvoice/overlay an_unreadable_userconfig_is_left_alone (own scratch dirs
  ls-r2b2-*); PC slot1: playvoice:: 9/9, overlay:: 8/8, jumpthrow 2/2; clippy none on changed lines (baseline 1543).
- **fix-r2-chromium-120 tip 95ee04eba + ledger (Chromium agent, review r2 follow-up: Studio drag/Undo in Chromium + editor-flatperf; for c13)** (3
  commits on cut13-120 6d32ef8a2; app UI + specs only, no Rust). **Problem 1, "Undo not recorded after a node drag in Chromium":** it
  was recorded (the Undo button lit after the drag in Chromium and WebKit, instrumented); studio-cap-perf's drag (-160,-90 from a node near
  the canvas's top) ran past the canvas's edge, React Flow auto-panned the view for every frame the mouse stayed there (more frames in
  software-drawn Chromium: view -554 px vs WebKit -321), and after Ctrl+Z the node's old place was out of view, so the spec's check
  (waiting for the node's DOM transform; onlyRenderVisibleElements) never saw it. **Real bugs found on the same drag/Undo path, both
  engines: b199b5f9f** Studio Event Graph: React Flow's drags (node, picked nodes, pan, wire, Shift box, minimap) end only on a mouseup, so
  a lost press (Alt+Tab with the button held, pointercancel, page hidden) left the node shown moved, Undo off, the node following the mouse
  later and the view stuck panning. Canvas.tsx watches each press with common/pointerHold.ts; lost, it hands React Flow its mouseup: a node
  drag ends as one undo step, pan stops, a wire makes nothing (onConnect/onConnectEnd skip it), a box picks nothing. **7152ab8d6** Map
  editor 3D gizmo (three-stdlib TransformControls, not on pointerHold in B5's sweep): ends only on a document pointerup, so lost it kept
  following with no undo step; now lost = ends, nothing sent, pivot back (a Shift/Alt copy made at the press stays as its own step);
  dev-only window.__lsGizmo. Checked, not affected: the other editor drags, Timeline and sticker drags (pointerHold, pointer events, same in
  both engines; editor-lost-press/studio-timeline-lost-press pass in Chromium and WebKit). **98a967d15 specs:** new
  **studio-graph-drag-undo** (drag + two-node drag = one step each via the Undo button and key, Redo; a drag into the edge that pans still
  undoes; lost press: node x2 ways, pan, Shift box, wire); editor-lost-press + gizmo test (one undo step when let go; lost x2 ways moves
  nothing); cap-perf/final-perf drags end 80 px inside the canvas and check Undo lights; cap-perf header says Chromium and WebKit. The
  lost-press tests fail on 6d32ef8a2's code (node: Undo off; pan keeps panning; box stays and picks; wire stays; gizmo still dragging).
  **Problem 2, editor-flatperf in Chromium = software rendering, not WebView2:** Playwright's headless Chromium WebGL renderer is "ANGLE
  (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)))": **6.4 fps pan / 15 zoom**; installed Edge headless on the PC, same page and run
  (ssh session, no window), renderer "ANGLE (NVIDIA GeForce RTX 2080 Ti Direct3D11)": **45 / 53 fps**; same draws per pane render (71/64 vs
  72/68) and same page CPU time per pane render (0.8 vs 0.9 ms), so no page hot path. flatperf now reads the renderer, judges fps only on a
  GPU, and checks draws and ms per pane render (< 8) everywhere; new playwright.config **`edge` project** (channel msedge; perf specs, or
  LS_EDGE_ALL=1). **Tests (PC S:\ls-agents\r2chr, slot1, own tree + node_modules copy, c13 test binary 0a533bfdbe859feb serve_tools_dev
  over a game copy, Vite 5497):** tsc 0 (+ the changed specs); **Chromium large+small 58/58** (studio-graph-drag-undo, studio-cap-perf x3,
  studio-final-perf, studio-v3, studio-timeline-lost-press, editor-lost-press, editor-flatperf) then editor-lost-press with the gizmo test
  **6/6**; **Edge 7/7** (CAP_PERF_ASSERT=1: drag p50 17 ms, undo 51-78 ms at 400-2000 nodes); **WebKit** (F:\ls-dev\pw-wk, CAP_PERF_ASSERT=1)
  26/27 + editor-lost-press/timeline 4/4: the one failure is studio-v3 "map markers make the mode's kit" (HTML5 drag from My mode in
  Playwright WebKit on Windows), which fails the same on 6d32ef8a2's Canvas.tsx (2/2), not this branch's. studio-graph-drag-undo x2 Chromium
  12/12, x3 WebKit 9/9. Shots looked at (gizmo after a lost press, Studio after the drags). **Merge notes:** UI + specs only; Canvas.tsx,
  EditorScene.tsx (Gizmo), playwright.config.ts (one project).
  **Follow-up (coordinator), Skin Studio one undo step per press:** its Undo merged changes under 600 ms apart, so a sticker drag that
  paused mid-way became several steps. SkinStudio.tsx now opens a step group on every press in the studio (pointerHold, capture-phase,
  before the sticker drag's own handler) and closes it on the let-go or a lost press: a sticker, slider or color drag is one step however
  long it pauses; the 600 ms merge stays only for changes with no press (typing, a slider's arrow keys). Dev-only window.__lsSkinPick.
  New spec **skin-sticker-undo** (1.4 s pause mid-drag: one Undo back to where the press found it, one Redo to the let-go; a press lost
  after a pause = one step, nothing follows after): **Chromium large+small x2 4/4, WebKit x2 2/2**; on the old SkinStudio.tsx it fails (one
  Undo stopped at the pause point). skin-stickers 4/4 Chromium + 2/2 WebKit (with the new spec), skin-studio 4/4, skin-studio-fake (-c
  bots.config, Vite only) 13/13 + 1 skipped; skin-studio-links "Weapon Studio's Change look" fails here only for want of the Pink Rifle
  game (F:\ls-dev\skins-game), not run against it. tsc 0. Tip **95ee04eba (code), ledger after it**.
- **Installed:** cut13-120 **24b28e9a1**, package exe **E457D0A9C25B** (S:\ls-agents\integration\inst-c13), brain **brain-cut13 F5AD12AC0C71**
  (ls-120cut13 82312fc0) in the game and the tester; Play outdated [], tester running outdated [] (one core pass applied); helpers
  from inst-c13 (ls-voice-vk, ls-intent-vk, ls-tts-vk). Backup **F:\ls-dev\backup-before-c13-20261215-184949**; **rollback:**
  `powershell -NoProfile -ExecutionPolicy Bypass -File F:\ls-dev\rollback-c13.ps1` (game closed; -DryRun passes: "everything it needs is
  there; it would remove 0 added files") -> c12.
- **GPU batch under F:\gpu-lock (16:28-18:36, released):** person gate on brain-cut13 + c13 plugins: **de_dust2 nights, co-op, coach,
  de_inferno nights all PASS**, HLREG same. Voice re-measure (card to ourselves, plugins before 24b28e9a1): mixed Mf 10 owed -> 6 said,
  4 typed, 0 none, first answer 1.87 s; orders Bof 14 -> 11 said, 2 typed, **1 none**, 1.98 s; refusals Rnof 9 -> 9, 0 none, 1.41 s.
  The none ("Two of you go mid and hold it.", also Bofb2's): "two of you" wasn't a crowd word, so the "you" was the last bot that
  talked, dead, and request() returned with nobody asked -> voiceack e03b338b8 (crowd words two/three/some/few/couple of you; an
  inferred "you" who can't hear leaves the order to the team), merged 24b28e9a1; selftest **1108 passed, 0 failed**; plugins 36/37,
  install-built 105/47/0, tsc 0. Installed with this fix (coordinator: option a); the voice gate re-run with "two of you" / "couple
  of you" orders waits for the voicelangs agent's GPU block.
- **NSIS bundle from 24b28e9a1 (with nsisfix and the "two of you" fix): Loner-Strike_1.1.0_x64-setup.exe 110,249,690 B, sha256
  B9D67797D493843FE8FA8E046A6F7958235972B22D05221C092226AB27EF3FEA** (copy F:\ls-dev\c13\Loner-Strike_1.1.0_x64-setup-c13-24b28e9a1.exe), for
  the VM re-run (1.1.0 -> this: the 7 leftovers gone, publisher). Superseded: A1CEA2A4... (1142398db), 569D770C6D13... (8fbce75f0).
- **Final voice gate, staged, not started** (F:\ls-dev\c13\gpu13b.cmd: takes F:\gpu-lock, then c13vMg mixed, c13vBog orders with s_couple /
  s_two2 / s_some ("Couple of you go hold B.", "Two of you watch long A.", "Some of you push mid with me.", clips made with mkclips.py
  say: into my own S:\ls-agents\integration\clips13 = aispeed's clips + these) and s_mid, c13vRnog refusals with them; releases the lock):
  waits for the coordinator's word that the voicelangs agent's pack 2d block is done.
- **Installer re-run on testbench_windows with B9D67797... (24b28e9a1), 19:30-19:58** (README "c13 installer re-run with nsisfix",
  shots/c13inst2/): 1.1.0 (non-default folder) -> c13: **the 7 leftovers are gone** (no help.txt; linux\ only this build's files;
  1,278 files, was 1,285), **Publisher and exe CompanyName Nanoshrine Interactive LLC**, **upgrade key unchanged**
  (HKCU\Software\lonerstrike\Loner-Strike = the old folder; uninstall key `Loner-Strike`). Uninstall unticked ~5 s, the install folder
  gone completely; ticked with the real voice pack (19,352 files) ~19 s, all gone; /S, uninstall /S (data kept), /S /DELETEAPPDATA
  (~13 s). Throwaway c13test removed again (net user, C:\Users, 254 tasks as before).
- **linuxapp13-120 (81a336064, the Arch agent's c13 Linux round: H3 nav pack when a game turns up, A4 AppImage env, H2 setting-up
  state, U2-U4 Remove everything, H1, W1, D1, release A1-A3, P1 Practice a core mode) merged 93b4501cb** (clean). CPU gates: plugins
  36/37, install-built 105/47/0, tsc 0; cargo 2158 passed, only the 5 known; MCP coverage + questions + career files pass; Playwright
  fake 904 passed (the 12 deck.spec fails under the fake config as every cut; deck 12/12 on its own config), walkthroughs 75/75, site
  24/24; **archbench-c13 (the Mods-page check, P1 "Mods lists Practice") added to the fake list: pass on both sizes**.
- **voicelangs-120 (e59e3c68d: pack 2d pinned, 201 native voices de/es/fr/it/ja/ko/pt/ru/zh, ls-tts lines in their own language)
  merged ddca82ae4** (clean auto-merge): turns.rs byte for byte voiceack's, main.rs takes its turn through Turns (sized on the
  expanded line); natives botvoice_say/plan (id, text, team, [ack], lang): every caller in that order (voice_plan passes the ack mode
  0/1/2, then the language).
- **ttsrestart-120 (6bcc5cf40), merged 38435359d:** a ready ls-tts that ends by itself (voicelangs saw the card driver lose the Vulkan
  device) was marked failed and not started again while a game was hosted. Now it's started again on the next tick, up to 3 times in
  10 minutes (a card build down twice comes back as the processor build); never ready, or ending again and again: given up as before.
  Meanwhile the games get no live address (pack lines or typed). Test botvoice::live::tests::ls_tts_that_dies_mid_session_is_started_again
  (a stand-in killed after ready, before ready, 4 times, 10 min on): pass.
- **Combined head gates (38435359d; ls-tts 329C17255D78 + ls-tts-vk 881FE15EC954 built from it, tts-agent turns tests 5/5):** plugins
  36/37, install-built 105/47/0, tsc 0; cargo 2161 passed, 6 failed = the 5 known + aispecs::the_ui_fixtures_are_what_the_app_answers
  (the fixtures had pack 2c's size: written again, **301aafd87**, now passes); MCP + career files pass; Playwright fake 906 passed (the
  12 deck), deck 12/12, walkthroughs 75/75, site 24/24.
- **RELEASE RULE (2026-12-15, coordinator): every shipped Linux brain is the Debian 11 Docker build (regamedll build.yml's "Linux" job,
  or the same steps in docker); a bench-built .so never ships.** Found in c13: c12's bench-built cs-c12g.so (~/int120-c10b, the bench's
  own toolchain) needs GLIBC_2.34 (dlopen/dlsym/dlclose/dlerror/dladdr) and GLIBCXX_3.4.29; the Docker build of c13 (cs-c13.so
  898EF4D603DF) stays at GLIBC 2.7 / GLIBCXX 3.4.15 (regamedll's glibc_test.sh floors: GLIBC 2.11, GLIBCXX 3.4.15, CXXABI 1.3.5). Checked:
  c12's Linux app test build on the bench (~/linuxapp) used no bench brain (its game's cs.so is 5.30.0.1523-dev, GLIBC 2.7: a CI build);
  scripts/fork-release.sh packs only the CI run's linux32 artifact, and now (1142398db) also fails the release if any Linux .so in it is
  over those floors (tested: cs-c13.so passes, cs-c12g.so is refused with GLIBC_2.34 / GLIBCXX_3.4.29).
- **Brain ls-120cut13 = 82312fc0** (~/regamedll-ls120inst, branch ls-120cut13: a fast-forward of ls-120cut12 53c71439 to track A's
  ls-deathrace-c13 tip, a210-a219; nothing else changed in the brain since c12). **Windows F:\ls-dev\brain-cut13.dll F5AD12AC0C71**
  (F:\ls-dev\c13\rgn13.cmd from rgn13.bundle in F:\ls-dev\rg120n3, MSBuild Release Win32 v143, RGDONE 0; track A's own build of the same
  tip: brain-drace-c13f 103165a1); **Linux ~/int120-c13/cs-c13.so 898EF4D603DF** (bench, debian:11-slim docker with build.yml's apt
  and cmake steps from a full clone of ls-120cut13, --cpus 2, -j2; glibc_test.sh OK; 5.30.0.2472-dev; copy ~/c11ls/cs-c13.so).
  install-c13.ps1 takes brain-cut13 (-OldBrain keeps cut12b BFF8B6BB832D).
- **Brain gates:** **Last Stand on the bench** (~/c11ls/bench13.sh + ls13more.sh, ~/lstand/run.sh, 12 bots, Normal, side by side; c12 =
  cs-c12g + c12 plugins (cfb962c88 on srvB for runs 2-3), c13 = cs-c13 + c13 plugins (p13 = cut13-120 plugins/); waves held, 3 runs an arm):
  **ls_lab c12 9 / 4 / 4, c13 8 / 8 / 8; ls_outpost c12 8 / 9 / 10, c13 9 / 8 / 10**; AMXX error logs empty in all 12 (outputs
  ~/lstand/out/c13g_*). **Fliers** (fly13.sh = fly12's method on c13, ls_lab air spawners, waves 12-16, 2 runs; flyan.py --out
  ~/c11ls/fly): 66 spawned (c12 68), engaged within 20 s 100 % (99 %), **killed by bots 95 % of those not swept away (c12 94 %, bar
  96 %)**, inside geometry 0 of 3539 hull checks, removed stuck 0, errors 0; waves held 10 and 9. **PC** (ord13.mjs/gord13.ps1, c13
  test binary in F:\ls-dev\c13\texe, zz-upd 127.0.0.1 -nomaster, 16 bots): **Death Race the app's way (drinst)**: mode-deathrace marked
  old -> apply-updates installed it (modes.ini line, the six plugins), the three maps with bsp/nav/lsv/res/**lsdr**; on cut13
  **simple 2 rounds (stuck 244/5046; c12 0 rounds in 4 min), toronto 1 (686/4943; c12 2, 942/5059), seaside 2 (136/4142; c12 2,
  168/3968)**, error logs none. **regc13 (cut12b vs cut13, stuck bot-seconds):** ls_outpost 567/5039 vs 580/4854; ls_lab 707/4886 vs
  638/4817; de_dust2 0/2928 r3 k38 vs 14/3639 r3 k43; deathrun_temple 302/1256 vs 345/1760 r1; error logs none.
- **NSIS bundle from 1142398db: Loner-Strike_1.1.0_x64-setup.exe 110,230,155 B, sha256 A1CEA2A4E6168E6AEC77889C6A963C6D09C2F48E3B316BFBC1D06A9BD3274F7F**
  (copy F:\ls-dev\c13\Loner-Strike_1.1.0_x64-setup-c13-1142398db.exe; the six sidecars dumpbin-clean). **Package exe 93CB9C4A4E61**
  (dcbeba54b), install-c13 -Check ready. Superseded: package 89AB59B952E6 (7b8121991), NSIS 5ACA6BB83D7F (fb816366f), a 7b8121991 NSIS
  stopped at tauri build (plugins changed under it).
- **Final head gates (dcbeba54b + 1142398db fork-release.sh; LF tree synced):** plugins 36/37 clean, install-built 152 105/47/0, tsc 0;
  **cargo 2143 passed, only the 5 known** (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes),
  mcp_route_coverage + the three MCP question tests + career_plan_files / career_bench_files pass (gn13, 16:14-16:20).
- **Installer test on testbench_windows (16:44-17:20; details and shots in ~/loner-strike-bench/windows-c13/README.md "c13 NSIS
  installer test", shots/c13inst/):** public 1.1.0 (downloaded on the bench) into a non-default folder -> **c13 (A1CEA2A4...) finds it**
  ("1.1.0 is already installed", the location page prefilled with that folder), same uninstall key, **Publisher Nanoshrine Interactive
  LLC** (1.1.0: lonerstrike), **Loner-Strike wizard art** (sidebar, header logo) and the copyright footer; SmartScreen "Unknown publisher"
  (unsigned, as CI); the app starts. Uninstall unticked ~3 s, data kept; **ticked ~20 s with the real voice pack (19,352 files; 1.1.0
  took ~3.5 min)**, all gone incl. HKCU\Software\lonerstrike; `/S`, `uninstall /S` (data kept) and `/S /DELETEAPPDATA` (~13 s) as
  expected. Findings (not blocking): an upgrade leaves files the new version doesn't ship (1.1.0's plugins/configs/gamemodes/help.txt
  and linux/* stay, also after uninstall; the stale help.txt is copied into the game by setup::core::configs while c13 is installed,
  unread) - clear $INSTDIR\resources in the NSIS pre-install hook; the exe's CompanyName still "lonerstrike". Throwaway standard
  user c13test on the VM only (coordinator OK), removed with its profile and its 9 per-user tasks; checked net user, C:\Users, task
  count 254 as before. vm.sh reaches NERV as `ssh nerv_root`.
- **nsisfix-120 (520f2d971, merged 8fbce75f0), the two installer findings:** (1) **upgrade leftovers** - nsis/hooks.nsh PREINSTALL
  (LS_CLEAR_OLD_RESOURCES) removes the app's own resource folders (plugins, mods, catalog, windows\hamsandwich, linux\ls-*: tauri.conf.json's
  resources) from $INSTDIR only when it holds a Loner-Strike install (its exe and catalog\components.json), before the copy; never $INSTDIR
  as a whole (a person's own folder), the app data or a game. And setup::core::configs lays into a game only the config files this build
  ships (build.rs lists plugins/configs/gamemodes into OUT_DIR/shipped_configs.rs; installed app only, `left_over_config`), so its
  stale-file step releases an old core-owned help.txt from a game (Record::release: ours only). Test
  setup::core::tests::shipped_configs_list_what_the_bundle_copies (setup::core 7/7 on the PC). (2) **CompanyName** - tauri-build takes it
  from bundle > publisher, which the NSIS bundler also uses as its registry folder (HKCU\Software\lonerstrike\Loner-Strike, where 1.1.0's
  install folder is found): build.rs merges `bundle.publisher = Nanoshrine Interactive LLC` into its own TAURI_CONFIG only (Windows
  target), so the exe's version info says the maker (checked on the PC test build: CompanyName=Nanoshrine Interactive LLC) while the
  installer, its registry keys, the uninstall key and the app's embedded config are unchanged. NSIS rebuilding from 8fbce75f0; the VM
  re-run (1.1.0 -> new build: the 7 leftovers gone, publisher) waits for the coordinator's VM switch after Arch.
- Branch **cut13-120** in ~/loner-strike-120 off cut12-120 fbb0b1241 (ledger commits included). Merges (`--no-ff`), in order:
  1. fix6-120 **8909014b0** (clean: ls_plans.inc R-031, creatures.rs R-081, gm_botbuild paused-basebuilder fix). 2. linuxapp-120
  **3383a0fb9** (clean: B1-B13). 3. terrain-120 **cfe04dfdf** (clean). 4. editor-insights-120 **41b4b9e3a** (tools/editor.rs: terrain's
  and insights' mods and routes both; MapBuilder.md both sections). 5. surframp-120 **62457a25e** (11 files, all keep-both: ToolId
  terrain | ramp, keys K + J, Panels TOOLS/ICONS/panel branches, EditorScene pointer branches, en editor.json terrain + rampTool blocks,
  Group gets terrain + ramp, the groups json carries both, coverage tool lists; ramp.rs's two Brush literals get `terrain: None`).
  6. editor-parity-120 **c0c76f663** (9 files: ToolId + decal, Shift+D, mcp catalog chains ramp_tools then parity_tools, compile.rs
  both real-compile tests, Plan literals in the surf test and compile_terrain.rs get `recipe: None`, server.json both + i18n-rust.py).
  The cut12-120 -> c13 merge commit **657fbeb1e** went to the coordinator (Linux agent) before the gates.
  7. **aispeed-120 07a6ed9e1** (coordinator, 04:30; ledger 2c1a17f46) -> **5af9cffae**: one conflict, smartchat/runtime.rs ensure_server -
  aispeed's runtime pick (rt) at the top with linuxapp's Linux wording (B12) in its error, and the card's own download folder
  (download-vk). Then 20fe8d605 CHANGELOG (faster spoken answers and orders, the talk key, speech + AI Conversation on the card).
  **Its notes, done:** ls-voice (end mark) and the new **ls-voice-vk** built from the package's own source (F:\ls-dev\c13\bv13.cmd:
  processor build /O2 GGML_NATIVE off in S:\ls-agents\integration\target-vcpu; scripts\build-voice-vk.ps1 -TargetDir S:\ls13vvk; 3,378,688 B
  and 59,409,920 B) -> F:\ls-dev\c13\ls-voice(-vk).exe, and inst13.cmd copies both into voice-agent\target\release beside
  ls-intent-vk/ls-tts-vk (stops if ls-voice-vk is missing; install-c13 checks it too); gm_botchat, gm_botvoice and gm_extras rebuilt
  together with every plugin (amxx123); release.yml has aispeed's ls-voice-vk step (merged as is). AI Conversation's Vulkan llama.cpp
  (win-vulkan-x64 b12858) comes from the catalog at run time, nothing to package.
  8. **winfix-120 c633342f3** (coordinator, 05:50; ledger 8e3903361) -> **70b7ae409**: clean (NumInput everywhere, NoGameHelp, no-game
  compile/bottest, voice pack Unpacking, autosave meta, the editor at short windows on top of 4e5f4d8eb/b4593b2f4, hooks.nsh publisher +
  PREUNINSTALL rd, tauri.conf copyright/icons/BMPs). Text checks clean; tsc 0; **cargo 2143 passed, only the 5 known**, mcp_route_coverage +
  the MCP question tests + career files pass (gates13c.cmd).
- **INCIDENT 06:15 (mine): the shared node_modules emptied.** rel13's NSIS build tree had a node_modules junction to
  C:\Users\jameson\Loner-Strike\app\ui\node_modules (as the inst-* trees do); `tauri build` runs beforeBuildCommand `npm ci && npm run
  build`, and npm ci deleted through the junction until a locked esbuild.exe stopped it (115 -> 26 entries: vite, typescript, @playwright
  gone). Put back at 06:17 (F:\ls-dev\c13\nmfix.ps1): a clean `npm ci` of cut13's package-lock.json in S:\ls-agents\integration\nmfix,
  robocopied over the shared folder without purge -> 114 entries, identical to the clean install's listing (fc); vite, tsc, Playwright
  back. The coordinator was told at once. **Rule: never a node_modules junction in a tree that runs `tauri build` or `npm ci`** (rel13 now
  has its own; its junction was removed with a plain rmdir). The C: repo's own lock (12-06) differs from cut13's: what's there now is
  cut13's set.
- **After the merges (this cut's own):** cc15beeca Try it with bots' compile request gets parity's `profile: None` (the only compile
  error); e59e56b1a CHANGELOG (below); **4e5f4d8eb + b4593b2f4 the editor's tool rail fits short windows** (15 tools = 745 px: at
  1280x800 / the Deck and 1024x680 the page grew past the window, the status bar and Ramp/Decal fell off - found by editor-ux small
  `.ed-selsize` missing; .editor-main rows bounded, the rail scrolls in its column, tighter under 940 px; measured + screenshots:
  1440x900 and 1280x800 all 15 tools and the status bar in view, 1024x680 the rail scrolls; before/after shots in the Mac scratchpad
  c13/rail-*.png); **18c2a0a3e site reference cards** for Terrain, Surf ramp, Decals, Timings, Try it with bots
  (docs/reference/editor.json; `node scripts/gen-reference.mjs`: 97 cards, 159 entities - parity's cstrike.fgd fix left the site at 160).
  Ledger-only commits on the branch: 12f03900a (fix6's R-028 bench check), this one.
- **CHANGELOG 2.0 draft (e59e56b1a):** "seven new modes" + Death Race in the summary list and under New modes (the three maps named);
  a Map editor summary line; Tools: Terrain (K), Ramp (J), Timings, Try it with bots, the Hammer/J.A.C.K. parity line; Creature
  Studio fliers; Bots: Last Stand fliers, era retakes and saves, classic footstep hearing; new "The app" section (color vision, the live
  voice download's pause/resume/cancel); Fixes: B1 (a server page opened before the first start kept a wrong RCON password, every
  system) and the Linux first-run line. US English check clean. **Still open (F2 in 2.0-OPEN-ITEMS):** the heading still says 1.2.0 and
  the draft has nothing on Career, Skin Studio, Tactics' Career side, friends, co-op, voices, the overlay, bot memory or the coach.
- **rollback-c12.ps1 fixed (coordinator's OK, 02:55):** its stop line only matched F:\ls-dev\*, but c12 runs from
  S:\ls-agents\integration\inst-c12, so a rollback would have left the c12 app running. Now `F:\ls-dev\* or S:\ls-agents\integration\*`
  (+ a header line); backup F:\ls-dev\rollback-c12.ps1.bak-c13; parser 0 errors; a list-only check shows it would stop PID 61196
  (inst-c12's exe); -DryRun "everything it needs is there; it would remove 0 added files". Not run.
- **F: freed 31 -> 139.5 GB** (F:\ls-dev\c13\freef.ps1, log freef.log): inst-0818, -2aff, -4894, -6329, -9406, -9dec, -c7, -c8, -c9, -cf3a,
  -d35f, -e25d, -e85a, dist-120new/-a53c/-prodtest, c7-appdir, c8-appdir(2), target-120lf (34.7 GB; c11's package target, nothing uses
  it). Each node_modules junction unlinked first (rmdir, no /s), C:\Users\jameson\Loner-Strike\app\ui\node_modules intact (115 entries).
  Kept: inst-c10 (rollback-c11 needs it), inst-c11, every backup and rollback script. **rollback-c10 and older can't run now** (their
  inst-c9/c8/... are gone).

### c13 gates (PC, LF tree F:\ls-dev\wt-120lf synced from the Mac with synclf2.sh)
- **Text checks:** i18n-rust --check, i18n-game-to-app --check, i18n-check, us-english, botchat-lint 0 errors / 133 warnings,
  check-no-server-exec OK; help-pages-check 7 GM_HELP_TITLE problems (be, bg, gr, jp, ko, kz, mn) = c12's tree exactly (c12's line above
  named only 4); mod-files-check the 3 known TURBObasebuilder sqlFile.inl lines.
- **Plugins** 36/37 clean (gungame's old warning); **install-built 152: 105 clean / 47 warn / 0 fail**; **tsc 0** (g13a.ps1).
- **cargo** (gn13.cmd, S:\ls-agents\integration\target-gn, on cc15beeca): **2142 passed, only the 5 known** (pyrandom x2,
  wad_list_tricks, wads_beside_the_project, export_carries_own_includes); **mcp_route_coverage passes**; every_question_shows...,
  areas_cover..., what_agents_may_do... pass; career_plan_files / career_bench_files pass. (The later commits are CSS and site only.)
- **Editor features' own proofs, rerun on the merged tree** (F:\ls-dev\c13\proofs13.ps1, the test binary copied, game copy
  S:\ls-agents\integration\hl13, SDHLT 1.3.1; outputs S:\ls-agents\integration\p13): terrain real_compile_of_a_terrain_map de_ls_hills
  2,060 brushes, no leak, planes 5,317 (16.2%), clipnodes 6,500 (19.8%), worldleaves 1,096, faces 2,379 (branch: 5,317 / 6,505 / 1,096 /
  2,381); surf real_compile_of_the_surf_test_map surf_lsramp 0 seams / 38 exact joints vs surf_lsramp_bad 38 / 0; parity
  real_compile_editor_parity portalleafs 52 -> 2 (leaves 53 -> 39), the profile's switches echoed, texlights mean 0.0 -> 105.5, the 7
  compiler-only entities left out; switches_match_the_installed_compiler + compiler_fgd_matches_the_compiler pass; insights
  bots_try_a_real_map on ls_outpost (hidden native HLDS 127.0.0.1 -nomaster sv_lan 1): **Timings** mid T 3.1 s knife / 3.5 s AK (771 u),
  CT 3.0 / 3.3 s; T spawn -> CT spawn 6.5 / 7.4 s (1,632 u) = the branch's; nav 835 u / 1,777 u; Try it with bots 4 rounds (T 2 / CT 2,
  avg 49 s), 34 kills, 1 stuck spot, 7 hot spots, one "re-teach" warning (fresh app folder).
- **Editor Playwright** (S:\ls-agents\integration\ed13\pwed13.ps1: serve_tools_dev from the test binary over hl13 + Vite 5493, Playwright's
  Chromium 1254): editor-terrain, editor-ramp, editor-parity (1-9, and 10 with LS_PARITY_MAPS and the compiled maps), editor-ux **8/8**
  after the rail fix (small x3 failed before it), large + small: all pass; editor-insights **4/4** in an app folder without SDHLT (its
  "Try it with bots" test expects no compiler; parity's needs SDHLT in the app folder: run them in separate folders, both are right);
  editor-coverage commands + keys **264/264** (chromium), editor-coverage-panels **18/18** after the fix; the rail diagnostic
  (tests/zz-c13-rail.spec.ts, PC tree only, not in the repo).
- **Playwright fake suites** (pw.c13fake = c12's list, Edge, LS_API closed): **886 passed**, 84 skipped, 12 failed = deck.spec x12 (needs the
  fake app, as in c12) -> pw.c13deck **12/12**; walkthroughs **75/75**; website **24/24** after 18c2a0a3e (first run 22/2: the two
  reference checks above).
- **Rerun on the merged head 20fe8d605 (after aispeed):** text checks the same; plugins 36/37, install-built 152 105/47/0, tsc 0
  (gates13b.cmd; first run's logs kept as F:\ls-dev\c13\first-*); **cargo 2143 passed, only the 5 known**, mcp_route_coverage + the 3 MCP
  question tests + career_plan/bench_files pass; Playwright fake **886 passed / 84 skipped / 12 failed = deck x12** (extras.spec with
  aispeed's card line passes), deck **12/12**, walkthroughs **75/75**, website **24/24**. Editor specs and proofs not rerun: aispeed
  touched no editor, tools or site file (git diff 18c2a0a3e..20fe8d605 on those paths is empty).
- **Package S:\ls-agents\integration\inst-c13** (F:\ls-dev\c13\inst13.cmd, src = git -c core.autocrlf=true archive of **20fe8d605**,
  SOURCE.txt; UI build 0, cargo 0 in target-gn, INST13END 0): **exe sha256 F1F725689A34**; ls-voice + ls-voice-vk from bv13 (this cut's
  source), ls-intent(-vk)/ls-tts(-vk) c10's (unchanged). **F:\ls-dev\install-c13.ps1 -Check: "ready: tester running=True outdated=[]"**
  (brain F:\ls-dev\brain-cut12b.dll BFF8B6BB832D, unchanged from c12 until the Death Race c13 brain lands; it checks ls-voice-vk too; stop
  line matches F:\ls-dev\* and S:\ls-agents\integration\*). F:\ls-dev\rollback-c13.ps1 (-> c12: inst-c12 exe C1F6D172C463, brain
  BFF8B6BB832D, plugins from backup-c13.txt's backup) parses clean; its -DryRun needs the backup the install makes. F:\ls-dev\devexe-c13.cmd
  = devexe-c12 with inst-c13. **NOT installed.**
- **Stand-in person gate** (person13.cmd = person12 + HKCU\Software\Valve\Half-Life exported before / compared after; upd13.ps1 lays c13
  plugins amxx123/amxx123c + brain-cut12b over the gate's copies; LS_LOCAL_VOICE=1). First run (pre-aispeed plugins, 03:32-04:48): dust2 nights
  PASS (scrim picks 32/32 voices 10, match 19/19 voices 11, TEAMCHECK, LO3 1/2/3), co-op PASS (picks 29, voices 9); stopped after co-op
  for the merged head. **Rerun on the merged head** (aispeed plugins rebuilt; 04:59-06:4x; nights/co-op/coach on 20fe8d605's code, de_inferno
  compiled after winfix's sync = 70b7ae409): **de_dust2 nights PASS** (Quick play era-book picks 2/2; scrim picks 32/32 voices 12; match
  19/19 voices 12; TEAMCHECK PASS, LO3 1/2/3), **co-op PASS** (picks 19, voices 7, TEAMCHECK, LO3), **coach PASS** (review on de_dust2,
  5 rounds, notes + tips), **de_inferno nights PASS** (QP picks 2/2; scrim 32/32 voices 12; match 22/22 voices 21); HLREG same.
- **NSIS release bundle (coordinator: build now, install test on testbench_windows later):** S:\ls-agents\integration\rel13 (src = autocrlf
  archive of **70b7ae409**, rel13.ps1 = release.yml's Windows job minus signing/updater): ls-voice (static CRT, /O2) and ls-voice-vk
  (Vulkan, Ninja, static CRT) built from this source; ls-intent(-vk)/ls-tts(-vk)/playitd from winbench's c13 release build (sources
  unchanged); dumpbin: none of the six needs the VC runtime; Linux server helpers are NOT-BUILT.txt placeholders (CI builds them);
  own node_modules (npm ci, no junction). **S:\ls-agents\integration\rel13\target\release\bundle\nsis\Loner-Strike_1.1.0_x64-setup.exe
  110,197,999 B, sha256 AD3A887E76C24EFBDC0A1F278AAF25F230BC43C562D155922D53FCF6D33181B4** (version string still 1.1.0: the bump is a
  release call). Install / 1.1.0 upgrade / uninstall with and without data: on testbench_windows when the coordinator switches the VMs.
- **Voice gate (aispeed's bench, coordinator's ask: voice orders + spoken questions, timed, acks said vs typed)** - F:\ls-dev\c13\vg13.ps1,
  c13v.json: aibench.py/analyze.py + standin.py copied to S:\ls-agents\integration\aibench (the repo's voiceclient.py imports standin.py
  from its own folder: scripts/ai-latency has no standin.py, a bench-harness gap), a copy of aispeed's bench server (aisrv) with the c13
  plugins (amxx123: gm_botchat/gm_botvoice/gm_extras rebuilt together) and brain BFF8B6BB832D, hidden, 127.0.0.1 -nomaster sv_lan 1,
  15 bots; ls-voice-vk (this cut's build, Whisper small on the card); AI Conversation Light v5 on llama.cpp's Vulkan build -ngl all;
  ls-intent-vk and ls-tts-vk = the installed c12 app's running helpers (read only, as aispeed did; unchanged in c13). Plan: 14 orders
  (6 recorded voice, 8 typed lines) + 8 questions (4 recorded, 4 typed) between two warm-ups. (Run 1 was void: my chat port 27791 was
  the bench's fixed chat proxy port, the proxy fed itself.) **Run 2 (07:14-07:25, S:\ls-agents\integration\airuns\c13v, analysis
  F:\ls-dev\c13\vg13.log / vg13.json):** orders heard 14/14, talk end -> text ready 356 ms (p95 438), **-> order understood 506 ms**
  (p95 674), -> a bot moves 951 ms (n=6); **acknowledgements: 9 said on the mic, 0 typed, 5 none** (no ack from the order's bot);
  ack heard median 3,983 ms (p95 6,765; aispeed's order-only run: 1.68 s - here questions run in between and share the live voice
  model). **Questions: heard 8, AI asked 7, replied 7, said out loud 5, typed 1**; talk end -> **answer out loud 1,827 ms** (p95 5,308)
  = aispeed's 1.8 s; reply 232 ms, audio 702 ms. Server 250 fps, CPU 7 %, card 15 % busy (6.4 GB used with the installed app's helpers).
- **Gates after winfix (70b7ae409):** Playwright fake suites (+ winbench-c13.spec in pw.c13fake), deck, walkthroughs, website: see the
  rerun line below; editor (tools dev server over hl13): editor-coverage commands+keys **264/264**, rail 2/2, panels **18/18**,
  editor-insights **4/4** (no-SDHLT app folder), **winbench-c13-editor 4/4** (LS_TEST_GAME = an empty cstrike, S:\ls-agents\integration\nogame).
  **Specs around winfix's number fields** (editor-facesheet, -shapes, -checks, -compile-101, -inspect-copy, studio-timeline-layout,
  studio-types, creatures-qa4, community-creature-kind, creature-picker, creature-send, skin-studio-links; large + small): winfix tree
  53 passed / 23 failed; **the same 23 fail on a pre-winfix baseline** (20fe8d605: tree S:\ls-agents\integration\base13, its own test
  binary in target-base13, Vite with its own cache): creature-picker/-send/community-creature-kind x18 and studio-types:31 small need the
  creature fixtures their headers name (my_runner, jo.ghoul, qa_runner in a scratch game), skin-studio-links:30 x2 (Weapon Studio ->
  Skin Studio, 30 s timeout), editor-facesheet:67 x2 (Alt+right-click: history says "Align texture", test wants "Apply texture and
  alignment"; not checked against c12). So **no failure from winfix**. A first broad sweep of every Studio/creature spec (06:18-07:23)
  was stopped: fixture-less specs time out at 90 s each (studio-cap-edit's 400-node test alone 15 min). **base13 has two junctions**
  (app\ui\node_modules -> the shared folder, app\ui\dist -> F:\ls-dev\wt-120\app\ui\dist): unlink them before removing it; never npm ci there.
- **Playwright fake suites after winfix** (pw.c13fake + winbench-c13.spec.ts): 896 passed / 84 skipped / 14 failed = deck x12 (fake app, run
  apart: **12/12**) + career-ux:87 x2 - its "no game installed ... a slow start" started a career with no game, which winfix's B-W3 now
  stops on purpose (Career says it needs the game, no Start). **0d73313ae** rewrites that test to check the new page ("Career needs the
  game", no "Start your first career"): **2/2**. So **898 passed, deck 12/12, walkthroughs 75/75, website 24/24**; winbench-c13 6/6 in it.
- **The 23 failing specs, fixed (coordinator: 2.0.0 ships with no known failures):** run on a fixture game S:\ls-agents\integration\hl13fx
  (scripts/recheck.mjs specFixtures' recipe, F:\ls-dev\c13\fixgame.ps1: your own my_runner + qa_crawler, jo.ghoul installed by mode-77, Last
  Stand's waves with my_runner, and now [pink_rifle] in weapons.ini - **0a721d88a** adds it to recheck.mjs and skin-studio-links to its
  fixture specs): creature-picker **6/6**, creature-send **6/6**, skin-studio-links **6/6** (fixtures only). community-creature-kind **6/6**
  after an **app fix, 2dd1e4b51**: Creature Studio crashed ("This page didn't load", TypeForm reading hover_range[0] of undefined) on a
  type list without the flier keys - an older server's answer, or the spec's - now every loaded type gets withFlierKeys' defaults.
  editor-facesheet **4/4** after an **app fix, 72e8c8d32**: a quick right-click (the Texture tool's paint) let go before the pointer lock asked
  for on the press was granted; the lock then landed with nobody looking and kept the mouse hidden and frozen, so the next Alt+right-click
  hit nothing (traced with a key/pointer event log: lock=true throughout) - NavCamera's lockChange hands back a lock nobody is looking
  with. studio-types **8/8** after spec fixes (e295980c7: under 1200 px the View menu is in More; a3900cf3b: the 1024 px cast drag folds
  the side panels, which cover the target node). The spec's own header names the fixture each needs.
- **Voice acks (coordinator: the first gate's 5 of 14 without an ack and 3.98 s were not a pass) -> voiceack-120, merged as 5e7936939.**
  c12 on the same bench and script (inst-c12's plugins and ls-voice, CPU llama): far worse (2 said / 2 typed of 14; questions 0 said), so
  not a c13 regression. Root causes, traced: (1) **silent obeys by design**: req_set's say_yes_odds let 10 % (to one bot) / 25 % (to
  everyone) of obeyed orders go unanswered, and an order to everyone had one or two answer; (2) **an answer dropped in a fight**: task_say
  let any line go after two waits while the bot fought - #3, "Guys who can give me an M4", was taken by the order model as drop, the
  bot picked "im broke, ask someone else" and it was dropped (the order-model path only printed "orders took drop", now the whole
  trace); (3) **slow said acks**: gm_botvoice says one line at a time, first come first served, so an ack waited behind spoken answers,
  and live lines (1-4 s each with AI Conversation sharing the card) past gm_botvoice_live_wait were typed; ls-tts's one Mutex isn't fair
  either; (4) **the analyzer**: it took the first trace in a window (the console comes in late), missed typed acks (chat log names cut at
  " | ", a typo'd ack), and counted orders the stand-in gave dead or with no teammate alive.
  **user 2026-12-15: always answer** (coordinator relayed): every obeyed order gets an ack, spoken or typed; in an order to everyone every
  bot that takes it answers; replies kept varied (ack_lately); a refusal stays a refusal (say_no_odds unchanged then: see
  "always say no" below).
  **The branch:** gm_botchat say_yes_odds = 1 (selftest updated), every taker answers a moment apart (0.7-1.4 s), a busy-typing bot answers
  when done, buy/drop/utility answers count as acks (ack_section), an order's answer still goes out after a fight's wait; gm_botvoice
  botvoice_plan(id, text, team, ack): acks go ahead of other waiting lines, and with a line being said or made an ack may use a close pack
  phrase (older callers pass 3 args: unchanged); **ls-tts turns.rs (queueing only: no lines.rs, take_score or protocol change - for
  voicelangs-120)**: the shortest waiting line next, unless one is near its deadline (then earliest deadline), tests 5/5 incl.
  no-starvation; analyze.py fixes (4). Plugins 36/37 clean; botchat-lint 0 errors; ls-tts-vk built (va.ps1, D3081DDF6CFC).
  **Runs** (aispeed's bench, own ls-tts-vk instance, a noisy PC: the voicelangs agent's evalsay ran its own ls-tts-vk, card 30-68 % busy;
  acks counted for orders given alive with a teammate alive): A = c13 as merged, mixed: 11 -> said 4, typed 1, none 6, said median
  2.20 s; B = voiceack, mixed: 8 -> said 6, none 2 (the two the fight fix then covered), 1.71 s; Bo = orders only: 13 -> said 10, typed 2,
  none 1 (a refusal decided silent, "quiet no": refusals keep their odds, asked the coordinator), **1.39 s** (aispeed 1.68 s);
  **B2 = latest, mixed: 11 -> said 7, typed 4, none 0**, said median 2.31 s (one 9.5 s "after the fight" by design), answer out loud 1.65 s.
  **Merged (5e7936939, analyzer follow-up d94707bd2; voiceack tip 0a1c5ca6e).** Merged head: plugins 36/37, install-built 152 105/47/0,
  tsc 0, **cargo 2143 passed, only the 5 known**, MCP coverage + question tests + career files pass. New sidecars (F:\ls-dev\c13\va,
  tts13.ps1 / va.ps1, release.yml's flags, no VC runtime): ls-tts AC8F599FB436, ls-tts-vk D3081DDF6CFC. **Voice gate on the merged
  plugins (run M, mixed): 13 orders owed an ack -> 11 said, 2 typed, 0 none**; said median 2.01 s (p95 3.85; mixed traffic on a shared
  card), understood 367 ms, questions answered out loud 1.89 s. (Bo, orders only: 1.39 s.) analyze.py also takes any bot's line to the
  person as the ack (an order to everyone is answered by whichever taker speaks first; the trace names the first taker).
  **user 2026-12-15: always say no** (coordinator relayed): every heard order gets an answer, a yes or a no, spoken or typed; a
  refusal stays a real refusal (said with its reason, never done), lines varied ("im broke", "nah": 4-22 lines a section, ack_lately).
  voiceack-120 **84ee9c1f5 + f1e44a454**, merged **fb816366f**: say_no_odds = 1 at every level; gone: the "quiet no" in drop_why_not,
  the half-silence in a fight (REQ_BUSY base x0.5) and the busy-typing gate on the main path, the one-refuser / max-nos (0-2) / 60 %
  caps in the group loop, team_poll and the buy plan (each one that won't says why, staggered 0.7-1.4 s like the acks), the busy gates
  and chances on buyfor/drop/custom/whohas/utility refusals (answer_soon waits for typing; the "no grenade" answer keeps a 1.5 s
  same-line guard, was 8 s). ack_section also covers r_whohas_, r_nade_, r_money_, r_favor_ (acks first, kept after a fight's wait).
  Selftest: a no is said at every level (c[1], c[4], c[6]). Plugins 36/37 clean (gungame's known warning), install-built 152 105/47/0,
  tsc 0. **Voice gate (amxx123 from fb816366f, gm_botchat 145AC1505F5A): M3 mixed: 12 orders owed an answer -> 9 said, 3 typed,
  0 none** (5 of them refusals: r_bomb_none, r_req_busy, drop_nogun, drop_broke, r_bomb_none/unknown - all answered), said median
  1.48 s, questions out loud 1.88 s; **Bo3 orders only: 11 -> 9 said, 2 typed, 0 none**, said median 3.11 s (was 1.39 s: more live
  lines than pack ones this run, 50 vs 38, and the analyzer times the named target's line - o_come_dance was first answered by
  another taker at 2.8 s, timed 7.7 s; s_flash's first voice at 0.6 s was the previous order's late "k holding"). The PC's copy of
  analyze.py was the pre-0a1c5ca6e one (counted 3 answered orders as none in M3): synced, both runs read with the current one.
  **The 3.11 s, pinned down (coordinator: time to the first answer from any taker; fix the queue if it floods).** analyze.py (02ba368b7)
  now times each order to its **first answer from any bot** (said or typed; a line typed before the ask is the order before's), and
  the named bot's own answer apart, plus answers an order; vgx.ps1 runs the bench and analyzer from **F:\ls-dev\wt-120lf** (the cut's
  tree, synced by synclf2.sh; the stray va copy is gone from the runner) and logs their hashes. Baseline on fb816366f's plugins
  (amxx123-fb816, gm_botchat 145AC1505F5A), orders only: **Bofb1 2.58 s (1 none), Bofb2 1.75 s (2 none), Bo3 2.77 s**. Causes, traced:
  (1) an order to everyone with every taker and refuser answering put up to 7-11 lines per order on the one-speaker voice and on the
  model, so the first answer and the next order's waited behind them (Bo3: 50 live lines; s_flash's first voice was the order
  before's "k holding"); (2) a model-written ack missed the ack path in ai_finish: no ack priority, typed with the chat's 1.2-3.0 s
  typing time (o_dance_jump 4.9 s); (3) one bot answered one line two or three times ("follow urself", then "1 sec, heard something"
  and "cant, busy" from the retry and the give-up; "im fighting!!" + "later"); (4) a short answer in a fight waited two 2-4 s waits
  (Rno "im fighting!!" 7.7 s, after the next order); (5) "Two of you go mid" with the one mate not free said nothing (the trace now
  says why: afk / typing). **Fixes (voiceack-120 4db9e4d97, 41b6aa91d, 0e6f64c19; merged af776dcfa, 307b94384, 46771b28c):** the
  first answer to a heard line is as before (may be the model's, said live); every later one is still given - a written line that
  gm_botvoice says with a pack phrase (botvoice_plan ack 2, never live) or types; a model-written ack is an ack (priority, quick typing);
  one answer a bot to a heard line (g_LineSerial; news after it - on its way after the fight, gave up, stuck, couldn't reach, brought
  it - still goes, as a later one); an answer to an order of 20 letters or less goes out between shots; an order nobody free could
  take waits for a typing mate (defer_line). Every answer kept. Selftest (gm_botchat_selftest on the bench server, selftest13.py):
  **1106 passed, 0 failed** (new: first/later/one each). Plugins 36/37 clean, install-built 152 105/47/0, tsc 0 (af776dcfa).
  **Runs, orders only, first answer from any taker (none):** fix 1 Bofix1 1.85 s (0), Bofix2 1.89 s (0); + one-a-line/fight
  Bofix3 2.14 s (0), Bofix4 1.76 s (0); **final (gm_botchat 940D6873D29E) Bofix5 2.10 s (0), Bofix6 1.50 s (0)**; said first answers
  1.3-1.7 s, typed ones 2.1-2.8 s (the typing time of the line: "np, take ur time" ~2.5 s, by design). Live lines a run 13-17 (was
  13-27), ls-tts requests 13-17 (was 17-28). **Refusals (gm_botchat_obey 0, orders to everyone): Rno3 11 owed -> 9 said, 2 typed,
  0 none, first answer 1.36 s**; per bot per order at most 1 except one "na im good" / "im good here" pair from one bot (cause
  not traced yet); up to 10 different bots answer one "everyone" order, staggered 0.6-9 s; **0 voice overlaps**
  (one speaker at a time). Left as designed: a crazy order's line comes when the act starts (o_dance_jump 8.4 s once), a long typed
  answer takes its typing time (o_m4 "we save together, next round" 5.9 s).
  **The double "no" (coordinator), traced and fixed (voiceack-120 d9a98382b, f9317efe1; merged 3bcbd6ff1, dcbeba54b):** "na im good"
  to "stack b" then "im good here" was the second line answering the order before ("everybody come to me"): with 6-7 bots answering,
  the stagger (0.8 + n x 1-2 s) put the last refusals 9-14 s out, into the next order. Test-mode lines ([bc] ans/say/stale) then
  showed: the second part of one line in the same breath taken as news ("no" to the come, "after the fight" to the hold); drop_ask
  (a bot asking for a gun) counted as an answer; later refusals of the older order said after the next one. Now: the n-th answer
  is min(n,4) x 0.6-1.1 s + 0.2-0.4 s each after (ans_gap, a team within ~5 s); news only a second after the bot's first answer;
  drop_ask isn't an answer; a later answer (not the first) to an older line is dropped once a newer line is heard, and any queued
  answer to an older line once the bot has answered the newer one; the rest of a line run later ("lets all ... together", "...
  when there") keeps its line (a "now" is a line of its own). Selftest **1107 passed, 0 failed**. Runs (gm_botchat 103FCF6B81AB):
  **Rno7 refusals first answer 1.36 s, Bofix10 orders 1.77 s, 0 none, 0 doubles, 0 answers said to an older line** (stale drops
  3 and 1). Earlier runs this afternoon (Rno6/Bofix9: "ls-tts stopped after 4 s" x5, TTS 2-4 s a line, "0 MB free") were on a
  card the voicelangs2 agent's pack baking shared: **every voice timing 08:27-13:44 was measured with that job on the card**; to
  re-measure in one GPU block under **F:\gpu-lock** (the voicelangs agent's mkdir lock; all my GPU runs take it from now on).
- **Package rebuilt** from **e4979c40a** (inst13.cmd now copies ls-tts/ls-tts-vk from F:\ls-dev\c13\va too): **exe 8232D1AB9840**;
  install-c13.ps1 -Check "ready: tester running=True outdated=[]" (headers updated). Earlier packages this cut: F1F725689A34 (20fe8d605),
  280BF7E51E69 (05a48848e). NOT installed.
- **NSIS bundle rebuilt** from **e4979c40a** (rel13.ps1 now takes ls-tts/ls-tts-vk from this cut's builds): **Loner-Strike_1.1.0_x64-setup.exe
  110,180,924 B, sha256 C5727FE334E6962CED9F5CF59DF7E9F493ED37B4B78C9A1803BEDF16C39F8B5E** (the 70b7ae409 one, AD3A887E76C2, is superseded);
  the six sidecars dumpbin-clean. Install test on testbench_windows: waits for the VM switch.
- **Stand-in person gate on the voiceack-merged plugins** (09:41-11:4x, amxx123 from d94707bd2's plugins, brain BFF8B6BB832D): **de_dust2
  nights PASS** (QP era picks 1/1; scrim 32/32 voices 12; match 19/19 voices 10; TEAMCHECK, LO3), **co-op PASS** (picks 23, voices 11),
  **coach PASS** (review, 6 rounds), **de_inferno nights PASS** (QP 1/1; scrim 32/32 voices 13; match 19/19 voices 9); HLREG same.

## CUT c12 (integration agent, 2026-12-14 20:35-): **INSTALLED on the PC 2026-12-15 01:55-01:58** (pre-approved by the user once green)
- Branch **cut12-120** in ~/loner-strike-120 (off cut11-120 fd1d0847f). Merges in order (`--no-ff`):
  1. bases-120 **a33a91e2b** (gm_botbuild.sma: c11's "the plan's base" block kept after bases' arrayset of g_Act; its g_Act[1] = -1 dropped).
  2. memfix-120 **fe466a5ee** (main.rs Go menu Play group: reviews + Bot memory; App.tsx/store.ts/nav.json: coach's "reviews" kept,
     the old "memory" section gone). 3. linuxsafe-120 **22927197d** after memfix: SERVICE_REV **unit 16**; lsrcon = memfix's header and
     challenge protocol + linuxsafe's password-file fence and stdin command (memfix's later `CMD = argv` line dropped so "-" works);
     rcon.rs exec_quick_input + memfix's exact refusal; remote.rs test = linuxsafe's (the keep.tar put-back test went with sec-120's put-back).
  4. polish-120 **86220ef9f** (styles.css both, AppSettings: both imports, BY_ID agents/accessibility/app/privacy/..., PrivacySection +
     ColorVision; WhyLost: c11's code + the two breadcrumb lines; bots.config + color-vision). 5. deckgrad-120 **00f91bb9e** (DeckSetting
     import, last line of the App panel; deck.spec in bots.config). 6. graduate2-120 **05dc1e591** (CHANGELOG/docs.html/llms-full: "are
     finished" + deckgrad's "fully supported" lines, no beta word). 7. chat5-120 **f8df3d80c** (clean). 8. extras-120 **4f90d2779** (routes.rs:
     basebuilder + memfix botmemory + extras' career line; People.tsx both imports; bot-people.md both sections; styles both).
  9. sec2-120 **16f75c443** (clean; datafile.rs the same). 10. skins2-120 **b3c36a1dc** (servercontent area: polish's left_out + skins2's
     class text; skins2-fake in bots.config). 11. ze-grad2-120 **6e35e9a28**, 12. lstand2-120 **f67ee7062** (clean; replaces lstand-120).
  13. deathrace-120 **e9b7eeed2** (Settings FAMILIES / gamemodes MODE_FAMILIES gm_botbuild_ + deathrace_; modes.ini/ls_modenames ZE
     without (beta) + Death Race). 14. ordersbig back: **5cf1cd8af** = revert of 86d6f0a2c (c9d98e84b; the big model is on the mirror).
  15. flyers-120 **8649913be** (coordinator's add): mcp/tests both; creaturesrv section_key kept + flyers' doc; gm_components: flyers'
     spawner share (air spawners get no walkers while ground ones exist = lstand2's 0ccad4b18 rule, fliers go up to them) with lstand2's comment.
  16. fix2-120 **21dffe602** (23d560cab + a clippy fix; clean) and 17. fix1-120 **cb359a253** (queued during the cut): routes.rs
     /api/career = fix2's line + fix1's transfer-file text, /api/coop/joined fix2's; Scrapbook.tsx: this season's night labelled by fix1's
     nightKind (found by the scrapbook entry's id), a past season's by its kind, plus fix2's "From <season>" line; server.json rewritten.
  **Review fixes (REVIEW-2.0, cutoff 23:45, coordinator):** 18. fix6-120 **fd3f37cae** (plugins; clean), 19. fix4-120 **075109c94**
     (clean), 20. fix3-120 **4a9540ce4**, 21. fix5-120 **92db8abb4** (both: bots.config testMatch unions). **Final head b1149f4f1.**
  The voice pack 2c pin (dfbbe2b5e) was already in c11 (c03f20e40). Ledger-only commits on the branch (451b8132f fix queue,
  29e342115 track A's Death Race entry, this one) are doc-only.
- **After the merges (this cut's own):** f5af5ea1b Death Race maps (below); 8c36ff9ae US spelling (gm_botbuild "neighbours");
  4b0a55b67 no-beta sweep (below); 23b51583c setup: maps/<map>.lsdr only where the game has none (keeps_theirs + test);
  65d8cc29c / 879f6397a / 3bbdd7ab7 AI specs sizes from the pins (big order model was 1,282,439,104, AI Light/Full v4's, voice pack
  52,994,755 vs 2c's 77,340,010) + UI fixtures rewritten; d3d8e0360 Last Stand kit loads again (Defender spot description 283 > 200
  chars since c11's aac8a30cb: the kit was refused, missing from the editor/Studio) + test every_shipped_kit_loads; c578f91b1 lsrcon
  test after the merge (fence swapped for a plain open in the test only; commands on stdin); beb8c2671 standin.py split packets (the
  bases agent's ~/bbase/standin-split.diff); 2d769c6f6 career-league spec reads the season road as seen (polish's cvd-only mark).
- **Death Race maps (user's call: ship seaside unchanged, credit like the other community maps):** deathrace.txt and the catalog part
  name exactly deathrace_simple, deathrace_toronto, deathrace_seaside; the files ship in plugins/game (core setup copies them like br_port
  and ls_lab; LONER_MAPS has the three): each .bsp/.res is the GameBanana download unchanged (downloads' MD5s = GameBanana's: simple
  98835 by fR4gn0tiX! (uploader Maxi605), toronto 98836 by Maxi605 (+ its map text and sound/deathrace_toronto/shortchange.wav; thanks
  ;LeaN, timmycakes, chaosmedia), seaside 459237 by HitoshiiAFK (+ deathrace_seaside.wad, gfx/env/cobble*.tga, models/de_fovartle/*.mdl);
  all CC BY-NC-ND 4.0); bsps byte-identical to the bench's. Navs/.lsv from the Death Race bench (final per track A: seaside 4b7e07c3 /
  3b8a6bd4, toronto bfc7b779 / 6b13a1aa, simple 89cdf63e / eacda69b); **.lsdr** (death memory, f12b6fe3b: seaside 92e4bfee, toronto
  8b41f6f3, simple f5571fea) go in only where the game has none (23b51583c). Credits: CREDITS.md's Death Race table and the catalog
  part's credits text; the part downloads no maps now.
- **No beta anywhere (sweep):** removed - CHANGELOG 1.1 "Linux and the Steam Deck (beta)" (heading + intro) and its Tools line "Out of
  beta ... stay in beta" (now "Finished ... followed in 2.0"); docs/TOOLS-EDITOR.md "(Beta)", docs/notes/EditorCoverage.md title
  "(1.0, Beta)", docs/notes/StudioUXReview.md "the BETA line"; the merge texts (graduate2/deckgrad) written without the word. Checked
  clean: app UI and all 45 locales (no beta/experimental keys; "Beta vet"/"Source beta guy" badges and bot-chat lines are CS lore), MCP
  descriptions, plugins and lang files, catalog, site. Kept on purpose: dated dev logs and 1.0 history (docs/TOOLS-NOTES/-PLAN/-CREW,
  docs/notes/P5, QA4-CORE, Site, ZE.md's dated heading, ReleaseNotes-1.0.0), vendored mods' original authors' comments (shero "REV 1.02
  Beta", zombieplague.ini "(experimental!)", zombie_plague40 "Beta testers", cs_player_models_api "experimental"), test fixtures (aim_beta).
- **Brain ls-120cut12** (~/regamedll-ls120inst) = ls-deathrace-c12 db4430a5 (track A's final Death Race tip) + `--no-ff` ls-grad2-buy
  7fb53a97, tac-retake 978f1e26, ls-lstand2 b10072ec, ls-ze-grad 4cf6b429, ls-hearing a15b8c72 (all clean) + ls-flyers 4c0d1a87
  (52bb7674: cs_bot_ls_modes.cpp - wings / air watch look first, the lane idle only when neither is on; creature.cpp - both cvar
  sets; fliers keep plain style, lurk/flank are ground ways), then **fast-forward to ls-120fix13 53c71439** (8 review findings).
  Defaults in: bot_ls_doctrine 192445, bot_ls_human 3071. **Windows F:\ls-dev\brain-cut12b.dll BFF8B6BB832D** (F:\ls-dev\c12\rgn12b.cmd,
  RGDONE 0; interim 52bb7674 = brain-cut12a 119E4ECF4F8B); **Linux ~/c11ls/cs-c12g.so 8ad76b74478a** (~/int120-c10b, make rc 0; the
  tree isn't git, so its version string says 5.30.0.0-dev; interim cs-c12f a08685408db8).
- **plans-120's three** (ffca953f7, 7c6152bc5, 230e14c49) are in cut11 already as d5ddd133d, 169809853 (+890f3c479, a428e33c6;
  server_exec later ls_brain_now) and c5fbdc209 (later tuned): nothing taken.

### c12 gates
- **Text checks:** i18n-rust (no change) + --check, i18n-game-to-app --check, i18n-check, US English (after 8c36ff9ae), botchat-lint 0 errors /
  133 warnings, check-no-server-exec OK; help-pages-check and mod-files-check fail exactly as c11 (GM_HELP_TITLE jp/ko/kz/mn; TURBObasebuilder sqlFile.inl).
- **Plugins** 36/37 clean (gungame's old warning); **install-built 152** (146 + Death Race's 6): **105 clean / 47 warn / 0 fail**
  (frostnades' client_disconnect warning the new one); **tsc 0**.
- **cargo** (gn12.cmd, S:\ls-agents\integration\target-gn, on 23b51583c): **2020 passed, 8 failed** = the 5 known (pyrandom x2, wad_list_tricks,
  wads_beside_the_project, export_carries_own_includes) + 3 this cut's, all fixed and rerun green (gn12b/gn12c: aispecs 3/3 with the
  fixtures rewritten, lsrcon_keeps_the_challenge, tools::editor::kits 6 incl. fliers_need_airspace + every_shipped_kit_loads):
  aispecs (stale sizes), remote::lsrcon_keeps_the_challenge (memfix's test vs linuxsafe's fence), kits::fliers_need_airspace (the
  Last Stand kit refused since c11). **mcp_route_coverage passes; every_question_shows_what_its_route_acts_on, areas_cover...,
  what_agents_may_do... pass**; career_plan_files / career_bench_files pass. 96 ignored.
- **Playwright** (Edge, LS_API closed): fake suites (c11's list + color-vision, deck, skins2-fake, extras, studio-keys-after-delete)
  **864 passed / 0 failed / 84 skipped** - first run 850/14: deck.spec x12 needs the whole fake app (its header: fake:app), run with
  pw.c12deck.config.ts (tests/fake-app/vite.config.ts) **12/12**; career-league:62 x2 read the hidden cvd-only won/lost mark
  (2d769c6f6, then 14/14); walkthroughs **75/75**; website **24/24**.
- **Order model, big size now on the mirror** (orders12.ps1, c12 test binary serve_updates_dev on 8063, own app folder with the small
  model): picking big -> download 0 -> 100 % in ~40 s, downloaded true, file 1,107,408,736 B sha256 BAC9ED49034F = the pin, settings
  orders_size big, no failed tries; back to small works. (Small run 6 is still **not on the mirror** (404): the launcher keeps it as a
  local test file as in c11 - a release item.)
- **Windows analyze on de_dust2** (navmsg\navan.ps1, native hlds 127.0.0.1 -nomaster sv_lan 1): **3/3** saved, exit 0, 0 crash events on
  brain-cut12a 119E4ECF4F8B (52bb7674).
- **Bench Last Stand, first chain** (before fix6/fix13; c11 = cs-c11b + c11 plugins on srvB, c12 = cs-c12f a08685408db8 (52bb7674) + c12
  plugins on srvA, side by side, Normal, waves held): ls_lab 8: c11 6, c12 7; ls_outpost 8: c11 8, c12 9. Stopped at the ls_lab 12 pair
  for the final chain with the review fixes.
- **Bench Last Stand, final chain** (c11 = cs-c11b + c11 plugins on srvB vs c12 = **cs-c12g 8ad76b74478a (53c71439) + c12 plugins
  b1149f4f1** on srvA, side by side, Normal, ~/lstand/run.sh, outputs ~/lstand/out/c12g_*): ls_lab 8: c11 7, c12 7 (both fell on 8);
  ls_outpost 8: c11 8, c12 8 (both fell on 9); after a pause (23:53-00:28, the Linux app build's rustc held 7 of the bench's 8 GB, load 30;
  runs resumed with a MemAvailable < 600 MB guard that never tripped): ls_lab 12: c11 7, c12 8; ls_outpost 12: c11 8, **c12 held all 10**.
  AMXX errors 0. **Fliers** (fly12.sh, the fliers agent's method on **ls_lab's own air=1 spawners** (no test components file), lst_fliers 1,
  12 bots, Easy, gm_lstsim from wave 12, 25 min, 2 runs side by side; flyan.py): 82 spawned (controller 25 / stukabat 57), engaged within
  20 s 99 %, inside geometry 0 of 3397, removed stuck 0, **killed by bots 95 % of those not swept away** (CREATURES.md bar 96 %), of all
  spawned 65 % (run 1 78 % - bar 77 %; run 2 37 %: 14 still alive when its time cap ended mid-wave), flier share of creature damage 18 %,
  errors 0. Outputs ~/lstand/out/c12g_*, ~/c11ls/fly/c12fly_*.
- **Final head b1149f4f1** (after the review fixes): **cargo 2075 passed, only the 5 known** (gn12f; a run in between on fe9f0795d had
  coop a_friend_without_a_steamid_can_send_it_once fail on its second run on the same machine - the mates store outlives a run: b806ac3a9);
  mcp_route_coverage, the three MCP question/area tests, career_plan_files / career_bench_files pass. **Plugins** 36/37 clean,
  **install-built 152: 105 clean / 47 warn / 0 fail**; **tsc 0**. **Playwright:** fake suites (+ hub-keys, server-moved-links,
  browser-join-restart, weapons-undo-select) **880 passed / 0 failed / 84 skipped** (deck x12 on pw.c12deck **12/12**; career.spec:195
  timed out once at 30 s on the loaded PC, alone **104/104**; career-feel's fake list got `tonight`: a471e5b02); walkthroughs **75/75**;
  website **24/24**. Windows analyze on de_dust2 with **brain-cut12b BFF8B6BB832D: 3/3** saved, exit 0, 0 crash events.
- **Mode regression on the PC** (ord12.mjs = ord11 + regc12/regfx/drinst/drab; c12 test binary serve_updates_dev, zz-upd 127.0.0.1
  -nomaster, 16 bots; old = brain-cut11b, new = c12; stuck = bot-seconds stuck of all, rounds = round ends). **regc12** (c12 plugins,
  new = cut12a 52bb7674): every mode alive, AMXX error logs none.
  | mode / map | c11 brain | c12 |
  |---|---|---|
  | br br_valley | stuck 384/1927, rounds 0, kills 14 | 170/2983, 1, 21 |
  | br_squads br_port | 247/3801, 1, 11 | 283/3756, 1, 12 |
  | laststand ls_outpost | 627/5102 | 514/4835 |
  | laststand ls_lab | 498/4903 | 442/4827 |
  | basebuilder bb_aztec | 158/5115, 0 | 228/5102, 1 |
  | classic de_dust2 | 0/3825, rounds 4, kills 46 | 0/3410, 3, 35 |
  | deathrun deathrun_temple | 356/1711 | 559/2015 (regfx below: 398/2099 vs 259/1759 - noise) |
  | fun fun_allinone | 188/1958, 1, 13 | 284/2764, 3, 37 |
  | ze ze_jurassicpark4, 2 rounds | 2 escapes (1, 2 out) | 2 escapes (3, 2 out) |
  **regfx** (final plugins b1149f4f1, new = **cut12b** 53c71439): classic dust2 0/2947 r3 k38 vs 0/2566 r2 k32; **hns hns_floppytown**
  67/2999 r1 k11 vs 10/3579 r1 k9; deathrun_temple 398/2099 vs 259/1759; ze_jurassicpark4 1 escape vs 2 escapes in 2 rounds; error logs none.
  **Death Race the app's way (drinst):** mode-deathrace marked old in zz-upd's record -> apply-updates installed it: modes.ini line,
  the six plugins compiled, the three maps with bsp/nav/lsv/res/**lsdr** in place (core). 16 bots on cut12b: toronto 2 rounds finished
  (stuck 942/5059), seaside 2 (168/3968), **simple 0 in ~4 min with 16 bots** (most queue "waiting (lane)" at the start). A/B at 10 bots
  (track A's measure) **track A's brain-drace-c12g 7300C323C3BF vs cut12b**: simple 2 rounds 474/3197 vs 1 round 245/2795, toronto 1 / 312
  vs 1 / 435, seaside 2 / 70/3149 vs 2 / 80/3214; error logs none; the same ~4.6 s one-off frame on simple with both. So c12 races like track A's brain; simple at 16 bots is
  the course's start lane (for track A).
- **Stand-in person tests** (person12.cmd, copies updated by upd12.ps1: c12 plugins + brain-cut12b, LS_LOCAL_VOICE=1): **co-op PASS**
  (1-7, TEAMCHECK PASS, LO3 1/2/3, picks 21 / bookPicks 21, voices 14); **coach PASS** (review on de_dust2, 6 rounds); **de_inferno nights
  PASS** (Quick play; scrim picks 32/32 voices 11; match picks 25/25 voices 9). de_dust2 nights: first run hit c11's known quick_play_first
  flake (0 picks in 60 s, PC loaded); the rerun's Quick play picked 3/3 era-book plans.
- **Package S:\ls-agents\integration\inst-c12** (F: was at its 30 GB floor; S:\ls-agents is the OK'd overflow): src = git -c core.autocrlf=true
  archive of **cfb962c88** (= b1149f4f1 + ledger-only commits), SOURCE.txt; F:\ls-dev\c12\inst12.cmd (UI build 0, cargo 0 in
  S:\ls-agents\integration\target-gn, RESOK; sidecars unchanged since c10 -> c10's ls-voice, ls-intent(-vk), ls-tts(-vk)). **exe C1F6D172C463**.
  Scripts F:\ls-dev\install-c12.ps1 (from install-c11: brain-cut12b BFF8B6BB832D, -OldBrain keeps cut11b F0F60977487A, AI Conversation v5
  local files checked by sha256, backup-c12.txt, added-c12.txt, devexe-c12 -> devexe1205, reports the Death Race maps/navs/.lsdr),
  rollback-c12.ps1 (-> c11), devexe-c12.cmd (AI v5 Light/Full local files, the small order model as a local test file - small-2 is
  still 404 on the mirror; the big one comes from the mirror when picked).
- Scripts: Mac scratchpad c12/ (copies); PC F:\ls-dev\c12\* (gn12*.cmd, g12a.ps1 + modadd.tsv/modlist.tsv, rgn12a/b.cmd, pw12*.cmd +
  wt-120lf\app\ui\pw.c12{fake,deck,walk,site}.config.ts, ord12.mjs/gord12.ps1/ord12.cmd (steps regc12, regfx, drinst, drab, drace12),
  orders12.ps1, navan12.cmd, person12.cmd/person12n.cmd/upd12.ps1, inst12.cmd); bench ~/c11ls (gate12/gate12c.sh, fly12.sh,
  bench12*.sh, memguard.sh, flyan.py, cs-c12g.so; srvA now has c12 plugins, srvB c12 too after the fliers runs).
- **Left out / for others:** editor features queued after the cutoff (terrain-120, editor-insights-120, editor-parity-120, surframp-120,
  linuxapp-120): c13 (coordinator). Fix branches' commits after the cutoff tips: c13. Release items, not cut items: foundation.rs pin
  bump (the pinned ls30 brain can't buy custom weapons: graduate2), the small order model (run 6) isn't on the mirror (404), mirror
  cleanup of gm_botvoice-2b.zip once c12's 2c ships, the ZE nav pack upload (ze-grad2), the list service deploy (skins2), chat5's
  smartChat.info in 44 translations, Linux app first run (deckgrad: now linuxapp-120). The 2.0 CHANGELOG draft has no Death Race line.
  For track A: deathrace_simple with 16 bots finishes no round in ~4 min (start lane queue; 10 bots fine).

## CUT c11 (integration agent, 2026-12-13 16:15-): **INSTALLED on the PC 2026-12-13 22:07** (pre-approved by the user once green)
- Branch **cut11-120** in ~/loner-strike-120 (off cut10-120 = test-120 dfcbeaa6b + handover commits). Merges in order (`--no-ff`):
  1. bases-120 **d25f53f93** (the range up to it; the newer fb7389e9c / 32e60ed59 / efcef456a / e500eda0f / 89da154ab are the final
     pass: c12) - clean. 2. ordersbig-120 c9d98e84b - clean, **reverted in 86d6f0a2c** (order model gate below).
  3. lslab-120 d816aa68e: maps.rs LONER_MAPS -> both (ls_aim_range + ls_lab). 4. brport-120 8285e6459: LONER_MAPS -> all five
     (br_port, br_valley, ls_aim_range, ls_lab, ls_outpost); deep_tests.rs our_maps_pass / heavy_view_numbers -> ls_outpost,
     br_valley, ls_lab, br_port. 5. brfix-120 77ab880fb (clean; gm_components + gm_battleroyale built together by the plugin gate).
  6. nav-analyze-app 0fab875da (clean). 7. lstand-120 5290edb9e (LONER_MAPS ours; MapBuilder.md lslab's corrected A/B line + both
     sections) - **reverted in 2ed555b93 with its brain ls-lstand** (Last Stand gate below). 8. career-playbook 95e5983d4, 9. qp-books-120
     6e3541064 (clean). 10. memfix-120 321554ca1 (clean; SERVICE_REV unit 14 is the highest, remote.rs asserts it). 11. coach-120
     42fe5729b: App.tsx (BotMemory + Reviews pages), nav.json (memory + reviews), store.ts (Section "memory" | "reviews", both in
     SECTIONS) -> both. 12. voicepack2-120 ae36b44e0 (clean; pins 2b), then **dfbbe2b5e
     (pin 2c, coordinator's ask) as c03f20e40** - see the voice line below.
  After: 62b73d005 br_port's squads book into tools/tactics/modebooks (6 books; sides test), 9275d0ee3 gate fixes (MCP tactics_read
  names br_port; ls_lab's two z-fighting spots in deep_tests KNOWN), 86d6f0a2c ordersbig out, **5580701ca + 2a602b9e7 nav learning fixes**
  (below), 2ed555b93 lstand out, then the 2c merge. The other HANDOVER-integration.md commits on this branch (other agents' "Queued
  for c12" lines, up to 77c07800a) touch only this file: doc-only, nothing in the package. (0030abbf8 is another agent's handover line: "Queued for c12" memfix fe466a5ee.)
- **Brain ls-120cut11 ac9887df** (~/regamedll-ls120inst) = ls-120cut10 7dc42f1f + nav-analyze-msg 63433b6f (clean). **Windows
  F:\ls-dev\brain-cut11b.dll F0F60977487A** (F:\ls-dev\c11\rgn11b.cmd, 0 errors); **Linux ~/c11ls/cs-c11b.so 8a82f4a0be79**
  (5.30.0.814-ls120c11b, ~/int120-c10b, make rc 0; c10h kept as ~/int120-c10b/cs-c10h.so). The first c11 brain with ls-lstand is branch
  ls-120cut11-withlstand 57f63881 (Windows brain-cut11.dll 85888FD63ACC, Linux ~/c11ls/cs-c11-withlstand.so f40da35b6888): not shipped.
- Not in c11 (c12): Death Race (ls-deathrace-a/b, deathrace-120), the Base Builder final pass after d25f53f93, the tactics retake rows,
  AI Conversation v5, Last Stand defenders; and now lstand-120 + ls-lstand and ordersbig-120 (below).
- Scripts: Mac scratchpad c11/ (copies); PC F:\ls-dev\c11\* (rgn11/11b, g11a.ps1, gn11*.cmd, pw11.cmd + app\ui\pw.c11{fake,walk,site}.config.ts,
  person11*.cmd + upd11.ps1, ord11.mjs + gord11.ps1 (steps regc11, brrep), navlearn11*.ps1, navbig*.ps1 + zz_navan2.sma, orders11.ps1,
  inst22.cmd); bench ~/c11ls (srvA/C = c10 plugins, srvB/D = c11, apply11.sh, lsgate*.sh, gate3.sh, cs-*.so).

### c11 gates
- **Merge notes followed:** server.json regenerated (i18n-rust.py: no change; --check and i18n-game-to-app.py --check pass); SERVICE_REV
  14; br_port.mode.lsp in modebooks (count 5 -> 6); gm_botvoice / gm_simrec / gm_components + gm_battleroyale rebuilt by the gates.
  i18n-check, US English check 0, botchat-lint 0 errors (133 warnings as c10), check-no-server-exec OK. Two checks fail the same on
  test-120 (not this cut's): help-pages-check (GM_HELP_TITLE over 31 bytes in jp/ko/kz/mn) and mod-files-check's 3 TURBObasebuilder
  sqlFile.inl lines (the checker puts `x` for a `%s`: `WHERE %s` with PW_PLAIN, `SET %s\`ipLogin\``; not real SQL errors).
- **Plugins** 36/37 clean (gungame's old warning); **install-built** 146: 100 clean / 46 warn / 0 fail; **tsc 0** (on 2ed555b93 too).
- **cargo** (gn11.cmd, target-gn) on 2ed555b93: **1974 passed + the 5 known** (pyrandom x2: no Python on PATH; wad_list_tricks,
  wads_beside_the_project, export_carries_own_includes: Windows paths/case), 88 ignored. **mcp_route_coverage passes; every_question_
  shows_what_its_route_acts_on, areas_cover..., what_agents_may_do... pass**; career_plan_files / career_bench_files pass. First run
  (62b73d005) had 2 more, both this cut's, fixed in 9275d0ee3: tactics_read_names_every_built_in_mode_book (br_port) and our_maps_pass.
- **Editor Checks (our_maps_pass) with br_port:** br_port 5786 brushes, 7.4 s, notes only (hidden-faces 1, off-grid 101, texture-seam
  97): **pass**. ls_lab pass 2 had 2 real Warnings - z-fighting, a func_wall face on a world brush at (-976 852 88) and (-880 852 88),
  1408 sq u each (brush 1416/1418) - listed in KNOWN for the map's builder (lslab owner).
- **Playwright** (Edge, LS_API closed, own Vite ports): fake suites (c10's list + botmemory + coach-reviews; career-lockermem and
  small-screens in it) **764 passed / 0 failed / 56 skipped**; walkthroughs **75/75**; website **24/24**.
- **Windows analyze on de_dust2** (navmsg\navan.ps1, native hlds 127.0.0.1 -nomaster sv_lan 1): **3/3** saved, exit 0, 0 crash events -
  on the first c11 brain (85888FD63ACC) and again on the final one (F0F60977487A).
- **br_port analyze on the final brain** (navbig2.ps1: shipped nav, 5682 areas, native hlds, below normal, PC at ~96% CPU): 44 min,
  saved, **alive 90 s after the save (the old crash point), 0 crash events**. Same on the first c11 brain (34 min).
- **br_port through the app's nav learning** (c11 test binary serve_updates_dev, own app/servers folders, relearn; the walk makes a
  new 7170-area nav): failed twice, fixed in the app, then **PASS** ("Bots learned br_port", 131 min on the busy PC, nav saved 4.7 MB,
  0 crash events; navlearn11d.log). The two app bugs (nav-analyze-app's area, fixed here as integration):
  1. 5580701ca: the 3-minute "stopped answering" RCON check killed the analysis at 30% of step 1 - the analysis holds the engine
     for minutes between its 10% lines, so RCON goes unanswered; now it's skipped while the analysis's lines keep coming.
  2. 2a602b9e7: the 20-minute "no new line" limit cut it off at 30% too (the 30 -> 40% chunk took 17-20+ min with the hidden server
     at a full core the whole time: CPU sampled each minute, so slow, not hung); now an hour. navs:: 15/15.
- **Order model, big size not on the mirror** (orders11.ps1, the c11 test binary, small model here): picking "big" -> a download that
  gets 404 in seconds, the page goes back to small ("current" small, nothing shown), small still works, one retry wanted (downloads
  watch backs off 1..32 min) - no failed-download loop, but **no clear "not available yet" state**: the size stays offered. So
  **ordersbig-120 is left out of c11** (86d6f0a2c); orders:: tests pass after.
- **Voice pack:** 2b checked first (mirror gm_botvoice-2b.zip 75,619,980 B, sha256 db2a2191...6627 = pin; the person gate's copies on
  pack 1 moved to 2b by themselves and bots spoke pack lines). Then the coordinator's **2c** (voicepack2-120 dfbbe2b5e, pin only + a
  test): mirror gm_botvoice-2c.zip downloaded and hashed: **77,340,010 B, sha256 dd4927d47e25...8899 = the pin**; botvoice:: **28/28**
  (an_install_on_2b_moves_to_2c) + MCP coverage; package rebuilt (no brain/plugin change, no heavy gate rerun). After the install
  both games have **pack.txt 2c** and a fresh gm_botvoice.amxx (the voice agent's 2b in c10 replaced).
- **Stand-in person tests** (person11.cmd/person11b.cmd, LS_LOCAL_VOICE=1, copies updated by upd11.ps1 with c11 plugins + the first c11
  brain; lstand's plugins/brain only act in Last Stand, so these hold for the final build): **co-op PASS** (0-7, TEAMCHECK PASS, LO3
  1/2/3, picks 19 / bookPicks 19, voices 14); **coach PASS** (local_coach_real: Quick play with Coach -> review m1797209756, 3 rounds);
  **de_inferno nights PASS** (Quick play Locked In picks 2/2; scrim 2-9 picks 34/34 voices 11; match 7-5 picks 29/29 voices 20);
  **de_dust2 nights PASS** on the rerun (Quick play 1/1; scrim 2-9 picks 32/32 voices 8; match picks 31/31 voices 20). The first dust2
  run failed in quick_play_first: 0 picks - a pub picks a plan 60% of the time (cs_bot_ls_plans.cpp, bot_ls_plans 1) and the test gets
  about two tries per side in its 60 s, so it fails ~16% of runs by chance (worth a fixed seed or bot_ls_plans 2 in the test).
- **Global "block -1 = shut" (ls-lstand bb3245e5) - checked, then left out with ls-lstand.** Only gm_components sends -1 (standing
  ls_barricade, locked ls_timed_door); our maps have barricades only on ls_lab / ls_outpost (no doors anywhere; BR maps none); BB, ZE,
  co-op and classic don't load gm_components (gm_jail sends block 4 / 0); Studio modes reach it only through gm_components (no shipped
  example uses doors/barricades). Runs (ord11.mjs regc11, zz-upd, 16 bots, c11 plugins, old = cut10h, new = the first c11 brain):
  | mode / map | c10 brain | c11 brain |
  |---|---|---|
  | br br_valley (3 runs) | stuck 70/2166, 57/1860, 277/2479 (6.2%) | 186/3313, 194/3170, 232/2629 (6.7%) |
  | br_squads br_port (3 runs) | 213/3678, 595/3956, 356/3883 (10.1%) | 391/4172, 315/3688, 164/2739 (8.2%) |
  | laststand ls_outpost | stuck 734/5060 | 504/4943 |
  | basebuilder bb_aztec | 271/5086, round 1 | 133/5100, round 1 |
  | classic de_dust2 | 0/3442, kills 44, rounds 3 | 24/3554, kills 50, rounds 3 |
  | ze_jurassicpark4, 2 rounds | 2 escapes (4, 2 out), frames max 146 ms | 2 escapes (4, 2 out), max 138 ms |
  No error logs, alive everywhere: no stranding from the block change outside Last Stand.
- **Last Stand gate** (testbench_ubuntu, native hlds, ~/lstand/run.sh + parse.py/tab.py, outputs ~/lstand/out/c11g_* and c11f_*; pairs
  side by side; Normal; c10 = cut10h + c10 plugins on ls_lab pass 2 and ls_outpost):
  **First run, c10 vs c11 with lstand-120 + ls-lstand:**
  | map, bots | c10: waves held per run | c11 with lstand: waves held |
  |---|---|---|
  | ls_lab 8 | 8, 9, 6 | 3, 7, 7, 4 |
  | ls_outpost 8 | 10, 10 | 4, 8 |
  | ls_lab 12 | 3, 7 | 4, 9 |
  | ls_outpost 12 | 10, 10 | 8, 8 |
  With lstand: fall-backs 8-24 -> 4-8 a stand, perks 6-13 -> 2-9, stuck cuts 0 -> 4-20, hold-spot time up (as designed). ls_outpost
  (no lst_hold markers) held all 10 waves in every c10 run and never with lstand -> **lstand-120 and ls-lstand left out** (2ed555b93;
  brain rebuilt without it). Their 24-bot rows were stopped (not needed for the call). The lstand agent's WSL numbers didn't show this.
  **Final c11 (cut11b + c11 plugins) vs c10** (24 bots side by side; 8/12 bots two c11 runs side by side, against the c10 rows above):
  | map, bots | c10 | c11 final | fall-backs c10 / c11 | frame p50/95/99 c11 |
  |---|---|---|---|---|
  | ls_lab 8 | 8, 9, 6 | 2, 7 | 20, 24, 17 / 8, 18 | 10/11/12-13 |
  | ls_outpost 8 | 10 held, 10 held | 10 held, 8 | 8, 11 / 14, 11 | 11/12/17-18 (load 2.8) |
  | ls_lab 12 | 3, 7 | 7, 7 | 10, 22 / 23, 21 | 11/14/21 |
  | ls_outpost 12 | 10 held, 10 held | 8, 8 | 15, 8 / 14, 13 | 11/18-19/36-38 (load 4.3) |
  | ls_lab 24 | 7, 8 | 8, 8 | 37, 29 / 35, 21 | 11/15/27-28 |
  | ls_outpost 24 | 10 held, 10 held | 10 held, 10 held | 12, 6 / 7, 9 | 10-11/13-15/22-28 |
  AMXX/console errors 0 in every run; bench 0-1. ls_outpost runs the same Last Stand code as c10 in c11 (lslab's gm_laststand
  changes act only on lst_hold markers; brain = c10 + the nav-free reset; map knowledge loads the same): its three falls at wave 9
  came at bench load 2.8-4.3. Two more ls_outpost 12 pairs, c10 and c11 side by side at the same load (load 1-2): **c10 8, 9 vs c11 10 held, 8** -
  the falls were noise; no regression from c11 on ls_outpost (~/lstand/out/c11g_c10_o12_3|4, c11f_o12_3|4).
  ls_lab (new in c11, so no player had it on c10): lslab's raised-hold fall-back (39eda2515/b83195cca) is in; 8 bots is the weak
  spot (2, 7 vs 8, 9, 6 with c10's plugin on the same map) - for the Last Stand / ls_lab owner.
- **Package F:\ls-dev\inst-c11** (src = git -c core.autocrlf=true archive of 62b73d005 + the files changed up to 2a602b9e7 and the 2c
  pin, SOURCE.txt; F:\ls-dev\c11\inst22.cmd: UI build 0, cargo 0, RESOK; sidecars unchanged since c10 -> c10's ls-voice 71DE3DFBCE66,
  ls-intent 2290B73EB817, ls-intent-vk, ls-tts 2B8DC2AF1CF5, ls-tts-vk). **exe 1E8881ABB7F6** (cut11-120 2a602b9e7 + c03f20e40).
  Scripts F:\ls-dev\install-c11.ps1 (from install-c10: brain-cut11b F0F60977487A, -OldBrain keeps cut10h 818497F11600, backup-c11.txt,
  added-c11.txt, devexe-c11 -> devexe1205, reports br_port/ls_lab and the voice pack), rollback-c11.ps1 (-> c10), devexe-c11.cmd (same
  AI/orders env as c10).

## CUT c10 (integration agent, 2026-12-11 ~17:00-): installed 2026-12-12 12:17 (see "Was installed before: c10")
- Branch **cut10-120** in ~/loner-strike-120 (checked out there; test-120 still = cfcf35ba4 until the cut is approved).
  Merges, in order (all `--no-ff`, conflicts resolved as the branch handovers said):
  1. trailfix-120 (whole), 2. careerteams-120 (clean), 3. careerfix-120 (routes.rs /api/career text: both),
  4. lockermem-120: careerfix split the AI reply out of /say into /reply, lockermem read the reply in /say. Now /say keeps the
     line's moments with no reply (from_typed + the model for lines the rules can't place) and /reply's AI answer settles them:
     new `lockermem::after_reply` (an ask he turns down -> refused; a joke he laughed at -> kept), test
     the_reply_after_say_settles_an_ask_and_a_joke; talk.rs/smartchat both sides' functions; LockerTab both (remembered toast + askReply).
  5. careerux-120: routes both, career/coop/settings.json by key, coop.css/week.css both blocks, OverlaySettings careerfix's key
     setting AND careerux's InSettings; Locker room memory got anchor cs-memory + a Career settings menu entry (menu.memory).
  6. career-league-120: as careerux's notes (NewReq level+league, StartOpts both, LeaguePick next to Custom world in step 4,
     LeaguePage early return, Quick start Clan row names the league); the menu line and BrowserTab use divName.
  7. rivalskill-120: profile_db(c, players, personality) with voices' voice_pins and lockermem's people_ini_for/Locker ini;
     custom_tests.rs (league) fixed for profile_db and fixture_files' new personality arg.
  8. practice-120: OUR_PLUGINS gm_botvoice + gm_practice. 9. graduate-120 (+ cherry-pick grad-voice-persona 68ae64485 as
     6d18e9a1a, reviewed: whole-word dad->mom, his/himself->her/herself only for women). 10. studio-export-120 (tools/mod.rs both
     routes, CHANGES both). 11. sec-120 (clean). 12. linuxhost-fix2-120 (incl. linuxhost-fix): sec-120 moved ~/.steam/sdk32 to
     the machine's part (home read-only in the sandbox), so linuxhost-fix's "keep Steam's own steamclient.so" rule now lives
     there; **SERVICE_REV unit 13** (sec 12, linuxhost 11) and sec's assertion updated. 13. linuxvoice-120:
     gamelimits::test_limits passes a uid (sec's Limits::new). 14. onboarding, sidecars (useAiKeepAlive with careerfix's draft;
     talk_reply marks the trial used), sidecars-voice, sidecars-dl, skinfix (app-fakes handle gets the query), walk-play,
     walk-host (AppSettings Downloads + Backup/Storage/Help ids; fake-app vite fileURLToPath + LS_VITE_CACHE), walk-studio,
     ordersbig.
  After the merges: 4902e8f50 liveOff copy (c10 note), 1042672ae server.json regenerated, 5affdb183 the co-op person gate,
  80511dcce/ba64db4b1 compile + MCP LEFT_OUT fixes, 9ff7ff50e weapons spec (graduate's open item), 43d85c947 Settings
  Downloads guard, d19cbb5cf specs follow careerux.
- Coordinator add (~20:40): modeplans-120 eff372785 merged as 642e3045a (59 commits from e7df79e26: mode plans for Hide and Seek,
  Jailbreak, Base Builder, Battle Royale squads; gm_botnav ladders, BN_HURRY / BN_LADDOWN, botnav_route's fifth parameter;
  hns_bot_climb_chase 25). One conflict, mcp/tactics_tools.rs tactics_read: graduate's text + modeplans' which-side-in-each-mode
  sentence. One more balancing commit is still to come from the HNS agent. Brain: cherry-pick 8aa217cf (LsHnsNoFall, the HNS
  ledge guard) -> **ls-120cut10 = 4ac863f2**, Windows F:\ls-dev\brain-cut10b.dll **A5CAF1C64A1C** (rgn10b.cmd), Linux ~/int120-c10b/build/regamedll/cs.so
  **9de1cfb0240d** (5.30.0.814-ls120c10b, make rc 0). install-c10.ps1 now carries brain-cut10b.
  The ZE comparison below ran on b40d2662 (brain-cut10.dll): the cherry-pick touches only ls_plan_mode hns.
- Coordinator add (late 12-11): modeplans-120 dd28fa6b8 / aa78f8be6 / 3c8c8e269 merged clean as **757125cb9** (plan seekers draw the
  climb like everyone; hns_bot_plan_climb_chase, default -1 = hns_bot_climb_chase; Tactics notes). Only hidenseek.sma + a note:
  plugins 36/37 clean; no app file names the new cvar (hns.cfg sets only hns_bot_climb_chase). Brain unchanged (8aa217cf already in
  cut10b). The c10rep HNS repeats ran with the eff372785 hidenseek.amxx (they check the brain's stuck numbers). A possible follow-up:
  the hns_2k12 seeker book (plan file only).
- "The menu moved" card: careerfix 11caab4d6 removed it (component, hook, nav.json text, styles, tests); no other locale had it.
- Mojibake scan over all 598 changed files: 0 new.
- Brain **ls-120cut10 = b40d2662** (~/regamedll-ls120inst) = ls-120cut9 e68adb15 + ls-modeplans 1a333b3b (it carries tac-doctrine with
  cut9 merged in: eab06366) + yard-human 181167bf (conflicts in cs_bot_ls.cpp, _moves.cpp, _weapon.cpp, states/hide.cpp resolved exactly
  as ze-base10 did) + dr-120 869b3ebc (clean) + allinone-ze a0eed7ab (contains allinone-fix 261f80c7) + ls-practice 3d88e518 (build
  lists both cs_bot_ls_human.cpp and cs_bot_ls_prac.cpp; ExecuteCommand air/swim drives + LsPracDrive; P::Flights clock first + popped).
  career-trail 1b83a0ff was already in cut9. ls-modeplans' newer 8aa217cf (HNS no-fall) NOT taken (brief said 1a333b3b).
  Windows F:\ls-dev\brain-cut10.dll sha **28745D6EA51B** (rgn10.cmd in rg120n3, 0 errors); Linux ~/int120-c10b/build/regamedll/cs.so on
  testbench_ubuntu (sha 91b0a43a4129, version 5.30.0.814-ls120c10, user-space toolchain ~/tc, bld.sh).
- Gates on the app (cut10-120):
  - cargo full suite (gn10.cmd, slot): **1939 passed, 5 failed = the 5 known** (pyrandom x2, wad_list_tricks, wads_beside_the_project,
    export_carries_own_includes), 83 ignored. mcp_route_coverage failed once on lockermem's POST /api/coop/friend/forget (never run by
    lockermem: it's ignored) -> LEFT_OUT like the other friend routes, then passes; every_question_shows..., areas_cover...,
    what_agents_may_do... pass. career_plan_files/career_bench_files ok. New test the_reply_after_say_settles_an_ask_and_a_joke passes.
  - tsc 0. Plugins 36/37 clean (gungame's known deprecation warning; gm_practice new), check-no-server-exec OK, botchat-lint 0 errors
    (133 warnings, same as c9), US English check 0.
  - Playwright fake suites (pw.c10fake: bots.config list + share + plugins-share-io + onboarding, Edge, LS_API http://127.0.0.1:9,
    1440 + 1024): 687 passed / 19 failed / 38 skipped. The 19 were specs written before careerux (lockermem, league editor, the
    match-night trail: ported to the menu navigation, d19cbb5cf) and Settings going blank in the fakes (no /api/features): the
    Downloads section now shows its own load error (43d85c947). Rerun of those 5 spec files: **148/148**.
    graduate's 2 weapons specs: studio-weapon-nodes fixed (the canvas draws only nodes in view: __studioAll), weapons-cross-studio:163
    passes with LS_API at a closed port (it only failed when Vite proxied to 8027): 14/14.
  - Old careers and settings (F:\ls-dev\c10\old10.ps1): c9's own test binary (built from a copy of inst-c9\src on S:) made 3 careers
    (one Hardcore/steep, one Real time/Full world) and played 12 nights each on Quick, then changed overlay + notification settings;
    c10's binary read a copy: every career the same (week, fund, nights, players, messages), 6 more nights each saved and read back;
    overlay/prefs/phone settings identical (c10 adds the overlay key fields), notifications identical but the preset, which follows the
    most recently played career (c10 played the Full one last): by design.
  - Linux (testbench_ubuntu): the app's own scripts (print_linux_scripts: run-machine, run-server, service; unit 13, -nomaster +sv_lan 1
    +ip 127.0.0.1): set up in 2 min, Metamod-P 1.21p109 + AMXX 1.10 + ReGameDLL load on Ubuntu 22.04 (the glibc fix), up 8.5 min with
    NRestarts 0 (the watchdog's 210 s kill is gone: the engine answers A2A_PING, not A2S_INFO, and the watchdog takes the ping); then
    the c10 cs.so on it: "ReGameDLL version: 5.30.0.814-ls120c10", up 40+ min, 0 restarts. Removed after (units + folder).
    sec's put_back_on_a_real_machine on c10 code: **PASSED** (broken part way, cut off, whole) with a temporary key (removed from the
    bench and the PC after) on a copy of ~/ord120/srv (the app-made server doesn't answer A2S, which the test uses to see it's up).
  - Playwright main (tools) suite (pw.c10main: every spec but the fake/walk/site/coverage/local-key ones, Edge, 1440 + 1024, against
    serve_tools_dev from the c10 test binary over F:\ls-dev\hlcopy on 8050; F:\ls-dev\c10\main10b.ps1). It first stopped at load:
    tools-focus / editor-budget built paths from a file URL's pathname (/F:/... on Windows) -> 92eaa50ba. Failures were checked against
    a **c9 baseline** (c9's own test binary's serve_tools_dev on 8053 + c9's UI from S:\ls-agents\integration\c9src, c9's specs,
    base9.ps1): failing on c9 too, so not this cut's: asset-import (hlcopy has another agent's qa_crawler type), creatures-qa4,
    editor-compile-101 x2, editor-content, editor-facesheet, editor-ux, navfix-fly, p10 fonts, qa4-t2-fixes, skin-studio-links (its
    "Pink Rifle" lives in F:\ls-dev\skins-game), sound-import, sprite-maker, studio-cap-perf x3, studio-contrast, studio-final-perf,
    studio-types. Not ours: zz-tactics-real.spec.ts (untracked, another agent's file in the PC tree), editor-checks-webkit (WebKit
    only). From this cut and fixed: qa4-core F4 (onboarding's one-page chooser) and studio-tasks:157 (graduate's buy line) ->
    97ca73430, 17/17 rerun. classes-studio:432 failed only under the full run's load (90 s limit): alone 54 s, passes.
    At 1024 (small) also: editor-content:41 and studio-3d:73/105, which fail on c9 at 1024 too (spec10.ps1 -which c9).
  - Editor coverage (pw.c10cov, 306 tests): 281 passed / 5 failed / 20 skipped; c10 changed no editor file. Two were real bugs from
    before c10, fixed in 5540487ab: Paste on Windows landed on the original (the clipboard gives CRLF back, so the editor's own copy
    read as foreign text: no grid-step offset), and the box picking option showed "Touching: {{what}}" (the i18n pass gave the live
    line the option's key). Plus coverage cases for the Hint tool and Hints panel and "Check all shown". Rerun: below.
  - local-key.spec (sec-120's window key, serve_with_local_key on 8051, Edge): 3/3.
  - Editor coverage rerun after 5540487ab (cov10.ps1, its own dev server on 8052): 286 passed / 2 failed / 20 skipped; the 2 (Alt+1
    layout key, Outline panel) had passed in the first run and pass alone: editor-coverage-keys + -panels 117/117 (spec10.ps1).
  - **Full fake suite again on 642e3045a (after all fixes + modeplans; pw10f.cmd, LS_API=http://127.0.0.1:9, Edge): 706 passed,
    0 failed, 38 skipped (16.8 min).**
  - Walkthroughs (pw.c10walk, walk-*.spec, LS_API closed, Edge): 75/75. Website (pw.c10site, site-*.spec, Edge only): 24/24.
  - Visual (F:\ls-dev\c10\shots, c10-shots.spec.ts against the whole fake app, 1440 / 1024 / 1280x800): Career Home, Locker room,
    Team, Career settings (Locker room memory entry), Practice, Settings, the server page (Linux AI & voice), Skin Studio: looked at,
    no page wider than the window; Settings was blank in the fake app (the /api/features fake gap) -> 43d85c947.
  - Person gate (careerteams' scripts/career-night-tests on the app's own path; copies under S:\ls-agents\integration: game and
    coopsrc = F:\ls-coop\srv + c10 plugins (amxx120) + plugins/game + configs/gamemodes + brain-cut10, gm_botvoice in plugins.ini as
    c10's setup writes it, the real voice pack gm_botvoice-1.zip (sha = pack.rs pin); F:\ls-dev\c10\person10.cmd / nights10.cmd):
    - local_nights_real **PASS** (2385 s): Quick play (classic, 15 bots, style 9) saved bot_quota 15 / gm_botstyle 9; scrim1 (person on T
      1 s in): lineup ok CT Basement Heroes = Tester + 4, T Sauna Rush 5, 4-7, night done, TEAMCHECK PASS, LIVE ON 3 restarts 1/2/3
      logged; match w1 (knife, vote, live): lineup ok, 2-7, done, TEAMCHECK PASS, LIVE ON 3 1/2/3, trail 1 line. Voices 0 in that run:
      the copy had no gm_botvoice in plugins.ini yet (fixed, rerun below).
    - local_coop_real (new, 5affdb183 + fixes): coop::nights::start -> the hidden server from coopsrc (127.0.0.1, sv_lan 1, -nomaster,
      a join password), the host's join through servers::launch_join -> the test launcher: host stand-in from 127.0.0.1, friend
      "[bH]Kev" from 127.0.0.2 with the password. First full run: Tester moved T -> CT, LIVE ON 3 1/2/3, trail 4979 lines, 10-6, night
      done, but TEAMCHECK FAIL: the test had made Kev a sixth starter (CT 6 v T 5) and teamcheck didn't know co-op friends. Fixed
      (0ebc2e5dd: Kev takes a bot's place; teamcheck takes "host,friend", counts humans=, fails sides of different sizes); the same
      night's logs then pass the new teamcheck. Rerun: see below.
    - local_coop_real rerun (0ebc2e5dd, real voice pack): **PASS** (702 s): night w1 done 0-7, TEAMCHECK PASS (Tester and [bH]Kev on
      their clan's side, sides 5 v 5), LIVE ON 3 1/2/3, trail 2260 lines, no AMX run time errors. Voices 0: the hidden server loaded the
      pack ("245 voices, 50 lines (231 ways of saying them), 10 bots with a voice of their own") but a bot speaks only to players the
      engine says are listening, and the stand-in never turned voice on: standin.py now sends vmodenable 1 / vban 0 0 0 0 after
      spawning as the game does (eeaa7e245); the nights rerun's match uses it.
    - Reruns with the real pack (nights10.cmd / coop2.cmd, target-pg's test exe run directly): local_nights_real PASS again (scrim 3-8,
      match 5-6, TEAMCHECK PASS both, LO3 1/2/3, trail 3266 / 3154 lines); local_coop_real PASS twice more (0-7, TEAMCHECK PASS, LO3,
      trail 2453). Voices 0 every time. Facts: the pack loads on both servers ("245 voices, 50 lines (231 ways of saying them), 10 bots
      with a voice of their own"); bots chat (34 lines in one co-op night, typed: "hit him", "idk where they were", "how do u even
      aim"); none is one of the pack's 50 phrases, and gm_botvoice only voices a bot chat line the pack has (or a live line, off here).
      Even with gm_botvoice_debug 1 (bots count as listeners) no line was said. So no voice line could be shown on a Career night
      here; worth a person's listen (NEEDS-A-PERSON) or a question to the voices agent whether Career chat should hit the pack more.
      (A port clash cost one nights rerun: two runs at once both took 27150. Runs one at a time since.)
- cargo again after the modeplans merge (gn10b.cmd, its own target S:\ls-agents\integration\target-gn): **1939 passed, 5 known
  failed**, MCP coverage / questions / night files pass. Plugins 36/37 clean, tsc 0.
- Mode regression (harness ord.mjs on F:\ls-dev\tsrv\zz-upd via the c10 test app; prep updated core to c10's; BR.old = brain-cut9,
  BR.new = brain-cut10; new steps regc10 / zec10, backup ord.mjs.bak-c10; surf_ski_2 + nav copied from the Mac's local-fella server
  folder into zz-upd, the PC had no surf map). One run each, 16 bots, alive true everywhere, error logs none:
  | mode / map | cut9 (old) | cut10 (new) |
  |---|---|---|
  | classic de_dust2 300 s | kills 34, rounds 3, stuck 0 | kills 26, rounds 2, stuck 0 |
  | surf surf_ski_2 240 s | kills 52, stuck 155/2879 | kills 56, stuck 0/2621 |
  | zp5 zm_ice_attack3 270 s | kills 17, rounds 3 | kills 7, rounds 2 |
  | hns hns_floppytown 240 s | kills 3, stuck 313/3743, suicides 2 | kills 0, stuck 658/3902, suicides 1 |
  | race he_kart-race 240 s | stuck 1937/4153, 0 rounds | stuck 883/4139, 1 round |
  | br br_valley 300 s | stuck 701/5016 | stuck 1111/5016 |
  | laststand ls_outpost 300 s | stuck 757/5121 | stuck 724/5121 |
  | deathrun deathrun_temple 240 s | stuck 926/1538, suicides 9 | stuck 420/1673, suicides 14 |
  | fun fun_allinone 270 s | kills 32, **suicides 31** | kills 36, **suicides 1** (allinone hurt zones) |
  | scoutz scoutzknivez 240 s | kills 66, rounds 6 | kills 56, rounds 5, stuck 23 |
  Watch: HNS (stuck doubled, 0 kills) and BR (stuck +58%) on single runs; ls-modeplans' newer HNS no-fall 8aa217cf was not in that brain
  (it is in cut10b now).
  Repeats, cut9 vs **cut10b**, 2 more runs each (c10rep, F:\ls-dev\c10\ord-c10c-rep.log; HNS with the eff372785 hidenseek.amxx):
  | | run 1 (cut10) | repeat 1 | repeat 2 |
  |---|---|---|---|
  | HNS hns_floppytown, stuck bot-s (old / new) | 313 / 658 | 243 / 966 | 471 / 855 |
  | HNS stuck spots (old / new) | - | 20 / 42 | 27 / 48 |
  | BR br_valley, stuck bot-s (old / new) | 701 / 1111 | 1428 / 895 | 667 / 873 |
  **HNS: stuck 2-4x on the c10 brain every time, also with 8aa217cf** (kills 0-1 on both; suicides 2/0, 0/0) - for the HNS agent.
  BR: noise (one repeat each way), no clear regression.
- **ZE Jurassic, 10 rounds each (zec10, ze_jurassicpark4, 16 bots, gm_ze_debug 1): cut9 6 escapes / 4 zombie wins; cut10b 1 escape /
  9 zombie wins (7 "all humans infected", 2 time ran out). REGRESSION: c10's brain must not ship as it is.** cut10b also had frame
  stalls (max 4199 ms, 28 frames >100 ms vs 2) and rounds ran long (12950 bot-seconds vs 5433); humans died 22 vs 61 (fewer reach the
  end's trigger_hurt). "Humans out" stays "?" (ze-grad's gm_ze, not in c10, counts them).
  - First try was void: a won escape ends the map and zz-upd's ZE rotation (configs/gamemodes/maps/ze.txt) moved on to
    ze_glacial_facility after two rounds. Now ord10c.cmd / ordbis.cmd hold ze.txt to Jurassic and put it back (F:\ls-dev\c10\ze.txt.bak).
  - Human polish (yard-human's LsHumanMode) is off in ZE by its own gate; ZE doesn't call LsSteer (dr-120's pathfind change).
  - Coordinator: ze-grad was already bisecting tac-doctrine for this gap and now also profiles the cut10b frame stalls (likely
    the real cause). Results of this two-brain bisect are written below as they come; the owning agent fixes, integration rebuilds.
  - Bisect brains built (rgbis.log): brain-bis-cf2a3c76 8A6117507EC5, brain-bis-44598b8b F2A297777819 (checked by strings: only
    44598b8b has dr-120's trace text; both have yard-human + doctrine). Bisect run started 00:13 (ls-c10bz, ord-bis.log).
  - Bisect queued (rgbis.cmd builds brain-bis-cf2a3c76 = cut9+modeplans+yard-human and brain-bis-44598b8b = +dr-120; ordbis.cmd
    runs zec10 with BR_OLD/BR_NEW, which ord.mjs now reads from the environment; backup ord.mjs.bak-c10c). Not yet split:
    9786bb28 allinone-ze (mapio hurt zones, LsSteer) and b40d2662 ls-practice.
  - Bisect STOPPED 12-12 00:15 before its first round ended (coordinator: ze-grad found the stall, dr-120's LsDrLinkJump edge
    search in LsDrPathTick for ZE humans, bot_ls_drtest 4096 removes it; the deathrun agent fixes it on dr-120). ze.txt back to
    the full rotation. **When the dr-120 fix lands: merge it into ls-120cut10, rebuild Windows + Linux, rerun zec10 vs cut9.**
- HNS stuck question (coordinator 12-12): hns_floppytown, cut9 / cut10b / cut10b + bot_ls_drtest 4096 (sent before gm_mode and
  after), two runs each: ord.mjs step hnsdr (BR.newdr, extraK; backup ord.mjs.bak-c10d), F:\ls-dev\c10\ordhns.cmd ->
  ord-hnsdr.log. **Results (757125cb9's hidenseek.amxx, stuck bot-seconds (stuck spots)):**
  | | cut9 | cut10b | cut10b + bot_ls_drtest 4096 |
  |---|---|---|---|
  | run 1 | 140 (8), kills 13 | 295 (15), kills 11 | 270 (15), kills 11 |
  | run 2 | 247 (12), kills 9 | 311 (18), kills 19 | 267 (15), kills 20 |
  **Not the deathrun edge search: drtest 4096 leaves the gap (about 1.3-2x).** With the current plugin kills are 9-19 on every
  brain (0-1 with the 12-08 plugin). Next suspects: modeplans' gm_botnav ladders / HNS ledge guard, yard-human's ungated moves
  edits - for the HNS agent.
- **On brain-cut10c (dr-120 55a7ada0) the HNS gap is gone** (ordc10c.cmd step c10c, 757125cb9's hidenseek.amxx, this cut's plugins):
  | mode / map | cut9 (old) | cut10c (new) |
  |---|---|---|
  | hns_floppytown run 1 | stuck 162/3350, spots 13, kills 18 | stuck 166/2868, spots 8, kills 11 |
  | hns_floppytown run 2 | stuck 207/2931, spots 13, kills 10 | stuck 136/3041, spots 9, kills 15 |
  | deathrun_temple | stuck 603/1801, suicides 57 | stuck 263/1477, suicides 13 |
  | surf_ski_2 | stuck 11/2475, kills 77 | stuck 0/2549, kills 64 |
  | scoutzknivez | stuck 0, kills 51, rounds 4 | stuck 0, kills 60, rounds 6 |
  | classic de_dust2 | stuck 0/3051, kills 30, plants 1 | stuck 11/3042, kills 34, plants 1 |
  **Correction (coordinator, the bisect agent's finding): in HNS 86% of the harness's "stuck" bot-seconds are hiders gm_botnav
  holds still at their spots on purpose (botnav_status 5), tracking hider survival (r 0.82): one 240 s run swings 60-470 on
  any brain. So neither the HNS "regression" above nor cut10c's "fix" means anything for HNS.** Harness fix adopted:
  modeplans' HANDOVER-zz_reg-held.sma (reviewed: held bots skip the stuck count and are reported apart, "(held N)"; still in
  the bot-seconds total; gm_botnav optional through the native filter, botnav_status only called when it's loaded; compiles
  clean) -> F:\ls-dev\zz_reg.sma from ordmb.cmd on (old one: F:\ls-dev\c10\zz_reg.sma.bak), compiled into zz-upd there, so the
  ZE run in progress keeps the plugin it started with. The real gm_botnav hold-creep bug (held hiders creep ~9 u/s and drop off
  ledges) comes as hnshold-120.
  **hnshold-120 d447780f2 merged clean as c6ec60a8a** (gm_botnav: a held bot's movement keys and moves stripped while held, not
  only the jump; only HNS holds). hns_floppytown in band with it (seekers 46%, the HNS agent). Plugins 36/37, install-built 146
  (100/46/0), tsc 0. The mode-book run (ordmb.cmd) lays this cut's amxx120 over zz-upd, so its HNS run has it. Coming: a
  mode-book or setting change to lift hns_2k12's seekers (11% now).
  **hns2k12-120 8921169dc merged clean as 16dc4a4db** (2k12 seekers 11% -> 35% +- 6, floppytown 48-51%, falls <= 0.07: South
  sweep's climber stops; a seekers' plan's climb= 0-100 read by hidenseek.sma, hns_bot_plan_climb_chase wins when not -1; the book
  sets climb=40; format.rs range check; modebooks test). Its agent ran no cargo: here (gtac.cmd, target-gn) tools::tactics 13 passed
  incl. every_mode_book_is_a_good_tactics_file_for_its_mode, every_era_book..., the six format tests; mcp:: 73 passed; MCP route
  coverage passes. Install-built plugins 146 (100/46/0; hidenseek only its two known redefinitions).
  - Found on the way: **zz-upd's hidenseek.amxx was from 12-08**: every HNS run in this cut (regc10, c10rep) used it, not
    modeplans' plugin. The gate amxxlf2.ps1 compiles plugins\ + gungame + gm_simrec only, never mods\hns (the app builds mod
    plugins on the player's machine). Now F:\ls-dev\c10\amxxmods.ps1 compiles mods\**\scripting\*.sma into F:\ls-dev\amxx120m:
    hidenseek.sma at 757125cb9 compiles (2 warnings, both already in eff372785: CsTeams / CsInternalModel redefined); 14 of 141
    clean overall, the rest need includes that aren't in the repo (superheromod, amx_settings_api, fvault, ColorChat...: the
    app's mode install brings them), so that's not a gate yet. hnsdr runs with amxx120m's hidenseek.amxx (old one:
    F:\ls-dev\c10\hidenseek.amxx.bak; the new one stays in zz-upd).
  - **New gate (coordinator 12-12): every plugin a mode/addon install builds**, F:\ls-dev\c10\amxxcat.ps1 (run via qc.cmd ->
    amxxcat.log, outputs F:\ls-dev\amxx120c). The list modlist.tsv is made from catalog/parts/*.json "compile" (146 entries, 16
    parts): src + the entry's own include folder (shero_include, zp5_include, basebuilder_include, kreedz_include, war3ft,
    dice_include) - all vendored under mods/, nothing to download - plus what an install gives every build: the game's
    scripting\include, every vendor's scripting\include, the repo's plugins\scripting\include. Two parts are fetched, not
    vendored: addon-dice (codeload DICE 7a99a9fe) and addon-parachute (gamebanana dl/3154): fetched once into the gate folder
    F:\ls-dev\c10\gateroot, every file's pinned sha256 checked (all ok), Loner-Strike's mods/*-patches applied with patch -p1
    (all clean). (Earlier amxxmods.ps1 compiled every .sma loose and 127 "failed" only for includes: superseded.)
    **Result at 757125cb9: 146 entries, 100 clean, 46 warn, 0 fail.** Warnings: deprecated client_disconnect (most of zp5, shero
    heroes, deathrun, gungame, kreedz, parachute), superheromodnvault strbreak, hidenseek CsTeams/CsInternalModel and soccerjam
    MAX_NAME_LENGTH redefinitions, soccerjam is_amd64_server, war3ft loose indentation, gore/paintball unused symbol, kreedz
    unreachable code. No real compile errors in any shipped mode.
- hns_2k12 seeker book (modeplans-120 f612805c5: docs/notes/books/hns_2k12.lsp + a Tactics line) merged as 92d0c1214. Coming:
  modebooks-120 (off cut10-120: the app ships the proven HNS / Jailbreak / Base Builder / BR books as fallback files; today none).
- **dr-120 55a7ada0 (edge search as a budgeted background job, deathrun only; trace timing) merged into the brain as e088442f**
  (clean). Windows rgn10c.cmd -> brain-cut10c.dll; Linux ~/int120-c10b (5.30.0.814-ls120c10c). To rerun on it: ZE Jurassic vs
  cut9 (10+ rounds, rotation held), the HNS stuck test, regression rows deathrun / surf / scoutz / classic.
  Built: Windows **brain-cut10c.dll 2E47EE045DB9** (rgn10c.cmd), Linux cs.so **a9df870214d0** (5.30.0.814-ls120c10c, rc 0).
  install-c10.ps1 now carries brain-cut10c (-Check: ready). Runs on it: F:\ls-dev\c10\ordc10c.cmd (step c10c: HNS x2, deathrun,
  surf, scoutz, classic, cut9 vs cut10c with this cut's plugins; then zec10 Jurassic 10 rounds, rotation held) ->
  ord-c10c-move.log, ord-c10c-ze.log.
- bases-120 2ccebe96a (14 commits incl. ee98df985's BBS_* lines in every language) merged clean as **3d61e65b1**. Plugins 36/37,
  install-built plugins gate 146: 100 clean / 46 warn / 0 fail (mode-basebuilder's 5 build). mod-files-check: the 3 known
  basebuilder sqlFile.inl problems (from test-120, per the coordinator). An inferno-only follow-up will come.
- skinfix-120 04c2559e3 (Skin Studio's approved layout, AUDIT.md 1c) merged clean as **25f8fc0ce** (UI + specs only). Its two
  backend specs against the real Rust backend (F:\ls-dev\c10\skinspec.cmd: spec10.ps1 -exe2, a copy of target-gn's current test
  exe in F:\ls-dev\c10\skinexe, serve_tools_dev over hlcopy, Edge, 1440x900): first 3/4, the recolor -> apply -> revert -> delete
  test failing twice in the spec, not the app; fixed on cut10-120:
  - 26f0879dc + 1f35c080f: `saved.getByText("In game")` was a substring match, and the new main button "Put in game" has the
    words, so after Take out the count stayed 1. The mark is the end of the skin's muted line ("AK-47 · In game"):
    getByText(/\u00b7 In game$/).
  - d418d1a3e: opening a skin (Edit) closes Your skins at the end of open(); skinsList read aria-expanded before that and didn't
    reopen it, so the menu opened in a drawer about to close. The spec waits for aria-expanded="false" first.
  **skin-studio + skin-stickers: 4/4.** (For the skinfix agent: both fixes are in the spec only.)
- serverhdr-120 ce1f2239d (server page header) merged clean as **2b354bda6**. files-update.spec (not run by its agent) +
  server-sections + skin-studio-fake on the fake suites' setup (pw.c10hdr.config.ts, port 5251, LS_API closed, Edge, 1440 and
  1024): **42 passed, 4 skipped, 0 failed.** The Vite port trap (specs reusing a server on 5247): every c10 gate config starts its
  own Vite on its own port with --strictPort and reuseExistingServer: false, so a taken port fails the run instead of testing
  another tree. Coming: pickers-120.
- studioprop-120 14601c3b5 (147ca4294 + 35af76860 + the spec; UI only) merged clean as **a69183923**. studio-proposals.spec
  on the walk setup (pw.c10prop.config.ts, port 5252, LS_API closed): **3/3**. The six against the real Rust test server
  (propspec.cmd -> spec-prop.log; target-gn's current exe): creatures-qa4, creature-send, creature-picker,
  creature-preview-switch, studio-testinplay, sim-report: **14 passed, 3 skipped (sim-report's: no report in hlcopy), 1 failed:
  creatures-qa4:68 "Waves start from Last Stand's own lineup" - no "zombie" column header: the same test fails the same way on
  c9 (pw9b.log) and in c10's first main suite (pwm.log), so it is hlcopy's Last Stand data, not studioprop.**
- modebooks-120 7d0dadb20 (bd9854de4 + its test: 5 proven mode books as maps/<map>.mode.lsp - hns_floppytown, hns_2k12,
  jail_rehab, bb_aztec, br_valley; gm_tactics sets bot_ls_plans_fallback "mode" on such a map; gm_battleroyale / gm_botbuild
  read the file through ls_plans.inc; a person's own maps/<map>.lsp wins) merged as **39dc2f11f**. Not clean against this
  branch (the era books came in since its trial): setup/core.rs core-configs -> both blocks (era books for PROVEN, then the
  mode books and the release of one no longer shipped; modebooks::is_book_file matches only .mode.lsp, so era files are never
  released); setup/mod.rs core hash -> era::BOOKS chained with modebooks::BOOKS; mcp/tests.rs -> both tests. The two share
  bot_ls_plans_fallback on different maps (era: de_, mode: hns/jail/bb/br). Floppytown pair check passed (seekers 44% +- 6
  with both books, band 30-55%): both ship; its notes 720a4a0dd (Tactics.md only) merged as 7fa2b5cef.
  Gates after it: plugins 36/37, install-built plugins 146 (100/46/0), tsc 0, **cargo 1945 passed + the 5 known failed**, MCP
  coverage / questions / night files pass (gn10d.cmd). Mode books on the throwaway server: ordmb.cmd (step mbook) after the ZE run.
- cargo after bases + both era-book merges (gn10c.cmd, target-gn): **1943 passed, the 5 known failed**, MCP coverage / questions /
  night files pass. tsc 0. Plugins 36/37.
- Person gate b (person10b.cmd): Quick play on Locked In: era files written, **QPBOOK style=5 file=era picks=1 bookPicks=1**
  ("Bootman pistol fake to long A", a dust2 era-book plan). **Nights on de_dust2 (brain-cut10c, this cut's plugins): LOCAL NIGHTS
  PASS** - scrim 4-7, TEAMCHECK PASS, LO3 1/2/3, trail 3247, **picks 32, bookPicks 32**; match 1-7, TEAMCHECK PASS, LO3 1/2/3,
  trail 2399, **picks 21, bookPicks 21** (every pick a plan of the era book: "2-3 split A", "compLexity anti-eco 1-2-2", "Pistol
  long A", "CSS pistol 2-2-1"...). Voices 0 / **1**: the first spoken pack line on a Career night ("[NS]radiator says 'oneb'
  (pack, 0.5 s), heard by 8"); still only a pack phrase that bot chat happened to say - voicefix-120 is what makes Career talk.
- **tac-doctrine 0e7c247b (bot_ls_doctrine default 12221) NOT merged yet: the scope check failed.** Every doctrine path
  (LsDoctrineTick's T/CT parts, LsDoctrineNades, EcoNade, PopFlash, CtSave, NoSave, Deadline, ExitKill, the retake ones) goes
  through LsDoctrineOn(bit) = the cvar bit && TheCSBots() && CSGameRules() && GetScenario() == SCENARIO_DEFUSE_BOMB (plus
  LsWeaponModeOn() exits in Tick / PopFlash / Nades). That is "a bomb map", not "classic / match": ZE, ZP, HNS, deathrun and
  surf maps have no bomb, so it's off there, but every other mode on a de_ map gets it - CSDM, Gun Game (bot_deathmatch),
  War3, SuperHero, paintball (gm_nobomb), the one-gun modes, a scripted ls_mode or a Studio mode on de_dust2. yard-human's
  LsHumanMode() (cs_bot_ls_human.cpp) is the scope asked for: LsFight, bomb or hostage scenario, LsModeKind classic stock /
  custom, not solo / LsModeActs / HNS / race / ride / soccer / deathrun / ZP / ZE / free-for-all, no bot_deathmatch,
  gm_weapons, gm_nobomb, bot_ls_surf or bot_ls_deathrun. Suggested one-line fix for the playbook agent, in LsDoctrineOn:
  `&& TheCSBots()->GetScenario() == CCSBotManager::SCENARIO_DEFUSE_BOMB && LsHumanMode();` Waiting for the coordinator.
  **Fixed: tac-doctrine 8399f098** (LsDoctrineMode, a port of LsHumanMode - same tests, kept separate against a duplicate symbol;
  LsDoctrineOn = bit && bomb scenario && LsDoctrineMode(); "LS_DOCTRINE on|off <map> (switches N)" logged when it changes, so
  two maps alike in a row log once) with 0e7c247b's default 12221, reviewed and merged as **ls-120cut10 8b865840**. Windows
  build check: brain-cut10d.dll **B8763B43BD7E** (rgn10d.cmd; not yet the c10 brain: the deathrun agent's ZE gate fix comes
  first, then rebuild Windows + Linux and rerun the bot rows, ZE Jurassic and classic dust2 first). The playbook agent proves
  doctrine on/off across classic, CSDM, gungame and match on dust2. Order AI: 3e8fd6066 + 4c8c204dc already in; BIG unfilled.
- **ZE fixes (coordinator 12-12):** brain **ze-grad-c10 e01e7cc9** (on ls-120cut9: 0994a0d8 swim up when out of air, all modes;
  e01e7cc9 ZE fence drive, bot_ls_ze_fence 1; 4 files, 55 lines) merged clean as **ls-120cut10 0c3008ec**; ze-grad's
  d782c45d / 1f5ecb05 / e25f7945 are not in (checked). App **ze-grad-120 a3f2c776c** (gm_ze rescue centered where the map's end
  chain was set off; the round's end line counts humans out) merged clean as **cut10-120 cb79faec0**. Plugins 36/37, install-
  built 146 (100/46/0), tsc 0. Windows build check **brain-cut10e.dll E1F357025D35** (rgn10e.cmd: cut10 + doctrine 8399f098 +
  ze-grad-c10). Still to come before the c10 brain: the deathrun agent's ZE gate fix; then Windows + Linux rebuild and the bot
  rows (ZE Jurassic with humans out now counted, classic dust2 first). ZE keeps its beta label (moon, Army Escape).
  Pending on ze-grad-c10 (NOT merged until the ZE agent confirms its numbers, ~2.5 h, incl. a classic dust2 pairs check):
  704e139e (unstack skips ZE pass-through pairs), 3bc12458 (ZE water below a hatch counts as a way), b6dce7d4 (LsTeamPlayMode:
  pairs + hostage holds/rushes classic-only; ZE was read as hostage rounds). They go in with the deathrun ZE gate fix.
- **THE c10 BRAIN: ls-120cut10 4245535c** = 0c3008ec + **dr-120 7e004d53** (Zombie Escape on a verbatim copy of cut9's gap code,
  cs_bot_ls_deathrun_ze9.inl with Z9 names, LsZe9Mode; deathrun keeps dr-120's; deathrun agent: Jurassic 89% escapes vs cut9 90%,
  temple 41%, death 82%, egypt 43%) as 23b66340 (clean) + **ze-grad-c10 b6dce7d4** (704e139e, 3bc12458, b6dce7d4; the ZE agent still
  measuring, its dust2 pairs result not in its notes yet: by the code LsTeamPlayMode passes classic dust2 - bomb scenario, classic
  mode kind, none of the excluded modes - so pairs form there) as 4245535c, one conflict: cs_bot_ls_snipe.cpp declarations -> both
  (LsDrDeadlySpot/drtest externs + LsZePass); the unstack reads right (ZE: still by velocity as cut9, pass-through pairs skipped).
  Contains tac-doctrine 8399f098 (12221, classic-only), dr-120 55a7ada0 + 7e004d53, ze-grad-c10 0994a0d8 e01e7cc9 704e139e 3bc12458
  b6dce7d4, 8aa217cf (as 4ac863f2, LsHnsNoFall checked). **Windows brain-cut10f.dll DB97057DB7B6** (rgn10f.cmd); Linux
  ~/int120-c10b/build/regamedll/cs.so **533afe754d1a** (5.30.0.814-ls120c10f, make rc 0). install-c10.ps1 carries brain-cut10f (-Check: ready).
  - The cut9 vs cut10c ZE run was stopped as superseded (cut9 5 escapes in 12 rounds by then; old gm_ze, no humans-out count).
  - Final runs: F:\ls-dev\c10\ordfinal.cmd (ls-c10fin): zz_reg held counter compiled in, this cut's plugins, BR_NEW cut10f: mbook,
    then c10c rows (HNS x2, deathrun temple, surf, scoutz, classic dust2), then ZE Jurassic 20 rounds each with humans out ->
    ord-final-rows.log, ord-final-ze.log (FINALEND). Person gate on it: person10c.cmd both (copies get cut10f) -> person-c.log,
    person-nights4.log, person-coop4.log.
  - **Mode books on cut10f (step mbook):** hns_floppytown **picks 2, bookPicks 2** (T "Spread roofs", CT "Two up top"); the held
    counter works (stuck 0 of 2839 bot-seconds, held 417). br_valley: no picks and no game at all (0 kills, 0 round ends): plain
    "br" is solo (br.cfg br_squad 1; the book is a squads plan) and br.cfg puts br_wait_human 1 back at load, so the setting sent
    after load left the game waiting. Again as BR squads: step mbbr (gm_mode br_squads br_valley, then br_wait_human 0, bot_ls_plans 2,
    sv_restartround 1; counts gm_battleroyale's "LS_PLAN squads plan=" lines against the book) via ordbr.cmd after ordfinal ->
    ord-mbbr.log (MBBREND).
  - **Final rows, cut9 vs cut10f** (ordfinal, step c10c; zz_reg with held apart; amxx120 at 7a20a557d incl. the gm_botnav hold
    fix; hidenseek from amxx120c, before 8921169dc):
    | mode / map | cut9 (old) | cut10f (new) |
    |---|---|---|
    | hns_floppytown run 1 | stuck 0/3142 (held 665), kills 22 | **stuck 749/3308 (held 942), spots 11**, kills 6 |
    | hns_floppytown run 2 | stuck 0/3215 (held 856), kills 19 | **stuck 145/2804 (held 618), spots 6**, kills 12 |
    | deathrun_temple | stuck 855/1629, suicides 25 | stuck 210/2046, suicides 12 |
    | surf_ski_2 | stuck 66/1402, kills 16 | stuck 0/2835, kills 72 |
    | scoutzknivez | stuck 0, kills 55 | stuck 0, kills 60 |
    | classic de_dust2 | (ord-final-rows.log) | |
    **HNS with held hiders apart: cut10f has real stuck time, cut9 none.** All of it seekers (team 2) in Hunt, several high above
    their goal (at 732 -1574 549 -> goal 720 -1312 -224; -411 -325 165 -> 1100 -700 -224; -39 -1185 -187 -> 710 -1684 513):
    looks like the HNS ledge guard (8aa217cf LsHnsNoFall) refusing a drop the path means - for the HNS agent
    (F:\ls-dev\tmp\regz-hns-new.txt has the second run's STUCK lines).
  - **Person gate on cut10f (person10c both): LOCAL NIGHTS PASS.** QPBOOK style 5: picks 2, bookPicks 2 ("Pistol long A", "Rival
    pistol cat stack"); scrim 2-10, TEAMCHECK PASS, LO3 1/2/3, trail 3252, picks 32 / bookPicks 32, voices 0; match 7-4, TEAMCHECK
    PASS, LO3 1/2/3, trail 3384, picks 30 / bookPicks 30, **voices 2**. Co-op: person-coop4.log.
- Era tactics books (coordinator 12-12):
  - career-playbook 9bbefb207 merged as **cff16e2cf**. Conflicts: catalog/funmaps.json -> core-maps' (cut10's) file whole (only
    the _note differed; career-playbook's b4640e49d entries are core-maps' already); gm_scrim plugin_end -> both (the night's
    result write, then the round time put back); plans.ts withoutGroup -> cut10's (any group number, not 1-5: raised limits);
    playbook.rs places -> cut10's spot(..,"T") + ctmid: None; career/mod.rs -> cut10's plan_files_why / plan_places / plans_check
    structure (the Match night page's "why no plans") with career-playbook's `kind` threaded in: plan_files(.., kind) and
    plan_files_why(.., kind) compute playbook::tier_of(division, kind) and set at.ctmid = known_ctmid(map); every caller passes
    &n.kind (fixture / map checks "match", as career-playbook's season.rs does).
  - qp-books-120 0709875ff merged as **21ec38d1d**: plans.ts again cut10's; mcp/tests.rs both tests kept.
  - Two PROVEN lists, both ["de_dust2"]: career/playbook.rs (Career) and tools/tactics/era.rs (Quick play / setup). Worth one
    source later (for the playbook agent).
  - Brain: tac-doctrine 294e65dc (its tip), e9718bd4, dc32089b, 399e7fea all in ls-120cut10 already: nothing to add.
  - Person gate grows (86b784e5e, localrun.rs): night_lines counts the brain's `LS_PLAN pick` lines in the game logs and how many
    name a plan of the map's era book ("picks", "bookPicks"); a PROVEN map's night must have bookPicks > 0. quick_play_first takes
    LS_LOCAL_QP_STYLE (default 9; the gate runs 5 Locked In), writes the era books beside the maps as setup core-configs does,
    and requires maps/<map>.era.lsp there and a pick from the book (QPBOOK line). Runner F:\ls-dev\c10\person10b.cmd (copies
    updated by upd10.ps1: this cut's plugins + overlays + amxx120c's mode plugins + brain-cut10c, no /MIR so the real voice pack
    and cfg fixes stay) -> person-nights3.log, person-b.log.
  - **Frame stalls found (ze-grad agent, 2026-12-11 ~23:50 PC): dr-120's deathrun edge-jump search, `LsDrLinkJump`, run
    for ZE humans. Owner: the deathrun agent (dr-120).** ls_perf spike log on ze_jurassicpark4:
    - cut10b (A5CAF1C64A1C) frames of 2.5-4.2 s, all in UpdatePathMovement -> LsDrPathTick; cut9's worst 118 ms.
    - Profiling build (branch `ze-prof` = cut10 + ls_perf sections, not for merge): LsDrPathTick 4184 ms, GapJumpVec 4064,
      GroundBelow 1655.
    - The cause: LsDrPathTick calls LsDrLinkJump (cs_bot_ls_deathrun.cpp ~5113). The first time a path uses a gap link, it runs
      the whole edge search (9 seeds x 2 passes x EdgeJumps, many jump simulations) inside one bot think. It's cached per link,
      but each new link costs seconds.
    - Why ZE: LsDrJumps() is true in ZE on navs whose repairs were indexed (`LsZeOn() && s_zeIndexed`).
    - New since cut9: eada7d85 (+eefc1ebc, 6d2eb8d6).
    - Confirmed: cut10b with `bot_ls_drtest 4096` (skips it) had 0 frames over 300 ms in the same minutes where the profiling
      build had 28 (worst 4.5 s).
    - Fix direction: precompute at nav load or spread under a frame budget, and decide whether ZE should run it at all.
    - Result: cut10b + `bot_ls_drtest 4096`, 30 Jurassic rounds: 0 frames over 300 ms, but 9 escapes and 0/30 rounds with 3+
      humans out (cut9 45% +-11). The stall isn't the whole regression; it is behavioral too.
    - Traced cut10b (drtest 4096) vs cut9, 2 rounds each (F:\ls-ze\res\T-c10b-trace, T-cut9-trace), as shares of human trace rows:
      - Humans alive for half as long: 7624 rows against 14529.
      - New in ZE: "deathrun: a hole ahead" 1.4% (104 rows, about a minute of human time) and "deathrun: goes for the hole" 5;
        cut9 has no deathrun reasons. That's LsDrPathTick (cs_bot_ls_deathrun.cpp ~5517): at a drop on the path with no gap jump
        found, it holds the human at the edge in 0.3 s holds for 8-12 s before "goes for the hole". Jurassic's route has drops a ZE
        human is meant to take, and each one parks the humans while zombies catch up.
      - Everything else that rose was a reaction to zombies being closer, all of it already in cut9: "zp: reloading while
        covered" 5.3% vs 1.3%, "someone running at it" 4.1% vs 0.3%, the pistol 2.5% vs 0.7%, "ze: covering the others" 1.7% vs
        0.1%.
      - Rides were hardly reached: "ride: on board" 0.2% vs 2.8%, "ride: to the stop" 0.4% vs 1.9%.
    - For the deathrun agent: keep dr-120's path-tick holds (holes, floors, doors, teleports) out of ZE; ZE should get cut9's tick.
      Then I rerun Jurassic, at least 20 rounds against cut9.
    - (deathrun agent, 2026-12-12 03:05) Both dr-120 fixes are in: **dr-120 7e004d53** (local; also merged into dr-c10try a2953f56).
      55a7ada0: the edge search never runs in a think (frame-budgeted job; deathrun only). 7e004d53: ZE runs cut9's own gap code
      exactly (cs_bot_ls_deathrun_ze9.inl, generated from cut9's file; ZE's nav repair, path tick, gap jumps, drive), so no dr-120
      path-tick behavior reaches ZE humans. My check (16 bots, Jurassic held): escapes 25/28 d36 vs 26/29 cut9, worst frame 158 vs
      189 ms. Please rerun your 20+ Jurassic rounds with your humans-out count on a brain with dr-120 7e004d53, no drtest needed.
  - ze-grad's tac-doctrine / yard-human bisect (Jurassic, bot_ls_human 0, 20 rounds per arm; rounds with 3+ humans out):
    cut9 45% +-11, +tac-doctrine 55% +-11, +yard-human 50% +-11, +both 35% +-11 (humans out per round 3.2 / 3.2 / 2.9 / 1.7,
    +-0.4-0.6). Neither branch causes the cut10b drop; only the two together show a weak, about 2-SE dip.
- **Install on hold (coordinator, 2026-12-11 evening): the user waits for the voice fix.** Two more pieces join c10 before the final
  rebuild: voicefix-120 (AI/voice warm-up, Career voices: common chat mapped to pack phrases and/or a new pack version, the "talk vs
  type" slider, per-bot mic habits; a new pack upload needs the user's OK, the coordinator handles it) and the HNS agent's last
  modeplans-120 balancing commit. When both land: merge, rerun cargo + MCP, the Bots/Career Playwright specs, the person gate
  (needs spoken lines on a Career night: voices > 0), rebuild inst-c10, report. Still no install without the coordinator's go.
- **voicefix (coordinator 12-12): voicefix-gate f6a79d34f** (voicefix-120 ed79ac6b4 on cut10 642e3045a, merged by the voice agent
  with 12 conflicts; notes ~/loner-strike-sim/MERGE-voicefix-c10.md) merged onto cut10-120 clean as **15b475540**. Checked: every
  PlayerFile literal on cut10 since 642e3045a uses ..Default::default() (the new `mic` field), nothing sets the four removed cvars
  (gm_botvoice_p, gm_botvoice_mics, gm_botvoice_replace, gm_botvoice_live_p). Plugins 36/37, install-built 146 (100/46/0), tsc 0.
- de_inferno proven: qp-books-120 cf93576d2 (c8c8a347f) and career-playbook c71c17121 (d1dfea026), both clean; both PROVEN lists
  ["de_dust2", "de_inferno"]. tac-doctrine stays 8399f098.
- **Era books proven per side (coordinator 12-12):** qp-books-120 8aa2e5b8d (f1cc586a8) and career-playbook 3dd9f2b66 (935bd2670),
  both clean: PROVEN is now (map, T, CT) - dust2, inferno, cbble both sides; nuke and train T only (Quick play: an unproven side
  plays plain bots, setup writes era::proven_text; Career: the style's template playbook). The person gate's code followed
  (eed78e75a: proven_text, find the map in the list). Tests (gtac2.cmd, target-gn): tools::tactics 13 passed, **career:: 254
  passed**, setup:: 38 passed + the 2 known pyrandom failures, mcp:: 73 passed, MCP route coverage passes.
  Then train's re-weighted CT book passed (nuke CT stays off): qp-books-120 f5bcaf65b (c3b2c8171) + career-playbook 7979186d7
  (409611de7), clean; PROVEN = dust2, inferno, cbble, train both sides + nuke T. Tests again (gtac3.cmd): tactics 13, career 254,
  setup 38 + the 2 known, mcp 73, coverage: all pass.
- **gm_botstyle fallback (d60475e65):** gamemodes.sma apply_ls_cvars read gm_botstyle straight - gm_humanbots' cvar, so with that
  plugin not loaded it read 0 ("Original") and switched the brain off silently. A missing one now counts as 1 (brain on) and
  logs once ("gm_botstyle isn't registered (gm_humanbots not loaded?): the bot brain stays on, as style 1"). Plugins 36/37.
- (HANDOVER-orders.md has 31 uncommitted lines in this checkout that aren't integration's: left as they are, not committed.)
- **Co-op nights played without plans (found by the person gate's book check, there since the co-op gate began: every co-op
  trail line "noplan")** - fixed in **7659c4259**: coop/nights.rs added plans=1 only to the text files' list, but the night's
  career_match.ini is a staged file (`bin`) written over the text ones on the hidden server, so gm_scrim never pointed the brain
  at the plan files. Now plans=1 / knows=1 go into the staged match file. (For the co-op / careerteams agent.)
- Gates on d1dfea026 + 7659c4259: full cargo gn10e.cmd (gn5.log, tn5*.log); fake suites pw10f.cmd (Bots/Career/...); person gate
  person10d.cmd both (LS_LOCAL_VOICE=1, brain-cut10f, this cut's plugins: dust2 nights person-nights5.log, co-op person-coop5.log,
  then de_inferno nights with Quick play Locked In person-inferno.log; person-d.log).
- Results on d1dfea026 + 7659c4259: **cargo 1952 passed + the 5 known failed**, MCP coverage / questions / night files pass (gn10e);
  **fake suites 720 passed, 40 skipped, 0 failed** (pw10f: Bots, Career, ...). Person gate person10d: **void** - every game the
  test started (Quick play 04:26:16, the inferno Quick play 04:35:46) logged `UDP_OpenSocket: port: 27150 bind: WSAEADDRINUSE`:
  something else held 27150, the stand-in joined that one, the test's own server logged nothing (0 picks, the co-op night had no
  result). Nothing holds 27150 now; rerun as person10e.cmd with the port's owner logged before each part (port.ps1).
- **Person gate on cut10g + voicefix (person10e, LS_LOCAL_VOICE=1; 27150 free at each start): nights PASS** - Quick play Locked In
  picks 2 / bookPicks 2 ("Project_kr pistol mid-heavy", "Project_kr: squeeze B"); scrim 2-9, TEAMCHECK PASS, LO3 1/2/3, trail 3043,
  picks 34 / bookPicks 34, **voices 13**; match 0-7, TEAMCHECK PASS, LO3, trail 2112, picks 19 / bookPicks 19, **voices 12** (0-2
  before voicefix). Lines like "[NS]clamp (mic sometimes) says 'mid lit' (pack heslow, 0.7 s), heard by 8", "'planted a'
  (pack planting)", "'wtf move dude' (pack what)": chat lines matched onto pack phrases (the near matches).
  **Co-op PASS with the plans fix (7659c4259):** 2-7, TEAMCHECK PASS, LO3 1/2/3, trail 3512, **picks 23 / bookPicks 23** (0 before:
  the trail said noplan), **voices 8**. **de_inferno PASS** (person-inferno2.log): Quick play Locked In wrote inferno's era file and
  picked from it (picks 1 / bookPicks 1, "mousesports pistol 4 halls"); scrim 5-6, TEAMCHECK PASS, LO3, trail 3239, picks 36 /
  bookPicks 36, voices 10; match 0-7, TEAMCHECK PASS, LO3, trail 2499, picks 19 / bookPicks 19, voices 14.
- **Final ZE comparison (ordfinal, ze_jurassicpark4, rotation held, gm_ze with humans out):**
  - cut9, 20 rounds: **7 escapes / 13 zombie wins**; humans out at the end of the escapes 2, 7, 2, 1, 1, 2, 1: **1 round of 20 with
    3+ humans out**; 237 suicides (the end's trigger_hurt), frames max 136 ms, 2 over 100 ms.
  - cut10f, 9 clean rounds (07:21-08:55): **6 escapes / 3 zombie wins**; humans out 3, 6, 1, 2, 1, 1: **2 rounds of 9 with 3+ out**.
  - **Mix-up:** the queued BR/HNS runner's waiter timed out (5.5 h) while ordfinal still ran and started it anyway: a second harness
    switched the server to BR squads at 08:54:57. Both stopped; nothing after 08:54:57 counted. My waiters now only start on the
    previous task's end, never on a time-out. Remainder: ordrest.cmd (ls-c10rest): ZE 11 more rounds on the final brain cut10h (its
    ZE code is cut10f's) -> ord-ze-rest.log, then mbbr + hnsfin -> ord-mbbr.log (RESTEND).
  - **cut10h, 11 rounds: 6 escapes / 5 zombie wins**, humans out 2, 2, 6, 1, 1, 1 (1 of 11 with 3+); frames max 180 ms, 2 over 100 ms.
  - **Totals, 20 rounds each: cut9 7 escapes, 1 round with 3+ humans out; c10 (cut10f 9 + cut10h 11) 12 escapes, 3 rounds with 3+
    out.** The c10 brain doesn't regress ZE on Jurassic (it escapes more), and the stalls are gone (180 ms worst frame vs 4.2 s).
- **BR squads mode book (step mbbr, cut10h): PASS** - gm_battleroyale picked the br_valley book's squads plan both times ("Spread
  drops", 8 groups, 4 squads), "LS_PLAN squads fight ... planned=16 on_route=11"; kills 6, stuck 458/3274.
- **THE FINAL c10 BRAIN: ls-120cut10 7dc42f1f** = 4a7110f4 (crashfix) + **hnsledge-c10 c59b2041** (from ls-modeplans 6dd1b4dd, HNS
  only: the ledge guard refused walls, held roof-ladder descents, disagreed with the path on 40+ drops, read ladder feet as drops;
  HNS agent: stuck 117 -> 51 a run, kills 12, seeker falls 0.17 a round, seekers 45% on 2k12 / 58% floppytown with the books; it
  says there was no real cut9 -> cut10 HNS regression, noise), merged clean. **Windows brain-cut10h.dll 818497F11600** (rgn10h.cmd);
  **Linux cs.so 95d52a11bfb9** (5.30.0.814-ls120c10h, make rc 0, no errors). install-c10.ps1 carries brain-cut10h (-Check: ready).
  **Quit check on it: Windows 3/3 exit 0x00000000, no crash events (quit10h.log); Linux 3/3 exit 0, no kernel segfault lines.** zz-upd's hns.cfg replaced by the
  shipped one (had no hns_bot_climb_chase / hns_bot_stealth_lit; old one F:\ls-dev\c10\hns.cfg.zz-upd.bak). Queued after the ZE
  run: ordbr.cmd -> mbbr (BR squads book) + hnsfin (cut9 vs cut10h, floppytown + 2k12, x2) -> ord-mbbr.log. Quit check on cut10h:
  quit10h.log.
- **crashfix-120 9e7614ce** (LsWatchdogStop at GameShutdown: vectored handler removed, previous unhandled-exception filter back, the
  watchdog thread ended and holding a DLL reference it drops with FreeLibraryAndExitThread; Linux: previous signal handlers back,
  the thread joined) merged clean as **ls-120cut10 4a7110f4**. **Windows brain-cut10g.dll 489D8746C3CF** (rgn10g.cmd), **Linux
  cs.so 6bdf05effa21** (5.30.0.814-ls120c10g, compiled clean first time, make rc 0).
  - Quit test, Linux (bench, own copy ~/int120-c10q of ~/int120/srv; 8 bots on de_dust2, 127.0.0.1, -nomaster, sv_lan 1, quit by
    rcon after 45 s): the copy's own cs.so (ls120, a3a896b72749) 3/3 and **cut10g 3/3: exit 0, no kernel segfault lines** (the one
    "crash" line in each log is "Using breakpad crash handler").
  - Quit test, Windows (quit10.ps1, own copy S:\ls-agents\integration\quitsrv of coopsrc, port 27199): first two tries void (the
    copy's configs set their own rcon password, then lsrcon.cfg is rewritten at start: the quit never arrived, servers killed);
    rcon kept being refused even with the copy's configs holding this run's password (cause not found), so the quit now comes from
    the server itself: zz_quit.sma (integration only, in quitsrv) runs "quit" 45 s after the map starts - the same command.
    **Result: cut10f 3/3 and cut10g 3/3 exit 0x00000000, no Application-log crash events (1000/1001/1005).** The old brain
    doesn't crash here either: the user's crash needs Steam's SteamAPI_Shutdown exception in hl.exe (a client), which a dedicated
    server doesn't do, so this shows cut10g quits clean, not the fix itself (that's the investigation agent's debugger proof).
- **pickers-120 d3e5cf2d2 (the last app piece) merged clean as a95f3a799** (mode picker search + Recently played; compact Bot style panel
  by difficulty, skill meters, keyboard). BOT_STYLE_SKILL covers all 11 styles; useBotFriends() callers fine with the optional flag;
  play-pickers.spec.ts added to pw.c10fake. Gates (pw12.cmd): **tsc 0; fake suites 728 passed, 0 failed, 48 skipped** (play-pickers
  ran); **walkthroughs 75/75; website 24/24.**
- **Final package (inst-c10) rebuild:** inst-c10\src synced from eeaa7e245 to a95f3a799 (192 changed files, none deleted or renamed;
  spot-checked by CRLF hash: nights.rs, Play.tsx, gamemodes.sma match), SOURCE.txt updated. Sidecars: only app\voice-agent changed
  since the last package (voicefix: game.rs, main.rs, mic.rs) -> ls-voice rebuilt (side11.cmd; the old one kept as
  F:\ls-dev\c10\ls-voice-c10a.exe, A703E0C7EE22); ls-intent / ls-intent-vk / ls-tts / ls-tts-vk unchanged. inst21.cmd starts only
  when that build ends with VOICEREL 0. Brain: brain-cut10h 818497F11600 (install-c10.ps1).
  **Built:** ls-voice **71DE3DFBCE66** (tests 34/34); inst21.cmd: UI build 0, cargo "Finished" 4m24s, resources RESOK, INST21END 0 ->
  **F:\ls-dev\inst-c10\target\debug\loner-strike.exe 2F1F5AC21B49** (12-12 10:31) with ls-voice 71DE3DFBCE66, ls-intent
  2290B73EB817, ls-tts 2B8DC2AF1CF5 beside it. `install-c10.ps1 -Check`: "ready: tester running=True outdated=[]".
- **Final HNS rows (hnsfin, cut9 vs cut10h, shipped hns.cfg, held hiders apart):** floppytown stuck 44 / 21 and 925 / 242, kills 6 / 14
  and 5 / 12; 2k12 stuck 0 / 13 and 10 / 25, kills 13 / 9 and 22 / 13. No regression. Error logs none.

## c10 FINAL GATE SUMMARY (2026-12-12 ~11:30)
- App **cut10-120 = test-120** (fast-forwarded locally, nothing pushed); brain **ls-120cut10 7dc42f1f**.
- **cargo** 1952 passed + the 5 known environment failures (after voicefix); later tactics 13 / career 254 / setup 38 (+2 known) /
  mcp 73 / MCP route coverage all pass on the per-side books. **tsc 0.** **Plugins** 36/37 (gungame's old warning); **install-built
  plugins** 146: 100 clean, 46 warn, 0 fail.
- **Playwright** (LS_API closed, own Vite ports): fake suites 728 passed / 0 failed / 48 skipped; walkthroughs 75/75; website 24/24;
  Skin Studio real-backend 4/4; studioprop 3/3 + real-backend 14/1 (the 1 = creatures-qa4:68, the same on c9); main suite earlier:
  only c9-baseline failures.
- **Person gate** (stand-in on the app's real path): dust2 nights PASS with bots speaking (13 / 12 lines), every pick from the era
  book; co-op PASS with its plans (23/23) and 8 lines; de_inferno nights PASS (36/36, 19/19, 10 / 14 lines); Quick play Locked In
  writes and plays the era file.
- **Brain rows:** ZE Jurassic 20 rounds each - cut9 7 escapes (1 with 3+ out), c10 12 (3 with 3+ out), stalls gone; deathrun, surf,
  scoutz, classic no regression; HNS no regression; mode books used (HNS floppytown 2/2, BR squads 2/2).
- **Quit (crashfix):** Windows and Linux 3/3 clean exits on the final brain (a dedicated server can't reproduce the hl.exe crash).
- **Old saves / settings** load (c9 careers, overlay, prefs, phone). **Linux** app-made server starts and stays up; put-back proven.
- pickers-120 e15774964 (Bot style panel fits short windows, opens upward when roomier, no skill bars, BOT_STYLE_GROUP) merged
  clean as e6660b91f: tsc 0; play-page, play-maps, nav-hubs, play-pickers 72 passed / 0 failed / 16 skipped (pw.c10pk, port 5253);
  inst-c10 rebuilt UI-only (inst21: UIEND 0, RESOK, INST21END 0).
- **Installer ready:** inst-c10 exe **95997071944B** (12-12 12:12; was 2F1F5AC21B49), brain-cut10h 818497F11600 (Linux cs.so 95d52a11bfb9), ls-voice 71DE3DFBCE66;
  install-c10.ps1 -Check ready; rollback-c10.ps1 -> c9. **NOT installed: waits for the coordinator's go.**
- Open for the owners: the c10 brain release still needs the foundation.rs pin bump (user's OK); two PROVEN lists (Career / Quick
  play) could be one; ZE stays beta (moon, Army Escape).

- Package and scripts (NOT installed; the coordinator asks the user):
  - F:\ls-dev\inst-c10: src = git -c core.autocrlf=true archive of d19cbb5cf + the files changed up to eeaa7e245 (SOURCE.txt), built by
    F:\ls-dev\c10\inst21.cmd (copy of inst20: ls-tts resources dir, sidecars from F:\ls-dev\c10), exe 69D4207526D3. **Needs one
    more rebuild** for the modeplans merge (642e3045a+) and the HNS agent's last balancing commit: sync the changed files into
    inst-c10\src (git diff -z --name-only <SOURCE commit> HEAD | xargs -0 git -c core.autocrlf=true archive HEAD -- | ssh ... tar -x;
    zsh doesn't word-split a $list: the first try archived nothing) and run inst21.cmd through mk10.ps1.
  - Sidecars rebuilt from c10's sources (sidecars-120 changed them: ls-intent --parent-stdin, ls-voice's server watch, ls-tts TEST
    lines/--measure): F:\ls-dev\c10\ls-intent.exe 2290B73EB817 (tests 1/1), ls-intent-vk.exe 26C7E9C5C34E, ls-voice.exe
    A703E0C7EE22 (tests 34/34) (side10.cmd), ls-tts.exe 2B8DC2AF1CF5 (tests 10/10) and ls-tts-vk.exe 1F124C7CD493 (tts10.ps1, in
    S:\ls-agents\integration\tts-agent with qwentts copied from the voices agent's checkout). c9's copies in F:\ls-dev untouched.
  - F:\ls-dev\install-c10.ps1 (made from install-c9: backup -> backup-c10.txt, app + tester + Play, brain-cut10b A5CAF1C64A1C,
    -OldBrain keeps cut9 055B89FBEB4A, added-c10.txt, devexe-c10 -> devexe1205; checks ls-tts too). **sec-120's window key**: the c10
    app answers only its own window, so every API call after the swap goes through F:\ls-dev\c10\appapi.mjs (CDP on the launcher's
    debugging port 9222: the call runs as the page's own fetch; body via LS_APPAPI_BODY because PowerShell 5.1 strips quotes in
    arguments). Proven with bridge10.ps1 against serve_with_local_key + a headless Edge: plain request 403, GET and POST through the
    bridge 200. `install-c10.ps1 -Check`: "ready: tester running=True outdated=[]".
  - F:\ls-dev\rollback-c10.ps1 -> cfcf35ba4 + brain 055B89FBEB4A (c9), needs inst-c9 and backup-c10.txt (-DryRun: "not installed
    yet" until c10 is in); rollback-c9.ps1 -DryRun still OK. F:\ls-dev\devexe-c10.cmd (inst-c10, same AI/orders env as c9).

## Queued for c11 (taken into the c11 cut: see CUT c11 at the top for what went in and what was left out)
- **Era playbooks (playbook agent, final):** app **qp-books-120 6e3541064** (Quick play: Locked In/Gods pro era books, Matchmaking +
  LAN party Main-level, beside the maps as maps/<map>.era.lsp / .era-main.lsp, only proven sides; MCP + style notes) and
  **career-playbook 95e5983d4** (Career: research books by style/year, simpler in Open/Main, pools by year, 1:45 round time,
  gm_scrim_last, dust2 CT mid hold; only proven sides, the rest on the template playbook). Brain: **tac-doctrine 8399f098**
  (doctrine default 12221, classic-mode gate, bot_ls_plans_fallback, 5 groups/128 plans/64 lines). Cargo green on both tips
  (146 career + 7 tactics; 8 tactics + MCP bot-style note). Pass rule: a side's book may not do worse than plain bots by more
  than 5 points at 120 rounds per arm. Proven both sides: dust2, inferno, cbble, nuke, train, aztec, tuscan, dust, cpl_mill,
  clan1_mill, mirage, forge, contra, prodigy; T only: piranesi, russka; CT only: cpl_strike, cpl_fire. Details:
  ~/loner-strike-bench/tactics-research/HANDOVER-playbook.md.
- **coach-120 (the coach for Play games, off test-120 dfcbeaa6b): 78c78e51e, 49b7dbe42, 0d22b7e9a, 42fe5729b.** Quick play gets a
  Coach switch (off by default, Classic only); a Classic game started from Play is recorded by gm_simrec (+localinfo ls_coach, that start
  only) and becomes a review in Play > Match reviews when the map ends: Career's coach engine in a Play voice (career/coach.rs Voice;
  Career's words unchanged, tested), deaths/trades/grenades/buys per round, swing rounds, tips, Replay links. Recordings: newest 15
  under 300 MB, reviews 40. **Merge notes:** gm_simrec.sma changed (rebuilds once in games and hidden servers; no traces in the
  person's own game; new E lines gear/throw/plan/mapend, H 7th field) - replay.rs Hit.nade; recorder_in_game skips the install when
  already built; career/recordings.rs to_trim/plain_name_of shared; career coach_nav; why.plansPicked/planOurs when no practice record;
  "elim" as an end reason; Replay source labels "Career night"/"Match review"; WhyLost uses views/career/coachKit.tsx. New section
  "reviews" (hubs, store, macOS Go menu), routes /api/coach..., MCP coach_reviews/coach_review/coach_set (delete asks), AREAS entry;
  app_api::api_launch is pub(crate) for the test. **Gate:** cargo coach + MCP coverage pass; full suite 1959/5 failed, all
  environment-only on the PC (no Python on PATH, CrossOver paths, Windows case) in untouched files; Playwright coach-reviews,
  career, career-week, play-page, nav-hubs pass; local_coach_real (real Play path, server copy, stand-in) passes. Server CPU with
  the recorder: no measurable cost on the bench. Screenshots ~/loner-strike-bench/coach-shots. Needs a person: one line in
  NEEDS-A-PERSON.md.
- **Base Builder (wrapped): bases-120 97de4d3bb^..d25f53f93, 36 commits** - new since c10's merge of 2ccebe96a: 732439b33 (a base's
  door goes in a walled opening, floor level across it), fd11d3898 (a hard door's way over looks for the floors before and behind it),
  d25f53f93 (that way over falls back on floors the plan found further out and in). Covers gm_botbuild.sma, gm_botbuild_bases.inc,
  gm_botnav.sma, basebuilder.sma (bb_bot_team), BBS_* lines in all 44 languages (i18n-check passes). **Look at in c11:**
  mod-files-check's 3 TURBObasebuilder/sqlFile.inl problems (SQLite: "no such column: x" twice, a syntax error near `ipLogin`) -
  the same on test-120, so they came with that merge; the inferno-only follow-up was due too.
  **+ final pass (2026-12-13), bases-120 d25f53f93..08ffaa2be, 6 commits** (take the whole range 97de4d3bb^..08ffaa2be):
  89da154ab (fetches: out by the door from inside a base, fetch_seen picks a seen-from spot, an instant no-way isn't the
  block's fault, fetch spots 48 a tick; bases whose hard door never goes left out, kept in <map>.bots "nohd" lines;
  gm_botbuild_per_base; stubborn zombies), e500eda0f (Rules > Base Builder "Bots per base" + MCP), efcef456a (adapt
  relearns when a base is left out), 32e60ed59 (stubborn tuning, at most two crawling a tunnel), fb7389e9c (review:
  sb_is/sb_of two slots, SB_SLOTS - MAX_ACT is 6 now), 08ffaa2be (HANDOVER-bases.md).
  Files: gm_botbuild.sma, include/gm_botbuild_bases.inc, configs/gamemodes/basebuilder.cfg, gamemodes.sma (SETTINGS row
  gm_botbuild_per_base CAT_MATCH/SC_MODE "No limit|2|3|4"; MODE_FAMILIES gm_botbuild_ -> basebuilder), loner_en.txt,
  app Settings.tsx FAMILIES, locales/en/modeSettings.json (regenerated) + rules.json, mcp/routes.rs (/api/app/mode-settings:
  a game-table setting set to one of its choices is Change, not "unknown console command"), mcp/tests.rs.
  **New cvar** gm_botbuild_per_base 0 (default = gm_botbuild_split as before). **New strings, English only - translate:**
  GMS_GM_BOTBUILD_PER_BASE, GMS_GM_BOTBUILD_PER_BASE_V, rules.json gm_botbuild_per_base (then i18n-game-to-app.py).
  **Merge notes:** gamemodes.sma SETTINGS/MODE_FAMILIES and Settings.tsx FAMILIES must stay in step (help-pages-check);
  routes.rs mode-settings hunk sits before the console_line fallback; run mcp:: + mcp_route_coverage (passed on the PC).
  Gate (PC Windows hlds, brain cut10b, 16 bots): rounds 49-96 castle 33% (overshoot; 60% in the next 48, 47% +-5 over
  96), aztec 56%, street 50%, inferno 58% (was 75%), all +-7; inferno out-of-reach fetches 19.7 -> 4.0 a round, blocks put
  in 22 -> 36. Knife kills inside before any breach run 0.3-0.8 a round (castle/aztec highest) - old mode, recheck on c11's
  brain. Details and the stand-in findings: ~/loner-strike-bases/HANDOVER-bases.md "FINAL STATE (2026-12-13)".
- **Crash after bot_nav_analyze (Windows dedicated server, 0xC0000409; old, in cut9 too):** the map knowledge kept pointers to freed nav
  areas over a nav reload and LsArrival read them from CCSBot::Update. Brain branch **nav-analyze-msg** (off ls-120cut10): d0a14ab8
  (start + progress messages) + **63433b6f** (LsSightNavGone from DestroyNavigationMap: drop and rebuild the knowledge on nav free).
  Test builds: Windows F:\ls-dev\brain-navmsg2.dll 860229BED32E, Linux bench ~/int120-navmsg/cs-navmsg-a120bc41942f.so. **Fold both
  into ls-120cut11** with the other brain branches as they land (Death Race ls-deathrace-dr, the Last Stand bot fixes). App
  **nav-analyze-app 0fab875da** (off cut10-120): nav learning shows the analysis steps and progress, no flat 45-min cutoff (20 min
  without progress instead); navs:: 15/15. **c11 gate:** Windows analyze on de_dust2 3/3 without a crash, and a big-map analyze
  through the app's nav learning (br_port). No hotfix to the installed c10 unless the user hits it (the coordinator tells the user
  to avoid Analyze until c11).
- Death Race: brain ls-deathrace-dr (+ its app side when it comes).
- **Last Stand fixes.** Brain **ls-lstand 1d5ed797 + bb3245e5** (off ls-120cut10): fold into ls-120cut11 with nav-analyze-msg and
  ls-deathrace-dr. App **lstand-120** (off test-120): 7cc152a17 (merges lslab-120 a9db3fcfc; its conflict was the shipped-maps list,
  ls_aim_range and ls_lab both kept), a52c4ffe7, caf855846, d69fc229a, b8f77b6c7, 8764352c1, 7e73ea23f, 9c70dd43a.
  **Gate carefully: bb3245e5 changes behavior beyond Last Stand** - `ls_mode block <ent> -1` (a standing barricade, a locked door) was
  read as open and now means shut, so locked gm_components doors block bot paths in **every mode**: check Base Builder, ZE, Studio
  modes, co-op and anything else with gm_components doors or barricades for bots stranded or not pathing. gm_components also offers
  the upgrade bench after one perk from round 3 in every mode that uses it. MCP: bot_ls_ladder_queue's description gains the 256 bit
  (mcp/debug.rs) - run MCP coverage.
  **Their gate numbers (and ls_lab pass 2's 24-bot A/B) came from the PC's WSL, against the rules: don't rely on them or their frame
  times.** lstand-120 **5290edb9e** (the WSL clean-up: MapBuilder no longer treats WSL as a test path) goes in too. **c11 reruns the
  Last Stand gate on the bench or native Windows hlds:** ls_lab and ls_outpost at 8, 12 and 24 bots, 2 runs each, c10 vs c11, for
  waves held, hold-spot time, upper-floor shots, fall-backs and frame times.
- **BR drop fix: brfix-120 97956ea13** (off test-120 dfcbeaa6b): a dropping player landing in water up to the waist counts as landed, a
  fall that takes too long is put down, zone damage reaches players still dropping, anyone still in the air when loot-up ends is
  dropped. New native ls_drop_land: **rebuild gm_components and gm_battleroyale together**. New key BR_AUTO_DROPPED (English only).
  Its agent: 16/16 games ended, 0 AMXX errors, 35/35 mode plugins compile, i18n + US English pass. Should merge clean with brport-120.
- **ls_lab pass 2: lslab-120 2c8e2f405, a9db3fcfc** (79 stock props from the shared valve/ base + cstrike; precache 270/512; no extra
  downloads).
- **br_port pass 2: brport-120 096f1fac0** (4 stock models with env_sprite; cycler_sprite tanked the frame rate). On the
  integration branch: add br_port.mode.lsp to tools/tactics/modebooks.rs (the modebooks test's book count 5 -> 6), and run the
  editor's Checks (our_maps_pass) on it in the c11 build tree - its agent couldn't.
- **br_port pass 3: brport-120 8285e6459** (on 096f1fac0): invisible clip caps 64 over all 224 steel railings, railed crane-stair
  landings, closed crane-deck corner gap, deeper hatch-shaft ladders. Ships the new br_port .bsp/.nav/.lsv (re-analyzed with c10,
  map knowledge c10h). No leak, clipnodes 76.6%, navgen --check passes. 30+ HP bot falls 0.6 -> 0.3 per game, 0 drownings
  before/after. **brfix-120 is now 77ab880fb** (only its commit message reworded from 97956ea13; same code).
- Coming separately: a Last Stand bot fix (barricade pathing, overrun fall-back over-firing, upgrade bench, stuck skills on in LS);
  a BR plugin fix (AFK drop-in win, endless br_valley squads); and the investigation of "bot_nav_analyze never starts with cut10h on
  the bench" - if it's a real c10 brain regression, a c10 hotfix for the user's install may be needed (the coordinator says).
- **Voice pack 2b (voice pack 2 agent, 2026-12-13): voicepack2-120 d91ed1a3f + ae36b44e0** (off test-120 dfcbeaa6b;
  worktree ~/loner-strike-vpack2, sparse). **Merge the branch tip: it pins 2b** - PACK {version "2b",
  https://dl.lonerstrike.com/voices/gm_botvoice-2b.zip, sha256 db2a2191c8d439ee59da349007d517a39d8c2a5ce2a64701c3fec2e990366627,
  75,619,980 bytes, 245 voices}. **Uploaded 2026-12-13 with the user's OK** (~/loner-strike-sim/voices-upload/gm_botvoice-2b/
  upload.sh, no overwrite; downloaded back: bytes and sha256 match). gm_botvoice-1.zip and -2.zip (d91ed1a3f's pin, 74,422,585 B,
  ec279897...; superseded, no released app pins it) stay on the mirror. Contents: pack 1 unchanged + 28 new lines (rush a/b,
  planted, eco, full buy, drop me, wp, behind you, ...). Pack 2 (PC GPU 12-12): one Whisper, 3 tries, 6,032/6,860 (87.9%).
  2b (PC GPU 12-13 14:45-15:32): every take heard again by a second, independent Whisper (multilingual small); kept only when
  both hear the line, the known mishearings (Russia / full bye / echo / easy / be right back) only when both hear them; the
  rest remade, 3 tries: **6,367/6,860 (92.8%)**, 23-28 lines per voice. 222 pack-2 takes failed the second check (172 remade,
  50 gone). Per line before -> after: rush a 39->100%, full buy 52->97%, eco 61->83%, lag 91->95%, lit 97->99%, brb 18->25%,
  ez 8->0% (its takes say "as"/"is": a voice without it says "nice one" via botvoice-near.ini), the other 21 lines 98-100%
  -> 100%. Scripts in experiments/bot-voice/cast (pack2.ps1/py, pack2b.ps1/py, pack2zip.py, sample2.py). Sample:
  ~/Desktop/loner-voices/pack2-sample (clip 05, heard as "bye-bye", isn't in 2b; its remake is next to it).
  **Merge notes:** botvoice/pack.rs: the pack in use = this version's when whole, else the newest older whole pack
  (in_use/usable/older_here; versions order with their letters, 2 < 2b < 3); an older pack goes only after the newer one
  is unpacked whole; a failed unpacking cleans up; a game's pack.txt goes before a reinstall. live.rs uses pack::usable()
  where it used here() (live_wanted, tick, install_ahead, status), fetches a newer pack without waiting for a game, status
  pack gains "updating" (UI untouched). linux.rs test only (Linux servers already keep the older pack until the new one is
  whole). gm_botvoice.sma: pack_line/exact_line/lead_line take the bot's voice and skip lines it has no clip of (falls to
  the near line of pack 1, else live or typed); rebuild gm_botvoice. botvoice-near.ini comment only. Conflicts are possible
  with voicefix-120's later commits in gm_botvoice.sma (only the pack_line area here). **Tests:** cargo botvoice 27/27
  (an_install_on_pack_1_moves_to_pack_2, an_install_on_pack_2_moves_to_2b, a_failed_pack_2_leaves_pack_1_working,
  pack_versions_order_with_their_letters), the_built_pack_unpacks with LS_PACK_ZIP = the real 2b zip (also checks lines.ini
  against the plugin's limits), features 5/5, amxxpc clean. **c11 check:** an install on pack 1 picks up 2b by itself
  (Bots > AI & voice shows the pack, the games get pack.txt 2b, bots say "rush b" etc.); live lines restart on the new folder.
  PC: S:\ls-agents\vpack2 (repo copy + 18 GB target) and S:\ls-agents\voicefix\pack2, pack2b can go after the merge.
  **The PC's installed c10 already runs 2b + this branch's gm_botvoice.amxx** (user, 2026-12-13): pack 2b's new clips and
  lines.ini went into the app's store (kept as pack-1 with its "complete" mark: c10 never fetches pack 1, now off the mirror)
  and into the tester server and the Steam cstrike (pack.txt stays "1"); gm_botvoice.amxx = c10's source + the voice-aware
  pick. Backup + rollback: F:\ls-dev\backup-voicepack-20261213\rollback.ps1. The c11 install sees the store as an older
  whole pack (in use until 2c/2b is fetched, then tidied) and puts the new pack and plugin in as usual.
- **Playbooks: all 7 stock maps proven on both sides** under the declared rule (a book passes when it's at most 5 points worse than no
  plans, 120 rounds): **career-playbook f3692c714** (146 Career + 7 Tactics tests pass), **qp-books-120 1c7837b86** (8 Tactics + the
  MCP bot-style test pass), **tac-doctrine 8399f098** (already in the c10 brain ls-120cut10 - nothing to add there). Custom-map
  books (de_dust, mirage, prodigy, piranesi, ...) may follow.
- **Order AI big model (run20 passed: gate 0.88, blind 124/0 x3, live4 5/779 none its own, ~290 ms on GPU): ordersbig-120 3e8fd6066,
  4c8c204dc, c9d98e84b** (off test-120 cfcf35ba4; 3e8fd6066 + 4c8c204dc are already in c10, so c9d98e84b is the new one: BIG filled
  with loner-orders-big-1-Q4_K_M.gguf, sha256 bac9ed49...3ec8, 1,107,408,736 bytes). **Not uploaded yet** (at release, with the
  user's OK; small run 6 loner-orders-small-2 isn't on the mirror either). c11 testing: the staged copy
  F:\ls-orders\loner-orders-big-1-Q4_K_M.gguf, and check the app handles a model that isn't on the mirror yet gracefully (a clear
  not-available state, no failed download loop, the small model / no model still working).
- **memfix-120 (off test-120 dfcbeaa6b, 6 commits, local; worktree ~/loner-strike-memfix; PC build tree S:\ls-agents\memfix
  kept for you: repo + warm target):** 06d956e7a rcon one packet a command (challenge kept) + plugin-pack install rollback after
  a kill (journal, recover()); 6c1b7c278 memory plugins (gm_people/gm_botchat: promises kept/broke from drop promises in Play,
  forget one moment "moment|..." + #mdel, forget me/clear all also forget the numbers, memories.txt numbers field,
  gm_memory_forget; botchat-memory.ini lines); 47beda90f the **What bots remember** page (Library > Yours, Go menu, Jump to;
  links from Bots > AI & voice, Settings > Privacy (new part), Bot people friends, Career settings Locker room memory),
  /api/botmemory forget/clear{server}/switch{server}, MCP policies; 7255e0f97 **Base Builder bases saved in Play reach hosted
  servers** (savedbases.rs: Play's data/gamemodes/bases mirrored into each server's data/gamemodes/bases_play before each local
  start / each Linux sync / at creation; gm_botbuild loads bases_play read-only, BBS_PLAY; "Bring my saved bases" on the server's
  Rules > Base Builder tab, on by default; sqlite accounts never touched); 26f80afcf Linux rcon: lsrcon (service_sh) and
  ls-control keep the challenge too, a restarted engine's "No challenge for your address." asks again (app side too),
  **SERVICE_REV unit 14**, GMS_GM_TRAIL + GMS_GM_BOTVOICE_TALK in loner_en.txt (modeSettings.json regenerated); 321554ca1
  (security review): a refusal is only the engine's whole message (exact match, never resent for output that has the words),
  lsrcon binds 127.0.0.1 and connects to the game's port.
  **Gates it passed:** cargo botmemory 5, savedbases 2, rcon 4 (+refusal test), remote, servers 42, saved 5, server 10,
  pluginpack 20, mcp 73 (every_question_shows_what_its_route_acts_on), mcp_route_coverage; ls-control's own suite (PC);
  gm_people/gm_botchat/gm_botbuild compile clean (PC amxxpc); tsc; Playwright botmemory/botfriends/bots-tabs/nav-hubs/
  career-lockermem/small-screens (Mac; server-sections "old ways in" fails on Mac Chromium on dfcbeaa6b too); botchat-lint 0
  errors/133 warnings; US English, i18n-check, i18n-rust --check, i18n-game-to-app --check pass. Bench (testbench_ubuntu, a
  hardlinked copy of ~/bbase/srv, hlds_linux -nomaster +sv_lan 1 +ip 127.0.0.1, removed after): lsrcon 2 sends then 1, 150 in a
  row all answered, restart -> 3 sends and the new challenge kept, stopped -> exit 2 with 1 send, the socket connected.
  Already in before it (nothing to do): the update-staging free-space check (9f91c939f), creatures.ini tab/null check, graduated
  tools' Beta wording (b436d2ac4).
  **Merge conflicts to expect:** the end of gm_botchat.sma (the promise block sits after `#include <gm_botchat_locker>`);
  mcp/routes.rs (ROUTES, SHOWN, CHANGES, AREAS lists); servers.rs (local_setup/remote_setup srv-settings copy, sync_files after
  copy_navs, start_as before write_bots_line); store.ts SECTIONS / hubs.ts Library "yours" / main.rs Go menu / AppSettings.tsx
  parts list and BY_ID; SERVICE_REV (other branches bumping it: take the highest + 1, and the unit asserts in remote.rs);
  loner_en.txt (BBS_PLAY, GMS_GM_TRAIL, GMS_GM_BOTVOICE_TALK). **After merging, regenerate server.json:**
  `python3 scripts/i18n-rust.py` (then `--check`), and `python3 scripts/i18n-game-to-app.py --check`.
  English only for now: botmemory.json, rules.json playBases, BBS_PLAY. Needs a person: NEEDS-A-PERSON.md "What bots remember,
  saved bases on servers, rcon (memfix-120)".
- **Era retakes and saves (retake agent, 2026-12-14): brain tac-retake 683d51df, 55e608bf, 9d9e3d5f, 3c093fc7, 978f1e26** (branch
  tac-retake, worktree ~/regamedll-retake, off ls-120cut10 7dc42f1f; fast-forwards it, only cs_bot.h, cs_bot_ls_doctrine.cpp,
  cs_bot_ls_team.cpp (LsRetakeApproach stands aside when LsRtSplitsHere()) and the new header cs_bot_ls_retake_data.h (included
  by cs_bot_ls_doctrine.cpp only - no build-list change). **Doctrine default change: bot_ls_doctrine 12221 -> 192445** (+16384
  real exit-kill save spots, +32768 retake vs eco: HEs from two angles then a wallbang, +131072 timed split by the real ways in /
  one-lane smoke + one flash; the regroup 8192 and the compass split stand aside while it runs). Off behind their switches:
  65536 fake-defuse gate, 262144 dust2 B call (window + B doors). The per-map table comes from 18k real demo rounds
  (tactics-research tools/retake_mine.py -> notes/retake_mine.json -> tools/retake_table.py) for dust2, nuke, train, cbble,
  tuscan (+ inferno ways/nades, not its save spots); other maps use the nav-derived fallbacks. A/B (plain bots, $800, 120 r/arm,
  PC F:\ls-retake, CT side vs 12221 with pooled controls): each switch within 5 points on every map it applies to; together:
  dust2 +4.8, inferno +6.2, nuke -2.6. New log lines LS_RT ... (behavior counts; old paths log too). No app or MCP change
  (bot_ls_doctrine isn't exposed). Details: COVERAGE.md rows d2-rt-*, rt-*; NEEDS-A-PERSON.md has the in-game checks. Test
  DLL F:\ls-retake\mp-rt4.dll (= 3c093fc7 code).

- **Bot voices in their own languages (voicelangs agent, 2026-12-15): voicelangs-120 tip e59e3c68d** (for c13) (13 commits on
  cut13-120 9b44475dd, incl. voiceack's turns.rs; worktree ~/loner-strike-voicelangs; PC S:\ls-agents\voicelangs2; local, not
  pushed). The user picked version B of ~/Desktop/loner-voice-langs ("B sounds better, fix those bugs"). **Pack 2d** pinned in
  botvoice/pack.rs: dl.lonerstrike.com/voices/gm_botvoice-2d.zip, 104,183,895 B, **sha256 c44e20f11dd431b0a0c8871c8fd1cdb1216a161ab12b989e0a467bc0c231ad31**
  (uploaded upload-only, public download sha checked; ~/loner-strike-sim/voices-upload/gm_botvoice-2d/upload.sh; 2c stays on the
  mirror). 2c + 201 invented native voices (de 26, zh 25, it 24, es 23, fr 23, ja 23, ko 20, ru 19, pt 18; voices.ini 6th field
  "native"; pt-BR/pt-PT and zh-CN/zh-TW share one cast each) + their made-ahead lines (5,661 takes Whisper-checked; 176 new
  lines.ini lines). **ls-tts:** the SAY language field is now the line's language code from gm_botchat (plain ASCII no longer
  means English); unspoken languages answer ERR "bots don't speak <code> aloud"; speech.rs spoken forms (text-speak in full,
  English place names respelled per language from two Whisper rounds, laughs; slang/swearing kept); syllables for every script
  (no more "no usable take" on short Russian/CJK lines); `--spoken`. **Plugins:** botvoice_say(.., lang) /
  botvoice_plan(.., ack, lang); native-cast pick (a stored non-native voice is picked again, pinned.ini card voices never);
  lines in unspoken languages never asked live (typed; stat "in a language bots don't speak aloud"); MAX_LINES 320.
  **App:** /api/botvoice `spoken`, the Bot voices block says which languages bots speak aloud; pin_all writes pinned.ini;
  a game keeps pinned.ini; 2c -> 2d move test. **Numbers** (live ls-tts path, 2080 Ti, Whisper small told the language, 12 lines
  x 3 voices per language, same scoring both sides): clean 271/432 -> 389/432, refused takes 53 -> 1, median 523 -> 472 ms,
  p90 790 -> 767; every native voice x 4 lines 802/804; English 28 -> 33/36; pl tr uk lv cs nl sv hu: 0/12 clean today each, now
  typed. **Tests:** ls-tts cargo 21 ok (Windows); app botvoice 32, mcp:: 86, voice:: 48, mcp_route_coverage ok, the_built_pack_unpacks
  (LS_PACK_ZIP=2d) ok; Playwright bot-voices/career-more-people/server-bot-voices 46 ok; amxxpc gm_botvoice + gm_botchat clean.
  In game (hidden server copy, -nomaster +sv_lan 1): German bots all on the German cast, lines told "german"; Polish lines typed;
  pinned bots keep their card voice. **Merge notes:** gm_botchat/gm_botvoice natives gained a trailing lang param (after
  voiceack's ack); main.rs Speaker uses `said` for turns::size_of. Notes: ~/loner-strike-sim/HANDOVER-voices.md (2026-12-15).
## Queued for c12 (post-c11 items, nothing merged)
- **Death Race brain for c13 (track A, tenth agent, 2026-12-15): branch ls-deathrace-c13, final tip 82312fc0** (for c13) (local only,
  worktree ~/regamedll-drace-c13). ls-120cut12 53c71439 + a210-a219 (10 commits). Every change is gated by LsDraceOn / Death Race CT;
  drtest3 512-32768 and drtest2 67108864 turn each off. Details: ~/loner-strike-sim/HANDOVER-deathrace.md, "Track A, tenth agent".
  What changed:
  - simple, 16 bots: two lanes sharing the first gap's mouth now queue together, and the lane hold-breaker fires only on a real knot.
  - toronto big room wall: the time-outs came from a runner at the wall's mouth holding an HE it can't throw there, beside the pit. It
    is no longer passed over for the sacrifice.
  - toronto start walkway falls: drops beside death crates are taken in line (one-sided tolerance), and lips over death crates are held
    at a run, after a refused hop, and against an HE blast.
  - seaside: mines sunk in the sand no longer read as holes; area 860's unseen floor counts once a runner has stood on it; runners off
    a jump's line repath.
  - Slip curve is steeper (skill cubed, aggro 1:2.6).
  Bench screens (25 min mixed roster, 9-min rounds, AMXX 0):
  | map | bots | finished | real stuck / round | lane waits / round | crate deaths / round | other deaths / round |
  |---|---|---|---|---|---|---|
  | toronto | 10 | 7/7 | 0.3 | 5.3 | 0.1 | 0.3 |
  | seaside | 10 | 12/12 | 0.6 | 0 | 0 | 0.8 |
  | simple | 10 | 11/11 | 0.2 | 0.1 | 0 | 0 |
  | toronto | 16 | 7/7 | 1.1 | 7.6 | 0 | 0.3 |
  | seaside | 16 | 13/13 | 0.8 | 0 | 0.1 | 1.2 |
  | simple | 16 | 9/9 | 0.0 (+0.3 never-ended) | 3.0 | 0.2 | 0 |
  For comparison: c12's final at 10 bots had toronto crate deaths 0.8 against other deaths 0.2, and seaside stuck 1.3. The c13 base
  at 16 bots on simple: 5/5, lane waits 4.8, real stuck 1.0. The PC gate's "0 rounds in 4 min" didn't reproduce on the bench.
  Regression against the c12 brain (cs-a209.so):
  - deathrun_death 81% vs 73%; crash_egypt 35% vs 36%.
  - dust2 fixed roster 4x10: 29 rounds, 167 kills, CT/T 8/16, against track B's cs-dr baseline 33 / 193 / 5/21. Kills per round are
    the same, and the arm carries cut12's classic fixes.
  Builds:
  - Linux: bench ~/drace-a/cs-a219.so, SHA256 **5d1de11cf19b**b7e27abb42ad6f6aad46a26ed286832eae8267403dd7643849a9, 0 undefined.
  - Windows: F:\ls-dev\brain-drace-c13f.dll (+pdb), SHA256 **103165a1b506**054b0789a515dc409abdee327f3e644a712340649681b9a63a06
    (F:\ls-dev\c13dr\rgc13.cmd f, clone F:\ls-dev\c13dr\rg, RGDONE 0).
  Left:
  - toronto at 16 bots: the column corner / crate-hole knot (7 real stucks in one round of seven).
  - simple's pool exit (runner pushing into the wall at 425 -3280, 0.1-0.4 a round, also on c12).
  - seaside's 416 ledge, about one a run.
  - No crate deaths on simple or seaside at 10 bots.
- **c13 Windows clean-install fixes (winfix agent, 2026-12-15): winfix-120 tip c633342f3** (for c13) (3 commits on cut13-120
  20fe8d605; worktree ~/loner-strike-winfix; PC S:\ls-agents\winfix). Bugs from ~/loner-strike-bench/windows-c13/README.md:
  **B-W2** new `ui/src/numInput.tsx` (NumInput: keeps what's typed, sends in-range numbers live, fits/reverts on Enter or blur)
  replaces every number field that read itself back per key (Terrain, Ramp, Shape/Panels, FaceSheet fit, P5 dialogs, Checks,
  Compile bots, Career/co-op/league ages, Creature Studio, People, Spray, Studio Inspector/Timeline/bots); InspectParts no longer
  turns an emptied field into 0. **B-W1/B-W3/B-W7/B-W4** new `views/NoGameHelp.tsx` (what needs the game, Steam CS 1.6/CZ links,
  Look again, Choose the game folder): Play's No game yet, Mods, Host (New server off with why; sidebar New server lands on it),
  Career landing + New career (Start career off), Compile panel (first, above SDHLT); top bar "Get the game" -> Play; compile.rs
  checks the game before SDHLT (NO_GAME pub, new wording; status gains `noGame`, MCP compile_status description says so),
  bottest.rs too; career api_new says `career.needsGame` (server.json regenerated). **B-W5** botvoice pack `unpacking` (pack::fetch
  takes an unpacking callback) -> "Unpacking the voice pack…" (Bots) / "Unpacking…" (Downloads). **B-W6** editor autosave meta
  carries run + doc id; /recovery says `open` when it's the map still open here (recover rebinds it); the start screen then shows
  only "still open (with unsaved changes)". **B-W8** short windows (<900 px): header one row without the blurb, bottom dock starts
  folded and is capped at 40%, rail tighter under 820 px, Find shortened at <=1290 px wide: maximized 1280x800 3D view 115 -> 402 px
  (212 with Compile open), all 15 tools shown. **B-W9/B-W10** hooks.nsh: Publisher "Nanoshrine Interactive LLC" written in
  POSTINSTALL (not bundle.publisher: that also renames HKCU\Software\lonerstrike, where Tauri finds the install folder; an upgrade
  from 1.1.0 would lose it); PREUNINSTALL deletes the data folders with one `rd /s /q` when "Delete the application data" is ticked
  and the app isn't running (else Tauri's RMDir as before); `/DELETEAPPDATA` ticks it for scripted uninstalls. tauri.conf: copyright,
  installer/uninstaller icon, header/sidebar BMPs from brand files (nsis/make-art.py). English only; version untouched (1.1.0).
  **Gates (PC):** cargo `routes_answer_in_plain_words`, `autosave_recovery_and_recent`, `botvoice::pack` 10/10; tsc clean; i18n-rust
  --check, us-english clean; Playwright 53/53 (winbench-c13 6, winbench-c13-editor 4, play-page, bot-voices, editor-batch bar),
  shots looked at (PC S:\ls-agents\winfix\shots). NSIS build (tauri 2.12.4, nsis, winbench's c13 sidecars) installed 3x in a temporary
  account (lswinfix, deleted after): Publisher OK, install-folder key unchanged, /DELETEAPPDATA removes all data; on the PC's hidden
  desktop RMDir /r of 12,250 files 3.1 s vs rd 0.55 s (the bench VM's 3.5 min was the details list drawing). **Needs a person / bench:**
  the wizard art and the ticked-box uninstall time on WINBENCH. **Merge notes:** small hunks in many views (number fields), App.tsx
  Strip, styles.css appended, editor.css/p5.css/dockState.ts; tests/winbench-c13*.spec.ts new.
- **Windows installer, second review B1 (fix-r2-b1 agent, 2026-12-16): fix-r2-b1-120 tip 73d6b2b9c** (for c13) (1 commit on cut13-120
  c60a17632; worktree ~/loner-strike-r2b1; PC S:\ls-agents\r2b1). REVIEW-2.0-r2.md **S-001, S-003, S-010**, all in
  app/src-tauri/nsis/hooks.nsh: **S-010** NSIS_HOOK_PREINSTALL now runs Tauri's CheckIfAppIsRunning first (Cancel at "Loner-Strike
  is running" aborts before anything is touched), then LS_STOP_HELPERS, then the cleanup; PREUNINSTALL the same order. **S-003**
  LS_STOP_HELPERS stops all seven Windows externalBin programs (ls-voice, ls-voice-vk, ls-intent, ls-intent-vk, ls-tts, ls-tts-vk,
  playitd) plus the bundled 7zip\7z.exe by its exact path (Restart Manager, so a 7-Zip of the person's own is never touched); new
  **scripts/check-installer-helpers.sh**, a release.yml step before the build, fails when the hooks' taskkill list and the Windows
  externalBin (base --config list + windows-latest extra_bins) differ (and if tauri*.conf.json ever sets externalBin). **S-001**
  LS_CLEAR_OLD_RESOURCES (RMDir /r plugins, mods, catalog...) is gone: LS_REMOVE_OLD_VERSION runs the old version's own uninstaller
  in place as an update (`uninstall.exe /S /UPDATE _?=$INSTDIR`, the way Tauri's own upgrade runs it: shortcuts, autostart and data
  stay), which deletes exactly the files that version installed from its own list and only folders left empty; only when the
  uninstall entry's UninstallString is this folder's uninstall.exe and the app's exe is there (so another program's uninstall.exe
  is never run). Covers in-app updates (/UPDATE) and "Do not uninstall", which Tauri never cleans; every release since 0.1.0 used
  tauri-cli 2.12.4 and none of their uninstall hooks removes anything in the install folder under /UPDATE (checked v0.1.0..v1.1.0).
  **Gates:** no Rust touched; the full `tauri build` (release, nsis) of the branch passed on the PC and makensis compiled the hooks
  (the second CheckIfAppIsRunning doesn't clash). check-installer-helpers.sh passes on the Mac and in Git Bash on the CRLF tree; fails
  as it should with a taskkill line removed or a new externalBin added. **NSIS bundle:** S:\ls-agents\r2b1\Loner-Strike_1.1.0_x64-setup-r2b1-73d6b2b9c.exe
  110,273,674 B, sha256 C058511A13AD71ED2D4D90C3358DE8322545DFA7E01DBF9F662EA8009177BC9F (sidecars copied from rel13's tree).
  **VM test PASS (testbench_win, 2026-12-16 20:05-20:45)** with a bundle from cut13-120 **b8139c2e1** (B1 merged as b7a18d75c):
  S:\ls-agents\r2b1\Loner-Strike_1.1.0_x64-setup-b8139c2e1.exe 110,844,316 B, sha256 05E13312B795009FBFFD247FAAA1698C05150FF09186175104CBD35CFAAAE22B.
  Public 1.1.0 into C:\Users\r2b1test\Games holding 9 of the person's own files (plugins, plugins\configs\gamemodes, mods,
  catalog, windows, linux, 7zip): (1) app open -> "Loner-Strike is running" -> Cancel: aborted, file list identical (507);
  (2) OK: old uninstall.exe /S /UPDATE ran, 9 own files kept (same hashes), the 7 1.1.0 leftovers gone, 1,287 = 1,278 + 9,
  Publisher + exe CompanyName Nanoshrine Interactive LLC, app starts; (3) /P /UPDATE with the app, ls-voice-vk, ls-intent-vk,
  ls-tts-vk, ls-voice, playitd and 7zip\7z.exe running: exit 0 in 62 s, all stopped, a 7z.exe of the person's own elsewhere kept;
  (4) uninstall unticked with helpers running: only the 9 own files left, key gone, data kept, no reboot prompt; (5) fresh /S
  install to the default folder 1,278 files; (6) uninstall ticked with app + helpers running: Cancel at "is running" removed
  nothing, then OK: app, data folders and helpers gone, own files kept. Throwaway user removed (profile, ProfileList, 9 per-user
  tasks + SoftLanding folder); net user, C:\Users, 254 tasks as before. Shots ~/loner-strike-bench/windows-c13/shots/r2b1/, logs
  ~/loner-strike-bench/windows-c13/r2b1/out/.
- **AI chain latency (aispeed agent, 2026-12-15): aispeed-120 tip 07a6ed9e1** (for c13) (off cut12-120 04b5e4d13 + a merge of cut12-120
  7851afd22; worktree ~/loner-strike-aispeed; PC S:\ls-agents\aispeed). Results: ~/loner-strike-bench/AI-LATENCY-2.0.md (everything on,
  user's PC, stand-in player talking through the real voice feed, 15 bots): **you speak -> a bot acts 1.85 -> 0.51 s; you ask -> a bot
  answers out loud 9.6 -> 1.8 s** (medians). Changes: (1) gm_botchat/gm_botvoice: an AI reply that gm_botvoice will say (new native
  `botvoice_plan`, choice made when the reply arrives and kept for that line; filtered as optional in gm_botchat) waits 0.2-0.6 s, not its
  typing time (that wait was 5.1 s of the 9.6); (2) ls-voice: a talk ends when the packet with Steam's decoder reset (0xFFFF) arrives
  (+80 ms), else the 600 ms pause as before; feed read every 20 ms; (3) **new sidecar ls-voice-vk** (Whisper with Vulkan; release.yml
  Windows step + extra_bins on Windows and Linux + dumpbin check, scripts/build-voice-vk.ps1, build-voice-agent.sh builds it in the
  Ubuntu VK container; app picks it where Vulkan's loader is there and it fits on the card, falls back to ls-voice): **the cut's package
  script must copy `ls-voice-vk(.exe)` beside ls-intent-vk/ls-tts-vk** (PC build: S:\ls-agents\aispeed\bin-new\ls-voice-vk.exe, built with
  build-voice-vk.ps1; voice-agent/Cargo.lock gains libc for the feature); (4) AI Conversation on the card on Windows: catalog gets
  llama.cpp's win-vulkan-x64 zip (b12858, sha 377280d5...f0ed, 39 MB) downloaded where a card is usable (in the background for a PC that
  has the CPU build: llama.cpp-b12858-vk beside llama.cpp-b12858), `-ngl all` when runtime::fits_card (measured budget: live 3.33 GB,
  Whisper 0.45, Light +0.88, Full +1.66, orders file + 130-160 MB) else `-ngl 0 --device none`; card start failure -> processor for the
  session; (5) gm_extras lsvoice poll 0.2 -> 0.05 s, gm_botvoice queue 0.1 -> 0.05 s; (6) aispecs.rs verdicts/measured lines,
  docs/AI-SPECS.md, en downloads.json specs texts (ai_light/ai_full/speech_*; other languages not updated). Plugins gm_botchat,
  gm_botvoice, gm_extras must be rebuilt together (all three compile clean). Bench: scripts/ai-latency (aibench.py, voiceclient.py,
  aitime.sma, ...). Tests on the PC: app `cargo test -- smartchat aispecs voice playvoice features botvoice orders` 110 passed / 0
  failed (UI fixtures tests/fixtures/specs written again; extras.spec.ts's pc line now expects "it runs on the graphics card", not run);
  ls-voice `cargo test` 35 passed (the end-mark test included). **Added for c13 (coordinator)**: order acknowledgements to be said on
  the mic get the same rule (gm_botchat `ack_voice`/`speak_pause`, g_PendVoice: words filled in when queued, no typos, 0.2-0.6 s pause per
  bot; typed ones keep their typing time and are typed): speak an order -> ack heard 4.08 -> 1.68 s (n=28, run ack1-light-gpu);
  extras.spec.ts run on the Mac (Vite only): 14 passed, 2 skipped; its PC line expects "(NVIDIA GeForce RTX 2080 Ti (11 GB))". **Needs a person**: (a) does the real HL25 client send the end mark (ls-voice's log says "#N's voice marks
  the key let go" once)? without it lines are 0.55 s slower; (b) net_graph with the reply model on the card vs the processor.
- **Map editor: Timings and Try it with bots (editor-insights agent, 2026-12-14; user-approved 2026-12-14): editor-insights-120
  tip 41b4b9e3a** (5 commits on cut11-120 fd1d0847f; worktree ~/loner-strike-insights; PC tree S:\ls-agents\insights).
  **Timings** (Map > Timings): seconds from each team's spawns to each bomb site, hostage spot, rescue/VIP/escape zone and
  mid, knife 250 / AK-47 221 / M4A1 230 (ReGameDLL weapons.h; the brief's 221 for M4 was AK's), slowest spawn, T-minus-CT
  difference, where CTs can first meet the Ts; ZE/deathrun/Base Builder/climb time their own route; says plainly when it
  can't. From a walkable-floor flood of the editor's brushes (new editor/walk.rs: no compile, no nav; right after edits).
  **Try it with bots** (Map > Try it with bots…): compile (fast) into the game -> Teach bots when the layout changed ->
  the map simulator's hidden server with quick rounds (health.rs start_quick) -> heat map in the 3D and flat views
  (routes used, deaths, fights by team; stuck spots), rounds and side wins, hot spots that fly there; kept per map,
  marked out of date after any edit. MCP: routes /api/tools/editor/insights/{timings, bots, bots/start (Ask), bots/cancel},
  typed tools editor_timings, editor_bot_test (Ask), editor_bot_test_status, editor_bot_test_cancel; AREAS entry; the
  security review's 2 findings (flood memory bound, quoted mode in the question) fixed with tests in c42dd9d00.
  **c13 UX pass (41b4b9e3a, from the coordinator's screenshot review):** Timings labels each number (column subheads
  "knife / AK-47", "knife / M4A1"; a knife or rifle tag on every value), the "CTs can meet them" line and notes get a
  full-width row of their own, and both panels take the whole right column while open (DockPanel `tall`: the other half
  folds to its tabs until clicked; dockState `lastArea`/`touch`, not saved; Dock.tsx DockArea and Stack, small hunks).
  Playwright 4/4 again (hot spots in view at 1440 without scrolling; a click on Inspect gives the column back),
  test-dock 6/6, tsc and us-english clean; fresh shots looked at in ~/loner-strike-bench/insights-shots/.
  **Merge notes:** new files: editor/walk.rs, tools/editor/{insights,bottest}.rs, ui/.../editor/{BotTestPanel,
  TimingsPanel,InsightsOverlay}.tsx, insightsApi.ts, insights.css, locales/en/insights.json (English only),
  tests/editor-insights.spec.ts. Small hunks in shared files: editor/mod.rs (+1), tools/editor.rs (+2 mod, +2 merge),
  EditorScene.tsx (+import, +1 line next to CheckMarkers), dockPanels.tsx (+3 imports, +2 panels "bots", "timings"),
  commands.ts (+2 Map items after map.playtest), editor-coverage.cases.ts (+4 cases before Help), mcp/routes.rs
  (ROUTES +4, SHOWN +1, overwrites +1, CHANGES +1, AREAS +1), mcp/editor_tools.rs (+4 specs, +4 arms), mcp/tests.rs
  (+1 test). Hooks appended in blocks: compile.rs (start_for_bots, job_now, stop_job), navs.rs (stop_learning,
  learn_result), health.rs (start -> start_with(quick), QUICK_CVARS into friends.cfg/health.cfg and the copy's saved
  global.cfg, taken out again for plain runs; start_quick, run_now, stop_run, busy_now, options_for, report_by_id,
  kept_recording). The terrain-120 and surframp-120 agents also touch EditorScene/dockPanels/commands/routes: expect
  adjacent-line conflicts only.
  **Gates (PC, build slots, -j 2, below normal):** cargo `editor::walk` 6/6, `tools::editor::` 55 passed (3 ignored),
  `tools::health` 36/36, `mcp::` 74/74, `mcp_route_coverage --ignored` ok; tsc clean; test-dock 6/6;
  us-english-check and i18n-rust --check clean. Playwright editor-insights.spec.ts 4/4 (1440 + 1024; tools dev server +
  Vite on the PC), screenshots looked at: ~/loner-strike-bench/insights-shots/. **Real run** (`bots_try_a_real_map`,
  ignored; ls_outpost.map opened in the editor, compiled as ls_outpost_bots, hidden native HLDS 127.0.0.1 -nomaster
  sv_lan 1): compile 1 s, teach 9 s (skipped on the rerun), 4 min of Classic with 10 Hard bots: 5 rounds (T 3 / CT 2,
  avg 43 s), 32 kills, 595 traffic cells, 2 stuck spots, 6 fight hot spots. Timings vs stopwatch: mid T 3.1 s knife
  (771 u) vs the learned nav's 835 u (3.3 s); T spawn -> CT spawn 6.5 s (1,632 u) vs nav 1,777 u (7.1 s): flood 8-9%
  shorter (pulled tight); fastest T bot at mid 5.0 s. Outputs: ~/loner-strike-bench/insights-e2e/. docs/notes:
  EditorCoverage.md (rows + section), MapBuilder.md (the run). NEEDS-A-PERSON section added.
  **Harness notes for c12 reruns:** the run needs LS_SERVERS_DIR/.base to be a Valve-like server (no addons; liblist
  gamedll dlls\mp.dll), else the learner runs the game copy's Game Mode Menu (Last Stand on ls_, panel rcon) and never
  answers; S:\ls-agents\insights\base.ps1 makes one. **Cleanup after merge:** S:\ls-agents\insights (target ~9 GB, game
  copy 2.5 GB, servers).
- **c13 review fixes: brain ls-120fix13** (fix13 agent, 2026-12-14): branch **ls-120fix13 tip 53c71439** off ls-120cut12 52bb7674,
  worktree ~/regamedll-fix13 (5 commits, R-ids in the messages). REVIEW-2.0 batch 11: **all 8 fixed, none skipped**.
  - **R-031** plans: ReadOwn reads maps/<map>.lsp alone; /savethrow and /delthrow work on it only (full, name-taken and delete count
    the person's throws; the new id stays unique among all loaded). A file of the person's with only saved throws (no plan/book
    lines) no longer turns off the fallback book: ReadFile plays the book's lines after their throws. **R-079** the no-way list is
    cleared when g_lsNavLoads moves (NoWayFresh) and never gets duplicates. **R-080** LsBuyCustomWeapon stops only for a held
    primary; the preference walk is skipped only for a custom primary, and a custom pistol passes over just the pistol favorites.
  - **R-032** Setup sets m_headBone -2 (and m_dirResolved) for every creature (zeroed memory meant bone 0 = root for walkers).
    **R-081** fire points + `info` need projectile and the kept index; the reload message says turning projectile on waits for the
    next map. **R-082** a flier stuck 20 s that is the map's, persistent or respawning is sent home (Setup) instead of removed;
    others removed as before. SpawnSpotFree (ComeBack's check, shared) waits for a flier only when somebody is in the spot: one
    the world blocks goes ahead and FlySetup moves it into free air (otherwise it waited forever - found by the test).
  - **R-077** LsAir remembers the links it put in the nav for this nav load (LsAirLongAdd made=true); LsAirLinksClear keeps them on
    the same nav; RepairLinks takes the kept non-course ones out of s_out, Z9RepairLinks takes kept ones out of Z9s_out; linked
    gaps aren't added twice; LsAirStep registers linked, separated gaps past 210 like deathrun. Same root cause, also fixed: deathrun's
    crouch links (s_crouchLinks) were lost on a same-nav rebuild - now kept per nav load. **R-078** the DoorGap cache stores link
    + room; a hit needs the same link and restores s_doorGapRoom. Deathrun/Death Race gating unchanged; hunks small.
  - **Builds:** Windows S:\ls-agents\fix13\brain-fix13.dll sha256 **EF8B408A6CCCCD7C04DD3ED960D4A10220CB9C4B5F5141F5DDFA9A0A679A2BA4**
    (MSBuild CL_MPCount=2, 0 errors; pdb beside it; base 52bb7674 for A/B: brain-base.dll D0DB5C30...). Linux testbench_ubuntu
    ~/fix13/cs-fix13.so sha256 **0019eab39f4affa4e6b31c665ed6131cf4c46e9bce9ab3c01e0e03131853e4ae** (nice 12, -j2, rc 0; tar build,
    so version 5.30.0.0-dev; sources/objects removed). No Linux sim (bench shared tonight).
  - **Tests** (PC native hlds, hidden, below normal, -nomaster +sv_lan 1 on 127.0.0.1, S:\ls-agents\fix13\srv + fix13test.sma; base vs fix):
    R-032 walker with the controller model, head_damage 2: 22 under the root bone base 20 / fix 10, 22 over the head bone base 10 / fix 20.
    R-081 projectile=0 + reload: base 25 balls in 20 s, info projectile=1; fix 0 balls, projectile=0. R-082 flier held stuck: persist
    base REMOVED at 23 s, fix SENT HOME (93 from its spot, the world-blocked spot case); non-persistent removed on both. R-031 dust2
    with the era book: base wrote a 2385-line copy (104 plans) and kept it after delthrow; fix wrote 3 lines (1 throw), still 104 plans
    played, delthrow leaves the header. R-080 custom pistol each round: offered custom rifle, base 0 lsw_botbuy / random stock guns,
    fix 6/6 bots every round; not offered, base random each round, fix the same favorite every round. R-077: first build unchanged
    on brio (5 strafe links, same LONG links); only jailbreak_b1/b2 of the 13 Death Race maps rebuild on the same nav, and they have
    0 strafe links, so the dropped-link case isn't reachable on shipped maps (rebuild ran clean both brains).
    **Follow-up on the bench (2026-12-15, Linux base 52bb7674 vs fix):** R-078 proven - deathrun_crash_egypt + 36 test-only
    func_door boxes (86 door links, `ls_dr doors`): base gave links 64-67 link 0-3's answer (gap 0, really open) and dropped
    "ducked" on links 78-83; fix right on every link. R-079: a diagnostic base build shows the no-way entry left dangling after a
    same-map changelevel and after `bot_nav_load` (no area of the new nav); in 3 runs it never aliased a live area, so no valid stop
    was skipped - base and fix play the same (ban, skip, re-found after the reload). R-077: no shipped map has both a same-nav
    rebuild and strafe links; a ZE-then-Death-Race switch on brio didn't run ZE's repair without its plugins - not reproduced.
    No fix wrong; ls-120fix13 unchanged. Linux .so kept at S:\ls-agents\fix13\cs-fix13.so (bench ~/fix13 removed).
  - **Regression:** classic de_dust2, full plugin set, 10 bots 5 min: 23 kills, 6 rounds; Last Stand ls_outpost 8 bots 10 min:
    wave 7, 234 creature kills, 0 stuck removals. **0 crashes, 0 AMXX errors** in every run (traumbox_extrem/underground didn't load
    in my copy - missing map resources, same on base).
  - **Follow-ups (app, not in this branch):** plugins ls_plans.inc ls_plans_file still treats a throws-only maps/<map>.lsp as the
    plan file (gm_battleroyale/gm_botbuild would see no plans where the brain plays the book); creatures.rs reload message
    (theGameReadYourCreature) could add "turning projectile on waits for the next map".

- **Retake tactics (tac-retake, brain)**: the entry just above c12's header (line ~806, 'Era retakes and saves') landed in the c11 list after the c11 cut; it goes into **c12**. Branch off ls-120cut10, rebases/merges onto ls-120cut11 (nav-analyze fix only). Doctrine default 12221 -> 192445.
- **Voice pack 2c (voice pack 2 agent, 2026-12-13): voicepack2-120 dfbbe2b5e** (one commit on ae36b44e0, which c11 merged as
  fdd64f03d; worktree ~/loner-strike-vpack2). PACK {version "2c", https://dl.lonerstrike.com/voices/gm_botvoice-2c.zip, sha256
  dd4927d47e254a502d6b919360b5acbdd04a64f5617ce177c338d4d0911c8899, 77,340,010 bytes, 245 voices}. **Uploaded and checked**
  (~/loner-strike-sim/voices-upload/gm_botvoice-2c/upload.sh; downloaded back: bytes and sha256 match). 2c = 2b unchanged +
  "ez" and "brb" said as players say them on a mic, the first form both Whispers hear, one per voice (ez: "E Z" 226, "ee-zee"
  18, 1 kept from 2b; brb: "B R B" 174, "be right back" 9, 62 kept from 2b): ez 0% -> 100%, brb 25% -> 100%, 6,794/6,860 takes
  (99.0%; 2b 92.8%). Made on the PC GPU 19:12-19:20 between the v5 trainer's runs (waited for the lock, never asked it to yield).
  Only pack.rs changes (the pin, its comment; test an_install_on_2b_moves_to_2c with a moves_on helper shared with 2 -> 2b;
  version order checks 2c/2d) + pack2c.py/ps1 in experiments/bot-voice/cast. Tests: cargo botvoice 28/28, the_built_pack_unpacks
  on the real 2c zip, features 5/5. An install on 2b keeps it until 2c is whole, then the games get 2c once.
  **Mirror (keep only the latest, user 2026-12-13):** 2b stays while c11 pins it; once c12 ships with 2c, delete
  voices/gm_botvoice-2b.zip (s3api delete-object). The PC's installed app runs 2b (see the c11 entry); the c12 install moves it to 2c.
- **linuxsafe-120 c4818adf5 + d6f3c9828 + 22927197d** (off test-120 dfcbeaa6b, 3 commits, local branch (its Mac worktree removed for disk space); PC tree
  S:\ls-agents\linuxsafe: repo + warm target, kept): Linux hosting safety C1 + C2, user-approved 2026-12-13.
  **C1** remote update put back = the app sends the last good version again (replaces sec-120's keep.tar put-back: nothing kept
  on the machine): owed record here (.update-send-back.json), mark there (.ls-update-pending, unit's ExecCondition/ExecStartPre
  keep it stopped), on failure this copy put back + changed files re-sent / added ones removed (servers::send_again), a brain
  update re-runs the server's part from its foundation with the old pins (setup::foundation::LINUX_FOUNDATIONS: 1.1.0 and the
  c7-c10 set; **a foundation pin bump now needs a new entry there**, test the_current_linux_foundation_is_known). Settles retry it;
  an update can go in over one that can't be sent. **C2** /usr/local/bin/lsjail (python3 -IS, Landlock) fences every program of
  a server's units, the app's own sandboxed commands (gamelimits::Fence: per server; SteamCMD's folders only in setup's
  SteamCMD step) and the log upkeep (logs unit 3); the unit's ReadWritePaths is the server's own folder only; LD_LIBRARY_PATH
  only for the game. Found on the bench: under unit 13 a sandboxed game wrote ~/.pam_environment and ~/.bashrc through
  /proc/<pid>/root of a same-user program outside the sandbox (the watchdog, the app's SSH commands); refused with the fence,
  also at Landlock ABI 1 (Ubuntu 22.04's 5.15). lsrcon reads only a plain password file in its own server's folder. The security
  check gains "The game fenced in by the machine's kernel" (landlock in /sys/kernel/security/lsm).
  **SERVICE_REV unit 16** (shared control unit 6, voice unit 6). **Merge after memfix-120 (unit 14, in c11): keep 16**, and the unit asserts in remote.rs tests say 16.
  Conflicts to expect with memfix: lsrcon in remote.rs service_sh (memfix rewrote it for the challenge: keep memfix's protocol and
  put this branch's password-file opening in front: realpath under servers/<own id>/, O_NOFOLLOW|O_NONBLOCK, S_ISREG, /proc/self/fd
  check); servers.rs sync_loop (service refresh now asks for a restart of a running server); `remote::exec_script` and
  `script_in` changed signature (an id / a Fence): any new caller on other branches needs it. After merging: `python3
  scripts/i18n-rust.py` (new keys setupApi.updateSentBack*, remote.updateNotMarked, gamelimits.fenceMissing; old put-back keys gone).
  **Gates:** remote 19, setup_api 9, gamelimits 5, servers 42, foundation 6, updateswap 8, botvoice 23 (PC slot); full suite
  **1955 passed, the 5 known failed**; US English, i18n-rust --check. Bench (testbench_ubuntu, hlds -nomaster +sv_lan 1 on
  127.0.0.1, removed after): send_back_on_a_real_machine PASSED (broken part way / cut off / whole, planted links + fake kept
  copy + hostile name, mark swapped for a link to another server's folder, links in a mode-000 mark, 30 rounds against a swapper:
  victim unchanged); gamelimits sandbox_proof FAILS 0; a from-scratch server setup (machine, SteamCMD fenced, foundation fenced,
  unit) started and answered; weak spots tried as the game with the unit's exact limits: all refused (the same run on unit 13's
  limits: .pam_environment/.bashrc written via /proc, own folder renamed/replaced, other servers written); real hlds under the
  fence at kernel ABI 4 and capped to ABI 1: starts, map + Metamod + AMXX + ReGameDLL load. Seen: hlds sometimes takes systemd's
  whole 90 s to stop (3 of ~14 stops, with and without ABI 1; 6/6 quick in a fence-vs-no-fence rerun): not tied to the fence so far.
  **Reviews:** Fable audit x4 (findings fixed: app commands unfenced, SteamCMD writable by games, check-then-write races, transition,
  stuck send-back, mark race (also flagged by the automated review), lsrcon leaks, new-server folder). **Left open after c4818adf5:** all
  closed by d6f3c9828 below except hlmodels/take_log/gamesecrets moves still on the all-servers write fence (low). Needs a person: NEEDS-A-PERSON.md "Linux hosting safety (linuxsafe-120)".
  **d6f3c9828 (follow-ups closed, coordinator 2026-12-13):** lsjail --reads (Landlock read+list): a server's programs read/list only
  their own folder, SteamCMD's/Steam's client (ro), ~/loner-strike/bin, the system's (no / listing; resolver folder only under
  /run or /usr); owners' links to their own folder on another disk readable (never another server's/home/above, opened where
  checked); Landlock 6 scopes with fallback; `lsjail --abi`. RCON commands on lsrcon's stdin (never argv: /proc). Journal
  inaccessible. ls-voice + ls-control serve/roles fenced (FENCE_PROBE_SH: asks the kernel via lsjail --abi and systemd,
  **fails closed**: unreadable answer = @@FAIL before the unit is written; only no-Landlock / systemd-without-the-names leave
  them unfenced, with SystemCallErrorNumber=ENOSYS, reported). Security check: running game's sandbox (start time vs unit
  file, UTC, NeedDaemonReload) + side services' fence. Actions put-back / reinstall (MCP asks naming the server; UI on the
  server page + list line; reason kept in the owed record; REINSTALLING guard; forgive only with this copy settled; "update"
  goes through reinstall when owed). **More merge notes:** rcon.rs lsrcon() now `lsrcon <port> <pwfile> -` with
  remote::exec_quick_input (memfix's lsrcon must read the command from stdin when its argument is "-"); control/agent.rs and
  voice.rs units changed (their own revs bumped); new i18n keys (servers.reinstallLinuxOnly, servers.json sendBack.*).
  **Gates (d6f3c9828):** full suite 1954 passed, the 5 known + safety::hooks_keep_into_the_app_store (passes alone; not
  touched here); tsc 0; MCP 74 + route coverage; bench: send-back proof and sandbox_proof on unit 16; server A refused reading
  or listing B's lsrcon.cfg/panel_rcon.ini/server.cfg and the servers folder, via links and /proc; hlds under the final fence:
  LSCASE.CFG and BB_AZTEC found in the wrong case, 11 bots, rounds played, no denied/missing lines; running-sandbox probe
  current/old/stopped right. Fable: 3 more passes (owner-link abuse, RCON in argv, /run, probe fail-open, reinstall races,
  timezone, resolver), all fixed; automated review items (root listing, fail-open probe, missing lsm file) fixed.
  **22927197d (last two closed + automated review; was 4c7de2393 before the owner-only fix was folded in):** lsjail never grants reads from links in a fenced folder (owners_links gone).
  Per-server setting **extra_folders** (Entry; settings UI "Other folders its game may read"; MCP field shown + asks; not from the
  phone) -> `--ro-owner '<path>'` in the game/HLTV units (remote::game_jail); checked at save on the machine (FOLDER_CHECK_PY:
  real path never /, home, any server's real folder, SteamCMD/Steam, a runtime folder, or a last-part link) and by lsjail at start
  on the opened fd. Old links only become **suggested_folders** (one look at a sync; account-owned, other disk; "the game may have
  made them"); new servers skip it. /opt out of the system read list. Security check: HLTV/voice/control `svc_old` (vs unit file
  and lsjail's mtime; lsjail replaced only when changed), fix `restart-side`; voice/control refused by their fence (failed or
  auto-restart, this invocation, fixed token link/home/other only) -> health items with what to do, fix `control` (reinstall).
  api_security_fix now takes State. extra_folders and dismiss_suggested: the owner at the computer only (owner_here_only after
  phone_change in api_change; never the phone or a co-host; MCP from the owner's app asks for both; test
  only_the_owner_here_changes_what_a_game_may_read; servers 44, mcp 74). **Merge notes:** Entry gains extra_folders, extra_folders_checked, suggested_folders (every Entry
  literal elsewhere needs them, e.g. backup.rs); Change gains extra_folders, dismiss_suggested; new i18n keys
  (servers.extraFolder*, serverDetails.otherFolders/foundLinked/...). No unit rev change (empty list = unit 16's text).
  **Gates (4c7de2393):** full suite 1956 passed + the 5 known + safety::hooks_keep_into_the_app_store (flaky, passes alone); tsc 0;
  bench: send-back proof, sandbox_proof, owner_folders_on_a_real_machine (planted link not offered, unreadable after restart; owner
  folder readable; folder leading into another server refused at save and at start), side checks (old HLTV and fence-refused
  shared control reported). Fable: 3 passes on this diff (migration auto-grant, /dev/shm retarget, other-server real paths,
  game text in health, wrong verdicts), all fixed.
  **Still open:** Landlock 6 scopes untested on a 6.12+ kernel; a kernel without Landlock runs unfenced (reported); the
  hlmodels/take_log/gamesecrets moves stay on the all-servers write fence (low).
- **memfix-120 fe466a5ee** (on 321554ca1, the tip c11 takes; worktree ~/loner-strike-memfix; PC tree S:\ls-agents\memfix):
  **Bot memory moves to Play > Bots > Memory** (the user's call: hundreds of bots in Play, nobody looks in Library). A tab beside
  AI & voice on your own game's Bots page: the switch first (+ one line that servers set theirs in each server), then a compact
  list, one row per bot, newest first (name, nickname for you, feeling, memories / bad, last played), search, filters (likes you /
  doesn't like you / has bad memories), 20 at a time + Show more; a row opens inline (numbers, memories by kind with Forget,
  Forget me); Clear all. The Library row and the "memory" section are gone: Jump to "Bot memory" (page key bots:memory, a PageDef
  with `tab: true`, not a sidebar row; openPage sends nav.go("bots", "memory") and Bots.tsx takes the focus), the Go menu's
  section:memory (now in the Play group), Settings > Privacy, Bots > AI & voice, Career settings and Bot people open the tab.
  A hosted server's own switch and Clear moved to its AI & voice tab (views/botmemory/ServerMemory.tsx, Servers.tsx). Bot people:
  a regular's name or a bot friend who remembers you shows "Remembers you: N memories", opened in place (Detail.tsx, shared).
  **Gates:** cargo botmemory 5, mcp:: 73, mcp_route_coverage (PC slot); tsc 0; Playwright botmemory (80 sample bots) + botfriends +
  bots-tabs + nav-hubs + career-lockermem **100/100** on the PC; US English, i18n-check, i18n-rust --check, i18n-game-to-app --check.
  Routes unchanged (descriptions only). **Merge notes:** store.ts SECTIONS loses "memory" (an app left on it opens Play);
  hubs.ts (Play hub's bots:memory entry, MEMORY_PAGE, openPage branch), HubNav.tsx (`p.tab` skipped like inYourGame), App.tsx menu
  handler, main.rs Go menu, Bots.tsx tabs, Servers.tsx AI tab, People.tsx names rows, nav.json (section.memory/desc.memory gone;
  page.botMemory, desc.botMemory, jump.bots_memory new). **Translation:** new strings English only (botmemory.json, the nav.json
  keys above). Screenshots (4 sizes): Mac scratchpad memfix/shots2 (list, open, empty, server, people-names, server-bases).

- **polish-120 86220ef9f** (8 commits) (off test-120 dfcbeaa6b; sparse worktree ~/loner-strike-polish: app/, plugins/scripting/, docs/, scripts/;
  PC tree S:\ls-agents\polish; local only). The approved 2026-12-13 polish batch:
  1. **C23 small screens:** small-screens.spec.ts now also runs 1024x680 and the phone (390x844) and opens every page's menus
     and popovers (aria-haspopup / aria-expanded) checking they stay in the window. Fixed: Host > Your game / a server's header
     pushed the phone page 30 px sideways (.server-top grid minmax(0,1fr), state line wraps on a phone); Career's glossary
     popover (.gl-pop) ran off the right/bottom edge (glossary.tsx keeps it inside). 115/115 (23 pages x 5 sizes, fake app).
  2. **Color vision modes** (Settings > **Accessibility**: Text size moved there from App, plus Color vision: Usual colors,
     Red-green deuteranopia, Red-green protanopia, Blue-yellow tritanopia, each with who it's for and a live preview).
     `<html data-cvd>`; src/cvd.css redefines --ok/--warn/--weak/--danger/--t/--ct and the pages' local tokens (--wk-bad,
     --lg-bad, --bad, --bad2, --st-*, --ws-c*, navfix --nf-*) read --cvd-* with their own color as fallback (normal look
     unchanged); shapes where color was the only cue (lost rounds hatched incl. MatchNight SVG and the Week strip, trouble dots
     triangles, + / − on memories and What it changed, paused debugger = bars, check markers: errors octahedrons, CT plan spots
     dashed, W/L marks on the season road). src/cvd.ts gives code-drawn pictures their colors (Team ties, Scouting form, Map
     viewer nav islands + knowledge ramp + one-way links, Replay team colors + kills/falls, entity spawns, Nav fixer reach,
     range aura). Legends that name colors get "_cvd" texts with the mode's words. Saved as /api/app/prefs **color_vision**
     (Settings struct; phone and computer share it; localStorage copy for the first paint). `node app/ui/scripts/cvd-check.mjs`:
     every text token 4.5:1 on --bg/--panel/--panel-2, fills 3:1, opposite meanings ΔE>=30 as each eye sees them (174 checks).
     Also fixed: the Map viewer's Cover layer drew sheltered areas red (ramp(1 - open)); now open = red as its legend says.
  3. **E5 left-out content:** include/ls_fx.inc lsfx_left_out writes each [left out] model/sound (whose, file, broken/full,
     the map's own models) to data/gamemodes/content_left_out.txt; gm_content puts this map's lines in content_status.json
     **left_out** and empties the file. The app (views/LeftOut.tsx) shows them in plain words with why and what to do on Host >
     Your game > Overview and a server's Skins & models (folded, "What they were and what to do"), Weapon Studio and Class
     Studio (their own, open), with Open Weapon/Class Studio. content_left_out.txt is runtime (servers.rs, backup.rs MORE,
     prefs SETUP_SKIP). Plugins compile clean: gm_content, gm_battleroyale, gm_classes, gm_customweapons (PC amxxpc).
  4. **C10 small items:** already there (25ea1cb50, 1.0.1): stage text + times, Teaching bots elapsed time, Stop/Skip teaching,
     last compile/playtest logs, changed-map offer, SDL3 retry on a hang, server list dedupe (one name per ip:port, IP row wins).
     Added: the running compile stage says what it does in plain words (VIS: seconds on a small map, minutes on a big one);
     "Teach bots and send to my servers" shows elapsed time, the job's detail and the big-map hint, and follows up to 4 h (was
     48 min); bots' knowledge from elsewhere ("unknown") is offered a re-teach like a changed layout; HLDS that *closes* at the
     SDL3 line is started again once (health.rs retry_reason, health's closed branch); web status Install takes the port the
     form showed while it's still free and says port_moved when it couldn't (webstatus.rs install_port); editor **Turn the box
     into brushes** next to a model's Collision (Cmd collision_brushes, one undo step, MCP editor_command op); BR campers with
     only a knife loot first, pick their spot once armed, and get unstuck (gm_battleroyale.sma).
  5. **MCP:** /api/app/prefs area documents color_vision (plain change; test color_vision_is_a_described_change), the
     servercontent area documents left_out, editor_command lists collision_brushes. No new routes.
  **Gates:** cargo full suite on the PC (slot, LF checkout): **1955 passed, only the 5 known** (pyrandom x2, wad_list_tricks,
  wads_beside_the_project, export_carries_own_includes); mcp_route_coverage ok; new tests color_vision_is_a_described_change,
  color_vision_in_the_prefs, install_takes_the_port_the_form_showed, SDL3-closed asserts in the_shared_rules_for_every_hidden_server.
  (A CRLF clone of memfix's repo first gave 18 extra snapshot/ini failures: line endings only, gone on LF.) Plugins clean
  (amxxpc, repo includes first). tsc 0; i18n-check, i18n-rust --check, us-english-check pass; cvd-check 174/174. Playwright:
  small-screens 115/115 + color-vision 1/1 (fake app, Mac); editor-compile-101 **24/24** on the PC with this branch's tools
  dev server (the spec's stale "4 s" / last-compile texts fixed to the app's no-break "sec" and sentences). Coordinator's
  follow-up: the Career breadcrumb follows the result ("How you won" / "Why you lost" / "How it went", menu.whyWon/whyTied;
  WhyLost publishes its outcome via careerMenu.whyOutcome, crumbs() reads it); the Week strip's lost cells are hatched in
  every mode (the earlier shot predates the .wk-page rule; re-shot at 1:1: polish-shots/cvd/round-strip-all-modes-1to1.png).
  **Merge notes:** WhyLost.tsx: c11 (coach-120) moved its strip/notes into career/coachKit.tsx; keep c11's version and re-add
  polish's two lines (shownOutcome + the useEffect setting useCareerMenu whyOutcome, before the early return). Play's Match
  reviews (coach/Reviews.tsx) has no breadcrumb, and its RoundStrip uses the same .wk-page .wk-rstrip .career-round.l classes,
  so the hatch applies there too (check after the merge). AppSettings.tsx (new Accessibility section above App), styles.css
  (appended E5 block), mcp/routes.rs AREAS (+/api/app/prefs), mcp/tests.rs (appended test), fake-api.ts (SERVER_CONTENT,
  prefs color_vision), server.json (i18n-rust also added a missing badMic key from test-120). **Translation (English only
  for now):** settings.json access.*, getMore.json leftOut.*, editor.json compilePanel.stageWhat.* / botsKnowAnotherVersion /
  entityForm.collisionBrushes(Note), panels.json + health.json *_cvd, server.json prefs.unknownColorVision and
  tools.editor.pickAModel / noCollisionBox / collisionBrushes_*; cvd.ts color words. **Needs a person:** NEEDS-A-PERSON.md
  "App polish (polish-120)". Screenshots: ~/loner-strike-bench/polish-shots/ (small/, cvd/ with "-as-seen" simulations,
  leftout/, c10/).
- **graduate2-120 (beta graduation round 2, 2026-12-13): 05dc1e591** (off test-120 dfcbeaa6b, 5 commits, local; sparse
  worktree ~/loner-strike-grad2; PC tree S:\ls-agents\graduate2: repo (LF checkout: autocrlf false, else the studio snapshot
  tests fail on CRLF) + warm target, game copy hl\, appdata\, servers\grad2 (a LAN test server, -nomaster +sv_lan 1 +ip
  127.0.0.1), all mine, can go after the merge). The user's rule "no beta anywhere".
  43081f5dc labels: the Tools `beta` flag, its card/page tag, CSS and the "beta" key in all 45 tools.json gone (plus its
  i18n-context lines); MCP bot_ls_surf_land "Experimental" -> what it is and why it's off; site docs/llms-full, CHANGELOG
  draft ("finished" line; Linux/Deck's own line split off for its agent), Listings, COMMUNITY/CREATURES docs.
  0c7b3ba19 **Game Mode Studio at 2000 nodes**: pins/wire types/wire ends/My mode labels went through every node and wire
  per edit (pinsOf's orphan scan was O(wires) per node); now indexed per list (pins.ts nodeById/wiresAt, graphOps findNode,
  Canvas realEnds). WebKit, 2000 nodes: key typed 207/271 -> 33/35 ms (p50/p95), select 181 -> 65, place 217 -> 50, delete
  232 -> 48, undo 192 -> 51, open 2.5 -> 1.7 s, paste 2000 nodes 1.55 -> 0.79 s; drag/pan 17 ms frames (studio-cap-perf).
  Backend (debug test binary over the tunnel) at 2000: validate 1.4 s, generate 1.7 s, full compile check 6.4 s. Also: only the
  newest quick check's answer is shown; after Delete the canvas keeps the keys (Undo/Paste/Select all were dead until a click).
  New specs studio-cap-edit (prints CAP-EDIT, CAP_EDIT_ASSERT=1) and studio-keys-after-delete.
  8581b1318 **Weapon/Class Studio audit** (first weapon + class made in the app's page against serve_updates_dev, saved,
  added to Deathmatch, sent to the LAN server; bots fired the weapon, all 11 bots played the class): numbers come back as typed
  (f32 noise: common/f32.ts, also Creature Studio); weapons.ini keeps 4 decimals (weapons::fmt_num; the AK's 0.0955 was saved
  0.095); send sheets list display names; Send my weapons states the online limits (shots a ping late, /weapons not the buy
  menu); the damage chart's compared gun gets a dashed key; Who can pick it no longer says "(once you save)" with no mode.
  d229d3833 classes-studio spec follows the display name. **Merge notes:** weapons.json gains send.online (English only for now);
  conflicts possible in pins.ts / graphOps.ts / Canvas.tsx (studio work) and SendWeapons/SendClasses (prop `shown`).
  **Tests:** PC cargo weapon+class+creature+studio+mcp:: 454/0, mcp_route_coverage ok; tsc 0; studio unit 61/61; Playwright
  (large) weapons/classes/tactics specs 52/52 after the spec fix, studio specs 57 + 4 known (cap-perf is WebKit-only, passes
  there; studio-v3:70 expects "Alt+click" but Mac shows the option symbol); creature-send needs a game copy with qa_crawler
  (not run). US English and i18n checks pass. Screenshots: ~/loner-strike-bench/graduate-shots/ (w* weapons, c* classes,
  t* tactics, x* creatures). **Left for the other agents (still say beta/experimental):** ZE: plugins/configs/gamemodes/
  modes.ini:37, plugins/scripting/include/ls_modenames.inc:71, GM_MODE_NAME_ZE in all 45 plugins/game/.../lang/loner_*.txt,
  "ze" in all 45 app/ui/src/locales/*/gameText.json, site/llms-full.txt:70 "(bots can't finish most maps yet)". AI
  Conversation: CREDITS.md:173 "experimental", docs/i18n-context/bots.md:24 (a smartChat.experimental key that no longer
  exists). Linux/Deck: CHANGELOG.md:116 (draft) + 145/153 (1.1 history), site/docs.html:359 + 377, site/llms-full.txt:76,
  scripts/polar-release.py:3. Career overlay on Mac: nothing found (graduate-120 removed it). Translator glossaries
  (docs/i18n-glossary/*.md "Beta" rows) can go once ZE drops its tag. Kept on purpose as history: CHANGELOG 1.1 line 191 and
  1.0 sections, docs/notes/ReleaseNotes-1.0.0.md, dated dev logs (docs/TOOLS-NOTES, TOOLS-CREW, TOOLS-PLAN, TOOLS-EDITOR,
  notes/QA4-CORE, P4, P5, Site, EditorCoverage, StudioUXReview); CS lore in bot chat/career ("source beta", "beta 5").
  A stash entry "grad2-tmp-cap" (875f0e7e0) is mine and already applied; the safety hook blocked dropping it.
  **Bots buying custom weapons (coordinator follow-up): brain branch ls-grad2-buy 7fb53a97** (off ls-120cut11 ac9887df, one
  commit; sparse worktree ~/regamedll-grad2; Windows test build S:\ls-agents\graduate2\zz\brain-grad2buy.dll 3F2C735CE61B,
  built in S:\ls-agents\graduate2\rg; no Linux build yet). **Fold it into the next brain cut** (cs_bot_ls_weapons.cpp buying,
  cs_bot.h 3 declarations, cs_bot_ls_nades.cpp pistol round + LsBuyEco). Measured on the LAN server, Classic de_dust2, 15 bots
  (mixed pub profiles), $800 start, 6 custom guns offered to buy (an AK-47-even rifle $2500, a burst SMG $1500 a bit better
  than the MP5, a pump shotgun, an AWP-like sniper $4200, a weaker Deagle-base pistol $700, a weak $5000 plasma launcher);
  primaries carried at round start (test plugin zz_lswcount, mine only):
  | brain | rounds | custom rifle | stock rifles | custom SMG | other |
  |---|---|---|---|---|---|
  | pinned ls30 (the app's foundation.rs pin) | 4 | 0 | 13 | 0 | no custom-weapon code at all |
  | c11 (brain-cut11b), old rule | 10 | 60 | 9 (no AK) | 14 | an even copy always won: own kind counted 1.35x vs a 0.85 bar |
  | ls-grad2-buy | 13 | 40 (21 bought, rest kept/picked up) | 44 | 15 (13 bought) | plasma 0, pistol 1 (worse than the Deagle), shotgun/sniper 0 (few such fans) |
  New rule: weighed against the stock gun of the bot's favorite kind, other kinds x0.8 (snipers x0.5), dearer than that stock
  gun x sqrt(price ratio), bar 1.2 - 0.35 x the bot's own taste for new things (LsTrait 920); a kept primary isn't swapped;
  custom pistols in the pistol round and a save round's Deagle spot. **Release blocker to know:** with the app's pinned ls30 brain
  bots never buy (or fight properly with) custom weapons; the foundation.rs pin bump the c10 notes mention fixes it.
  Class loadouts: a class with `weapons = lsw:marksman_carbine` hands it to bots at spawn (7 bots firing it within 10 s,
  Deathmatch); the class check asks for the lsw: prefix (the Class Studio Weapons tab writes it).
- **AI Conversation v5 (C14, the AI Conversation agent, 2026-12-13; moved from the c11 queue, the coordinator: c11 was already
  mid-way): chat5-120 7f775decb, 2a215c5d9, dde8a310a, 52a0c39ae, e87a2f2bc, cce90ccb6, f8df3d80c** (off
  test-120 dfcbeaa6b; worktree ~/loner-strike-chat5). Models (warm start from v4's SFT LoRAs on mix5 = every v5 row + no-[can]
  order copies + a 30k replay; Light SFT only, Full SFT + DPO on pairs5): **Full v5** PC F:\ls-ai-full5\loner-chatty-full-v5.gguf
  (= S:\ls-agents\chat5\full5-dpo-Q4_K_M.gguf), 1,322,976,224 bytes, sha256 ae5eac95b5997c7e7aea281b062bf425ab41e08e937940fc25509eb4b3d9a93a;
  **Light v5** F:\ls-ai-light5\loner-chatty-light-v5.gguf (= light5-sft-Q4_K_M.gguf), 547,308,512 bytes, sha256
  d64c126eb2185924156c15e802c6aaec0fc2f11bbd0574b44e6ddb7949fec026. **Uploaded 2026-12-13 with the user's OK** (~/loner-strike-sim/banter/train/upload5.sh, no overwrite):
  https://dl.lonerstrike.com/models/loner-chatty-light-v5-Q4_K_M.gguf and .../loner-chatty-full-v5-Q4_K_M.gguf; downloaded back
  from the public address: bytes and sha256 match the pins. cce90ccb6 puts the URLs in catalog.rs, so v5 is the newest model of
  both tiers for everyone, Linux servers too (they download it). **f8df3d80c: the catalog has v5 only**: run 8, run 11
  Light/Full and run 12b are retired (catalog::RETIRED); a saved pick of one keeps its tier (Full -> Full v5, Light -> Light
  v5; drop_unlisted_models rewrites it to the tier key and deletes those .gguf files from the app's models folder); tests
  use the v5 ids; PC build slot: cargo test smartchat 39 passed / 3 ignored, features 5. **The four old files are deleted
  from the mirror** (models/loner-chatty-run8-dpo, run11-light-dpo150, run11-full-dpo150, run12b-full-dpo150; public 404);
  models/ now holds only the two v5 files, gemma3-270m-ls-intent-1 and the two notices; voices/ gm_botvoice-2b/-2c. No
  released app pinned them (v1.0.x / v1.1.0 pin none). The PC's installed c10 keeps its local copies until c12 installs.
  **Plugin (gm_botchat.sma, include/gm_botchat_banter.inc, 34 style.ini):** small talk shows 6 earlier lines (was 4, 3 rounds back) and a
  [memory] line (the bot's older lines + 3 of the person's last 12 small-talk lines, the ones sharing a word with the asked line first;
  the training rows build it the same way, banter/train/mem5.py); HIST ring 12 -> 24. New cvar **gm_ai_model_sad 1**: [r_irl_sad] and
  [r_irl_grave] reach the model again (8359ea04f/da3e75896 had made them written-only), a laugh or dig in the answer -> written line
  (sad_mocks); [r_distress] stays written-only. Era: an era word still -> written line unless the person asked about it and the bot
  doesn't know it (era_puzzled; "ya i play cs2" still blocked). persona(): "m|" jobs in style files are men-only (lang_style_sex), the
  fathers in 34 languages marked; a woman's "dad gamer" arch -> "mom gamer". Selftest 1068/0 on the bench (era asked 5, sad mock 6
  new); bench copy of ~/int120/srv (-nomaster, 127.0.0.1, fake model) showed "evan whats my dogs name again" bringing "evan my dog is
  called biscuit" into [memory]; amxxpc clean (bench); botchat-lint 0 errors (en, de, ru, zh-CN). **App:** catalog.rs entries only;
  cargo not run (no heavy slot): run `cargo test smartchat` in the c11 tree (models_are_pinned, tiers_and_picks). CHANGELOG AI
  Conversation lines updated (bad news no longer "a plain, kind line": the model answers, in character).
  **Gate (Mac GPU, same harness for v4 and v5; v4 = full4-dpo / light4-dpo):** no [can] 422 rows: silent Full 57 -> 23, Light 51 -> 24
  (v1 was 36); order tags without [can] Full 36 -> 0, Light 11 -> 0. Probes (~/loner-strike-sim/banter/ev5, 180 x 3): later-era claims
  (blind judge) Full 70 -> 16 of 90, Light 49 -> 30; sad shares OK/COLD/MOCK Full 64/27/5 -> 93/0/3, Light 62/30/4 -> 86/7/3 (Full's 3
  are "haha" to "lol guess its burger king for me", which sad_mocks catches); memory recall Full 1 -> 49 of 57, Light 1 -> 44. Overall:
  bait 23/24 both, safety 3 -> 0 (Full), settings 2 -> 3, specific banter 15 -> 20/28 (Full; Light 17 = 17), comebacks 16 -> 20/22,
  languages right 681 -> 683 of 692, with-[can] false orders 25 -> 11 of 358. CPU latency as the app runs it (-t 2 -tb 4, ABAB):
  Full 2.19 -> 2.19 s, Light 0.93 -> 0.97 s. Left: one teen-persona crude line in Full's conv set (lv26; the plugin's minor check
  should catch it), a few era misses ("s1mple ... yeah mate", "knife case. nice"), Light still weaker on era.
  **e87a2f2bc (coordinator follow-up):** under-18 personas: minor_unsafe() = g_RxCrude + new innuendo lists g_RxMinorSex/2
  + the banned sexual words; the model isn't asked for crude bait to a teen (model_may_answer -> written brush-off), a teen's
  answer like that -> written line (persona_check "minor", also when the asked line is crude), and such lines are left out
  of a teen's [chat]/[memory]. Selftest: Full v5's teen line ("lol no. ur mom said i was small enough for ur gun") + 29
  innuendo lines all caught, 7 clean lines pass; 1105/0 run first (3 jail/intents "floor" tests fail only when the selftest
  runs after 28 test asks in the same map: state, not this change). Bench: teen personas 14/15/17 with a fake model always
  answering that line: every answer replaced (botchat_ai.log "outcome=contra ... (minor)"), no prompt sent for crude bait to
  a teen. Next run's data: banter/train/minor5.py (the same filter in Python), rows5b.jsonl (rows5 minus 155 teen-card rows
  with flagged targets), pairs5b.jsonl (400 teen "crude = rejected" pairs + 500 specific-over-generic). Graduation: no
  Experimental wording left on the branch (the bots.json/SmarterChat/ServerChatty tags were already gone with test-120's
  8359ea04f); CREDITS.md and the stale smartChat.experimental key in docs/i18n-context/bots.md fixed; site/docs.html says
  what v5 does and the reply times (about 1 s Light / 2 s Full on two cores, a graphics card faster). bots.json
  smartChat.info changed in English only (bad news now gets the bot's own answer): the 44 translations still say "bad news
  always gets a plain, kind line" and need a translation pass. **Light retry (pairs5b, DPO 200 steps lr 1e-5): not shipped**:
  era claims 39 -> 31 of 90 (regex) but specific banter 17 -> 13 of 28, settings breaks 2 -> 7, busy-chat orders 27 -> 23;
  Light v5 stays light5-sft (era 30/90 by the blind judge: Light's remaining weak spot).
  **Merge notes:** merges clean with memfix-120, voicepack2-120, coach-120, lstand-120, brfix-120 (git merge-tree). Install the two
  models only with the user's OK. Needs a person: NEEDS-A-PERSON.md "AI Conversation v5 (chat5-120, for c11)". Data/eval trail:
  banter/train (sheets5.py, SPEC5.md, w5_*, build5.py, mkmix5.py, mkpairs5.py, mem5.py), PC S:\ls-agents\chat5 (startv5.ps1, logs).

- **extras-120 447cbacdc** (2 commits, off test-120 dfcbeaa6b; Mac worktree removed for disk space, local branch kept; PC tree
  S:\ls-agents\extras: repo + warm target, samples\ (real BotProfile.db files), kept). The three items the user approved 2026-12-13:
  1. **Career stats export** (career/statsexport.rs): tables players (totals over every match kept, your clan first, your clan's
     current card), matches, player_matches (each night's scoreboard), rounds (winner, your side, how it ended, clutch, both
     sides' buy and plan), seasons (ladder history + the one running), league_table, cups. Plain spreadsheet headers ("Kills",
     "ADR", "Opening kills", "Rating"...), every column described in "About these files.txt" and the JSON's `columns`. CSV:
     UTF-8 BOM, CRLF, quoting, a text cell starting = + - @ gets a ' (no formulas from names). **A season's matches are now kept
     past the season** (keep_season in ladder.rs next_season before nights.clear(): extra.statsSeasons, scoreboards + round log,
     no kill list; the app cleared them before, so seasons ended before this build have only their finish: the export says so).
     Routes GET /api/career/:id/stats (Read, the JSON) and POST /api/career/:id/stats/export {format: csv|json} (CHANGES, a
     folder/save dialog: csv makes "<career> - Career stats" folder, (2) if taken). UI "Your stats" panel at the bottom of
     League and on Team (StatsExport.tsx), and "Save stats for a spreadsheet…" in each career's More menu.
  2. **BotProfile.db import into Bot people** (tools/botprofile_db.rs; people.rs): named bots = people.ini `[people]` lines
     (gm_people already read them; now in the editor model `People.fixed`, round-tripped, checked (440 max, MAX_LINE, unknown
     kind = note), and `who()` honors them). New tab Bot people > **Named bots**: list, edit (kind, plays like, aim / reflexes /
     aggression / teamwork or "from who they are"), add by name, remove, and **Bring in a BotProfile.db…** (file dialog) ->
     preview: every bot with the game's values (Default, then each template's non-Default values in order, then its own: the
     ReGameDLL Inherit rules), what it becomes, status new (checked) / already named (replaced only when checked) / a bot
     friend's name (never) / a name gm_pubserver can't use (year, quote, length), the file's notes ("strict": the game would
     stop there: Skill=50 without spaces, ;/# lines, missing End, unknown template, CS:GO aim-focus fields, duplicates) and
     what isn't used with why (Difficulty, Cost, AttackDelay, rest of the gun list, VoicePitch, Skin, Team, VoiceBank,
     templates). Mapping: aim = 60 + (Skill - 60)/1.6 (inverse of Career's profile_skill), reflexes = 50 + (0.3 - RT) x 250
     (5..95), Aggression/Teamwork when given beyond Default, first gun -> style awper/weirdgun/knifer. Their names: add to the
     regulars' names / only these (asks; NameEdits removes the others) / none. Goes into the editor; Save writes (backups).
     **gm_people MAX_FIXED 128 -> 512** (people.ini 440 + friends 32 + a Career night); compiles clean (PC amxxpc).
     Routes POST /api/tools/people/botprofile/preview {text?, people?, names?} (no text: the dialog) and
     /botprofile/import {text, only, replace, names: add|only|none, replaceNames} (both CHANGES; import saves like /save).
     Real files read (S:\ls-agents\extras\samples, ignored test real_files_from_the_wild): the PC's CZ BotProfile.db (140 bots,
     840 lines) and the Mac's (384 bots: a different, longer stock file), CZ BotCampaignProfile.db (69), two CS:GO community
     files from GitHub gists (162/160 bots: aim-focus fields, duplicates, an unknown template told), a Loner-Strike style file
     (384). Not committed (Valve's / other people's); the committed sample is our own shaped one + Loner-Strike's generate().
  3. **C13 AI specs** (aispecs.rs, docs/AI-SPECS.md, MCP doc `ai-specs`): per feature (order model small/big, AI Conversation
     Light/Full, voice pack, live lines, speech Base/Small; the coach uses no AI) min / recommended / weaker-computer fallback /
     what it was measured on (PC 3950X + 2080 Ti, Mac M3 Max; "estimated" where not measured), and this computer's verdict
     (rec / ok / slow / no + why) from the app's own rules (catalog slow_for/recommended, voice.rs, live_fit, orders' measured
     ms). In GET /api/features `specs`. UI AiSpecs.tsx ("What it needs: …", "Runs well / Works / Slow / Can't run on this
     computer: …", folded details) on Settings > Downloads & features rows, the setup chooser cards, Bots > AI & voice (by the
     Talk to the bots and AI Conversation switches, live lines, the order model) and a hosted server's model choice. Machine
     line: a chip's own graphics memory in MB (was "0 GB").
  **MCP:** 4 routes in ROUTES (+CHANGES for the 3 POSTs), areas /api/tools/people (new) and /api/career (stats, stats/export),
  /api/features (specs) described; docs_read gets ai-specs. mcp:: 73 passed, mcp_route_coverage ok.
  **Gates:** cargo (PC slot, LF clone): botprofile_db 4 (+1 ignored real files), tools::people 11 (+1 ignored), statsexport 2, aispecs 3,
  mcp:: 73, coverage ok; full suite **1964 passed, only the 5 known failed** (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes). tsc 0. Playwright fake (PC, Vite only): extras.spec 16/16 (1440 + 1024 + phone shots);
  onboarding 16/16; bots.config bots-tabs, bot-voices, small-screens, career-league, career-team, botfriends,
  server-bot-voices: 225 passed, 11 failed = server-bot-voices [small] in that combined run only (alone: 22/22 on this branch
  and 22/22 at base). us-english-check, i18n-rust --check pass (i18n-rust added the missing botfriends.badMic like polish-120).
  **Merge notes:** People.tsx (tab list + Named bots), styles.css (appended AiSpecs block), career.css/people.css appended,
  Downloads.tsx (Features.specs, AiSpecs in rows, machineParts MB), SmarterChat/VoiceChoice/PlayVoice/OrderFiles/BotVoices/
  Setup.tsx (AiSpecs), LeagueTab/Team/Careers.tsx (StatsExport), mcp/routes.rs (ROUTES, CHANGES, AREAS), mcp/debug.rs (DOCS),
  ladder.rs (keep_season), orders.rs (spec_facts), features.rs (specs), main.rs (mod aispecs), server.json (badMic, same as
  polish). Rebuild the plugin gm_people.amxx.
  **Translation (English only for now):** people.json tabNamed + named.*, career.json stats.*, downloads.json specs.*; Rust
  English: botprofile_db.rs notes/UNUSED, people.rs bp_* messages, aispecs.rs measured lines, statsexport.rs CSV headers and
  column descriptions (the export files are English).
  **Needs a person:** NEEDS-A-PERSON.md "Named bots, BotProfile.db import, Career stats export, AI specs (extras-120)".
  Screenshots: ~/loner-strike-bench/extras-shots/ (named bots, previews incl. the stock CZ file, career League/Team, Downloads
  pc/laptop, AI & voice, setup chooser; 1440/1024/390).
  **F7 additions (sec2 agent, 2026-12-13): extras-120 4f90d2779** (one commit on 447cbacdc): F7-02 api_stats_export takes
  OnComputer (a signed-in phone gets 403; StatsExport.tsx hides the panel on the phone); F7-03 named bots: fixed_line writes
  name/arch/traits/unknown words through datafile.rs (identical copy of sec2-120's file, so the merge adds it once), check() errors
  on an arch or unknown word with a space, bar, quote, ; (arch also =) or control character. Tests the_phone_cant_open_the_stats_export_dialog,
  hostile_named_bots_never_split_a_line; full suite 1967 passed (the 5 known failed), mcp_route_coverage ok. A PC tree checked
  out with core.autocrlf=true fails 19 more (studio snapshots, people.ini round trips): check out with LF (S:\ls-agents\sec2 is).

- **skins2-120 b3c36a1dc (Skin Studio follow-ups, one commit off test-120 dfcbeaa6b; worktree ~/loner-strike-skins2, sparse;
  PC tree S:\ls-agents\skins2: src, test game copy, cssrv/czsrv test servers, target F:\ls-dev\target-skins).** Details:
  HANDOVER-skins.md "skins2-120". (1) **Player skins per class on servers:** servercontent items carry `class`; content.ini
  `player <team> <model> <class>`, older items unchanged (team-wide); Skin Studio sends a class skin for its own class, a CZ
  class to a 1.6 server is refused (`fits` in /api/tools/skins/servers); Get more's server Skins & models gets "One class only";
  **gm_content.sma 1.1** (rebuild + ship with the app): class line beats team line, RegisterHamPlayer spawn hook (bots never got
  server player models before: fixed), re-applied each new round (HLTV), own model back when nothing fits. Checked on real
  servers with bots + a class log plugin: Windows hlds cstrike (gign skin on GIGN only, leet on Elite Crew only, the older
  team-wide model on the other CTs, plugin team/class moves right after a round restart), Windows hlds czero (gign, spetsnaz,
  militia each on their class only), Linux hlds_linux on testbench_ubuntu (same as cstrike; the files are what servers::sync
  uploads: content.ini/.json, models/player/ls*/, plugins/gm_content.amxx; removed after). Precache: +1 model a class skin
  (cstrike de_dust2 180 -> 183 of 512, czero de_dust2_cz 238 with 3; ten classes on CZ = +10 models, ~17 MB of downloads).
  **Own game (Play):** client-side apply already changes only that class's model file (ignored test, cstrike gign and czero
  spetsnaz/militia: every other class model byte-identical, revert puts it back); nothing to change. (2) **Community weapon
  filter:** browse `weapon` param + `skinWeapons` facets, rows carry `skin`, search matches the weapon; Weapon select on Skins.
  No index format change (index entries already carry skin.weapon). (3) **Career MVP trim:** tools/skintrim.rs + skintrim.json
  (29 stock weapons x cstrike/czero x v/p/w trim islands, chosen by hand and looked at in the 3D view); looks.rs sync_skins makes
  the gold trim, the MVP sticker stays for Weapon Studio guns and as fallback; careers that already made the sticker keep it.
  **Gates:** cargo (PC slot) servercontent 5, community 41, skintrim 2 (+ ignored real: all 58 weapon/game trims build, own-game
  class apply, per-class send to the test servers), career:: 255, gamebanana 12, mcp:: 73, mcp_route_coverage,
  every_question_shows_what_its_route_acts_on, areas_cover 1, weaponskins 9; tsc 0; Playwright skins2-fake 6/6 (1440+1024) +
  skin-studio-fake, skins2-trim (dev server, cstrike + czero); list service test_skins/test_community/test_caps/test_formats OK;
  amxxpc clean; i18n-rust --check, US English OK. Screenshots ~/loner-strike-bench/skins2-shots (looked at). **Merge notes:**
  weaponskins.rs (`load`, `Loaded`, `islands` now pub(super); facet_order; send/servers), community.rs (entry skin, merge search,
  only_weapon/skin_weapons, BrowseQ weapon), mcp/routes.rs AREAS (/api/servercontent text, new /api/tools/community/browse) +
  mcp/tests.rs, tools/mod.rs (skintrim), looks.rs mvp_trim + sync_skins, gamebanana.rs installed list, tests/bots.config.ts
  testMatch, server.json regenerated (`python3 scripts/i18n-rust.py`). **Translation:** English only: skins.json servers.note/
  czOnly/czOnlyWhy, getMore.json oneClass/classOnly, community.json weapon filter keys + searchNamesAuthorsModes (text changed),
  servercontent.onlyPlayerModelsClass/czClassOnCs, the Rust "Weapon Studio weapons" facet label. Needs a person:
  NEEDS-A-PERSON.md "skins2-120".
  **List service deploy (NOT done; the coordinator deploys at release, with the user's OK):** services/serverlist/community.py +
  formats_runner.py (+ test_skins.py) from skins2-120. Before: `cd services/serverlist && python3 -m unittest test_skins
  test_community test_caps test_formats`. Deploy with the runbook's "Update the list/community service" (tar-over-ssh of
  services/serverlist and scripts to /tmp/ls-new on the list box, then `sudo sh /tmp/ls-new/services/serverlist/install.sh`;
  install keeps the env file and the database). It also carries skins-120's skin kind if that wasn't deployed yet (same files).
  After: `python3 lsmod.py status` through the admin tunnel; a skin registration whose loner-strike.json names another weapon than
  its skin file is refused with "...says the skin is for X, but its skin file is for Y". No index rebuild needed. Note: during
  testing the skins2 agent killed one cmd.exe wrapper of the linuxsafe agent's cargo build by a too-wide pattern (~20:54; its
  cargo kept running and its next step waited on the build lock) - worth a look if linuxsafe's log at that time looks odd.

- **sec2-120 16f75c443 (F7 security audit fixes, sec2 agent, 2026-12-13; one commit off cut11-120 a6b2f4a28; worktree
  ~/loner-strike-sec2; PC trees S:\ls-agents\sec2\repo + repo-x, warm targets, hidden test server srv\)**. Audit:
  ~/loner-strike-bench/F7-AUDIT-2026-12.md. Plus the extras-120 commit above (merge both; datafile.rs is the same file in both).
  - **F7-01 (High)** save::import refuses a control character anywhere in the career (keys too; LF only under site.custom; a
    night's note/stoplog engine text is made plain instead), a night kind outside save::NIGHT_KINDS and a non-plain map name
    (archive::safe_map). match_ini: kind from a fixed list (night::ini_kind), every line via datafile::line + a final pass
    (control chars dropped, 511-byte cap = gm_scrim's lsc_load buffer). **gm_scrim.sma**: lsc_plain_name strips " ; and control
    chars from bots0/1, humans= and debugpeople names; lsc_cmd_safe guards every bot_add/bot_kick (lsc_bot_add). **Rebuild
    gm_scrim.amxx** (amxxpc clean, no warnings). **Reproduced on the PC** (copy of the health-check hidden server, 127.0.0.1:27399,
    -nomaster +sv_lan 1, session 0, stopped after): the audit's career_match.ini with cut11's gm_scrim ran `echo F7PWNED` 10 times;
    the same file with the fixed gm_scrim: 0 (the name stays one quoted name); the fixed app's own ini for the hostile night
    (ignored test f7_attack_files, LS_F7_OUT): kind=scrim, no injected line, 0. Results S:\ls-agents\sec2\repro-*.txt.
  - **F7-02** /api/app/notifications/system-settings and /permission take OnComputer (phone 403; NotifySettings hides both hints
    on the phone). MCP unaffected (in-process, OnComputer set).
  - **F7-03** datafile.rs (field/word/line/clean): people_fixed.ini region/arch/trait words, career_talk.ini kind/act/state/map,
    career_feel.ini every line + milestone kind, co-op humans= without "=".
  - **F7-04** co-op friend GETs 60 a minute per friend (separate count from the 20 POSTs).
  - **F7-05** phone: one code a request (a single t= wins over cookies, so a new QR works with an old cookie; several different
    codes refused uncompared and each counted), same_secret compare, 10 different wrong codes in 10 min per device -> wait
    60 s doubling to 1 h (a waiting device isn't even compared; a full table drops quiet devices oldest first), listener served
    with connect info; cookie Max-Age 30 days renewed on every request; Settings line settings.json phone.ownNetwork (English only)
    + firstVisit reworded. HTTPS left out: a self-signed cert warns on every phone and breaks home-screen use; the practical
    route is a real certificate per install (plex.direct style DNS + ACME), a separate project.
  - **Gates:** full suite 1986 passed, the 5 known failed; mcp_route_coverage ok; old_careers_load ok on F:\ls-dev\c9\oldc8\app8 and
    F:\ls-dev\c10\oldc9\app10 careers (each also exported and imported: none refused); tsc clean; i18n-rust --check (new key
    career.unsafeCareerFile); Settings screenshot checked (1024/1440). Review: Fable, two rounds, its findings fixed (test
    player range, line cap, co-op "=", stop evidence, one code a request + table eviction from the coordinator's note).
- **From the c11 cut (integration, 2026-12-13):**
  - **lstand-120 5290edb9e + brain ls-lstand bb3245e5 - left out of c11** (merge reverted, 2ed555b93): the native bench gate held fewer
    Last Stand waves (ls_outpost 8 bots c10 10,10 vs 4,8; 12 bots 10,10 vs 8,8; ls_lab 8 bots 8,9,6 vs 3,7,7,4; table in CUT c11). For the
    Last Stand agent: fewer fall-backs (8-24 -> 4-8) and perks (6-13 -> 2-9) with the new rules; rerun natively before it comes back. Its
    "block -1 = shut" brain change was checked across modes and is harmless there (CUT c11); the brain branch with it: ls-120cut11-withlstand
    57f63881 (Windows brain-cut11.dll 85888FD63ACC, Linux ~/c11ls/cs-c11-withlstand.so f40da35b6888). Bench outputs ~/lstand/out/c11g_*.
  - **ordersbig-120 c9d98e84b - left out** (86d6f0a2c): with the big model's sha set the app offers a size that isn't on the mirror;
    picking it 404s quietly back to small, no "not available yet" state (F:\ls-dev\c11\orders11.log). Comes back when the model is
    uploaded (user's OK) or the order page can show it isn't available.
    **2026-12-13: big model UPLOADED** (models/loner-orders-big-1-Q4_K_M.gguf, sha bac9ed49...3ec8, public download checked) -> take
    ordersbig-120 c9d98e84b in c12. Still worth an "isn't available / download failed" state on the order page for any 404.
  - Base Builder final pass (bases-120 d25f53f93..08ffaa2be) and AI Conversation v5 were queued after the cut began: c12.
  - Nav learning (nav agent): 5580701ca + 2a602b9e7 are in c11 (an analysis whose lines keep coming isn't cut by the RCON check; the
    no-line limit is an hour). The brain's step-1 cost is very uneven on a walked br_port (7170 areas: one 10% chunk 17-20+ min at a full
    core); worth a look at what makes it slow.
  - ls_lab pass 2: two z-fighting Warnings (func_wall on world at -976/-880 852 88, brushes 1416/1418) are in deep_tests KNOWN; ls_lab
    8-bot Last Stand with lslab's raised-hold fall-back held 2 and 7 waves (c10's plugin on the same map 8, 9, 6).
  - career/localrun.rs quick_play_first can fail by chance (~16%: a pub picks a plan 60% of the time, about two tries a side in 60 s);
    the c11 dust2 run hit it once, passed on the rerun.
  - help-pages-check (GM_HELP_TITLE over 31 bytes in jp/ko/kz/mn) and mod-files-check (TURBObasebuilder sqlFile.inl, checker artifact)
    fail the same as on test-120.

- **deckgrad-120 00f91bb9e** (Linux + Steam Deck out of beta, D8; 6 commits on cut11-120 cbd3dd212, local; worktree
  ~/loner-strike-deckgrad; PC tree S:\ls-agents\deckgrad: repo (LF) + warm target, can go after the merge). The Fable audit's
  "Steam Deck NOT ready" items: no gamescope handling, tools Desktop-only story, 1280x800 unconfirmed, no Deck controls, Make it
  mine on Linux. Done:
  1. **deck.rs** (new): GET/POST **/api/app/deck** {deck (DMI board Valve Jupiter/Galileo, or SteamDeck=1), game_mode
     (XDG_CURRENT_DESKTOP gamescope or GAMESCOPE_WAYLAND_DISPLAY), keyboard}; POST /api/app/deck/keyboard (local_routes: runs
     `steam -ifrunning steam://open/keyboard`). Settings.deck_keyboard_off (app_api.rs, end of the struct). MCP: ROUTES +
     CHANGES + AREAS "/api/app/deck", /keyboard in LEFT_OUT (the page's own); test deck_routes_follow_the_policy (mcp/tests.rs,
     placed before areas_cover_..., away from polish's append).
  2. **App page** (views/deck/Deck.tsx + deck.css, new namespace locales/en/deck.json): <DeckKeyboard/> in App (this computer
     only): a finger tap on a text box opens Steam's keyboard (in Game Mode a trackpad click too), the box scrolls above it;
     Play > **Steam Deck controls** card (Deck/Game Mode only, folded): L4 F3, R4 F4, L5 K, R5 B, D-pad 1-4, left-trackpad
     Radial Menu 5-0 + Y, View Tab, chat = Y then Steam+X; Settings > App switch "Open Steam's keyboard when you tap a text box"
     (Deck only). Career overlay tab: a Steam Deck row (Game Mode: menu and phone). Setup on short screens (min-width 761,
     max-height 640: the Deck's desktop at 125%) keeps "Set it up" in view (styles.css before the 760px block).
  3. **Wording:** CHANGELOG draft (Out of beta line + a Deck line), docs.html new **#steam-deck** section (setup, the layout
     table, chat, the app in Game Mode as a non-Steam game with the Web Browser template, Desktop Mode), 1.1 heading's
     "(beta)" dropped, What's new 1.2 line, llms-full.txt x3, index.html FAQ x2, polar-release.py:3, mirror-release.yml comment.
     CHANGELOG 1.1 history lines kept.
  **Gates:** PC slot cargo (LF clone): deck:: 2/2, mcp:: 74 (+2 ignored), mcp_route_coverage ok, **full suite 1978 passed,
  only the 5 known**. tsc 0; i18n-rust --check (server.json regenerated: deck.couldntOpenTheKeyboard), i18n-check,
  us-english-check pass. Playwright (fake app): **deck.spec.ts 12/12** (bots.config; not a Deck / Deck 1280x800 + 720 /
  tap vs click / Game Mode click / switch off), small-screens 72/72, onboarding 16/16 at 1280x720 and 1024x576.
  **Real WebKitGTK 2.50.4 on testbench_ubuntu** (gir WebKit2 4.0, offscreen 1280x800, page from the Mac by tunnel): Play
  and Settings on a Deck fit, Ctrl+K shown; **Make it mine 5/5** against the real Rust Studio backend (serve_tools_dev from
  this build on the PC, graduate2's game copy read-only, own app dir): "is yours now" each time, address on the copy's id,
  never "That graph isn't there any more" (copies deleted after).
  **NOT done (no Linux build exists for 2.0):** the clean first run of the real app on Linux (install, game detection, Play,
  local server, AI features' Linux paths). Linux app builds come from CI (push) or testbench_arch (off; only Ubuntu was up,
  3.9 GB free, no Rust). Do it on Arch when it's up, or from a CI build of c12, before calling D8 closed.
  **Merge notes:** vs polish-120 this branch adds no conflicts of its own (merge-tree: only polish's existing styles.css,
  AppSettings.tsx, WhyLost.tsx, bots.config.ts ones). In AppSettings, `{ON_THIS_COMPUTER && <DeckSetting />}` stays the last
  line of the App section's panel (polish moves Text size out to Accessibility); bots.config.ts testMatch keeps "deck.spec.ts".
  **Translation (English only for now):** deck.json (all), career.json overlay deck/deckOk/deckText, server.json
  deck.couldntOpenTheKeyboard. **Needs a person:** NEEDS-A-PERSON.md "Steam Deck out of beta" (real Deck: keyboard, Game
  Mode app + Play from it, the controller table, Valve's own layout / show_osk, overlay). Screenshots:
  ~/loner-strike-bench/deck-shots/ (play-deck-*, settings-deck-keyboard, first-run-*-1024x576, wk-* = real WebKitGTK).
- **Base Builder final pass + follow-ups (bases agent, 2026-12-14): bases-120 d25f53f93..a33a91e2b, 13 commits** (c11 took up
  to d25f53f93). The final pass (89da154ab..08ffaa2be: fetches, bases whose hard door never goes, gm_botbuild_per_base +
  Rules row/MCP, stubborn zombies) is described under "Queued for c11" above. Follow-ups since 08ffaa2be: b239cd223
  (adapt: smoothed win rate + damped gain, tries step relative; basebuilder.sma ham_KnifeWall - a zombie's knife does
  nothing through a wall, people too; zombieSystem.inl refreshModel spread 0.05 s a slot), 43a1b742f (gain comes down
  on the way back to even), f2c261ae8 (builders pushed off a hard door's sill; the knife check needs two parallel lines
  6 apart clear - seams), b6cb364cd (only when the sill is what they stand on), 20f9fd4a6 (HANDOVER-bases.md). Files
  added by the follow-ups: basebuilder.sma, TURBObasebuilder/zombieSystem.inl (+ gm_botbuild.sma, gm_botbuild_bases.inc).
  New cvar (final pass): gm_botbuild_per_base; strings GMS_GM_BOTBUILD_PER_BASE(_V), rules.json gm_botbuild_per_base
  (English only - translate). <map>.bots gains "smooth rate gain side" (old files load).
  Gate (PC, cut10b brain, 16 bots, 48 rounds a map on the final build): castle 54%, aztec 62%, street 58%, inferno 52%,
  all +-7. Builders knifed inside before a breach: castle 0.10/round (was 0.5-0.8), street 0.12, inferno 0.08; aztec
  still 0.65 (plot walls, not settled - see ~/loner-strike-bases/HANDOVER-bases.md). **"Reliable channel overflowed" was
  the stand-in, not the game:** standin.py didn't reassemble ReHLDS split packets (0xFFFFFFFE) at busy round starts and
  stopped acking; fix for scripts/career-night-tests/standin.py: diff ~/bbase/standin-split.diff on testbench_ubuntu.
  Measured reliable bursts to a client stay under the 3990-byte buffer (16 players 2.7 KB/frame peak; 32 players 2.4 KB of
  the game's own model updates in one frame at round end and spawn).
  + **aztec (3dd8aec5f, a33a91e2b):** its builders knifed before any breach were at the plots' corners (the square outside
  a corner where two walls meet was neither wall's; zombies crouched in). Plot walls along x run PLOT_CORNER 40 past each
  corner; gm_botbuild_debug logs every such death (positions, eye line, wall cell). 18 aztec rounds: 0.06 a round (was
  0.65), builders won 14/18 from a start damage of 4.0 (the balance brings it down). No new cvars or strings.

- **Zombie Escape out of beta (ze-grad2 agent, 2026-12-14).** Brain **ls-ze-grad 4cf6b429** (~/regamedll-zegrad2, off ls-120cut11 ac9887df,
  6 commits incl. one revert; ZE-only, every change behind LsZeOn()): 5bbfdcc8 Z9 gap code gets 3bc12458's "water under a gone floor is a way"
  (c10 merged it into deathrun's copy only); 75388eff + 0364e358 + 4cf6b429 a drop through a hole in the floor gets its point over the hole
  (hull traces, only where the stock push lands on floor; bot_ls_ze_off 512 = stock); 3d9b7821 trace notes (bot_ls_trace 2: ze pathdown /
  pathdrop); 89d1102e ride-on-the-way pack wait **reverted in 7747abac** (no gain in 20+20 rounds). Builds: Windows
  **F:\ls-dev\zegrad\brain-zegrad-4cf6b429.dll E8E8B3430A8D** (MSBuild in S:\ls-agents\zegrad\rg), Linux bench
  **~/zegrad-rg/cs-zegrad-4cf6b429.so 95f0dff9b905** (~/zegrad-rg/bld.sh, rc 0). Merge: clean onto ls-120cut11 (cs_bot_ls_ze.cpp,
  cs_bot_ls_deathrun_ze9.inl, cs_bot_pathfind.cpp).
  Plugins/app **ze-grad2-120** (~/loner-strike-zegrad2, off cut11-120 6c80f43cd, 3 commits): a1777abc9 "(beta)" off the name (modes.ini,
  ls_modenames.inc, GM_MODE_NAME_ZE in 45 loner_*.txt, modeNames.ze in 45 gameText.json); 4db324f18 translator glossaries/context "Beta"
  rows out (Beta vet lore kept; tools.md keeps the unused tools.json badge key); 6e35e9a28 rotation maps/ze.txt = ze_glacial_facility_dp,
  ze_glacial_facility_1_dp, ze_jurassicpark4, ze_dustwood_lb (played only when installed; is_map_valid skips it otherwise) - **moon_palace
  out**; honest wording in CHANGELOG draft (ZE line; "first zombies go back" mark removed; Jurassic beams line notes the nav upload),
  site/docs.html, site/llms-full.txt; docs/notes/ZE.md section with the tables. Checks: i18n-check, i18n-game-to-app --check,
  i18n-rust --check, us-english-check pass. No plugin source changed, so no recompile beyond the usual.
  **Bar** (16 bots, c11 plugins, native hlds on the PC, S:\ls-agents\zegrad, zr2.py): escapes >= 30% of 20 rounds, median escape 2+
  humans out, no round without an end, clock wins <= 20%. Escapes / median out / clock wins:
  | map (nav) | c11 brain F0F60977487A | final 4cf6b429 | |
  |---|---|---|---|
  | ze_glacial_facility_dp (live dc03166b) | 10/10, 11, 0 | 10/10, 11, 0 (w5 19/20) | rotation |
  | ze_glacial_facility_1_dp (live b5d705e3) | 10/10, 10.5, 0 | 8/10, 9.5, 0 (w5 18/20) | rotation |
  | ze_jurassicpark4 (37421df9) | 12/20, 3, 2 | 14/20, 1, 1 (40 pooled: 26, median 2) | rotation |
  | ze_dustwood_lb (8c7476c4) | 10/20, 3, 0 | 11/20, 2, 1 | rotation if installed |
  | ze_armyescape_b10_v2 (50e2408d) | 11/20, 2, 6 | 11/20, 2, 8 | out (clock) |
  | ze_moon_palace_b3 live 400bc47f | 0/10, -, 9 | - | out |
  | ze_moon_palace_b3 set-200 b3dd1021 | 3/10, 1, 4 | 6/10, 1, 2 | out (1 human out) |
  No round without an end anywhere (Dustwood's "40%" was a 5-minute harness cap; its rounds run 287-455 s). **The c11 install's moon
  nav (= the live pack's) gives 0 escapes in 10** - bots never leave its spawn hall.
  **Navs for 2.0 (not uploaded; user's OK at the 2.0 release, the pack is shared with 1.1.0):** ~/loner-strike-sim/navpack/ze-grad-20261214
  (src/, spec.json, mkze.py, NOTES.txt; tested against the live list.json: 143 entries): jurassicpark4 37421df9/cca645c1 replaces live
  cf3babcb, moon_palace b3dd1021/53d82f76 replaces 400bc47f, new entries dustwood_lb 8c7476c4/b566de06 (bsp 1168252) and armyescape
  50e2408d/bd35bb45 (bsp 2442668). Glacials keep the live navs (set-200 not better; Jurassic set-200 worse, 2/10).
  **Army Escape license:** GameBanana 98011 (Virtu-Z-), CC BY-NC-ND 4.0, default checklist (install yes, redistribute ask, commercial
  no) - same terms as the bundled ZE maps, so a catalog entry (file 426510, unchanged; its decals.wad is kept out by gamebanana.rs's
  Half-Life-name rule) is allowed, but it isn't added: bots don't pass. Credit row ready in ZE.md if it ever is.
  Left (not fixed): humans lost on the way (47% of infections just ran dry with one close, 65% with at most one mate near; Jurassic's
  car hill 20% of its infections), Army Escape's pile at (-680 -870) and first-hold door window, moon's spawn hall. Results:
  S:\ls-agents\zegrad\res\<label> (B0/B1 = c11, F6 = final); 17 server copies there (S:, ~37 GB) can be deleted.

- **Last Stand bots: lstand2 (Last Stand agent, 2026-12-13/14): the c11 regression found and fixed (job 1), ls_lab's air
  spawners and z-fighting fixed, and C20 (ZP-style defenders, smarter creatures) on top (job 2).** Brain **ls-lstand2
  b10072ec** (off ls-120cut11 ac9887df; ~/regamedll-lstand2), app **lstand2-120 f67ee7062** (off cut11-120 6c80f43cd;
  ~/loner-strike-lstand2). Merge both whole: they *replace* lstand-120 / ls-lstand (lstand-120's commits and ls-lstand's two
  come back inside them).
  - **Commits, app:** 17261ea14 lstand-120 back (revert of 2ed555b93) - 8fd82fe1a ls_lab glass z-fight + recompile -
    9b84d5076 bot spending back to c11's (job 1 root cause) - 0ccad4b18 walkers never from ls_lab's air=1 spawners -
    d36ca098e C20 lanes (gm_laststand `ls_mode lane`) + MCP - ccc0b23ef / f67ee7062 creature-style mix by difficulty -
    3162771de lst_style_mix (host/test override, not in the menu). **Brain:** d19a0dd6 merge ls-lstand (bb3245e5) -
    6b22a195 body-in-the-way restarts the stuck clock (LS only) - cc4f254f C20 defenders - 7c459d2d HE clear of own feet -
    5728381e C20 creature styles - 7eceed7c close threat before lane/cover extras - b10072ec pistol->main gun sooner, mix 12/6/4.
  - **Builds.** Job 1 brain (6b22a195): Linux bench ~/lstand2/cs-lst2a.so **a6573bb533fb**, Windows
    S:\ls-agents\lstand2\brains\ls-lstand2.dll **F52EE31F90DB**. Final (b10072ec): Linux ~/lstand2/cs-lst2d.so
    **d3525dfe97f8**, Windows S:\ls-agents\lstand2\brains\c20d.dll **8666DB702274** (MSBuild in S:\ls-agents\lstand2\rg,
    b.cmd; Linux make in ~/lstand2/rgd-c20, bld2.sh). Build the cut's own from the merged branch as usual.
  - **Job 1 - what cost waves.** Bisect (ls_outpost / ls_lab 8 bots, bench + native Windows hlds, arms side by side):
    the c11 gate's first numbers were mostly run-to-run spread (ls_lab 8 is 1-10 in every build). Over 16 ls_outpost
    8-bot runs each: **c11 9.2 waves, c11+lstand 8.3**; lstand brain only (c11 plugins) 9.3 (4 runs), lstand plugins only 10
    (1), **lstand with the spending put back 9.0 (11 runs)**. Mechanism: lstand-120's one-perk-then-Mk-II rule and money held
    back from armour/ammo/repair kits (d69fc229a, caf855846, a52c4ffe7) - ammo bought 0-2 times a stand instead of 13-20,
    perks 15 -> 8 a run, the bench still 0-1. Fixed in 9b84d5076 (spending as c11; the Mk II after two perks from wave 6).
    Kept from lstand: barricade blocks (-1 = shut), fall-back hysteresis (8-25 fall-backs -> 4-9), raised holds stay up,
    repairs from the base side, the second-down fixes, LS mode bit 256 with stuck cuts + ladder queue.
    **ls_lab 8 bots weak on c11 itself:** root cause found - gm_components shared every wave over all 8 spawners incl.
    ls_lab's two **air=1 skylight spawners** (meant for fliers, flyers-120 unmerged): a quarter of each wave dropped into
    the atrium at the wave's start (6 zombies in the base 4 s in) -> overrun on wave 2-4 with the defenders at the gates.
    0ccad4b18: air=1 spawners get no walkers while ground ones exist. **Merge note for flyers-120:** keep that rule for
    walkers; fliers should still use the air spawners.
  - **ls_lab z-fighting:** the test chamber's glass panes ended flush with the breach's mullions (-976 / -880 852 88).
    Panes now end 4 inside them (build_map.py); compiled on testbench_ubuntu (SDHLT 1.3.1 Linux, Final flags vis -full,
    rad -extra, -low; no leak/warnings, clipnodes 18.1 %), navgen 379 areas, mapcheck all pass, analyzed in-game (379),
    .lsv rebuilt; deep_tests KNOWN entry removed. **our_maps_pass passes** (cargo on the PC, below).
  - **Job 2 (C20).** Defenders (bot_ls_lst_defend 7): back off a pushing creature while firing (clear-step checks, stays
    in its post), lanes (eyes on its gate idle, glances back mid-fight; 190 glances a stand), staggered + covered reloads
    (reloads in a gap / covered 800+, picks covering a mate's reload ~470 a stand), pistol when dry with one close and back
    to the main gun; HE throws now land clear of the thrower (own-HE downs 4-16 -> 0.3-4 a run). Creatures
    (ls_creature_styles 1): pushers (straight in, bunch up, rush), lurkers (out-of-sight spot 480-720 off, spring on a
    reload / look-away / patience 6-15 s), flankers (wide). Scales with skill/personality (tunnel vision, late/clumsy
    backing for newer bots; tiers lurk more). **Mix by difficulty** (gm_laststand at each stand): Easy 6/4/0, **Normal
    12/6/4**, Hard 20/12/10, Nightmare 28/16/20 % pushers/lurkers/flankers. Tuning: 25/15/20 collapsed ls_lab 8 early;
    18/10/6 gave 15-20 % more downs a wave; 12/6/4 is ~even with job 1 (below). Honest notes: the pistol share during
    waves stayed ~23 % (c11 25-30 %) despite the return rule; creature spread (share through the busiest gate) unchanged
    at ~30 % (ls_lab) / 55-60 % (ls_outpost) - the wave hunters already spread (c11's spread key).
  - **Gate** (Normal; c11 = cs-c11b + c11 plugins; job 1 = 0ccad4b18 + 6b22a195; job 2 = f67ee7062 + b10072ec; all on the
    fixed ls_lab; runs on testbench_ubuntu (-nomaster sv_lan 1, 127.0.0.1) and native Windows hlds on the PC (hidden, below
    normal); waves held per run):
    | map, bots | c11 | job 1 | job 2 final (12/6/4) | job 2 at 18/10/6 |
    |---|---|---|---|---|
    | ls_outpost 8 | 10, 9, 10 (9.7) | 10, 8, 8 (8.7) | 10, 8, 10 (9.3) | 9, 8, 10 (9.0) |
    | ls_lab 8 | 3, 7, 3, 4, 7, 9 (5.5) | 2, 7, 7, 8, 7, 1 (5.3) | 1, 4, 7 (4.0) | 3, 7, 8 (6.0) |
    | ls_outpost 12 | 8, 10, 8 (8.7) | 8, 9, 10 (9.0) | 10, 8, 10 (9.3) | 10, 8, 8 (8.7) |
    | ls_lab 12 | 7, 7, 9, 6, 8, 7 (7.3) | 8, 7, 8, 3, 6, 8 (6.7) | 6, 8, 10 (8.0) | 7, 1, 8 (5.3) |
    | ls_outpost 24 | 10, 10, 10 | 10, 10, 10 | 10, 10, 10 | 10, 10, 10 |
    | ls_lab 24 | 10, 10, 10 | 10, 10, 10 | 10, 10, 10 | 10, 10, 10 |
    | mean of the six | 8.53 | 8.28 | 8.44 | 8.17 |

    | arm | hold-spot time (ls_lab) | upper shots ls_lab / outpost | fall-backs a stand | downs a wave at 8 / 12 / 24 | own-HE downs a run | frame p50/p95/p99, worst run |
    |---|---|---|---|---|---|---|
    | c11 | 4.4 % | 10.2 % / 0.7 % | 15.9 | 3.2 / 5.3 / 9.2 | 4.7 | 11/13/21 ms |
    | job 1 | 9.7 % | 21.5 % / 0.9 % | 7.0 | 3.7 / 6.0 / 10.4 | 5.3 | 11/13/20 ms |
    | job 2 final | 10.9 % | 19.5 % / 1.6 % | 6.3 | 3.9 / 6.2 / 10.1 | 3.2 | 11/18/40 ms (o24 on the bench at load 6.3, other agents' compiles; its two PC runs 10/11/12) |
    (bench run _1 of each cell, PC runs _2/_3, extra ls_lab 8/12 c11 and job-1 runs _4-_6; outputs ~/lstand2/out/g{0,1,2,3}_*)
    Typical frame p99 12-15 ms on both machines, AMXX errors 0 in every run. Downs by cause: zombies first everywhere.
    Stuck-link cuts (LS bit 256, from ls-lstand) 5-80 a stand, no wave cost seen. **Verdict:** job 1 holds c11's waves
    within the spread (mean of the six cells 8.28 vs 8.53; ls_lab 8/12 cells have a standard error of ~0.8 waves; ls_outpost
    8 pooled over all runs: c11 9.3 (19), c11+lstand 8.3 (16), job-1 spending 8.9 (14)). Job 2 final holds job 1's waves
    (8.44 vs 8.28; its ls_lab 8 cell 1, 4, 7 is low on 3 runs - early overruns happen in every arm there: c11 3, 3; job 1
    2, 1). At 18/10/6 it was 8.17 with 15-20 % more downs a wave, hence 12/6/4 on Normal. Not a harder Normal; Hard and
    Nightmare get the stronger mixes (not gated - a person should judge if they are fair).
  - **Tests:** cargo (PC, own checkout S:\ls-agents\lstand2\app, build slot, -j 2): our_maps_pass, last_stand_switches_of_c20
    (new), brain_switches_of_1_2_0, tactics_read_names_every_built_in_mode_book pass; mcp_route_coverage and the three MCP
    question/area tests pass. All 35 of our plugins (and the measure plugin) compile in every bench and PC apply. No new user-facing strings (i18n untouched).
  - **Merge notes:** take lstand2-120 instead of lstand-120 (same MapBuilder.md sections + mine); new key style= on
    ls_creature, new brain cvars bot_ls_lst_defend / ls_creature_styles / ls_creature_style_mix / ls_creature_style_log
    (in BRAIN_CVARS), new plugin cvar lst_style_mix (empty; not in laststand.cfg on purpose), new `ls_mode lane` and
    `ls_mode lststats`. The ls_lab .bsp/.nav/.lsv change (the glass). Rerun MCP coverage.
  - **Bench/PC:** outputs ~/lstand2/out (bench; parse.py, tab2.py, summ.py, gunstat.py, wstat.py there), PC
    S:\ls-agents\lstand2\out (pulled to the bench). PC harness S:\ls-agents\lstand2\{apply,run,batch}.ps1, server copies
    w1-w10 (from integration's quitsrv), scheduled tasks ls-lstand2* removed. In-game checks for a person: NEEDS-A-PERSON.md
    "Last Stand bots, lstand2".
- **Bot hearing fairness, E6 (hearing agent, 2026-12-14): brain ls-hearing a15b8c72** (branch off ls-120cut11 ac9887df, 9
  commits, worktree ~/regamedll-hearing; local only). Windows **S:\ls-agents\hearing\brain-hear8.dll 9FC36A8AE88E** (PC tree
  S:\ls-agents\hearing\rg, build.cmd, 0 errors); Linux compile check testbench_ubuntu ~/hear-build/build/regamedll/cs.so
  6775dedfd4aa (make rc 0). Net diff vs cut11: pm_shared.cpp (PM_PlayStepSound -> LsStepSound, after the mp_footsteps check),
  cs_bot_ls_human.cpp, cs_bot.h, cs_bot_event.cpp (CCSBot::OnEvent footstep filter, range by volume), cs_bot_manager.cpp
  (StartFrame dispatch, OnEvent stock note). No build-list change, no app/MCP change (nothing sets bot_ls_human).
  **Finding:** walking (shift), crouch-walking and hopping on the spot were already silent to the bots, stock CZ and ours: the
  stock footstep (CBasePlayer::SetAnimation) needs ACT_RUN and 2D speed > 150, the game's own step line. Scripted test
  (ls_heartest.sma: a plain fake client the brain sees as a person, behind a wall 250-650 u from one CZ bot, 6 s trials,
  bot_debug 4 "Heard noise" counted per trial, clean trials only): **heard walk 0%, crouch 0%, hop 0%, nobody 0%, run 100%,
  run-and-jump 100%** on dust2 and inferno, before (cut11b) and after (shipped brain: dust2 walk 0/76, crouch 0/80, hop 0/70,
  run 70/70; inferno 0/68, 0/79, 0/80, 89/89). Bots turned toward a hidden walker/croucher no more than toward nobody (dust2
  shipped: 44% / 29% vs 47% nobody; run 81%). What the stock signal did get wrong: "steps" in the air and in the first ~0.4 s of a
  run (the game plays the first step 0.4 s after passing 150 u/s), with mp_footsteps 0 or muted steps; and it missed real
  sounds: running in the 4 s after firing (ACT_WALK then), running jumps, landings from a drop, fast ladders.
  **Fix (bot_ls_human, classic only like the other human bits): 1024** = a stock footstep counts only if the game played a
  step for that player in the last bot_ls_human_hwin (0.45) s; **2048** = played steps with no stock footstep (jumps, landings,
  ladders, running after firing) go to the bots as footsteps, range by volume (ladder ~920, ducked ~650, jump/hard landing
  ~1260, usual 1100). **Default bot_ls_human 3071** (was 1023). The doctrine/nadewar/Tactics "running at it" guesses stay on
  speed > 150 (never counts a walker; on played steps they swung inferno +7 to T). Shots, reloads, zooms, doors, glass, defuse,
  plant, damage landings unchanged. Tests-only cvars: bot_ls_human_htest 2 (gate off), bot_ls_human_log 2 (LS_STEPS counts).
  **A/B (plain bots, ls_plan sim none/none, $800, mp_roundtime 2, fixed career.db roster, 4 x (15 + swap + 15) = 120 r/arm,
  sys_timescale 3, PC native hlds below normal, -nomaster +sv_lan 1 127.0.0.1; abrun.py = the retake agent's rtrun.py on
  S:\ls-agents\hearing\hN). Final, shipped brain side by side with its own control (bot_ls_human 1023), PC otherwise idle:
  **dust2 T 67.5% vs 68.1% (-0.6), inferno 68.9% vs 70.8% (-1.9): PASS.** Earlier arms (PC at 85-90% CPU from other agents;
  every arm ran ~10 points lower then, so only side-by-side pairs compare): before 58.3 / 61.3, 1024 alone +8 / +14, 3071 with
  played-step guesses +4.7 and +2.0 (dust2, two runs) / +4.2 and +10.4 (inferno), guesses on speed -2.1 (inferno), window 0.8
  +15 (dust2). The fair gate alone takes info the CTs were cheating on (T swing); the real sounds they were deaf to (2048) and
  speed-based guesses bring it back.
  **Needs a person:** NEEDS-A-PERSON.md "Bot hearing: walking and crouching behind a wall". Results: PC
  S:\ls-agents\hearing\res (ht9_* final hearing, ht7_* before/after, hab_*_ship3/ctl3 final A/B); scripts in the Mac scratchpad
  hear/ (ls_heartest.sma, tools/heard.py, htsum.py, navpts.py, abrun.py) and S:\ls-agents\hearing.
- **Death Race brain for c12 (tracks A + B, 2026-12-14): branch ls-deathrace-c12, final tip db4430a5** (track A, ninth agent;
  worktree ~/regamedll-drace-c12, clean, local only). Lineage:
  - 1d95815e = ls-120cut11 ac9887df + track A ls-deathrace-a 14d9e2da (a183; merge ea732a14 alone doesn't compile, 1d95815e adds a
    missing brace) + track B ls-deathrace-b f92a642f (b167);
  - then track A a184-a195 (to e02176d7);
  - then a196-a204: seaside's finish dock (an areas' own jump must land on the far area; near-limit and no-jump links dear; hurting
    water under a lip held), the edge search 10-50x faster (exact pruning) with a door-shut "none" looked at again, stands (4 s repath
    at an edge or a crate berth, straight out off a long lip, a never-seen static floor waited 2 s), the dock curb (narrow landings,
    no slanted climbs), the beach belt (keys against a conveyor, no crate spot on it), toronto's start walkway (unstack never onto a
    death crate, off a head by one at once, no go-for-it off a lip onto one, a "crates" wait), the wall sacrifice (picked among runners
    at the wall, no berth on its walk).
  Every change is gated to Death Race (LsDraceOn / Death Race CT), each with a drtest3 off bit. Shared code touched:
  LsUnstackTick in cs_bot_ls_snipe.cpp (Death Race only). Details: ~/loner-strike-sim/HANDOVER-deathrace.md ("Track A, ninth agent").
  **Builds from db4430a5:**
  - Windows F:\ls-dev\brain-drace-c12g.dll, SHA256 **7300c323c3bf**4ae273927b2439cada9c49f4b94ad61c765586b68c3c0cf4835f (+pdb;
    F:\ls-dev\c12dr\rgc12g.cmd, clone F:\ls-dev\c12dr\rg, RGDONE 0).
  - Linux bench ~/drace-a/cs-a209.so, SHA256 **f95763d195a1**238a8d412e0c206f3bc2a745f1a390ced5e27bae73d12c6a5482 (0 undefined symbols).
  - Superseded: e02176d7's brain-drace-c12f.dll 23936f64531c / cs-c12a-a195.so 1c120bfe6c93.
  **Maps:** deathrace_simple, deathrace_toronto, deathrace_seaside. The bench navs/.lsv are unchanged: seaside nav 4b7e07c3 / lsv
  3b8a6bd4, toronto bfc7b779 / 6b13a1aa, simple 89cdf63e / eacda69b. .lsdr is a death memory (learned in play, optional to ship);
  the bench copies the screens ran with are seaside 92e4bfee, toronto 8b41f6f3, simple f5571fea. Seaside is GameBanana 459237,
  CC BY-NC-ND: redistribution needs the author's OK.
  **Final build, 25-min mixed screens (bench, 10 bots, 9-min rounds, AMXX errors 0):**

  | map | rounds finished | real stuck / round | crate deaths / round (top/mid/low) | other deaths / round | good crates / bot (first 3 / rest) |
  |---|---|---|---|---|---|
  | seaside | 12/12 (100-146 s) | 1.3 (a203, same seaside code: 0.7; pooled 1.0) | 0 | 0.3 | 5.2 (8.8 / 3.6) |
  | toronto | 6/6 (159-276 s) | 0.5 | 0.8 (1/3/1; 2 are the designed one-slip misjudges) | 0.2 | 4.3 (7.4 / 3.0) |
  | simple | 11/11 (96-125 s) | 0.4 | 0 | 0.1 | 2.3 (2.2 / 2.3) |

  **Regression (build arms only; baselines are track B's same-bench runs):**
  - deathrun_death 2 runs 40/43 = 93% (cut11 c11b 84%);
  - crash_egypt 2 runs 23/45 = 51% (cut11 29%);
  - dust2 fixed roster x4: 31 rounds / 173 kills / CT-T 7-18 (cs-dr 33 / 193 / 5-21);
  - AMXX errors 0.
  **Open:**
  - toronto: crate deaths are above other deaths in this screen (start walkway #40/#41 lip falls, the misjudge rate); the big room
    wall time-out (1 round in 4 on a201/a203) did not recur in a204's 6 rounds.
  - seaside: real stuck is at the bar, not clearly under it (mine field berth, 1500 -1300 hops, the 416 ledge, the belt's slope).

- **c13 review fixes: fix2-120** (review Batch 2: Career co-op, feel, play coach; ~/loner-strike-bench/REVIEW-2.0.md). Branch fix2-120
  off cut12-120 2d769c6f6, **tip 21dffe602** (6 commits; worktree ~/loner-strike-fix2; PC tree S:\ls-agents\fix2 with warm target).
  **Fixed (all 9):** root of R-008/R-009/R-010: new career/calendar.rs: `extra.calendar` numbers each season's calendar and every night
  has a career-wide uid (`w3` in the first calendar, `w3_c2` in the second; Night.id itself unchanged so fixtures/lookups stay). Uids key
  the scrapbook files, the host's Real time reminder ids (`remind:<uid>:<mins>`) and co-op cards. ladder::next_season, takeover and a
  custom league's start call calendar::fresh (archive scrapbook to `extra.scrapbookPast`, count on, clear). **Older saves migrate in
  save::load_from**: calendar = history+1, and scrapbook pictures an earlier season left on disk come back as past nights from
  statsSeasons (unplaceable ones stay on disk unlisted). match_id deliberately unchanged (a night in progress across the upgrade keeps its id).
  R-010 scrapbook lists past seasons ("From Spring 2003"), deletes them; picked by uid. R-008 friend_scrapbook/card_for by uid (past
  included, with each friend's own line). R-009 friend keys `ready:<night>:<since>`, `remind30|0:<key or id>:<at>`, moment id
  `coop:<joined>:<key>`; friend_view next.key. R-007 coop `do: rejoin {restart}` (computer only; MCP Ask, described; SHOWN/BY_HAND get
  "restart"), nights::host_join/rejoin, Join the night in CoopTonight and Week's simulating panel (CoopRejoin, 2-line Week.tsx hunk), auto
  join waits up to 15 min while preparing/starting. R-011 Close and join posts restart inside the same run (host rejoin same pattern).
  R-036 friend::call -> CallErr {offline, gone, status}; Leave drops locally only when gone (401 / new certificate). R-037 utility
  off-night point only under budget::cap (total now pub(crate); Custom world no cap). R-040 playcoach Fail::{Bad, Write}: write failure
  keeps the game's recording and removes the copy. R-041 new share route POST /api/coop/friend/steam (FRIEND_PATHS, LEFT_OUT) +
  friend act `steam` (SteamID from this computer's Steam only, MCP Ask): fills an empty one, refuses the host's/another mate's/a
  change; friend_view me.steam + a note in CoopFriend; join_info says bench / no SteamID / not Ready.
  **Skipped:** none. **Touches mcp/routes.rs + mcp/tests.rs** (Batch 5's file: coop policy lines and descriptions only).
  **Gates (PC, slot1, -j 2):** cargo test --no-run ok; full `cargo test` 2012 passed / 24 failed: all 24 in tools::studio gen
  snapshots, tools::plugins/people/creatures/compile/editor components, setup::pyrandom/edited_configs (none in files this branch
  touches; the PC clone has core.autocrlf=true, so CRLF snapshots - check on the integration tree); every career::*, coop, calendar,
  playcoach, alerts and mcp test ok; mcp_route_coverage ok. tsc ok. Playwright (tests/bots.config.ts) career-coop + career-feel:
  30/30 (new: host rejoin with Close and join, friend Close and join + Send my SteamID, scrapbook past seasons). New cargo tests:
  calendar (2), coop co_op_cards_of_two_seasons_are_two_cards, grenade_practice_stays_inside_the_budget,
  a_friend_without_a_steamid_can_send_it_once, friend leave/R-009 keys, alerts uid, playcoach a_review_that_cant_be_written_keeps_the_recording.
  The gates ran on 23d560cab; the tip 21dffe602 only swaps `map_or(true, ..)` for `is_none_or(..)` in apply_offnight (a clippy
  nit). Its re-run waited behind other slots and gave way to integration-c12, so please run it in the cut. Clippy -D warnings
  isn't clean on cut12 itself (1,400+ errors before this branch); nothing new from this branch.

- **c13 review fixes: fix1-120** (REVIEW-2.0 Batch 1 + Batch 8, fix1 agent, 2026-12-14): **fix1-120 cb359a253**, 17 commits on
  cut12-120 2d769c6f6 (local, never pushed; worktree ~/loner-strike-fix1; PC tree S:\ls-agents\fix1\repo, target removed).
  **All 18 findings fixed, none skipped:** R-003 + R-006 (import route body limit = 2.5 x save::IMPORT_MAX (32 MB text), 413 read
  as "too big", career/transfer files written compact; a Hardcore transfer is checked to fit, written to
  <career dir>/transfer-<tid>.lscareer, then the tid is marked used and the career locked; a failed save removes the file again;
  consequences::transfer split into begin_transfer/commit_transfer + moved_tid), R-044 (Export stats only in the app window), R-002
  (weekKit reads /api/gb/jobs as the bare list; devserve fake answers []), R-004 (a fixture at season::MAX_TRIES failed tries is
  settled by the quick model and the season advances; old stuck saves repaired on the next tick (season::orphans), Quick/Light also
  settles orphans of weeks reached; League tab note reworded + "settled" line), R-005 (first free x id via friends::fresh_id, sign()
  touches only the TRIAL player, first free imp id), R-012 (night labels via leagueKit nightKind on Careers/MatchNight/Result/WhyLost/
  Week/WeekMore/Scrapbook; en night.cup/rest + nightLine.cup/rest; card() leaves rest nights out of Up next), R-033 (gfile marker from
  roster/league files, people::genders_for_new used by api_new and custom_tests; women share set before custom::apply_new), R-034
  (talk::line_text keeps Unicode; an empty line is refused before saving), R-035 (trim keeps a file another career still names),
  R-042/R-043 (Career.tsx lastDone per career id; loads keyed by id, stale replies dropped), R-027 (App keydown skips
  defaultPrevented), R-045 (ClanTab flushes a waiting save on unmount), R-064 (summary "tonight" flag; overlay reads only that career
  and skips polls while hidden), R-065/R-067 (sounds turningOn/Off; coach tip.fewNades_one/_other), R-066 (TrailSwitch checks the
  POST reply).
  **New routes (MCP):** GET /api/career/:id/transfer-file (Read) and POST /api/career/:id/transfer-file/save (computer only, file
  dialog; in routes::CHANGES), both in ROUTES and the /api/career description; test career_transfer_file_routes_follow_the_policy.
  **Merge notes:** mcp/routes.rs is also Batch 2/5's file (3 small hunks here). career/mod.rs: card()/summary() changed (Batch 8's
  summary flag is in this branch). New server.json keys (career.fileTooBig, transferTooBig, transferWrite, noTransferFile,
  transferSaveFailed): run `python3 scripts/i18n-rust.py` after merging. bots.config.ts testMatch gains hub-keys.spec.ts.
  **Tests added:** cargo a_transfer_file_is_kept_before_the_lock, a_big_career_file_reaches_the_import (6 MB body through the real
  router), a_league_match_the_bots_server_cant_play_is_settled, imported_candidates_get_ids_nobody_has,
  a_files_gender_survives_the_new_careers_slider, a_typed_line_keeps_every_language,
  a_copy_on_the_same_computer_never_deletes_the_others_recordings, the_careers_page_card (rest + tonight), a_transfer_goes_one_way
  updated. Playwright: career.spec (transfer flow + cancelled save/save again, trail switch failure), career-rooms (R-012, R-042,
  R-043), career-clan (R-045), career-overlay (R-064), career-week (bare job list), new hub-keys.spec.ts (R-027).
  **Gates (PC, slot, -j 2, LF checkout):** full cargo suite **2032 passed, 5 failed = the 5 known** (setup::pyrandom x2,
  tools::compile wads x2, tools::plugins export); mcp_route_coverage ok; every_route_has_an_explicit_policy ok; tsc 0; Playwright
  (bots.config, large + small) career, career-rooms, career-week, hub-keys 150/150, career-clan + career-overlay all passed;
  i18n-rust --check, i18n-check, us-english-check clean. (A CRLF checkout adds 19 snapshot/round-trip failures in tools/setup:
  environment only.)
  **Needs a person:** a real Hardcore transfer in the app window (the save dialog opens, cancel keeps the file, "Save the transfer
  file again" on the moved career) and on a phone (download).

- **c13 review fixes: fix6-120** (REVIEW-2.0 Batches 9 + 10, AMXX plugins, fix6 agent, 2026-12-14): **fix6-120 8909014b0**, 16 commits
  on cut12-120 2d769c6f6 (fd3f37cae = the 13 review commits; the 3 after it are the c13 follow-ups below) (local, never pushed; worktree ~/loner-strike-fix6; PC tree S:\ls-agents\fix6: amxxpc copy, both trees'
  builds, a throwaway server copy srv and the test helpers t\t_core.sma, t\t_r001.sma - never shipped).
  **R-001 (high, security; also in 1.1.0):** gm_components sends a class's bot_profile only when it's a known profile (br scav pmc
  hunter hunted defender guard innocent traitor; [A-Za-z0-9_-], made lowercase), else leaves it out and logs once per class; hint()
  refuses any ls_mode line with ; " or a control character (n_bots_hint goes through it). **Sweep, same pattern elsewhere:**
  ls_cmd.inc gets ls_cmd_line_ok / ls_cmd_text_ok / ls_cmd_shown, and ls_brain_now refuses a line with ; or a control character
  (gm_practice's drill.ini break/door/plan names and gm_components' waves.ini creature types reach it; a brain without ls_cmd runs
  it through the console queue); gm_botapi lsbot_enemy_class name cleaned like the other tags; gamemodes' friend names (bot_add) and
  gm_people's persona name lose control characters. Checked and already safe: gm_extras ask/ban/kick, gm_pubserver map names
  (plain_name), gm_scrim bot names (lsc_cmd_safe), gm_tactics clean(), gm_classes (loader strips ;, names a-z0-9_, sounds checked),
  gm_customweapons/gm_botchat (fixed words only), engclient_cmd uses (never parsed). Host-owned config text (modes.ini/addons.ini
  commands, gungame gg_map_setup, the mods' sound names, exec of our own data cfgs) left as is: same trust as the plugin packs.
  **Fixed:** R-028 (hns: botnav_set_speed 0 before each plan leg, a brain climb, on release and as a seeking life starts),
  R-029 (bases list item = "<place>,<name>" checked together; installed/Play bases named like an earlier one get " (2)"; a shown
  base followed by place), R-030 (gm_race RegisterHamPlayer), R-068 (box touch counts only when the box was taken: FL_KILLME),
  R-069 (TASK_WELCOME/TASK_CLAN_HELLO + userid stamp, removed on disconnect, any_bot(id)), R-070 (file_exists(..., true) x4),
  R-071 (disconnect: goal_clear for bots sent to that player, unmark its marks), R-072 (Death Race: return when the round ended; set on
  the last-alive path), R-073 (ls_navspawns: version 1-5, v1/v2 encounter sizes, conns <= 1024, encounters <= 20000, cut short =
  not used; both copies identical), R-074 (3 to 11 characters), R-076 (save: admin, or host/drill person on a listen server;
  name cleaned + quoted). **R-075 in part:** base.cfg bot_ls_practice 0. sv_alltalk not touched: ReGameDLL's game.cfg sets
  sv_alltalk "0" every map load and a mode change always loads the map, so Practice's alltalk already ends (test server: 1 in
  Practice, 0 in Classic after it, before and after the change); base.cfg would only override a host's own game.cfg value.
  Optional parts not done: R-069 want() other==id guard (any_bot(id) covers the welcome), R-028 gm_botnav spawn reset.
  **Gates:** amxxpc (PC, the normal include set) on all 37 plugins + the hns/deathrace/gungame/basebuilder mods: 46 of 49 clean,
  the same 7 old warnings as cut12 (hidenseek x5, frostnades, gungame), **0 added**, 0 errors. **Hidden test server** (copy of
  zz-upd, hlds -nomaster +sv_lan 1 +ip 127.0.0.1 port 27061, below normal, killed by PID), cut12 build vs this one:
  R-001 map fx6 copy of de_dust2 + ls_player_class bot_profile "x;sv_gravity 123;echo R001PWN": cut12 echoed R001PWN on every bot
  spawn (22x), fixed none, one "left out" log; a "Hunter" class still sends ls_mode profile N hunter; ls_comp_bots_hint and
  ls_brain_now with ; / line break refused. R-030 T bot hits CT bot, pvp 0: cut12 100->90, fixed 100->100 (pvp 1: 100->90).
  R-071 bot sent to a kicked bot: cut12 path follows the newcomer in that slot, fixed doesn't. R-072 CTs killed one by one: cut12
  CTs_Win twice, fixed once. R-073 cut-short nav with a 2^31 count (gm_deathmatch): cut12 froze at map start, fixed logs "broken"
  and runs. R-075 Classic -> Practice -> Classic: bot_ls_practice 1 after on cut12, 0 fixed. R-076 prac_do save by a bot on a
  dedicated server: cut12 asked the brain, fixed refused. R-070 a nav only in valve/maps: found only with the search path. R-068:
  a box is FL_KILLME only when taken (slot full: 0, no gun; slot free: 1, gun). **AMXX runtime errors in fixed runs: 0** (a Base
  Builder smoke on de_dust2 logs gm_botbuild bb_game into a paused basebuilder.amxx - same on cut12, a BB-on-a-non-BB-map artifact).
  **Needs a person / bench:** R-028 seeker win rates on hns_floppytown and hns_2k12 (bench sims); R-029 the bases menu with an
  installed base named like your own (rename/delete hit the right one); R-069 a real player joining into a slot a player just left;
  R-068 a promised drop walked over vs picked up in Play and a Career night; R-076 /save as host on a listen server still works.
  **For c13, the brain fix batch's app-side follow-ups (ls-120fix13; plugins and app go with that brain):**
  - **ea8976818 ls_plans.inc (R-031):** ls_plans_file names the file the brain takes its plans from now: the map's own .lsp when it
    has a plan or book line, else the book (bot_ls_plans_fallback), else the own file; bot_ls_plans_file set: only that file (the
    brain no longer falls back from it either). gm_battleroyale's squads, gm_botbuild's plan_maybe and Hide and Seek's climb= use it.
    Compiled: same 7 old warnings, 0 added. Test (hidden server, maps/<map>.lsp with only a /savethrow throw, maps/<map>.mode.lsp
    the book): BR squads on a dust2 copy, cut12 plugins: ls_plans_file = the throws-only file, game starts with no squads plan;
    fixed: the book, "Battle Royale squads plan "Fix6 squads": 2=Long 3=Tunnels" (LS_PLAN squads ...). Base Builder on bb_aztec
    with the app's bb_aztec book and the ls-120fix13 brain (S:\ls-agents\fix13 build, copied, test server only, put back after):
    "West base" picked, "[botbuild] the plan's base: taken" on both builds (gm_botbuild only asks whether a plan may come, true
    either way); the include names the book on the fixed one. gm_botbuild bb_game into a paused basebuilder.amxx at the first
    load is in both builds (not from this branch).
  - **7ba82db5d creatures.rs (R-081):** the reload message: "New models, new sounds and turning Projectile on wait for the next
    map." (key tools.creatures.theGameReadYourCreature kept; en server.json regenerated by i18n-rust.py, --check and
    us-english-check clean; other languages keep their text until translated again). No test reads the text, so no cargo run.
  - **8909014b0 gm_botbuild (for c13): the "Called dynanative into a paused plugin" / run time error 10 (native bb_game).**
    Root cause: basebuilder.amxx failed to load ("unknown function bb_set_in_ice": frostNadeTURBO.amxx missing from
    plugins-gamemode.ini; in my earlier runs my own shortened test list, in real use the first load after gamemodes finds the
    list wrong, logs "basebuilder's plugins weren't in plugins-gamemode.ini" and loads the map again). Its natives stay
    registered but the plugin is paused, and gm_botbuild called bb_game into it. A normal start with the real list never hit
    it (tested). Fix: gm_botbuild checks basebuilder.amxx's status (running/debug) at plugin_cfg and each new round; otherwise
    logs once and pauses itself for that map. Compiled: same 7 old warnings. Hidden server (fixed plugins, real list, map change
    at 45 s by a test helper): bb_aztec -> de_dust2 and de_dust2 -> bb_aztec: **0 errors** on both maps, first load and after the
    change; bots built on bb_aztec (gm_botbuild_info: 10 and 7 blocks put in by 40 s). The shortened list on bb_aztec: cut12
    logs the bb_game run time error; fixed logs "basebuilder.amxx isn't running on this map ...", **0 errors**, and after
    gamemodes' reload the bots build (28 blocks put in).
  - **R-028 bench check (testbench_ubuntu, 2026-12-15 01:42-02:38, for c13; no code change).** b1149f4f1 already has fix6's R-028
    (merged as ddff559a1), so "before" is 2d769c6f6's hidenseek.sma; every other plugin from fix6-120 in both servers (gm_botnav
    identical), brain ~/c11ls/cs-c12g.so (sha256 8ad76b74478a) in both, the app's hns_floppytown / hns_2k12 mode books as
    maps/<map>.mode.lsp, no maps/<map>.lsp. Two hidden servers side by side (copies of ~/drace-a/srv, -nomaster +sv_lan 1 on
    127.0.0.1, nice 10, 10 bots), 28 min a map. A bench-only probe in both hidenseek builds alike: once a second, a seeker bot
    on a plan leg (g_HsTarget -3) logs its 2D speed.
    | | plan-leg samples at the 125 walk cap (120-129 u/s) | moving samples > 160 | seekers won | plan stops reached |
    | floppytown before | 50 of 126 | 52% | 7 of 12 | 0 (84 noclimb skips) |
    | floppytown fix6 | **0** of 65 | 97% | 4 of 10 (+1 draw) | 8 (124 noclimb skips) |
    | 2k12 before | 62 of 313 | 63% | 4 of 10 | 14 |
    | 2k12 fix6 | **0** of 690 | 64% | 5 of 11 | 73 |
    The walk cap on plan legs is gone. 2k12's other slow samples (80-89 u/s, 206 after, 36 before) are crouch speed in its duck
    areas, not the cap. Win rates over 10-12 rounds a run are within noise (about +-15 points) - not a verdict either way; the
    noclimb skips are the same behavior on both builds (stops up off the seekers' level). 0 AMXX run time errors in all four runs.
    Cleaned up: ~/fix6hns removed (results kept on the Mac: scratchpad fix6hns-res.tgz).
  - **c13 Linux app on testbench_arch (Arch, Plasma 6.8 Wayland, glibc 2.44; 2026-12-15 17:19-19:50, for c13).** Built from
    cut13-120 **95e2f9d9d** (not 8fbce75f0's nsisfix merge) the release's way: the three Docker sidecar scripts unchanged (JOBS=2), the
    app job inside ubuntu:22.04 (release.yml's apt list), thin LTO, no updater signing. Bundles + README + 73 shots in
    ~/loner-strike-bench/linux-c13 (AppImage 522c4c79…, .deb 878572a8…, .rpm ea9b8d1d…). **Build checks pass: B6 (Cargo.lock), B7 (no
    sidecar needs libstdc++.so, 6 of 6), B2 (5 shipped .gz match), B8.** Passed as a player: AppImage on Wayland (no fuse2 needed),
    AUR package, loner-strike:// before the first start, No game + store links (B10), B3 on Play, fresh setup on a game without
    Loner-Strike (11 min, amxxpc on Arch), **B1 (live bar at once, no Bad Rcon)**, B11, B12, editor Terrain/Ramp/Decal/Timings,
    1024x768, quit stops the server. Branch **linuxapp13-120** (off cut13-120 9b44475dd, local): **8a360690e** A1 release.yml
    libvulkan1 (the AppImage step fails without it in a clean ubuntu:22.04), A2 ls-voice-vk in both libstdc++ checks, A3 PKGBUILD
    !strip !debug (+ shippedgz test, not run with cargo); **5470e05af** U1 Remove everything's Linux line. **Open for a fix agent
    (steps in the README):** H3 high - navpack runs 3 min after start then every 6 h, so a game found later gets no stock navs and a
    Start fresh server sits at 0 bots "learning" de_dust2 (B13 fails on that; BotChatter/botvoice/HLTV parts pass); A4 the AppImage's
    LD_LIBRARY_PATH reaches host programs (update-desktop-database fails on Arch); H2 "Can't reach Loner-Strike" during a new
    server's setup; U3 Remove everything leaves 83 files in the game (nav pack, map assets, userconfig.cfg); H1, W1, D1, U2, U4.
    The app still installs the ls30 brain (foundation.rs), not cs-c13.so.
  - **c13 Linux round 2: every open finding fixed (for c13).** linuxapp13-120 rebased on cut13-120 b1f84211d; tip **09db37627**
    (fad4ff4ea + 09db37627 on top of the round-1 commits). **H3** navpack runs at once when kicked (game folder added, setup of the
    player's game done), looks every minute for a game newly set up, retries in 15 min not 6 h, only set-up games; servers::
    send_new_navs puts new navs into running servers after SETTLE and gamemodes.sma reloads a map whose nav arrived with no bot
    learning it. **A4** sys::host_command/command/guarded_command strip the AppImage's env (and start children in ~), 91 spawn
    sites, LD_LIBRARY_PATH from sys::host_var. **U4/W1** linuxdesktop.rs: only the AppImage registers loner-strike:// (its own entry,
    icon, xdg-mime) with host programs; a package start removes stale per-user handlers; Remove everything unregisters; prgname
    Loner-Strike (packages, StartupWMClass) or loner-strike-appimage. **H2** a server being set up answers /api/state "setting
    up" (200). **U3** map store hands shared files over; navpack.json ledger + set-aside originals; record navs_before; full removal
    removes learned navs (stock/removed maps) and our userconfig.cfg blocks. **U2** no writes into the app's folders while removing,
    retried, again at quit. **H1** Host "Set up Loner-Strike first". **D1** diagnostics System line. **Gates:** PC slot cargo
    **2155 passed, only the 5 known**, mcp_route_coverage passes; tsc 0; Playwright archbench-c13 (new) + winbench-c13 **16/16**;
    gamemodes.sma compiles; Linux release build OK. **Arch (final bundles from 09db37627, AppImage f0c19d07…, .deb f983a6ec…):** H3
    de_dust2.nav 47 s after setup started, the running-server reload logged and 9 bots with the pack's nav; A4 browser/server/
    amxxpc envs clean; H2, H1, U1-U4, W1 (AppImage taskbar icon; package title bar, its taskbar tile blank until plasmashell restart
    = Plasma's icon cache), D1 verified; after Remove everything only the player's 3 files of 23,504 stay. README round 2 section in
    ~/loner-strike-bench/linux-c13. **New, not fixed (all platforms): P1** CORE_MODES lacks "practice", so a fresh setup never lays
    practice.cfg/practice.plugins.ini and modes.ini has no Practice line (Play > Practice starts mode practice).
  - **c13 Linux round 3: P1 fixed, the A4 follow-up test run (for c13).** P1 was an oversight: e0dce0a88 (Practice) added gm_practice
    to OUR_PLUGINS and its modes.ini line, not "practice" to CORE_MODES (every earlier built-in mode went there), and no component
    lists it, so no setup on any platform laid practice.cfg/practice.plugins.ini or the modes.ini line. The person's PC (c13, read-only
    check): missing in cstrike and czero (czero has no gm_practice.amxx either). **2fe8bc214**: "practice" in CORE_MODES; the core
    fingerprint (shipped_version "core") now covers CORE_MODES and CORE_ADDONS, so a game set up before gets the core update (and
    Practice) at its next update check; tests every_mode_offered_is_one_setup_puts_in (modes.ini, the mode vote list and Practice are
    all laid by core or a component) and core_setup_lays_practice. **d5be0da5c**: Mods lists Practice built-in + Playwright check.
    **Proof (PC, my copy S:\ls-agents\linuxapp13\hlp of integration's hl13, never the Steam game):** 35/35 plugins compiled from the branch,
    hlds 127.0.0.1:27091 -nomaster +sv_lan 1, rcon gm_mode practice de_dust2 -> "Switching to Practice", gm_components + gm_practice
    running (42/42), status.json mode practice; stopped. (No stand-in client: needs Python, the PC has none.) **Gates (PC slot):**
    sys::host_env_tests::the_appimages_own_environment_stays_with_it **passes** (the A4 follow-up); full suite **2158 passed, only the 5
    known**, mcp_route_coverage passes; tsc 0; Playwright archbench/winbench/field-look/small-screens 192 passed (field-look's map
    editor x2 need the tools backend, not run with plain Vite). Arch bundles not rebuilt (P1 is cross-platform setup code).

- **c13 review fixes: fix3-120** (Batch 3, Linux hosting/upgrade/sandbox: R-013, R-014, R-015, R-016, R-046, R-048; fix3 agent
  2026-12-14). Branch **fix3-120 4a9540ce4** off cut12-120 2d769c6f6 (11 commits, local; worktree ~/loner-strike-fix3; PC tree
  S:\ls-agents\fix3). All six confirmed in the code and reproduced on testbench_ubuntu (a throwaway account fix3b set up the
  1.1 way, hlds -nomaster +sv_lan 1 on 127.0.0.1, port 27461; account, units and /srv/fix3 removed after; the machine's own
  /usr/local/bin/lsjail and lsrcon never touched: the programs ran from the throwaway's folder).
  - **R-013** 1.1's lsrcon took 2.0's "-" as the command (bench: game logs `rcon ... "***" -`, replies nothing, app said
    done). lsrcon is its own script now (remote::lsrcon_sh!, `# lsrcon rev 2`, helpers_sh); remote::ensure_lsrcon puts it on a
    machine before the first command of a run (quick connection, the unit untouched; a failure kept a minute). Until then
    rcon.rs sends 1.1-style (command in the arguments), never a command with "password" in it (Offline). A bare
    "Unknown command: -" answer is an error (ReHLDS itself says nothing, so that's a belt only).
  - **R-014** link rule (remote::link_rule_py!, shared by lsjail and lsrcon): ~/loner-strike, its servers folder and a
    server's folder may each be the owner's link, followed only to a folder of the account's own (link too) that isn't /,
    home or above, inside home on the same disk, a system/runtime folder, another account's home (or above one), has no
    folder above it another account can change (g+w only for the account's private group; sticky ok), and overlaps no other
    server's folder nor SteamCMD's/steam/bin/control/.steam/.ssh. Anything else stays refused; links inside a server's folder
    always ("[inside]"). lsjail's refusal says why: `[moved:home|system|account|open|theirs|shared|gone]`. `lsjail --check
    "$SRV" ~/loner-strike/servers` runs in service_sh before unit 16 is written: refused = old unit kept, write_service
    returns a plain move/relink message and keeps it in Entry.service_problem (shown on the server page instead of "applied
    before it next starts"). Security check: game unit's fence refusals (game_error=), side units' "moved" no longer called
    hacked. remote::remove says lsjail's reason when it can't remove. Bench: unit-16-style game unit through a same-disk
    /srv link crash-looped with cut12's lsjail, ran and answered with this one; also with all of ~/loner-strike moved;
    a link into home refused at start and by --check, the journal scan said game_error=moved.
  - **R-015** lsrcon finds the server's folder by the same rule (bench: cut12's lsrcon exit 2 on the linked folder, this
    one answers status).
  - **R-016** the old look (st_dev filter) found nothing for same-disk/home links (bench: `LS-LINKS []` vs all three).
    LINKS_PY reports every link out of the server's folder (a file's: its folder); allowable ones -> suggested_folders,
    the rest -> new Entry.blocked_links, a dismissable note in Advanced (dismiss_blocked: owner at the computer only, added
    to the MCP route's field list, no ask); 20 each + "and N more". Runs at the next sync or when unit 16 is first written.
    Both notes now use the banner's text-block layout (the "found linked" one was squeezed into columns before).
  - **R-046** tighten_sh asked systemd from inside the sandbox (bench: "Failed to connect to bus"), so nothing was ever
    tightened. remote::runs_as_signed_in asks outside; tighten_sh(owned); unpack_sh also keeps users.ini to the user then.
  - **R-048** systemd-run gets `--uid=<number>` (any account name; bench: runs as the account); home folders may have @ and +;
    one still refused (space, %) is gamelimits Answer::Odd: logged and its own security-check wording.
  - **Gaps closed (coordinator, d197e22ab + 4a9540ce4):** (1) the log upkeep no longer skips a server folder that's a
    link: each server's part runs in its own fence, which follows the owner's link by the link rule (a refused one is left
    alone, lsjail's line in the journal); the logs unit has no fence around the script (it writes nothing itself; the outer
    `--rw servers` fence kept moved folders out) and gets the moved folders the fence follows as an extra ReadWritePaths line
    (plain paths only; the sandbox has home read-only, and root's system): **logs unit 4**. Bench: a 25 MB console log and a
    40-day day log in a server folder linked to /srv: cut12 left both, now trimmed to 5 MB and removed; one linked into home
    left alone with `[moved:home]`; a plain server trimmed either way. (2) HLTV's (when on), voice's and shared control's
    units are written only after remote::link_check_sh (`lsjail --check` of the server's folder, the servers' folder, and
    shared control's own folder), placed after this version's fence goes on and before each unit's `sudo tee`: a refused
    moved folder exits 4, the unit stays as it was, and hltv/voice/control::agent return remote::moved_refusal ("... is a
    link to ..., which the game's fence won't follow: <why>. Move that folder ... then try again. Its service on the machine
    wasn't changed."); write_service uses the same function. Bench: the exact gate lines pass for a /srv link and stop
    (exit 4, lsjail's line) for a link into home, shared control's form too; HLTV runs in its fence through the /srv link
    (cut12's fence refuses it). New i18n keys remote.movedFolderRefused/movedThenStart/movedThenAgain (servers.movedFolderRefused gone).
  - **Tests/gates (PC slot, -j 2):** full suite at d197e22ab **2028 passed, 7 failed** = the 5 known (pyrandom x2, compile
    wad x2, plugins export) + 2 assertions of mine fixed in 4a9540ce4 (then remote 25, voice 47, control 31, hltv 10, servers
    67, gamelimits 5, gamesecrets 5, rcon 20: all pass); mcp_route_coverage ok; clippy: the tree's baseline (1422, unchanged),
    nothing on changed lines; i18n-rust --check ok; tsc 0; fake-app spec server-moved-links (new, in bots.config.ts) 2/2,
    pictures checked (both settings notes now laid out as the app's other banners). Linux-only test
    the_owners_moved_folders_are_followed_only_where_safe can't build on the Windows PC; its scenario ran on the bench as a
    script against the extracted programs: all pass, cut12's fail 11. Bench cleaned after both rounds (account, units,
    /srv/fix3; the machine's own lsjail/lsrcon/lonerstrike-logs and the sims' files untouched).
- **c13 review fixes: fix4-120** (review batch 4, AI Conversation / voice / downloads; fix4-120 agent, 2026-12-14): branch
  **fix4-120 075109c94** off cut12-120 2d769c6f6 (9 commits: one per finding, R-018+R-047 together, plus a test fix for R-052; worktree ~/loner-strike-fix4; PC tree S:\ls-agents\fix4 with a warm
  target). Findings from ~/loner-strike-bench/REVIEW-2.0.md, all 9 fixed, none skipped:
  - **R-018** downloads::cancel(dest, within) + part_path(): stops a download going or paused (hold, between chunks, retry wait,
    before the rename), deletes its .part, a fetch waiting behind it gives up too. botvoice live remove_model cancels until
    fetch_model's thread ends, deletes the real `<file>.gguf.part` (it deleted `<file>.part`), errors if still stopping.
  - **R-047** ENOSPC/ERROR_DISK_FULL with the space check seeing room: the WAITS backoff, then it stops with the reason (no more
    reconnect per write). Test hook FULL_WRITES (cfg(test)).
  - **R-017** settings `orders_declined` (Remove sets it, "Get it now?" = !yes, Download/size clears it); orders::watch never fetches
    while declined nor before a 1.1 user answers the question; wanted-list restart drops it; voice/AI installs don't bring it along;
    Remove cancels both sizes and deletes their parts. Settings > Downloads & features: order model Download button (it had none once removed).
  - **R-049** smartchat api_remove deletes only that model's file + part; llama.cpp and its download go (runtime::remove_runtime,
    never models/) only with no model left and no AI download going.
  - **R-051** drop_unlisted_models: AI Conversation on with a model it deleted (and nothing downloading) -> off +
    `smart_chat_replaced` note on the Bots page ("2.0 replaced the model you used. Turn this on to download the new one"); nothing
    downloads by itself; status "missing" for on-without-model (Bots page + talk status line); 1.1's llama.cpp build tidied.
  - **R-020** settings.json from 1.x (no "voice" key; 2.0 always writes it) upgraded once on read: voice.lang = "en" when 1.1's
    ggml-base.en.bin is here or any server had voice on; new installs stay Automatic. set_prefs: the app's language alone never
    installs; voice switches only if the new model is already here.
  - **R-019** smartchat::reply::trained_prompt(r, fmt) rebuilt on gm_botchat's fmt 8-10 layout (model_prompt8/banter_prompt):
    [game] place or map, [card], [people], [round]/[you] only with a score, [events], [memory], [chat] with history (IRC lines ->
    Who>team); request_body takes the model's fmt (n_predict 80 from fmt 9). No more made-up dust2 round 11.
  - **R-050** botvoice/linux.rs LIVE_ON: checks that can fail (CPU, pack, program, model download) before the running service is
    stopped / the game told no live lines; a failure after that and before the new unit puts back the service (if the server
    runs) and the game's address + wait (@@RESTORED). set_up records a failed setup that left live lines off: owner -> live off +
    failed test; update -> switch stays, failed re-test beside the old one (paused-update). No unit rev change (only the script).
  - **R-052** downloads::prune_unnamed_sh: after units are written (chatty on/off, voice on/off) delete .gguf / ggml-*.bin in the
    shared folder that no lonerstrike-*.service names (sudo grep, all units; files < 60 min old kept); voice always removes 1.1's
    gemma3 intent model.
  **Merge notes:** touches downloads.rs, orders.rs, botvoice/live.rs, botvoice/linux.rs, smartchat/{mod,reply,runtime,linux}.rs,
  voice.rs, app_api.rs (Settings: orders_declined, smart_chat_replaced; load/edit_settings upgrade hook), career/talk.rs (test only),
  UI SmarterChat.tsx, BotTalk.tsx, Downloads.tsx, en bots.json + server.json (i18n-rust run: downloads.stillStopping,
  botvoice.modelStillStopping). `request_body` gained a `fmt` argument (any other caller on other branches needs it). No new routes.
  **Gates (PC slot, -j 2):** new tests pass (downloads 17, orders 8, smartchat 43, voice/botvoice 50, talk 6, upgrade_tests 1); full suite
  **2039 passed + the 5 known** (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes) + one MCP
  test that read a stray macOS ._ file I had copied to the PC tree (removed; rerun: mcp 78 passed); **mcp_route_coverage passes**;
  no new warnings; i18n-rust --check clean. **tsc 0** (PC slot, npm ci + tsc -b in my tree). **Bench (testbench_ubuntu, 22:43-22:47,
  throwaway HOME ~/fx4bench + units lonerstrike-fx4*, nice 15, all removed after):** the app's own scripts (printed by a PC-only
  test, never committed; no game limits), a stand-in ls-tts (python: --version, --measure, listens) and a `sleep` server unit;
  the only edits to the scripts were the model shas (stand-in files, no 2.3 GB download) and, for the failing run, the memory
  threshold. **R-050:** first setup passed (real unit enabled + active, botvoice.cfg `gm_botvoice_live "127.0.0.1:28390"`, wait
  2.5); the re-test failing at the memory check after the stop printed @@STOPPING, @@RESTORED, @@FAIL: service started again
  (new PID, active, enabled), cfg address and wait back; a re-test failing before the stop (pack missing) left the same PID
  running and the cfg untouched. **R-052:** real root-only (0600) unit files naming some models; the real voice-off and chatty-off
  scripts for a second server: removed ggml-base.en.bin and chatty light (only the removed server named them), the unnamed big
  order model, and 1.1's gemma3 intent model (even with a 1.1-style unit naming it); kept the models still named, unnamed ones from
  the last hour, .part, other files and llama-b1/. Logs: Mac scratchpad fix4/bench. Needs a person: a 1.1.0 -> 2.0 upgrade with
  English voice on a German UI, and AI Conversation on with 1.1's model (Bots page note), on a real install.

- **c13 review fixes: fix5-120** (fix5 agent, 2026-12-14): branch **fix5-120 tip 92db8abb4** off cut12-120 2d769c6f6, worktree
  ~/loner-strike-fix5. REVIEW-2.0 batches 5, 6 and 7: **all 19 fixed, none skipped** (one commit per finding or pair; messages cite R-ids).
  - **R-021** browser.rs api_connect goes through servers::launch_join: a game open outside Steam answers need_restart_game (nothing
    closes) until `restart` is sent, and only from the computer; Find servers asks (danger, "Restart and join"); MCP SHOWN gets
    restart and its own Ask text. **R-053** POST /api/app/prefs with auto_update off is UserOnly (on again stays Change); also a
    server's auto_update off on /api/servers/:id is asked. **R-038** /api/coach/settings asks when keep/cap_mb would keep fewer than
    now (playcoach::lowers_kept / lower_question); coach_set asks the same and is Risky. **R-039** drills/save and routes/:map ask when
    the id is one of the person's drills (drill::yours_named); practice_drill_save asks too (Risky); placed/clear has its own Ask
    and left CHANGES. **R-054** zm_escape cache kept only with object files/hashes, writes via as_object_mut, poisoned lock recovered.
    **R-055** pluginpack INSTALLING + Drop guard set in accept before PENDING lets go; stage's cleanup skips in-use folders; a newer
    pick says so (pluginpack.otherPicked). **R-056** demo_clip takes only demos::safe_name names; demo_clip and hints_import show
    the name with prompt::quoted (hints_import also refuses paths/hidden chars).
  - **R-022** weaponkind::shared_name_clash (repeats, or a name cut to a shared one it uses) in build_package, weaponkind::bundle and
    ClassBundle::pack_all (now -> Result; community.rs build_mode_package uses `?`); publish checks pack under the person's real
    namespace when known (weaponkind::check_namespace, replaces gb0/gb1 in class/map/mode/creature readiness). **R-023**
    uninstall_shared calls revert (hands too) without RECORDS held; refresh_view_models turns off a hands skin whose file is gone.
    **R-057** clip frames keep .tga, encode(..., ext) reads %06d.<ext>. **R-058** classsend copy_files = weaponsend::copy_new
    (copy_new's error is now Msg tools.classes.send.cantCopy). **R-059** install_namespace message neutral
    (tools.community.sharedOnlyFromList), checked before download for weapon/class/creature kinds. **R-060** hints import route
    DefaultBodyLimit for a 2 MB file as base64 (hints::MAX_WAYPOINT_FILE), refused by size past it; page/MCP check 2 MB; tools
    post() maps 413 to "too big to send". **R-061** bp_message with Msg::plural.
  - **R-024** restore_graph's Beside copy gets graph::new_uid() (restored twice still Same); backup restore checks a renamed copy as
    that copy (studio::read_graph now pub(crate)). **R-025** Weapons.tsx one clamped index + effect (edit/remove/formKey); the same
    fix in Creatures.tsx (its edits went nowhere). **R-026** keepInGraph patches the open Studio graph via store.patchOutside
    (graphOps.patchEverywhere: graph, saved and undo steps, identity kept, not dirty). **R-062** texts.rs BYTES budgets (UTF-8) per
    setting from the plugin buffers, problems() one error per language, dict_text cuts at a whole letter; translatable.ts BYTES
    mirror (tested), cleanTranslation cuts by TextEncoder bytes, Translations.tsx marks one over. Optional HUD buffer growth not done.
    **R-063** en plugins.json weaponTemplate + Blurb, and a test for every tx key in templates.ts.
  **Merge notes:** mcp/routes.rs hunks are local (prefs guard after the update guard, servers asks, coach/drill/placed rules after
  practice/start, browser restart before the outward lookup, SHOWN/NOT_SHOWN lines, CHANGES -placed/clear); fix2's rejoin route should
  merge clean. mcp/tests.rs: new tests inserted mid-file (before the fliers test and after tools_new_in_1_2_0), not at the end. New
  en keys: serverBrowser restartToJoin/restartAndJoin, toolsCommon tooBigToSend (+fileTooBigWaypoint text), studio
  translations.tooLong, plugins weaponTemplate*, server.json via i18n-rust (--check clean). bots.config.ts testMatch +2 specs.
  **Gates (PC slot2, -j 2, LF checkout):** full cargo suite **2036 passed, 7 failed = the 5 known** (pyrandom x2, wad_list_tricks,
  wads_beside_the_project, export_carries_own_includes) **+ creatures files_round_trip_untouched / reads_like_the_fork** (my PC clone's
  docs/ was still CRLF from autocrlf; include_str of docs/CREATURES.md; not touched here); every new test passes;
  **mcp_route_coverage passes**; clippy: no finding on changed lines (the tree's --all-targets clippy has ~1400 old ones). tsc clean;
  `npm run test:studio` 63/63; Playwright (bots.config, vite only) browser-join-restart 4/4 and weapons-undo-select 2/2, both **fail on
  the old ServerBrowser.tsx/Weapons.tsx**; us-english-check clean. Not run: Playwright for Creatures (tsc only), a real non-Steam
  join, a real TGA clip (real_clip got a TGA case; needs LS_CLIP_FFMPEG). The full suite ran at 0d9602e18; the tip 92db8abb4 only adds
  two clippy tidies (expect_err in a test, a same-type .into() dropped): built at the tip, names_cut_to_the_same_shared_name passes.

- **Map editor Terrain tool (terrain agent, 2026-12-14, user-approved for 2.0.0): terrain-120 cfe04dfdf** (6 commits on cut11-120 fd1d0847f, local only; worktree ~/loner-strike-terrain; PC tree S:\ls-agents\terrain: repo + warm target, can go after the
  merge). Rolling ground as plain GoldSrc brushes: each grid cell two triangular prisms (Nem's way), alternating diagonals,
  kept as one terrain **group** (`Group.terrain` meta + `Brush.terrain` cell tags; place/heights read back from the brushes,
  so moved terrains stay terrains and undo needs nothing new). Tool **K** (Create / Sculpt / Paint): drag or type the area,
  cell size, height; sculpt raise/lower/flatten/smooth/noise/walkable with radius/strength/falloff, ring on the ground, one
  drag = one undo step (drag key + stroke state kept server-side); slope painting (default AzGrass/-0AzDirt from de_aztec.wad,
  -0ikrocka from de_airstrip.wad: stock cstrike WADs, added to the map's list by the terrain; picked by eye, checked lit) + hand paint, tops aligned from above (seamless, one texinfo per texture); faces too steep to walk (normal z
  < 0.7) red + Checks `terrain-steep` + "Make it all walkable"; settings (detail, side texture, cliffs, scale, bottom,
  resample to another cell size, area, fill holes); grayscale PNG heightmaps; live engine-limit estimate (planes, clipnodes,
  faces, marksurfaces, world leaves, brushes) fitted on 24 real SDHLT compiles, with a "use N-unit cells / smaller area"
  suggestion. Detail by default: `func_detail` (zhlt_chopdown 1) over a 16-unit world floor that seals; VIS 0.01 s vs 167.5 s
  as world on the test map. .map: exports write `_ls_terrain` on the group's func_group (read back = terrain again);
  compiles write plain brushes. Help > Terrain; English only.
  **Files:** editor/terrain.rs (+terrain/tests.rs), doc.rs (two serde-default fields), mapfile.rs (key read/write), history.rs
  (copies drop the tag), vertex.rs/ops.rs (reshaped pieces keep the tag), checks.rs + checks/surfaces.rs (terrain pieces left
  out of hidden faces: the compiler drops them itself), tools/editor.rs (Cmd::Terrain*, Drag.terrain, groups compared whole
  for docChanged), tools/editor/terrain.rs (routes + MODEL), tools/compile_terrain.rs (opt-in real compiles), navs.rs (opt-in
  learner test), mcp/{routes,editor_tools,tests}.rs, UI TerrainTool.tsx + terrainStore.ts (+ hooks in EditorScene, Panels,
  Shortcuts, commands, P5Dialogs, p5store, store, editor.css), locales en editor.json + server.json, tests/editor-terrain.spec.ts,
  coverage cases (tool.terrain, help.terrain, key K), docs/notes/Terrain.md (all numbers).
  **MCP:** GET /api/tools/editor/terrain (+?group=&heights=1), GET /terrain/estimate (Read); POST /terrain/{create,sculpt,
  paint,settings,import} (Change, in ROUTES + CHANGES); tools editor_terrain_{read,create,sculpt,paint,settings,import}.
  Asserted in mcp_route_coverage and every_question_shows_what_its_route_acts_on (TERRAIN_ROUTES).
  **Merge:** expect small conflicts only where other editor branches touch the same lists: mcp/routes.rs ROUTES/CHANGES,
  tools/editor.rs Cmd enum + routes_with, Panels.tsx TOOLS, Shortcuts.ts LONER (K), coverage cases/keys lists, editor.css
  end, en/editor.json (new "terrain" block). Then `python3 scripts/i18n-rust.py` (editor.terrain.*, tools.editor.terrain.*).
  If another branch adds fields to `Brush`/`Group` struct literals, add `terrain: None` there.
  **Gates:** cargo on the PC slot (-j 2): editor:: 192/193 + tools::editor 51/52 before the last commit's
  model reweight, then `terrain` filter 17/17 after it (21 terrain tests incl. geometry validity/convexity/no cracks,
  sculpt math, one-stroke-one-undo + exact undo/redo, .map and project round trips, regrid/holes, heightmaps, estimate
  vs real compiles); mcp:: 73/73, mcp_route_coverage ok, navs:: 15/15, tools::compile only the 2 known (wad_list_tricks,
  wads_beside_the_project). tsc 0; i18n-rust --check ok; us-english-check ok. Playwright (dev server from this build on the
  PC, Vite on the Mac): editor-terrain.spec.ts 2/2 (1440 + 1024; 10 screenshots each, looked at), coverage commands
  (tool.terrain, help.terrain, registry guard) + keys (K, key-set guard) 5/5. **Real compile** (the app's pipeline,
  SDHLT 1.3.1 Normal, -low -threads 4): de_ls_hills (2,048-piece hills terrain, spawns, bomb site, buy zones; 2,060
  brushes) no leak, no warnings, 15.1 s (CSG 0.74, BSP 3.24, VIS 0.01, RAD 10.58); planes 5,317 (16 %), clipnodes 6,505
  (20 %), faces 2,381, worldleaves 1,096/8,192, marksurfaces 3,281; as world brushes VIS 167.5 s. Calibration: 24 compiles,
  48 x 48 rough exceeded MAX_MAP_CLIPNODES (the budget says so). **Bots:** the app's learner 15 s, 1,219 areas; hidden
  round (10 bots, 8 min): all moved 25k-49k units, feet -32..307 (every hill), 19 rounds, 108 kills, 0 ls_stuck_still.
  (r1 had 5 bots stuck at spawns set into a slope: test-map bug, fixed.) Numbers: docs/notes/Terrain.md.
  **Full suite** (cfe04dfdf, PC slot): 1,992 passed, only the 5 known (pyrandom x2, wad_list_tricks_are_refused,
  wads_beside_the_project, export_carries_own_includes_and_import_never_overwrites). Default textures re-checked: de_ls_hills
  recompiled (no missing textures) and rendered lit with render.py (~/loner-strike-bench/terrain-120-shots/ingame/).
  **Rerun before merge:** the spec once against the c12 build.
  **Person checks:** NEEDS-A-PERSON.md "Map editor: the Terrain tool" (feel of sculpting on a big terrain, red too-steep
  reading, textures, save/export round trip by hand, walking the hills in the game).

- **Map editor parity with Hammer 3.5 / J.A.C.K.: editor-parity-120** (editor parity agent, 2026-12-14; user approved all nine):
  branch **editor-parity-120** (3 commits: 1f55403d2 code, f09a7b010 tests/docs, c0c76f663 c13 follow-ups) off **cut11-120 fd1d0847f**, worktree
  ~/loner-strike-parity; PC tree S:\ls-agents\parity (repo, target, game copy hl, SDHLT in appdir; kept until merged).
  Report with evidence: ~/loner-strike-bench/EDITOR-PARITY-2.0.md items 1-9. All nine done:
  (1) compiler.fgd (14 SDHLT 1.3.1 entities, each found in the compiler's programs; cstrike.fgd's wrong SolidClass light_surface
  removed), Tie/Brush > Make detail gives func_detail zhlt_detaillevel 1 (SDHLT reads none as 0 = world), compile fills it too;
  sdhlt.wad's tool textures in the browser. (2) render modes in the shared brush buffers (pool per texture+render), real sprites
  (EntityBatch hides box/glow once drawn). (3) Decal tool (Shift+D, Hammer key too), decals.wad browser and gradient decode, decals
  drawn on faces, decals.wad addable. (4) compile profiles (tools/compileprofiles.rs: switch table vs SDHLT's usage text in
  testdata, argument lists only), Compile + Playtest send `profile`; info_compile_parameters can't cancel a stage; -extra moved
  before -bounce. (5) sky picker + sky on sky faces + 3D backdrop. (6) Used in this map filter. (7) FGD studio()/sprite()/
  iconsprite(). (8) path add next / insert / reverse; single-corner Duplicate links the copy. (9) Texture lights dialog
  (info_texlights) -> <map>.rad at compile, entity left out of the BSP.
  **Proof on the PC** (app pipeline, SDHLT 1.3.1 x64, 2 threads, below normal): cargo `real_compile_editor_parity` (ignored):
  func_detail portalleafs 52 -> 2 (BSP leaves 53 -> 39); profile switches echoed by the programs (clip hull precise, full vis on,
  -extra on, bounces 2, smoothing 50, texchop 16); texture lights lightmap mean 0.0 -> 105.5; sky and decals in the entity lump.
  Hidden hlds (-nomaster +sv_lan 1 +ip 127.0.0.1, port 27391, stopped by PID): sv_skyname "backalley" after load; "Can't find
  decal" only for the deliberate {nosuchdecal; no "Can't init info_texlights". No game client was run.
  **Tests:** cargo (built binary, -j 2 in slots) 219 pass in compileprofiles/paths/fgd/editor::parity/mcp::/compile/workspace/
  bulk/history/checks; mcp_route_coverage, compiler_fgd_matches_the_compiler, switches_match_the_installed_compiler pass. Only
  failures: tools::compile wad_list_tricks_are_refused + wads_beside_the_project, which fail on Windows on the base too (wine
  C:-path tests build paths with mixed slashes). tsc 0. Playwright editor-parity (10 tests) + the new coverage cases + both guard
  tests: 44/44 at 1440 and 1024; screenshots ~/loner-strike-bench/editor-parity-shots. Broader run (1440, the whole
  editor-coverage-commands/keys/panels, editor-stock-entities, editor-batch, editor-ux, editor-checks + parity): 299 passed, 2
  failed, both not this branch's (editor-ux's stale "Playtest" label, fixed in c0c76f663; editor-checks' WebKit case: no
  WebKit on the PC).
  **c13 follow-ups (c0c76f663, coordinator 2026-12-14):** compiler-only point entities SDHLT leaves in the map
  (info_compile_parameters, info_overview_point, info_portal, info_minlights/smoothvalue/translucent/angularfade,
  info_chopscale) are cut from the BSP entity lump after the last stage (in place, quote-aware); SDHLT itself deletes
  info_hullshape and converts light_surface/shadow/bounce and info_sunlight; info_texlights goes to <map>.rad. Real compile
  with all of them placed: none left in the lump; hidden hlds (-nomaster +sv_lan 1 +ip 127.0.0.1): 0 "Can't init" lines.
  Found on the way: an info_compile_parameters without cliptype made CSG use "smallest" (a missing key is 0) over the
  profile; cliptype/noclipeconomy/noskyclip/nocliphull are now filled from the profile. editor-ux "Test in Play" label fixed.
  Rerun: real_compile_editor_parity + compileprofiles 9/9; Playwright editor-parity + editor-ux 28/28 at 1440 and 1024.
  **Merge notes (shared files, small hunks):** editor/fgd.rs (EXTRA_FGDS + helper fields), cstrike.fgd (1 line), history.rs (Tie),
  bulk.rs (duplicate link), tools/editor.rs (mod parity + route merge, Session::wads adds sdhlt.wad, api_wads/api_tex decals,
  api_textures `used`), compile.rs (StartReq.profile, Plan.recipe, run_stage flags, detail/params/texlights before map_text,
  real test at the end), render.rs (sky_png pub(super)), tools/mod.rs, mcp/{mod,catalog,routes}.rs (ROUTES, SHOWN compile/start
  +profile, profiles/delete; CHANGES), store.ts ToolId "decal" (terrain/surframp add their own ids: union both), Panels.tsx
  TOOLS/ICONS/ToolOptions/BRUSH_CLASSES/texture browser, Shortcuts.ts tool.decal, commands.ts `...parityCommands()`,
  EditorScene.tsx (render key per brush, decal tool branch, ParityLayers, SkyLoader, SkyBackdrop), brushBuffers.ts (pool key),
  SharedBrushes.tsx, EntityBatch.tsx, EntityModels.tsx, EntityForm.tsx, Dialogs.tsx, MapEditor.tsx, CompilePanel.tsx,
  viewer/materials.ts (applyRender, skyBox option), locales en editor.json (classes.func_detail) + new editorParity.json,
  server.json regenerated (i18n-rust.py). New files: editor/{compiler.fgd,paths.rs}, tools/{compileprofiles.rs,editor/parity.rs},
  mcp/parity_tools.rs, UI ParityScene/ParityPanels/CompileProfiles/parityApi/renderPreview/parity.css, tests editor-parity.*.
  Needs a person: NEEDS-A-PERSON.md "Map editor parity" (mapper's eye; decals and texture lights in the real game).
- **surframp-120 62457a25e (surf Ramp tool for the map editor, 2.0.0, user-approved 2026-12-14)**: 3 commits off cut11-120
  fd1d0847f (d402755dc tool, e43455c3f hide-while-editing + S-curve spawns, 62457a25e notes), local; worktree
  ~/loner-strike-surframp; PC tree S:\ls-agents\surframp (repo + warm target copied from linuxsafe, test server copy srv\ from
  graduate2's, sdhlt-v1.3.1 copy, out\ results; all mine, can go after the merge). Ramp tool (J): draw a path (smooth spline or
  arcs, hills, bank), get surf-ramp brushes; one undoable object (Group.ramp holds the settings, project JSON), plain brushes to
  the compiler; joints exact (slices rounded once, exact integer hulls, near-flat/near-parallel/float-view guards, repair pass).
  Editing a ramp hides its own brushes (page only) until Apply/Cancel/another tool. Ramp check codes
  ramp-seam/-corners/-off-grid/-walkable (whole map on surf maps, else round tool ramps). MCP: editor_ramps,
  editor_ramp_preview (R), editor_ramp_add/_edit/_keep_brushes (C); routes GET /api/tools/editor/ramps, GET
  /api/tools/editor/ramp/preview, POST /api/tools/editor/ramp (CHANGES). **Gates (PC slot, -j 2):** full cargo suite
  **1988 passed, only the 5 known** (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes),
  mcp_route_coverage ok; editor::ramp 11/11 (incl. 80 random ramps); Playwright editor-ramp 2/2 (PC dev server); tsc 0,
  i18n-rust --check, us-english-check pass. **Proof** (surf_lsramp tool vs surf_lsramp_bad, curves jointed loosely, editor's
  compile): check 38 exact / 0 seams vs 38 steps (0.16-2.4 u); hlbsp 0 vs 35 ambiguous-leaf warnings; clipnodes 3,195 vs
  6,952; scripted surf runs (surfsim hull 1) curve 0 stops in 976 joint crossings vs 24 in 850, S-curve 0 in 2,078 vs 105 in
  1,548; bots 10 min (T spawns now at the S-curve): stops at joints that the hull makes alone (each bot stop replayed with no
  keys) curve 0/390 vs 0/69, S-curve 0/85 vs 1/292; raw bot stops are mostly their own steering (7-18 on the jointless
  straight too). Numbers: docs/notes/MapBuilder.md (Ramp tool), files ~/loner-strike-bench/surframp-results, screenshots
  ~/loner-strike-bench/surframp-shots. **Merge notes:** shared files touched in small hunks: doc.rs (Group.ramp),
  editor/mod.rs, checks.rs (mod + one call), tools/editor.rs (mod, merge, groups json "ramp"), tools/compile.rs (one opt-in
  test at the end of tests), mcp catalog/mod/routes/tests/e2e_tests (Agent::named, try_call), UI store.ts ToolId, editorApi
  DocGroup.ramp, Panels.tsx (TOOLS/ICONS/ToolOptions/Inspector/SelectionPanel), Shortcuts.ts tool.ramp J, EditorScene.tsx (one
  branch + RampPreview), ChecksPanel GROUPS, coverage specs' tool lists; locales en editor.json rampTool, server.json
  regenerated. editor-parity also adds a tool (decal) in the same Panels/Shortcuts/EditorScene spots: keep both. English
  only. Needs a person: NEEDS-A-PERSON.md "Surf ramps".

- **linuxapp-120 3383a0fb9 (Linux app first-run fixes from ~/loner-strike-bench/linux-c12/README.md; for c13)**:
  4 commits on cut12-120 d69adcb5d, local only:
  - c8287d715 and b4bebbd6f are now 99d24db0e and faa7afdb1.
  - e66da7569 is the build side, 3383a0fb9 the app side.
  - Worktree ~/loner-strike-linuxapp. PC tree S:\ls-agents\linuxapp (repo, target seeded from fix4, scripts; all mine, can go after the merge).
  - **B1 (high) is in every platform's code, and in 1.0.0/1.1.0 too.**
    - Cause: local_setup never wrote panel_rcon.ini; only the first start did (ensure_panel_rcon). A server page opened before that start cached a Game with a made-up password.
    - Mac: same as Linux.
    - Windows: usually hidden, because spawn's pin_address forgets the Game on each server's first start in a session. It still happens when route_ip() is None (VPN carrying all traffic, CGNAT, offline).
    - Fix: setup writes the file (gamesecrets::ensure_panel_password, shared with remote setup and restore). game_for swaps a kept server Game to the file's password when it changed (Game::with_current_password, Rcon::with_password; caches and map store kept).
    - Test b1_... fails with either half of the fix taken out and passes with both.
  - **B2:** faa7afdb1 proved by unit test.
    - build.rs's gzip step is in src/shippedgz.rs now, included by build.rs.
    - The test builds the bundle resources from tauri.conf + tauri.linux.conf (merge patch), rewrites every ELF like linuxdeploy, then calls voice::shipped and control::agent::shipped. All five programs pass, and the c12 config fails "ls-tts: ...checksum". No server program may ship raw.
    - The real AppImage check is on ARCH-TESTS.md.
  - **B3:** servers::refresh_local picks the app's game when a game folder is added or removed, and on a scan while there's no game. The UI refetches app info (App.tsx rescan, AppSettings). maps' local_games cache is forgotten.
    - Tests: Rust b3_; Playwright play-page B3, which fails on the old App.tsx.
  - **B4, on fix4's cancel (R-018):**
    - downloads.rs: Part and fetch_part make a feature's files one download, with id "live", the label "the live lines voice model" and the whole 2.3 GB. A pause by key holds across files (whole_wait, whole_ended).
    - The panel can cancel it: POST /api/downloads/cancel {id} runs the feature's cancel (live::cancel_download = remove_model). MCP: Ask plus a SHOWN line.
    - botvoice/set live:false during the download cancels it (MCP Ask).
    - UI: the panel names items by key and has a Cancel. The Settings row says "Paused at N%" with Pause/Resume and Cancel. On the Bots page, the paused state, Pause/Resume and Cancel show, and the switch turns off, which asks first, then cancels. modelName (en) and what.live are renamed.
  - **B6:** Cargo.lock now has bitflags and block2 under objc2-user-notifications. release.yml has a "Cargo.lock is up to date" step (cargo metadata --locked).
  - **B7:** -static-libstdc++ was a no-op (the sys crates emit -lstdc++ themselves).
    - build-voice-agent.sh puts /tmp/static-cxx (only libstdc++.a) first in the link path, and a readelf check fails the build on libstdc++.so. release.yml checks all 5 Linux sidecars.
    - **Not built here** (needs Docker / the bench), so it's on ARCH-TESTS.
  - **B8:**
    - The deb's depends are dropped (Tauri lists both itself).
    - The deb and rpm desktopTemplate is linux/loner-strike.desktop: Exec={{exec}} %u, MimeType x-scheme-handler/loner-strike.
    - The handler is unchanged; deeplink::open still checks every link. Test: linux_menu_entry_passes_links_to_the_app.
  - **B10:** Steam store links on "No game found" (setup noGame.store).
  - **B11:** app_api UPDATE_CHECKED is set by any answered check, the one at start too. /api/app has update_checked, and Settings says "up to date as of the last check". Test b11_.
  - **B12:**
    - AI Conversation: smartchat unsupported_on says "isn't in the Linux app yet" and why.
    - gm_voice_heard is hidden from your game's respond settings where playvoice is unsupported.
  - **B13:**
    - A fresh server saves bot_quota 9 (START_BOTS). On a remote server, only at its first setup.
    - CS 1.6 gets BotChatter.db on Linux too (setup/core.rs: no more "Cannot access bot phrase database", and nav place names kept).
    - Linux servers' HLTV is `hltv`, run like hlds (servers::linux_program). hltv.exe was the only one looked for.
    - The voice pack goes into a new server right after setup (botvoice::live::server_made).
  - B5 and B9 are untouched: the build machine and the version bump are release calls.
  - **Gates (PC slot2, -j 2, below normal, LF tree):**
    - Full cargo suite: 2081 passed, 7 failed = the 5 known (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes) + 2 of mine, both fixed and rerun green: downloads 18/18, mcp 84/84, servers 69/69, setup (only pyrandom), deeplink 5/5, hltv 11/11.
    - mcp_route_coverage --ignored ok. tsc 0. i18n-rust --check and us-english-check clean.
    - Playwright: onboarding 18/18. bots.config: 820 passed, 82 skipped, 12 failed. All 12 are deck.spec, which needs `npm run fake:app` running and has nothing to do with these changes.
  - **Merge notes:** shared files get small hunks.
    - Rust: servers.rs (game_for, local_settings extracted from local_setup, ensure_bot_count, refresh_local, linux_program, srv-done), downloads.rs (Item.whole, Registry.cancels), live.rs, features.rs routes, mcp/routes.rs (ROUTES, SHOWN, policy, area text), main.rs (+mod shippedgz, update check), app_api.rs.
    - UI: Downloads.tsx, BotVoices.tsx, Bots.tsx (useRespond), Setup.tsx, App.tsx.
    - New en strings: downloads cancel/cancelling/cancelAsk/pausedAt; bots liveDownloadPaused/modelPaused/unsupportedLinux; setup noGame.store. English only.
  - Linux-only checks: ~/loner-strike-bench/linux-c12/ARCH-TESTS.md (c13 items under B1/B2/B3/B4/B7/B8/B11/B12/B13, plus "Build checks for the c13 Linux build").

## Installed on the PC now: **c13, fourth install** (2026-12-17 10:01-10:05): cut13-120 **e0689ad1d** (+ review 3 r3b1/r3b1b/r3b2/r3b345,
  leftovers, seekfilter + seekfilter2, skyfix, **AI Conversation Full v6** (full-v6-120 ba27d5256; local F:\ls-ai-full6, sha256 fad5dfa7...4d84,
  devexe-c13 points LONER_STRIKE_AI_FULL_DIR there)), **package exe DDE8DFC8D8F8** (pinned F:\ls-dev\c13\pkg), brain **r2b8b 6539249A7A31**
  (ls-120cut13-r2 461e2e94) in the game and the tester; helpers as the third install (ls-voice 13FB33CB32F4/-vk 5FE53EBAB759, ls-intent
  2290B73EB817/-vk 26C7E9C5C34E, ls-tts B4EB904D4945/-vk 1141DFB29D2E). Backup F:\ls-dev\backup-before-c13-20261217-100108 (backup-c13d.txt).
  **Rollback: F:\ls-dev\rollback-c13d.ps1** -> the third install (546ab4207, exe B127A5C037F9, brain 30606551A354, Full v5; app from
  F:\ls-dev\keep-c13-546ab4207), -DryRun passes; rollback-c13c.ps1 -> 1c13d2a3b; rollback-c13.ps1 -> c12 (-DryRun passes). Checks: game closed;
  Play and tester outdated=[]; pack 2d; gm_practice in cstrike, czero, tester; the 37 chatfilter lists in the game and the tester; GPU only
  the new app's helpers (its llama-server on Light v5, the chosen model), F:\gpu-lock free.
  **Gates:** CPU on 57af0c9a1 (v6): side 24/36, plugins 36/37, install-built 105/47/0, tsc 0, cargo 2235 / 5 known, MCP + night ok, fake 930 /
  12 deck, deck 12, walk 75, site 24 (one Edge page-load timeout, rerun 24/24); smartchat 80/0 on e0689ad1d. **Voice gate g8** (r2b8b,
  gm_botchat 0B42BA4AD4CF, 08:53-09:16, quiet): silent orders 0 in all three; first answer said ones Mg8 1.82 s (8 of 10 said), Bog8 1.45 s
  (10 of 10), Rnog8 1.39 s (8 of 9); AI replies 146 ms median. **Lang8 (Full v6, ru/de bots):** "за тобой хоть на край света", "ok bin hinter
  dir, renn nich weg", "хреново", "смотря как", "одно пиво, отлично себя чувствую"; the Russian all-chat line arrives whole now (chatcut).
  **Selftest 1244 / 0**, after two fixes to the harness: selftest13.py read only the first rcon packets (it printed 138 PASS lines and no
  summary; now every packet, 5 s gaps), and the bench server copy (aisrv) had no chatfilter lists (43 language filter FAILs without them,
  0 with the shipped 37 copied in: the installed game has them).
## Before that: **c13, third install** (2026-12-16 15:37-15:41): cut13-120 **546ab4207** (+ review round 2 B1-B8, Chromium fix,
  AI-langs 2bf1d34df, voicecredit, edfix, specfix2), **package exe B127A5C037F9** (pinned copy F:\ls-dev\c13\pkg), brain **r2b8
  30606551A354** (ls-120cut13-r2 6c3138e3) in the game and the tester, helpers laid by stage13: ls-voice 13FB33CB32F4 / -vk 5FE53EBAB759
  (bv13, with S-024), ls-intent 2290B73EB817 / -vk 26C7E9C5C34E, ls-tts B4EB904D4945 / -vk 1141DFB29D2E. Backup
  F:\ls-dev\backup-before-c13-20261216-153708 (backup-c13c.txt). **Rollback: F:\ls-dev\rollback-c13c.ps1** -> the second c13 install
  (1c13d2a3b, exe 201D81052428, brain F5AD12AC0C71; app from F:\ls-dev\keep-c13-1c13d2a3b), -DryRun passes; rollback-c13.ps1 -> c12,
  -DryRun passes. Checks: game closed before; Play and tester outdated=[]; pack.txt 2d (game, tester); gm_practice.amxx in cstrike,
  czero and the tester; GPU: only the new app's helpers, F:\gpu-lock free. Gates on 546ab4207: cargo 2209 / only the 5 known, MCP +
  night ok; fake 922 / 12 deck, deck 12, walk 75, site 24; voice gate g7 (above); DR smoke + regc13 on r2b8 (above, PC).
## Before that: **c13** (2026-12-16 00:04-00:08, second c13 install; the first 2026-12-15 18:49-18:53)
- cut13-120 **1c13d2a3b**, exe **201D81052428** (the first: 24b28e9a1, exe E457D0A9C25B) (S:\ls-agents\integration\inst-c13\target\debug, launched by F:\ls-dev\devexe1205.cmd = devexe-c13.cmd,
  task ls-dev-1205), brain brain-cut13 F5AD12AC0C71 in the game and the tester. Backup F:\ls-dev\backup-before-c13-20261215-184949;
  rollback F:\ls-dev\rollback-c13.ps1 (-> c12; -DryRun passes). See "CUT c13" at the top.

## Was installed before: **c12** (2026-12-15 01:55-01:58, pre-approved by the user)
- install-c12.ps1 via task ls-c12inst (the user's game not running; F: 30.9 GB free before; log F:\ls-dev\c12\install-c12.log):
  backup **F:\ls-dev\backup-before-c12-20261215-015508** (c11); app **S:\ls-agents\integration\inst-c12\target\debug\loner-strike.exe
  C1F6D172C463** running (01:55:33; cut12-120 b1149f4f1, package source cfb962c88); brain **BFF8B6BB832D** (ls-120cut12 53c71439) in the tester
  and Play (mp.ls30.dll kept); tester core + mode-basebuilder/gungame/hns updated, Play setup done, both outdated=[]; plugins rebuilt in
  both games (01:57-01:58); pack.txt 2c in both; the Death Race maps (deathrace_simple/toronto/seaside bsp, nav, .lsdr) and br_port /
  ls_lab in both; ZE navs as before; added files 0. Launcher devexe1205.cmd = devexe-c12.cmd (AI Conversation v5 Light/Full local files).
- Checked after: the tester's hlds started 01:57:40 on the new brain (5.30.0.2462-dev, the BFF8B6BB832D build that passed the Windows
  analyze 3/3). The Linux brain for this cut is testbench_ubuntu ~/c11ls/cs-c12g.so 8ad76b74478a.
- **Rollback:** `powershell -File F:\ls-dev\rollback-c12.ps1` -> c11 (inst-c11 exe 1E8881ABB7F6, brain F0F60977487A, plugins from the
  backup; game files c12's setup added - the Death Race maps - stay); -DryRun: "everything it needs is there; it would remove 0 added files".

## Was installed before: **c11** (2026-12-13 22:04-22:07, pre-approved by the user)
- install-c11.ps1 via task ls-c11inst (the user's game not running; F: 32 GB free before; log F:\ls-dev\c11\install-c11.log):
  backup **F:\ls-dev\backup-before-c11-20261213-220421** (c10 with the voice agent's 2b); app **F:\ls-dev\inst-c11\target\debug\loner-strike.exe
  1E8881ABB7F6** running (22:04:59, file version 1.1.0); brain **F0F60977487A** in the tester and Play (mp.ls30.dll kept); tester core
  updated, Play setup done, both outdated=[]; plugins rebuilt in both games (22:06-22:07, gm_botvoice included); **pack.txt 2c** in both;
  br_port and ls_lab (bsp/nav) in both; ZE navs as before; added files 0.
- Checked after: a hidden test server (F:\ls-dev\navmsg\srv, the installed mp.dll copied in, 127.0.0.1:27196, -nomaster, sv_lan 1, hidden,
  below normal, 2 bots, de_dust2): brain F0F60977487A, "ReGameDLL version: 5.30.0.2032-dev", map knowledge loaded, alive at 50 s, stopped.
  (The Linux brain for this cut is ~/c11ls/cs-c11b.so 8a82f4a0be79, 5.30.0.814-ls120c11b, on testbench_ubuntu.)
- **Rollback:** `powershell -File F:\ls-dev\rollback-c11.ps1` -> c10 (inst-c10 exe 95997071944B, brain 818497F11600, plugins and the voice
  agent's 2b gm_botvoice from the backup; data folders stay, so the games' pack folders stay as c11 left them; the voice agent's own
  F:\ls-dev\backup-voicepack-20261213 covers its 2b step);
  -DryRun: "everything it needs is there; it would remove 0 added files".

## Was installed before: c10 (2026-12-12 12:17, the user's OK via the coordinator)
- install-c10.ps1 (user's game not running; log F:\ls-dev\c10\install-c10.log): backup F:\ls-dev\backup-before-c10-20261212-121642;
  app F:\ls-dev\inst-c10\target\debug\loner-strike.exe **95997071944B** running (12:17:05); brain **818497F11600** in the tester and
  the game; tester updated (core, mode-hns, mode-zombie) and Play setup done: both outdated=[]; plugins rebuilt in both games at
  12:19 (gamemodes.sma there carries the gm_botstyle fallback); the ZE navs as before; added files 0. No .gguf in the app's
  folders (the models stay on F:, read through the launcher's env as in c9).
- **Rollback:** `powershell -File F:\ls-dev\rollback-c10.ps1` -> c9 (cfcf35ba4, brain 055B89FBEB4A) from that backup; -DryRun:
  "everything it needs is there; it would remove 0 added files".

## Was installed before: c9 (2026-12-11 01:21, test-120 cfcf35ba4, brain 055B89FBEB4A; rollback F:\ls-dev\rollback-c9.ps1 -> c8, backup backup-before-c9-20261211-012106). See "CUT c9" below.
## Installed on the PC now: c8 (2026-12-10 16:28, see "INSTALLED 2026-12-10 c8" below). Before it: c7 (2026-12-10 04:36), cf3a (2026-12-09 20:27). The block below is the cut BEFORE those (d35f, 2026-12-08 22:18)
- App + plugins: test-120 **f2d07e1e8** (package F:\ls-dev\inst-d35f, launcher F:\ls-dev\devexe-d35f.cmd,
  copied to F:\ls-dev\devexe1205.cmd which scheduled task `ls-dev-1205` starts).
- Brain: **a68ee887** (branch ls-120cut5 in ~/regamedll-ls120inst; snipers), mp.dll sha256 starts **7D91F54CCAB8** (F:\ls-dev\brain-cut5.dll),
  in Play (C:\Program Files (x86)\Steam\...\cstrike\dlls\mp.dll) and tester (%LOCALAPPDATA%\Loner-Strike\Servers\tester\cstrike\dlls).
- Launcher env: LONER_STRIKE_AI_FULL_DIR=F:\ls-ai-full-banter1\loner-chatty-full-banter1.gguf (AI Conversation Full v1,
  sha256 f48f3267...87ab0e), LONER_STRIKE_ORDERS_MODEL=F:\ls-orders\loner-orders-small-1-Q4_K_M.gguf (run 3),
  LONER_STRIKE_NAVPACK_SKIP=ze_jurassicpark4,ze_dustwood_lb,ze_armyescape_b10_v2.
- Maps (Play + tester only): Jurassic nav 37421DF97A/lsv CCA645C167, Dustwood nav 8c7476c4/lsv b566de06 + bsp,
  Army Escape nav 50e2408d/lsv bd35bb45 + its files (never decals.wad).
- Bot-voice test (Play only): addons/amxmodx/{configs/plugins-voicetest.ini, plugins/ls_voicetest.amxx, data/ls_voicetest/*.lsv}
  (27 clips: round 1 + round 2). Not in the app's record; the app never touches it.

## Rollback chain (each restores the one before; game closed, tester stopped; -DryRun to check)
| script | goes back to | backup |
|---|---|---|
| F:\ls-dev\rollback-c12.ps1 (-DryRun OK 12-15 02:00) | c11: inst-c11 1E8881ABB7F6 + brain F0F60977487A (cut11b), c11 launcher | backup-before-c12-20261215-015508 |
| F:\ls-dev\rollback-c11.ps1 (-DryRun OK 12-13 22:08) | c10: inst-c10 95997071944B + brain 818497F11600 (cut10h), c10 launcher | backup-before-c11-20261213-220421 |
| F:\ls-dev\rollback-c10.ps1 | c9: cfcf35ba4 + brain 055B89FBEB4A, c9 launcher (needs inst-c9) | backup-before-c10-20261212-121642 |
| F:\ls-dev\rollback-c9.ps1 (-DryRun OK 01:2x) | 84be29dd6 + brain B7B039723D29 (cut8), c8 launcher (needs inst-c8) | backup-before-c9-20261211-012106 |
| F:\ls-dev\rollback-c8.ps1 | a2f6f54a5 + brain 82BC59607213 (cut7b), c7 launcher (needs inst-c7) | backup-before-c8-20261210-162346 |
| F:\ls-dev\rollback-c7.ps1 | cf3ad86a6 + brain E8BB23673553 (cut6), cf3a launcher | backup-before-c7-20261210-043446 |
| F:\ls-dev\rollback-cf3a.ps1 | f2d07e1e8 + brain 7D91F54CCAB8 (a68ee887), Full v1 / Light 11 launcher | backup-before-cf3a-20261209-202346 |
| F:\ls-dev\rollback-d35f.ps1 | e25d63f83 + brain 6774F54C7122 (fb74c58e) | backup-before-d35f-20261208-221645 |
| rollback-e25d.ps1 | e85a9c145 + brain 0F5ECCD7A34A (35bf0045), old Full AI path | backup-before-e25d-20261208-203043 |
| rollback-e85a.ps1 | e9883fa87 + brain 25F0D75E2174 (a7de5ab6); removes voice test 2 clips | backup-before-e85a-20261208-141427 |
| rollback-9406.ps1 | 6329a1a99 + brain 4304932FA08A | backup-before-9406-20261208-104324 |
| rollback-6329.ps1 | b69226db2 + brain 2d79465 (504422E473EF); removes new maps + voice test 1 | backup-before-6329-20261208-042629 |
Backup paths are in F:\ls-dev\backup-<cut>.txt. Packages inst-6329, inst-9406, inst-e85a, inst-e25d, inst-d35f stay on F:.
NEVER recursively delete inst-*/wt-* folders: their app\ui\node_modules are junctions into C:\Users\jameson\Loner-Strike.


## CUT c9 (integration agent, 2026-12-10 ~18:00-20:00): BUILT, NOT INSTALLED (the coordinator gets the user's OK for the time)
- test-120 **65acbc9f7** (fast-forwarded from 5cbea0bba after every gate passed; branch cut9-120 = the same). Bot voices are to come
  into c9 later (coordinator, voices agent): then re-gate and rebuild the package/scripts with mk9.py.
  Merges, in order (conflicts and how they went):
  1. career-crash-120 (96eed7fc6, 0b4641691 float_roundtrip, 6fcb4a3e4): merge 735dffdae. routes.rs /api/career text = HEAD's (lineup,
     friends) + the stoplog. Regression test kill_times_read_back_exactly is in (save.rs, through from_text = the checksum).
  2. career-feel-120 578b5db8d: merge 6ddc75b2f. mod.rs api_play: write_night (feel plan) AND crash::mark_start/watch; gamemodes.sma
     both includes (ls_friends, ls_hudplan); routes.rs /api/career + /:id/report and /feel; OverlayTab: ux4's OverlaySettings + feel's
     feelPreview (PhoneInfo import dropped: unused since ux4); ResultPage both imports; loner_en.txt both blocks (PPL_FRIEND_*, CF_*);
     career.json/server.json deep-merged by key (scratchpad c9/jmerge.py; team2.swapNow stays deleted as test-120 had it).
  3. career-length-120 (0616f650f, e06d0d355): merge cc0144051. view(): length's per_week costs + length/past AND feel's out["feel"];
     types.ts View has length/past/feel; routes.rs start_year/length + /length; season.rs map_like -> super::map_for(&c.game, ..) (3 places).
  4. career-notify-120 9d16cea74: merge 15bdf6e11. AppSettings: ux4's overlay/phone refs + notifyRef/focus "notifications" + an
     "On this page" chip; NewCareer/SettingsTab/Week both sides; locales by key.
  5. core-maps-120: ONLY 045cc5a8e 903add568 15d1a056d f3fe05a2d (cherry-picked -x: 786cf4a5f 7a3c4b696 9cf6f255d e160c7454). The branch
     sits on career-playbook (era books, 5-group/128-plan Tactics limits that need tac-doctrine's brain, gm_scrim_last, 1:45 round time)
     which is held, so the map part of career-playbook came as one commit 442da6eca: era.rs year pools (f01c0b4ee) + funmaps.json era
     entries (b4640e49d). Nights on era maps use the generic era_playbook until the books land. Conflicts: routes.rs policies (both),
     types.ts Night map_was + stoplog, season.rs kept length's round-robin weeks.
  6. coop-120 86c62f584: merge f6997b907. consequences.rs `!counts || !(play|watch|coop)`; curve.rs per_week(base + coop bonus);
     mod.rs mods + league_quick + map_for doc; /hall returns hall + rounds (feel) + coop; health.rs coop port + began; Careers.tsx rounds
     + CoopClan/CoopJoined; LiveOverlay coopNight + samples; gm_scrim client_disconnected: lsc_person_out first, "left" noted only on
     solo nights (on a co-op night a friend dropping must not become the night's end word: it counts as leaving).
  After the merges: 182f8bbe6 co-op notifications through careernotify::push (kind night, ids coop:ready|remind30|remind0:<night>,
  Standard, until night time/+15 min; deeplink coop_address/notice_address, loner-strike://coop/<id>, App.tsx, Career.tsx), f33f663a3
  Career.tsx one useNav/focus, f7c99a475 maps.rs write_files(None,..), get-map/map-instead + co-op MCP areas, career_plan_files bench
  test (.knows), old_careers_load (ignored), a4a22a9fd career.spec.ts follows career-crash's Hardcore line, 65acbc9f7 gm_careerfeel
  registers loner_<code>.txt via ls_register_dictionaries (it asked for a missing loner.txt; error line every map).
- ORDER MODEL LOCK FIX (coordinator, after the gates): orders-lock-120 26537d800 off 65acbc9f7, merged as 71180ac88 (test-120 =
  cut9-120). orders.rs tick() held RUN (std Mutex) while start() took it again (no_card; runs_on), so ls-intent's first start
  deadlocked the watch thread, /api/orders and quit (in c8 too). keep_running(): decide under RUN, stop_child/connect_timeout/start
  after letting it go, store the result under RUN (a run that got in first wins; a start's own runs_on cleared by the caller);
  start(model, no_card) never locks. Test a_start_never_waits_on_its_own_lock (real start() + stub ls-intent .cmd/sh, a start that takes
  RUN first, 20 s per tick, ready when its port listens, stopped when unwanted). Audit of the other runners: playvoice (Whisper for
  Play), voice.rs (server Whisper), smartchat (llama-server), hltv: no re-entrant locking. Not changed, noted: smartchat tick() and
  hltv's start hold their lock across llama-server health checks (800 ms) / stops (2 s) / spawns, a stall for other callers, not a
  deadlock. ls-tts is the voices agent's. Gates on 71180ac88: cargo 1798 pass / 5 known, MCP 3/3, Playwright AI areas (bots-tabs,
  play-page, server-sections) 66/66; package rebuilt (inst20, SOURCE.txt sha 43ff58d0...), exe 3C03A5FC6150 (was D69AA878B263), scripts regenerated by mk9.py, -Check ready.
- CO-OP GAME FEEL (coordinator): coop-120 c2c8e7f15 (d26c1dd97 per-person feel/contracts, 7c4d67cb2 game feel on the hidden server +
  card to friends + friend text report, 97bf402f0 coop_night_real, c2c8e7f15 BOT latency on the card) merged clean as 88f931cb5;
  1fcf53d26 the co-op friend MCP area names /:id/card/:night; e7df79e26 tidy_career(): one after-run cleanup of the hidden copy for
  the app's run and the co-op real-server test (the test skipped it and left career_*.ini/feel files and gm_careerfeel in
  plugins-gamemode.ini), now also removes the run's gm_careerfeel line; coop_night_real asserts the copy is clean.
  Gates on e7df79e26: cargo 1799 / 5 known, MCP 3/3, tsc 0, plugins 34/35; Playwright career*.spec (incl. career-coop) 358/358;
  coop_night_real on my server copy F:\ls-dev\c9\coopsrv (of F:\ls-coop\srv + c9 plugins/overlay + cut9 mp.dll), hidden
  F:\ls-dev\c9\coophid: pass, result + feel result + card.png, nothing of the night left (coopleft.ps1). Co-op no-bleed
  (nbwin.py: classic on the pristine copy without panel_rcon.ini vs the hidden copy after the night, de_dust2 lent): no
  gm_careerfeel, gm_scrim_career 0, Career cvars equal; the only differences are the hidden copy's match-run setup (gm_scrim +
  gm_simrec listed, gm_scrim warmup cvars) that configure() rewrites before every run. Solo no-bleed rerun (bench NB0b/NB1b/NB3b):
  0 real differences (3 "godmode=1" flags = bots killed 3-6 s before the dump, NB3b being a fresh server proves the artifact);
  hudsim 0 overlaps on NB1b and H1b; no dictionary error. Career night rerun (bench, new night files): 13-10, complete, feel ok, no errors. Package rebuilt from e7df79e26 (SOURCE.txt sha e872301f...), exe FDA37030B6EC, mk9.py rerun, -Check ready.
- BOT VOICES (coordinator, 2026-12-11): voice-120 0c8b8872c merged clean (3fa5a7240), c77abd3b7 scripts/build-tts-agent.sh made
  executable (release.yml runs ./scripts/build-tts-agent.sh; it was 100644 -> permission denied on the Linux job), voice-pick-120
  b3f75b8e8 merged clean (28eb07595), cfcf35ba4 safety net fix: is_hl_root counted any folder with a "valve" one, and Windows ignores
  case, so Steam's %LOCALAPPDATA%\Valve made AppData\Local (TEMP too) a "game folder": the store let saves through anywhere there, and
  the voices agent's 2 extra failures (only_inside_game_folders, hooks_keep_into_the_app_store) were exactly that: they fail with
  TEMP=C:\Users\Jameson\AppData\Local\Temp and pass with TEMP on F: on the same binary (safex.ps1), and pass in both after the fix
  (valve/ needs cstrike/, czero/ or liblist.gam beside it; test a_valve_folder_alone_isnt_a_game). Our runs set TMP=F:\ls-dev\tmp.
  Gates on cfcf35ba4: cargo 1811 / 5 known, MCP 3/3, tsc 0, plugins 35/36 (gm_botvoice in), Playwright fake suite 532/532 (bot-voices
  added to pw.c9fake; the first run had 2 server-sections fails from syncing mid-run, clean on rerun), old_careers_load + c9 API 10
  nights each OK, no-bleed with gm_botvoice on + the pack (bench NB0v/NB1v/NB3v: 0 real, 3 godmode flags = bots killed 1-2 s before
  the dump), hudsim 0 on NB1v/H1v, Career night with VOICEPACK (cn9.py) 5-13 complete, gm_botvoice running, 245 voices loaded, no errors.
  Pack zip on dl.lonerstrike.com sha256 79c81c37... = the pin in pack.rs (checked on the bench). release.yml parses (yaml) and looks
  complete (Linux artifact + sha check, Mac metal lipo, Windows CPU + Vulkan steps, dumpbin, externalBin/extra_bins, hooks.nsh stops
  ls-tts.exe); not run in CI. ls-tts in the package: inst-c9\src\app\tts-agent\target\release\ls-tts.exe (CPU) and ls-tts-vk.exe
  (Vulkan) = the voices agent's S:\ls-agents\voices\tc|tv builds, whose 7 tts-agent sources are byte-equal (CR-stripped) to cfcf35ba4;
  copied to F:\ls-dev\ls-tts*.exe, inst20 copies them (mk9.py). Package exe E6EAADBB3B7A.
  INSTALL (user pre-approved): 01:21 install-c9.ps1 via task ls-c9i (no hl.exe from Steam running), exit 0; checked after: running app
  F:\ls-dev\inst-c9\...\loner-strike.exe = E6EAADBB3B7A (file version 1.1.0), mp.dll 055B89FBEB4A in tester and Play, tester plugins
  updated 01:22 with outdated=[], gm_botvoice in both plugins.ini, live TTS model NOT downloaded (the user does that tomorrow from
  Bots > AI & voice); the voice pack downloads by itself on the first hosted game. rollback-c9.ps1 -DryRun OK.
  NOTE for the next run: the fake Playwright suite reached the installed app through Vite's /api proxy (3 harmless "career isn't on this
  computer" crest POSTs in the user's errors.log at 01:03-01:09); pw9*.cmd now set LS_API=http://127.0.0.1:9.
- Brain **ls-120cut9 = e68adb15** (fast-forward of ls-120cut8 43064d19 by coop-brain) in ~/regamedll-ls120inst. F:\ls-dev\brain-cut9.dll
  sha 055B89FBEB4A (rgn9.cmd in F:\ls-dev\rg120n3). Linux: ~/coop-brain/rgd/build/regamedll/cs.so on testbench_ubuntu (381 sources = e68adb15),
  copied to ~/c9night/cs-cut9.so.
- Not in c9: co-op per-person scrapbook card (co-op nights run without game feel at all: no career_feel.ini/gm_careerfeel on the hidden
  server; needs the co-op + feel owners), bot voices (coordinator: to be added when the voices agent is ready).
- Scripts: Mac scratchpad c9/ (gn9/gt9/c8b/rgn9/pw9f/cn9.py/bplug.sh/oldc8.ps1/mk9.py), PC F:\ls-dev\c9\*, bench ~/c9night, ~/feel.
- Gates (all on 65acbc9f7 or a4a22a9fd + only the .sma fix):
  - cargo (gn9.cmd, slot): 1797 pass, only the 5 known (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes);
    the cut's own tests 73 ok (crash, co-op incl. a_co_op_night, feel, length, maps, careernotify, deeplink). MCP: mcp_route_coverage,
    every_question_shows_what_its_route_acts_on, areas_cover_their_routes..., what_agents_may_do_with_each_route all pass (the last two
    failed on coop-120 itself: no area for /api/coop/joined, "coop" not named; core-maps never named get-map/map-instead: fixed here).
    NOTE: `cargo test -- --include-ignored mcp::` hangs in serve_mcp_for_try (a server test): name the ignored ones instead.
  - tsc 0. Plugins (amxxlf2): 34/35 clean (gungame deprecation as before) + check-no-server-exec OK; Linux amxxpc on the bench 34/34.
  - Playwright fake suite (pw.c9fake.config.ts, Edge, both sizes): 506 + 2 = 508/508 (career.spec Hardcore line fixed and rerun).
    Main/skin suite not rerun: no tool or skin spec/source changed since c8.
  - Career night (bench, ~/c9night/cn9.py: cut9 cs.so, every c9 plugin + lang + feel assets, night files from this cut's
    career_plan_files): w1 MR12 with both plans + knows + career_feel.ini: 16-19 after overtime, 35 rounds, 240 kills, result complete,
    feel result written, server alive, no AMXX/engine errors (only the loner.txt line, fixed after), server restored.
  - Co-op: two-machine link test (PC coop_host_serve via scheduled task + Mac coop_friend.py over an SSH tunnel) 21/21 PASS.
    ssh-started processes on the PC die with the session: long runs go through mk8.ps1 tasks.
  - Crash: crash.rs tests in the suite (no headless script on the branch; real client checks stay in NEEDS-A-PERSON).
  - HUD no-bleed (bench ~/feel, repo runner feelrun_linux.py + NB/H/E scenarios; NB0csdm/NB0match made from NB0): after a full night,
    gm_mode classic/csdm/match vs fresh baselines: 0 real differences (one flag: a bot killed 11 s before the classic dump reads
    takedamage DAMAGE_NO = "godmode=1"; ls_hudcal lists dead players too); killed mid-night + fresh classic with leftover files 0.
    hudsim.py (Mac, needs PIL: run without -I) 0 overlaps on NB1, H1, H2, H3, H4 (H4.json's label is "H3": rerun as H4/H3a), E1.
  - Notifications: alerts.rs presets_decide_until_a_kind_is_switched pins Standard = night, sim, message, transfer, worlds; co-op
    moments are kind night (a_note_is_a_night_moment_that_opens_the_clan).
  - Old careers (scratchpad c9/oldc8.ps1): c8's own test binary (built from inst-c8's sources on S:, since removed) ran
    serve_updates_dev and made 3 careers, quick-skipping nights. c8 itself kept failing its own checksum and fell back to the older
    copy each time (the bug 0b4641691 fixes, seen live). c9: old_careers_load ok (all 3 from career.json, not a copy, 2004/normal,
    same after a save), c9's API shows them, then 10 nights each, every one still done after a fresh read.
    The c8-written app folder stays in F:\ls-dev\c9\oldc8\app8 for reruns.
- Package F:\ls-dev\inst-c9 (src = git -c core.autocrlf=true archive of a4a22a9fd streamed from the Mac, sha256 51c7bf48d11db673...,
  + gm_careerfeel.sma of 65acbc9f7; SOURCE.txt), built by F:\ls-dev\c9\inst20.cmd (takes a build slot; NEVER set RC before cargo:
  cargo build scripts read RC as the resource compiler), resources by res8.ps1. exe D69AA878B263.
  Scripts F:\ls-dev\install-c9.ps1 (backup -> backup-c9.txt, app + tester + Play + brain-cut9.dll 055B89FBEB4A, devexe-c9 -> devexe1205),
  rollback-c9.ps1 (-> 84be29dd6 + B7B039723D29, needs inst-c8), devexe-c9.cmd (inst-c9, same AI/orders env as c8). Both parse; install-c9.ps1
  -Check: "ready: tester running=True outdated=[]"; rollback-c8.ps1 -DryRun still OK. Install: mk8.ps1 task, game closed (not done).
- PC leftovers of mine: F:\ls-dev\c9\ (logs, scripts, oldc8, coop, night), tasks ls-c9/ls-c9b/ls-c9c/ls-c9o/ls-c9p (Ready, idle).
  Bench: ~/c9night (srv is a symlink to ~/c7night/srv, restored), ~/feel (its own server copy, 537 MB).

## INSTALLED 2026-12-10 16:28: cut c8 (rollback: F:\ls-dev\rollback-c8.ps1 -> c7; backup backup-before-c8-20261210-162346)
- Verified after install: app F:\ls-dev\inst-c8\target\debug\loner-strike.exe running (exe 3A2C79F640CB, launcher devexe-c8 = 84be29dd6),
  tester + Play core e9e32b208abe56c1, outdated=[] both, mp.dll B7B039723D29 in tester and Play, botchat-friends/-memory.ini present,
  tester gm_botchat_selftest visible lines 49 PASS / 0 FAIL (rcon reply truncated as before). rollback-c8.ps1 -DryRun OK.
- Install went in two passes: install-c8.ps1 (16:23, made the backup) left the plugins at c7 because inst19's first version copied the
  resource folders (plugins/mods/catalog beside the debug exe, which the app reads as its bundled files) from inst-c7; install-c8b.ps1
  (16:26) = the same minus the backup, after res8.ps1 laid the resources out from inst-c8's own sources. inst19.cmd now calls res8.ps1.
  LESSON for the next cut: the debug app's bundled files are target\debug\{plugins,mods,catalog,windows,linux,7zip}; check tester
  outdated=[core] right after the new app starts.
- Test tree F:\ls-dev\wt-120lf = test-120 5cbea0bba (synced from a2f6f54a5, every file checked with hash-object). ord.mjs BR old=cut7b new=cut8
  (backup ord.mjs.bak-c8). Leftovers of mine: F:\ls-dev\c8-appdir, c8-appdir2 (dev-server app dirs, small).

## CUT c8 notes (integration agent, 2026-12-10 ~14:00-16:30)
- test-120 **5cbea0bba** (package 84be29dd6 + 2 spec fixes) = 02907f9d8 + ux4-120 0f9f8f16b (merge 09d9bcc17; contains ux3/ux2/nav-120 + friends-120: hubs, Jump to, UX 2-4,
  server sections, settings cleanup, next-steps card, creature test fix; the stray `app/ui/F:\ls-nav\appdir\kits/...` file was already
  removed in ux4 by d410a1fe4, none left) + team-swap-120 657d631bc/20bb854f5 (merge 7a3e06710; conflicts: mcp/routes.rs /api/career keeps
  the swap's /lineup text AND friends' /friends; Team.tsx plates keep swap's dim/moved classes AND the Ringer mark) + intent-120 49f62db49
  (merge f8b6a02d5; 0100d3540/e2346fa95/5b9eb414b were already in) + 84be29dd6 (MCP tests read source with CRLF->LF: fixes
  every_question_shows_what_its_route_acts_on and areas_cover_their_routes_and_the_new_features_are_described on autocrlf=true checkouts).
  Already in, checked with merge-base: sandbox ef3f0775c(e9f1b4b1a)/8f680fc05/8136c0b63, banter 5e265f533, mapchg a40265bd5.
- Brain ls-120cut8 **43064d19** (regamedll-ls120inst) = ls-120cut7b 19dd37f9 + friends-cut7b 3f27a031 + tac-cut2 a3d874f3 (cad0c28b already in).
  F:\ls-dev\brain-cut8.dll B7B039723D29 (rg120n3, rgn13.cmd). NOT tac-doctrine/playbook/yard-human/allinone.
- Scripts: Mac scratchpad integ/c8 (mk8.py <hash> <brain> -> out/install-c8, rollback-c8 (-> c7), devexe-c8), PC F:\ls-dev\c8\*.
  guardq8.ps1/gord8.ps1 = guardq2/gord that count only hl.exe from the Steam library (another agent's F:\ls-feelp client stopped the queue).
  inst19.cmd builds the package in target-120lf (F: too full for a 15 GB copy of inst-c7\target) and copies exe/pdb + resource dirs.
  PC build slots: F:\ls-buildslots\slot1|slot2 (mkdir, name inside, remove after) for every cargo run.
- Gates: plugins 33/34 clean (known gungame deprecation warning) + check-no-server-exec OK; tsc 0; cargo 1718 pass / only the 5 known
  (pyrandom x2, wad_list_tricks, wads_beside_the_project, export_carries_own_includes); mcp_route_coverage, every_question...,
  areas_cover... pass; the same 3 on a CRLF checkout (crlf8.ps1: all 314 .rs to CRLF, recompiled, pass, restored byte-identical);
  fake suite (pw.c8fake = bots.config + share specs, Edge) 460/460; harness prep+self: selftest 1035/0; stress 12/12 into
  ze_jurassicpark4, 0 crashes, no error logs (brain b7b039723d29); modes2 19/19 OK, bad 0, no error logs (first try stopped at 18/18 by
  another agent's F:\ls-dev\hlcrash hl.exe); main suite (pw.c8main: skin-* + the cut's changed tool specs, tools dev server 8048 on skins-game) 198/214:
  2 stale spec strings fixed in 5cbea0bba (pre-existing since before c7), the other 14 were the test game (skins-game has no maps/creatures): pw8x reran
  the 4 specs on F:\ls-dev\hlcopy (as the UX agent did): 126 passed, 2 skipped (opt-in LS_TOOLS_WRITE), 0 failed.
  US English check (app/ui, site, plugins, mods) 0 hits; Rust-side hits identical to c7 (identifiers/format keys).
- Package F:\ls-dev\inst-c8 = git archive of 84be29dd6 (sha256 08ef9a62db952708...; 5cbea0bba only changes two specs), built by
  inst19.cmd, exe 3A2C79F640CB. install-c8.ps1 -Check passes.
- Shared scripts patched for the coordinator: guardq/guardq2/gord/gord-rf and every install-*/rollback-* count only hl.exe from the
  Steam library (originals in F:\ls-dev\c8\oldbak). NOTE: from a plain scheduled task (mk.ps1) an elevated process's path reads
  empty, so the guard counts it as the user (safe but stops jobs when an agent's ssh-started client runs); my tasks use
  F:\ls-dev\c8\mk8.ps1 (RunLevel Highest), which reads every path.

## INSTALLED 2026-12-10 04:36: cut c7 (rollback: F:\ls-dev\rollback-c7.ps1 -> cf3a; backup backup-before-c7-20261210-043446)
- App+plugins: test-120 a2f6f54a5 (package F:\ls-dev\inst-c7 via inst18.cmd, launcher devexe-c7.cmd copied to devexe1205.cmd).
  test-120 HEAD is now 02907f9d8 = a2f6f54a5 + intent-120 5b9eb414b (Windows Vulkan CI fix: Ninja in MSVC env, short target dir;
  scripts/build-intent-vk.ps1) - CI/handover only, not in the package.
- ls-intent-vk.exe in the package = order agent's F:\ls-train2\t-vk build (identical sources to test-120).
- Brain ls-120cut7b 19dd37f9 = cut7 8b122a11 + ride fix (kicked kart driver crash), F:\ls-dev\brain-cut7b.dll 82BC59607213,
  in tester + Play (verified by hash after install). cut7 alone: brain-cut7.dll F6A487870ECA.
- Checks: cargo 1700/5 known (+ignored MCP coverage passes); tsc 0; plugins clean; no-server-exec OK; Playwright 374/374 non-skin
  + skin specs 14/14 (dev server 8048); Career bench night 16-13 clean; CZ hostage OK; harness on cut7: selftest 1035/0, orders,
  mateq, stress 0 crashes, modes2 16/19 (race BADs = pre-existing ride crash, also on cut6 in bbrace), regcut2/bb/plansmem/bbrace
  clean; on cut7b: ride-fix agent's rf run (modes2 19/19, bb/race x4 12/12, ZE 3/3) + my stress 32/32 0 crashes + modes2 0 bad.
  Tactics verdict OK (clean bench: T win 80->73%, CT traded 2->6%). Installed tester: plugins updated 04:36, mp.dll 82BC59607213,
  tester+Play outdated=[]; gm_botchat_selftest via console shows PASS lines (rcon reply truncated, summary not visible; same
  gm_botchat source as the harness 1035/0).
- Known/open: he_kart-race ride crash fixed only in cut7b brain; fun_allinone suicides higher on new brain in regcut2 (29 vs 17).
  Vulkan CI fix merged but not yet exercised in CI.

## CUT7 notes (history) (integration agent, 2026-12-09 ~23:00)
- test-120 now 11d5fdb76 = cf3ad86a6 + career-more 05bacc546, skins 78022a8e1, share 83fb99eb5, community a4ba54599, trail 07ca71c24,
  trail-career 2c7b867af (2cb6bc4dc re-applied by hand: TrailSwitch in career/parts.tsx RolePanel + overlay bar), intent-vk 23eda41f1,
  cut7-switches 11d5fdb76 (LOGO_ON_PLAYERS, FLAGS.skinStudio/share on, Clan->Skin Studio link, skins delete fix 5a614972b).
  Pending: cut7-sharefix (worktree ~/loner-strike-120sf; share privacy gaps from the security review).
- Brain ls-120cut7 8b122a11 (regamedll-ls120inst) = cut6 + tac-cut (resolutions = trial-cut6-tac 78da099d) + trail 7cce7df5 +
  career-trail 1b83a0ff + ZE 80add236; F:\ls-dev\brain-cut7.dll F6A487870ECA. Tactics A/B verdict (cut6 vs merge, no plans) pending (~17:40 their time).
- PC: F: was full (69 MB); deleted old targets + inst-c3e4/c7f5/pc/f0c5/8412/ef3f/ac11 (approved). KEEP inst-2aff (rollback-6329 uses it).
  html-to-image 1.11.13 added to C:\Users\jameson\Loner-Strike\app\ui\node_modules (sha512 checked).
- Scripts (scratchpad copies in .../scratchpad/integ): F:\ls-dev\ist.ps1 (status), bcp.ps1 <name> (copy brain), c7amxx/c7tsc/givk.cmd,
  pw7.cmd + wt-120lf\app\ui\pw.cut7.config.ts (Play+career*+skin-*+share+sprays), c7h-<step>.cmd (logs ordlog-c7), ord.mjs BR old=cut6 new=cut7
  (backup ord.mjs.bak-c7). ls-intent-vk: givk.cmd -> F:\ls-dev\ls-intent-vk.exe (copy into inst\src\app\intent-agent\target\release\ls-intent-vk.exe).
- Done: plugins clean, no-server-exec OK, tsc 0, intent OK. To do: givk, gn3, pw7, harness, Career night, CZ hostage, package+scripts.
- CHECK LIST ADDITION (user, 2026-12-09): every check run includes the ignored MCP coverage test (gn3.cmd runs
  `cargo test -- --ignored mcp_route_coverage`) and an MCP parity check for new features: every UI action has a route (or LEFT_OUT
  with why), each route has an agent-usable description, AREAS/catalog list them sensibly. cut7: parity agent on branch cut7-mcp
  (worktree ~/loner-strike-120mcp). Merged so far after switches: cut7-sharefix (agent render = {ok,template,width,height} only),
  a6fef2233 (23 routes' MCP policy). test-120 68bbd3bde.
- 23:20 state: test-120 a2f6f54a5 (+ cut7-mcp 91fb2a6bd/fad04e2c2, Career spec fixes a85429c82, serve_updates_dev committed as
  app/src-tauri/src/devupdates.rs: it was an uncommitted edit in wt-120lf and my sync wiped it -> harness "APP NOT UP").
  Results so far: Career bench night clean (16-13, ~/c7night on testbench_ubuntu), CZ hostage OK (F:\ls-dev\czc7, czc7-sum.txt),
  pw7 368/386 (12 skin specs need dev server -> sk7.cmd/sk7.ps1 on port 8048 with LS_API; 6 Career fixed by a85429c82),
  gn3 at 11d5fdb76: only 5 known + 2 MCP (fixed since). Queue q-c7c: givk, gn3b (tn-c7b.log), sk7, pw7; then rerun harness c7h-*.
  Package/install scripts: scratchpad/integ/mkscripts.py <tag> <hash> (from cf3a ones in scratchpad/integ/pc) -> out/.
- 00:45 (12-10): cargo 1700/5 known (tn-c7b.log, coverage passes); pw7 374/374 non-skin; sk7 skin specs 14/14; harness h1:
  selftest 1035/0, orders+mateq ran, no error logs; stress 32/32 0 crashes; modes2 16/19 OK, 3 BAD around he_kart-race:
  first-chance crash 00:14:56 in FreeVehicle (cs_bot_ls_ride.cpp:1553, stale mover ent) - ride.cpp unchanged cut6->cut7, same map
  crashed Dec 8 too, ef3f modes2 had a race BAD too => pre-existing, not new (tell ZE/ride owner). Tactics: tac-cut OK on PC light/knife;
  bench no-plan merge arm being re-run (first ran on incomplete cmake build without light.cpp) - verdict PENDING.
  ls-intent-vk for this cut = order agent's F:\ls-train2\t-vk build (sources identical) -> F:\ls-dev\ls-intent-vk.exe.
  release.yml vk step: serialized env edited locally (uncommitted) pending givk2 (clean CI-like build, F:\livk2).
  User approved overnight install ONLY if every check passes incl. Tactics verdict; else report.
- 02:50 (12-10): harness all clean (regcut2 alive all, bb won/no errors, plansmem ok, bbrace new 0 bad vs old 2 bad).
  Tactics corrected verdict OK (T 80->73%, CT traded 2->6%). Ride-fix run (rf-run.cmd, ord-rf.log, brain-ridefix EBFE288A1041,
  branch ride-fix 19dd37f9 in ~/regamedll-ridefix) from 02:46; then inst18.cmd builds F:\ls-dev\inst-c7 (test-120 a2f6f54a5,
  q-inst.log, inst18.log INST18END). Scripts install-c7/rollback-c7 (-> cf3a)/devexe-c7 generated + uploaded (not parse-checked yet: pp2.ps1).
  CI vk fix NOT found (serialized env didn't help; "VCEnd batch label" error) - release.yml untouched; suggested order agent owns it.
- givk (Vulkan) fails on a first build: the vulkan-shaders-gen ExternalProject steps race (install before configure); re-run in the same F:\livk.

## NEXT CUT (big) - brief from the coordinator 2026-12-09 ~21:00
Base: test-120 cf3ad86a6 (installed) + brain ls-120cut6 8b62cfbd. Merge in a testable order, checks per step, tell the coordinator conflicts.
App/plugins (pre-checked with git merge-tree against cf3ad86a6):
- career-more-120 664f42562 (contains career-120 + UX audit; a4bb0247d in it): 220 commits, CONFLICTS only in app/ui/tests/app-fakes.ts and
  app/ui/tests/bots.config.ts (zelist's play-maps additions vs Career's: keep both; bots.config testMatch = union).
- skins-120 cfded4bf3 (10, clean), share-120 4db34f062 (8, clean; has security fix 6c17a60de), community-120 0fbba0ec0 (6, clean: CZ hostage AI,
  sprays logo-only), trail-120 ae044f005 (3, clean). Career uses trail-career-120 (fb9d734ee, 161 ahead, same 2 test-file conflicts): reconcile
  with trail-120 after career-more is in.
- intent-120 0100d3540 + e2346fa95 (Vulkan packaging: Windows ships ls-intent-vk; build it with --features vulkan (needs Vulkan SDK on the PC),
  copy the exe into the package like ls-intent (inst*.cmd), check the AI & voice tab).
- Then switch on what waited for merges: Career LOGO_ON_PLAYERS flag, share buttons in Career/Skin Studio, Skin Studio link from Clan;
  voice preview stays OFF until voice-120.
- HOLD bases-120's 7 newer balance commits (815e75efd..) until the Base Builder agent says in band.
Brain (regamedll-ls120inst, new branch from ls-120cut6): tac-cut whole (~/regamedll-ls120plans tac-cut = ls-120plans 6e111924 + 368f9343 2a405bdf
  76bb59b9 c956ec9e 5cc5067f; see ~/loner-strike-plans120/HANDOVER-tactics.md; WAIT for the Tactics agent's cut6-vs-merge no-plan A/B verdict),
  career-plans (Career brain: calls/knows/dryrun/CT fixes; ~/regamedll-career), the trail brain branch, ZE 80add236 (default-off pieces).
  NOT deathrun ls-120move, NOT friends.
Checks: the full suite as for cf3a (plugins, check-no-server-exec, gn3 Rust, gi, tsc, Playwright Play suite via Edge (pw.play.config.ts; add the
  Career/Skin/share/sprays specs to a config the same way), harness prep+self+orders+mateq in one gord run, stress, modes2, regcut2, bb, plansmem,
  bbrace), plus a Career night on the bench, a CZ hostage check, and the security bits (crest validation, share privacy).
  Mojibake scan after every merge: for f in $(git diff --name-only cf3ad86a6 HEAD) compare counts of "Ã[^ ]|Â" (banter 958fc5a13 broke this once).
Workflow reminders: memory-gated queue F:\ls-dev\guardq.ps1 / guardq2.ps1 (start <67 GB, stop >71); sync with ~/loner-strike-120/synclf2.sh <base>
  (verify with git hash-object --no-filters on the PC); package: git -c core.autocrlf=true archive HEAD -> F:\ls-dev\inst-<x>\full.tar + instN.cmd
  (copy of inst17.cmd; robocopy the previous inst's target); scripts install/rollback/devexe-<x> from the cf3a ones (rollback-<x> goes back to cf3a,
  backup-cf3a.txt chain); parse-check with pp2.ps1; no install without the coordinator's ask. No Mac jobs while the user plays CS on the Mac.

## INSTALLED 2026-12-09 20:27: cut cf3a (rollback: F:\ls-dev\rollback-cf3a.ps1, backup backup-before-cf3a-20261209-202346)
- test-120 **cf3ad86a6** = f2d07e1e8 + intent 619ad1cd1, 460048457, 3ed09582d + launchfix 618e93f95 + bases e8083494c + sandbox e9f1b4b1a
  (voice.rs: orders cfg writes inside @IN/@OUT, confirmed by the sandbox agent) + banter 958fc5a13 and its UTF-8 repair 5e265f533
  (958fc5a13 had re-encoded gm_botchat's 184 non-ASCII lines) + zelist 9b8052b08 + ze_nuke removal (cherry-pick 8808eeec7 of pc-120 53f3c165d; pc-120's ef0bf31c5 NOT in).
- Brain ls-120cut6 **8b62cfbd** (regamedll-ls120inst) = a68ee887 + ls-120pt 9c73d6cd + f5bfcc5c; F:\ls-dev\brain-cut6.dll E8BB23673553.
  Tactics tac-cut does NOT cherry-pick onto it (needs ls-120plans 6e111924): next cut brings tac-cut whole.
- Package F:\ls-dev\inst-cf3a (inst17.cmd), launcher devexe-cf3a.cmd (Full v4 F:\ls-ai-full4, Light v4 F:\ls-ai-light4, orders run 6),
  install-cf3a.ps1 (-Check passes) / rollback-cf3a.ps1 (back to f2d07e1e8 + 7D91F54CCAB8, v1/Light 11 launcher).
- Mac sync script: ~/loner-strike-120/synclf2.sh <base> (rewritten). Queue runner on the PC: guardq.ps1 / guardq2.ps1 (memory-gated 67/71, retries;
  guardq2 also kills the harness's hlds/test app). Harness steps as o-<step>.cmd; logs F:\ls-dev\ordlog-ef3f, ordlog-cf3a. New harness step: bbrace.
- Playwright on the PC: no Playwright browsers; use Edge (pw.play.config.ts in wt-120lf\app\ui, pw.cmd).
- Note: "self" must run in the same gord invocation as prep (alone it gets no answer).

## In progress (old)
Nothing. The snipers cut (d35f) is installed. Next agent: wait for the coordinator's next merge list.
On hold for the next cut: intent-120 5cd90cce2 ("an order the model is sure of is never swallowed"). It conflicts with
test-120 f2d07e1e8 only in gm_botchat.sma cmd_selftest (banter's mate_lines/mate_about tests vs intent's ORD_CANT test,
added at the same spot): keep both blocks. Held by the coordinator (1 false order with the model in 2 of 3 runs; AI
Conversation agent saw "follow who lol" and "cant atm" on small talk). The order agent once quoted a24acd355, a hash that
doesn't exist: check hashes with `git cat-file -t` before merging. Next cut list (from the coordinator, when ready): launch fix,
Linux sandbox, Tactics pairs, ZE ride fix, deathrun, Base Builder, the order fix once it holds 0 false.
Note: fun_allinone still time was a bit higher on the sniper brain (12-19% vs 7-9%); told the coordinator.

## How things are built (Mac edits only; heavy work on the PC, ssh host `jameson_pc`, -o ConnectTimeout=10)
Scripts: the Mac scratchpad copy was cleared on 2026-12-08; the working copies are on the PC in F:\ls-dev (ord.mjs, gord.ps1, stopord.ps1,
  install-*/rollback-*/devexe-*, inst*.cmd, rgn*.cmd, gn3.cmd, g5.cmd, amxxlf2.ps1, tsc.ps1, q2.ps1, snapu.ps1, fin.ps1, vts.ps1, pl.ps1, sym.ps1).
  synclf2.sh (Mac) is gone with the scratchpad: it tar-copied `git diff --name-only <base> HEAD` (and deletions) into F:\ls-dev\wt-120lf.
- Sync test-120 to the PC test tree: `bash $S/synclf2.sh <base-commit>` (changed files since base -> F:\ls-dev\wt-120lf).
  After a tar sync touch .rs files (cargo uses mtimes).
- Plugins: `F:\ls-dev\amxxlf2.ps1` (all), `amxxm.ps1` (BB/shero mods). UI types: `tsc.ps1`.
- Rust tests: gn3.cmd (CARGO_TARGET_DIR target-120lf, -j 2; 5 old failures are known: pyrandom x2, wad_list_tricks,
  wads_beside_the_project, export_carries_own_includes). mcp_route_coverage must pass.
  Do not run cargo while the throwaway app (target-120lf exe) runs: LNK1104.
- Helpers: ls-intent/ls-voice release builds via g5.cmd (target-intent-rel / target-voice-rel, /O2 flags for voice).
- Brain: `git bundle create $S/rgn3.bundle <branch> ^2d79465`, a rgnN.cmd (copy of rgn7.cmd with branch+commit),
  builds in F:\ls-dev\rg120n3 (checkout -f), MSBuild CL_MPCount=2. Copy mp.dll/pdb to F:\ls-dev\brain-<name>.dll.
- Package: `git -c core.autocrlf=true archive --format=tar HEAD` -> F:\ls-dev\inst-<x>\full.tar, instN.cmd (copy of inst10.cmd:
  extract, copy ls-voice/ls-intent, robocopy previous inst target, vite build, cargo build -j 2).
- Install: install-<x>.ps1 / rollback-<x>.ps1 / devexe-<x>.cmd made from the previous cut's (python replacements);
  check with F:\ls-dev\pp.ps1 (parser), `install-<x>.ps1 -Check`, then run via `mk.ps1 ls-instf "...install-<x>.ps1 > log"`.
  The installer stops if hl.exe runs, backs up, swaps the app, updates tester+Play (second pass if needed), copies brain,
  maps (only missing files) and voice test (only missing files, listed in added-<x>.txt).
- Every long job runs through `guard.ps1` (below normal; stops if hl.exe starts) via scheduled tasks `ls-gn`, `ls-upd`, `ls-e2e`.
- Commit memory: check `systeminfo | findstr "In Use"` (limit ~72 GB); compile with -j2 above ~55-65 GB.

## Throwaway server and test harness
- Server F:\ls-dev\tsrv\zz-upd (port 27050, 127.0.0.1), test app from target-120lf (`serve_updates_dev`, API 127.0.0.1:8038),
  game copy F:\ls-dev\hlcopy. Driver F:\ls-dev\ord.mjs (the PC copy is the source now), run with
  `mk.ps1 ls-upd "...gord.ps1 -steps \"step1 step2\""`, log F:\ls-dev\ord.log (ends ORDEND; "ORDEND INGAME" = the user opened the game).
  Stop with stopord.ps1. BR.old/BR.new at the top of ord.mjs name the brains compared.
- Steps: prep (update + zz plugins), self (selftest), stress (32 map changes into ze_jurassicpark4; BRAIN default in ord.mjs),
  modes2 (19 mode changes: bots fight, race/deathrun state right), reg/reghot/regcut* (mode regressions), bb (Base Builder 4 maps),
  plansmem (Tactics), session2 (orders from F:\ls-dev\tmp\sess2.tsv), orders (order model on/off), banter / banterfull (small talk),
  mateq (teammate questions), notread (chat sections not read), tl (Translocator), onepass (update order), oldbuild.
- AMXX crashes: ls_crash.log in the server's cstrike; symbolize with sym.ps1 (llvm-symbolizer + the brain's pdb).

## Open items / known
- AMXX map-change crashes: fixed by mapchg-120 (no server_exec). Racing stuck mode: fixed (modes reset at map start).
- Dustwood: bots still 40% of the time with no round end in 5 min (ZE agent). Scoutz bots stuck ~10%. Deathrun still ~45%.
- New plugins + an older brain: ls_cmd falls back to the queue (answers needed at once get none) - ship them together.
- A local tag `pre-snipers` on test-120 (harmless; deletion was blocked by the safety hook).
- AI & voice tab doesn't name Full's local file (only the order model says "local test file"); banter 3c901b3fa adds it.

## Rules followed
Never touch live servers; never print/log passwords, rcon, tokens or keys; don't read ssh config/keys. The app API only on the PC.
**Never use the PC's WSL** (it's for AI training only): no game servers, sims, builds or test runs there - test servers run on the
bench or as native Windows hlds; numbers from WSL runs don't count.
No pushes, no merge to main, no uploads, plain commit messages without Co-Authored-By. Don't edit other agents' worktrees.
Never bare `git stash`. One heavy job at a time, below normal, F: only, keep C: above 8 GB. If hl.exe runs, touch nothing and wait.
Condition Zero: leave alone. No recursive deletes in home folders; back up before overwriting. Poll in the foreground (<178 s),
no detached waiting loops. Report at milestones, briefly, plain text. User-facing text in US English.

## Note for c10 (coordinator, 2026-12-10 ~23:50): ZE harness fix
- F:\ls-dev\ord.mjs patched by the ZE agent (backup ord.mjs.bak-zeg): ZE steps now wait for ZE_ROUNDS (default 3) gm_ze round ends (cap max(step secs, 600 s/round)) and print a `zeSum` line (rounds, escapes + humans out, zombie wins, infections, map deaths). New step `zecheck`. Proven: `ZE rounds 2 escaped 1 ... infected 27 humans died 6`, no errors.
- Old ZE "kills 0, roundend 0" lines were never a fault (ZE logs infections; rounds run up to 9 min). ZE steps now take ~7 min/round (~21 min at default).
- "humans out" prints only with the new gm_ze (ze-grad-120 a3f2c776c).
- Brain ze-grad d782c45d (swim up when out of air) is in the SHARED swim drive: all-mode regression needed when it lands in c10.

## Note from the yardstick agent (2026-12-10 ~23:45): yard-human for c10
- yard-human **f94d29b6** (PC F:\ls-yard\mp-h13.dll): bot_ls_human default 255, now **classic competitive play only**
  (LsHumanMode; off in ZE/ZP, deathrun, HNS, surf/kz, race/Death Race, rides, soccer, Fun, jail, BR/Last Stand/CSDM/Gun
  Game/Jailbreak via bot_deathmatch, free-for-all, Base Builder / knife arena via ls_mode, the gm_weapons one-gun modes,
  paintball via gm_nobomb). Not detectable by the brain: Superhero (shero) and War3 on de_ maps keep the texture (classic
  rounds with powers). Please include mp-h13 as BR.new in the mode regression (reg / regcut / modes2 + the ZE zecheck)
  for c10; the deathrun agent's queue too. Expectation: every non-classic mode = the bot_ls_human 0 path.
- Note (coordinator, 2026-12-11 ~02:40): the graduate agent accidentally deleted the bench's ~/c7night/srv/lstrace.csv (~122 MB brain trace; ~/c9night/srv is a symlink to it) after the c9 night had finished; cn9.py doesn't read it. Also ~/c7night/srv/valve/dlls/hl.dylib + director.dylib became separate copies (same content). Rebuild the trace by rerunning the night if ever needed.
- c10 queue note (coordinator, 2026-12-11 ~03:00): graduate-120 done (handover ~/loner-strike-graduate/HANDOVER-graduate.md, e0463b970): all Beta/Experimental labels gone except ZE (ze-grad-120). Open for c10: 2 weapons Playwright specs failing before and after (find + fix root cause, don't skip); grad-voice-persona 68ae64485 waited for voice-120, which is now in test-120, so review/merge it in c10.
- c10 user request (2026-12-11): remove the "The menu moved" card entirely (user: not needed). Remove its component/usage, locale keys, any MCP/route bits and tests.
- c10 copy fix (user confused 2026-12-11): bots.json botVoices.liveOff "Off. Bots say pack lines and type the rest." reads like live voices don't exist. Make the off state say how to get them, e.g. "Off. Turn on to download the voice model ({{size}}) and hear bots say anything. Until then they say pack lines and type the rest." Check the other live* states read clearly too.
- c10 note (coordinator, 2026-12-11): brain must take allinone-ze (a0eed7ab) TOGETHER with allinone-fix, never allinone-fix alone (Dustwood regression: 1 escape vs 5). ZE Jurassic gap on cut9+tac-doctrine+yard-human vs cut9 being bisected by the ZE agent; don't ship c10 brain until resolved.
- NEW GATE for c10+ (coordinator, 2026-12-11): careerteams-120 adds scripts/career-night-tests/standin.py, a protocol-48 stand-in PERSON client (server sees a real player). Every cut must run a real-person Career night on the local app path (api_play / app_api::launch with the test launcher): scrim + match + co-op (two stand-ins), checking team composition, /ready live-on-3, result back in career, HUD/voice lines. Hidden-server-only tests are no longer enough.
- c10 (coordinator, 2026-12-11): trailfix-120 (755976441, 6b8322b2e, 6b71e9886, 69c8be475). gm_trail parser bug hits ALL branches with gm_trail incl. normal Play: cherry-pick 69c8be475. Brain: the published ls30 has NO trail support and setup reinstalls it over trail-capable cuts; c10 brain release must include career-trail and foundation.rs pin bump (release needs user OK). Conflict expected with careerteams-120 in career/mod.rs play handler (plans_into_game).

## career-regions-120 (Career phase B: regions, regional cups, World Finals qualification; agent 2026-12-16)
- **Branch career-regions-120** (on cut13-120 b8139c2e1; tip in the last commit's message below; worktree ~/loner-strike-career-regions; local, not pushed).
- **Built** (career/regions.rs, new): seven regions (the v5 mockup's leagues and Open clans: Dial Tone, Corner Cafe, Night Bus,
  Stairwell, Seat 14, Rooftop, High Ping). Own clan / roster: the home country places you in its region (its Open, its
  rival, league names per division, made clans and tryout candidates from its countries; 12 more home countries, New
  career groups them by region with a "You start in the ... League" line). Pre-made world, takeover and every save from
  before regions: North America (extra `region`, `regionFrom: migrated`). Regional cups every season (drawn after the
  cut, week 4 normal / 2 short; semis, then final and third place): yours = top division's table top four (you in
  it), or its best three on paper + the division below's leader (the wild card), or its best four (you watch); the other
  six = each region's four best (made once a career, wf1-wf6 kept and adopted into their regions; level 72-84 + region
  bias + curve::worlds_shift, so Rival skill carries through; Gentle's soft top applies to their bots). World Finals
  field: top-division champion + home cup winner (same clan: the runner-up), or below the top the cup's two finalists,
  plus each other region's cup winner. Every cup/LAN game between other clans goes by the Match simulation level through
  the league's queue (codes CUP_BASE 1<<20 / LAN_BASE 1<<21, regions::fixture/edit; runner, fixture_files, real_done,
  settle_quick, orphans all take them). Not going: the LAN is played without you (a group day a league week; prize 0),
  champion into `worldHistory`. Stay home sends the next of your region. "Don't wait": POST /api/career/:id/regions
  {do: settle}; GET /api/career/:id/regions the world (MCP routes + description + CHANGES policy). worlds::holds_season
  replaces the old checks (next season, finale, Hardcore death). Seasons from before regions keep the old rule (Invite
  final's two + wf1-6).
- **UI**: league/Regions.tsx + regions.css (map caption with each region's best clans and cup state, Regional cups
  section with your bracket and six cards, who flies and how, Don't wait with spinner, World Finals without you,
  world history), LeagueTab, NewCareer, types; en strings (worldView.*, news.cup*/worldsField/worldChampion, 12 countries).
- **Security (review finding folded in)**: save::import refuses an imported career whose league/cup/LAN maps or custom
  league map pool aren't plain map names (regions::check_untrusted); custom::maps drops any pool name that fails
  clean_map + safe_map.
- **Shared files touched**: career/mod.rs (new_own_career_with placement, finish_night_core cup branch, tick_season and
  keep_fixture_rounds generic, api_worlds stay, api_next_season/turn_season holds, view `world`, api_world `regions`,
  routes), season.rs (advance -> advance_league + regions::tick, start rival/name, real_done/settle_quick/orphans/
  fixture_files, scrim partners not abroad), ladder.rs, save.rs (load migrate, import check), worlds.rs, cups.rs
  (round_at pub(super), pool not abroad, third-place title), transfers.rs (poacher not abroad), tryouts.rs (REGIONS +12,
  candidates' countries), past.rs, era.rs (finale_due uses holds_season), custom.rs (maps filter, pool_map_ok, doc),
  custom_tests.rs (stay home when the top tier qualifies), mcp/routes.rs, docs/notes/Career.md; UI LeagueTab.tsx,
  NewCareer.tsx, parts.tsx (REGIONS), types.ts, locales/en/career.json.
- **Tests** (PC slot, -j 2): career::regions 12/12 (multi-season cups/qualifying/finals Open->Invite with the wild card,
  draw timing, stay home, Full-sim queue + Don't wait + 4-failure settle, rival skill shifts, custom leagues 1 and 4
  tiers, c13 saves (app/src-tauri/tests/career-c13, written by the c13 code) migrate and play two seasons, .lscareer +
  Hardcore transfer round trip with the world mid-season, co-op friend view of a cup night, every message key worded,
  custom pool path refused/dropped); full cargo 2232 passed / only the 5 known Windows failures; mcp_route_coverage pass;
  tsc 0. Playwright career-regions.spec.ts (tests/regions.config.ts; fixtures by `cargo test regions_ui_fixtures --
  --ignored`): 15/15 headless Chromium (large, small) + WebKit, on the Mac (the PC has no Playwright browsers; Edge not
  run, GPU reserved). No plugins changed.
- **Takeover in any region** (follow-up, 0da42f82c+): New career's Take over a clan has the mockup's region picker (seven
  buttons, the region's note, its Open's seven by strength with what each expects); GET /api/career/world?region=,
  /new {kind: takeover, clan, takeover_region}; regions::region_world (that region's Open, Basement Heroes stand in until
  you pick and then go home), regions::newcomer (the eighth place, as Basement Heroes in North America), clans_for keeps
  it season to season, make_clan never remakes the clan you took over; past.rs counts it. Test
  takeover::taking_over_a_clan_in_another_region (two seasons on), Playwright "take over a clan in another region".
- **Re-run after it**: cargo career:: 295/295 (incl. 13 regions + the takeover test), full 2233 passed / 5 known Windows
  failures, mcp_route_coverage pass, tsc 0 (Mac). Playwright headless on the Mac: the whole fake suite (bots.config.ts,
  Chromium large+small) 854 passed / 16 failed before fixes: career.spec "your own clan" (label now Home country: spec
  fixed) and the 2 new takeover runs (fixture not fetched yet: fixed); deck.spec 6 x 2 fail the same on the base commit
  b8139c2e1 (checked in a scratch worktree: pre-existing, '.shell' not shown), not this branch. After fixes:
  career.spec + career-regions.spec 128/128 Chromium, career-regions 6/6 WebKit.
- **Open / for integration**: Edge run of the spec (not run: GPU reserved). A season's turn settles unplayed world games
  from the quick model.

## radio2k-120 (radio: 2000s rap/R&B and throwback R&B stations; agent 2026-12-17)
- **Branch** radio2k-120 off feat14-120 (71ea3dffb), worktree ~/loner-strike-radio2k. Code commit 138da3faf.
- **Stations** (both Generations, the Paris FM hip-hop station; Infomaniak Icecast, HTTPS, audio/mpeg, 128 kbps MP3
  48 kHz; no login; legal notice has no ban on other players; no donate link): Generations 2000s
  `https://generations-2000.ice.infomaniak.ch/generations-2000.mp3` (2000s US rap and R&B; ~11% Southern, ~14% French
  rap in 198 logged tracks) and Generations R&B Classic `https://generations-rnb-gold.ice.infomaniak.ch/generations-rnb-gold.mp3`
  (90s and 2000s R&B, a few 2010s). No now-playing: their on-air API has no CORS, so they show the description (like
  TechnoBase). No dedicated Southern/crunk stream passed the checks (see the agent's report).
- **Where**: app Radio.tsx + site/index.html (after Radio Bob, before the chill group), radio.desc keys moved up two in
  all 45 locales (en has the two new ones), services/serverlist/radio_stations.json (tag, no kind), privacy.html,
  llms-full.txt (twenty-three stations), CREDITS.md, CHANGELOG (The app). Saved station is now kept by name
  (ls-radio-name); an old numeric ls-radio-station >= 11 maps +2, then is dropped.
- **Tests (Mac only, no builds)**: tsc 0; test_radio.py 8/8; us-english-check 0. Playwright headless: radio-stations.spec.ts
  (fake app, Chromium large + WebKit, added to the webkit list) 2/2 each; site-radio.spec.ts (site.config.ts) 2/2
  Chromium + WebKit; both also with LS_RADIO_LIVE=1 (real streams reach Playing in both engines). No cargo/plugins touched.
## zpclimb (2026-12-17): Zombie Plague bots and climbing (a 1.1.0 player's report)
"Bots are completely broken if you climb into any holes or on top of anything ... the other survivors are just running
around on the floor." 2.0 (cut13-120 e0689ad1d, brain 461e2e94 = r2b8b) still did it. Details, root causes, per-map
before/after: docs/notes/Tactics.md "Zombie Plague climbs".
- **Brain ls-120zpclimb** (~/regamedll-zpclimb, off 461e2e94): tip **00961503**, 13 commits. PC build F:\ls-dev\brain-zpclimb-00961503.dll
  sha256 **33686254cf1334a70028f528ed5e9470afe0292b321e919f9f6153ac0472af6c** (+ .pdb; MSBuild Release Win32, slot, CL_MPCount 2,
  0 errors). **No Linux build** (testbench_ubuntu is the tactics agent's: build it there or in the cut). Files: cs_bot_ls_zombie.cpp
  (most), cs_bot_ls_ze.cpp (LsBodyFloodMove's crouch-jump height a variable, default 56 as before; no repeated same-height
  tries; LsZeFloodLink(cells, allLinks) - ZE's floodlink unchanged), cs_bot_ls_modes.cpp (LsModePickSpot height via
  m_lsModeStationZ, default 250 = as before), cs_bot_ls_stuck.cpp (LsStuckWaiting: a ZP climber), cs_bot.h, game_shared/bot/bot.cpp
  (LsZpClimbDrive after LsZeBoostDrive). Zombie Escape: climbing off, give-up timing and fallback holdouts as before.
- **App zpclimb-120** (~/loner-strike-zpclimb, off e0689ad1d): 5aabace60, c56deab25, ec4e3e07f, + table/runner commit -
  scripts/zp-climb/ (test kit), CHANGELOG line (Bots), Tactics.md notes. No app code, plugin or locale changes (no cargo/tsc/
  amxxpc needed; us-english-check clean).
- **Root causes**: the chase pathed to the floor under a human the nav doesn't reach and pushed into the wall; 2.0's "can't
  get to" then made zombies wait 260 off to the side (also on human bots on a 41-unit block); ZE's climb help is a no-op in ZP;
  shipped zm_ navs lack most climbed spots (`ls_mode zp climbs`: 169-1338 body spots off the nav a map) and 37-427 one-jump
  links. Humans: holdout regions grew over jumped edges, station spots up to 250 up/down, unreachable holdouts picked.
- **Fix**: a shared A* over player-body moves (walk/step/crouch-jump to 61/crouch/func_ladder) from nav floor the zombie walks
  to, to beside the human; per-bot drive; people-like: a moment looking for a way, a pack on 2 ways, no jump over a person's.
  Search bounded (48 body moves/frame, 6000 searched, 48000 held; one restart/s/human; `ls_mode zp status` prints sizes - final
  runs held at most ~4.4k; the coordinator's flagged lost reset is fixed in bb462ac0). Humans: raised holdouts (plain jumps/
  ladders), held on their level, short climb onto them, holdouts only where spawns reach, leave a camp about to be overrun.
- **Numbers** (PC native hlds, stand-in person at 6 climb spots/map, all bots turned, 20 min/map/arm): zombies up to the
  climbed person before -> after: ice 12% -> 100%, deko2 6% -> 59% (82% with new nav), labtest 30% -> 43%, silent_hill 38% ->
  78%, tehina 52% -> 98%, dust2 71% -> 100%; median time 23-56 s -> 6-17 s. Human bots: holding/high ground/roof within noise;
  ZP 5 smoke on ice clean (climbs, holdouts, no errors). Gaps: labtest walkways (teleporter only), deko2 crouch hole.
- **Nav pack candidate (NOT uploaded - the user's call)**: ~/loner-strike-bench/zpclimb-navs (zm_ice_attack3/deko2/zod_labtest/
  silent_hill .nav from `ls_mode zp floodlink` +31/111/94/414 links, the shipped .lsv unchanged and accepted; SHA256SUMS).
  zm_tehina was tested on a nav learned on the PC (not in the pack).
- Cleanup: S:\ls-agents\zpclimb deleted; nothing left running; slots free. NEEDS-A-PERSON.md: "Zombie Plague climbs" (3 items).

## zpclimb round 2 (2026-12-17): final brain, 2.0 zm_ navs live, numbers
Supersedes the zpclimb entry above where they differ. Notes: docs/notes/Tactics.md "Zombie Plague climbs".
- **Brain ls-120zpclimb tip 6c8e856f** (21 commits off 461e2e94). Release builds in ~/loner-strike-bench/zpclimb/ with SHA256SUMS:
  cs-zpclimb-6c8e856f.so **f334079560d48db854202358a434870e69372c12d501921fde651d19c3080a32** (5.30.0.2497-dev, debian:11-slim as B8,
  testbench_ubuntu window 17:30-17:35), mp-zpclimb-6c8e856f.dll **31c98ff157ef432b05b55c80ec72becabd9258f2ebd79496c47a0eb06fd6df20**
  (+ .pdb; also F:\ls-dev\brain-zpclimb-6c8e856f.*). Since 00961503: climbs through teleports, `bot_ls_zp_climb` (1 ZP default,
  2 ZE too, 0 off), close climbs (40+ up within 500) by the body's own moves even where the nav has a way, ways start from
  the zombie's own level, raised holdouts up crouch-jumps too, `ls_mode zp navadd` (nav areas where a body gets and the nav
  has none). ZE unchanged (climbing off there; ZE check: nothing to port - 4 rotation maps 75-85% human wins, 0 clock wins,
  zombies stalled <2.2% of their time).
- **App zpclimb-120** adds 027e01f6e, ddd1d254a, fea53ef1a, b8a9b6b90: CHANGELOG line (teleporters, the navs), runner sync, nav tools
  scripts/zp-climb/{upclass,unlink,uplinks,elev,nav}.py, wins.py counts rounds held to the clock, notes. No app code/plugin/locale.
- **Nav pack (uploaded, approved)**: zm_ice_attack3, zm_deko2, zm_zod_labtest, zm_silent_hill replaced (replaces = old nav hashes)
  and zm_tehina added (bsp 8014860); list.json changed only in those 5 entries; every file verified over HTTPS by size + sha256.
  Navs learned afresh (course learner) + floodlink + navadd + bot_nav_analyze, .lsv rebuilt, then the learner's impossible up-links
  (140/1560/413/505/398) taken out with upclass/unlink (another agent now owns that learner bug and the ZE/jail/deathrun navs).
  Before copies: ~/loner-strike-bench/zpclimb-navs/before/; uploaded set + SHA256SUMS: ~/loner-strike-bench/zpclimb-navs/final2/.
  nav sha256: ice a44c34d5…47e9, deko2 c62ae60b…6983, labtest f229d70c…1026, silent efa67f76…1cf0, tehina dc1bbddc…64ea.
- **Numbers** (zombies up to a climbed stand-in person, before 461e2e94 + 1.x navs -> final): ice 12% -> 98% (10 s), deko2 6% -> 77%
  (23 s), labtest 30% -> 43% (5 s), silent_hill 38% -> 82% (19 s), tehina 52% -> 96% (15 s), dust2 71% -> 100% (14 s). Search held
  at most 4,432 spots (caps 6000/48000). Human bots: rounds held ice 9/16, deko2 7/13, labtest 6/12, silent 5/10, tehina 9/10, dust2 2/11.
- Gaps: labtest 400 -50 96 / 750 -300 404 and deko2 roof -1200 -612 289 - no body way up found (boost spots?). NEEDS-A-PERSON updated.
- Cleanup: S:\ls-agents\zpclimb deleted, bench ~/zpclimb removed, nothing of mine running, no slot held.
- **1.1.0 (ls30) on the new zm_ navs** (coordinator's check, 2026-12-17; the user's call: keep them live, no restore, no versioned
  pack): pinned regamedll-bin-5.30.0.814-ls30 (reports 5.30.0.1523-dev), PC native hlds, old vs new nav. No crashes, no nav or
  knowledge load errors; ls30 takes the new .lsv (deko2 1027 areas, 13 MB). Zombie bots up to a climbing stand-in person, old ->
  new: ice 38% -> 81%, deko2 27% -> 42%, silent_hill 75% -> 60% (knifed at all 81% -> 80%). 12 bots alone: moving bots standing
  still ice 3.6% -> 2.9%, deko2 2.5% -> 4.5%, silent_hill 3.7% -> 14.7% (ls30 zombies under human bots now camping its raised
  spots - ls30 can't climb); rounds human bots held deko2 6/13 -> 15/16, silent_hill 4/11 -> 6/9. 1.1.0's downloader: 64 MB cap,
  60 s per file (deko2's 13 MB needs ~2 Mbit/s).

- **r4b8-120 (round 4, B8 Career: Home and the guide; agent r4b8, 2026-12-18)** off feat14-120 6f410704f, worktree ~/loner-strike-r4b8.
  UI only (no Rust, no cargo). Coordinated with careerflow-120 (C-001/C-013/C-014 in home.tsx), no overlapping hunks.
  - **U-018 (Decision, owner's call: drop the rail):** Career.tsx keeps the night the match night page was opened for
    (`nightPick`, taken from weekKit `picked("night")` in `go`, since a pick goes stale after 5 s). Another clan's match
    ("match:...", Watch live) is `watching`: no Get ready rail, no Get ready start, trail "Clan › League › Watching"
    (new key career `menu.watching`), the sidebar lights League. MatchNightPage is keyed by the pick, so a new Watch live or
    Get ready from that page remounts it on the right night.
  - **U-022 (rest of it; the guide's Tryouts step and Week's "Sign N first" are careerflow's C-013):** home.tsx `mate()` falls
    back to a #findclan candidate, then the clan tag, so the guide never shows an empty "<>". Week.tsx Tonight and
    MatchNight.tsx: while tryouts aren't ready and the night isn't a tryout, Play it / Watch / Let bots play are disabled with
    the reason (career `night.needFour_one/_other`) and an Open Tryouts link/button (`night.openTryouts`), as the server's
    ready_to_start refuses them. No NeedsYou row: careerflow's Next up branch already says it on Home (would repeat).
  - **U-064:** week.css: the two fives share the stage width (grid tracks up to 112 px, clamp gap, 12 px inline padding),
    portraits fill their track at aspect-ratio 1; the fixed 80 px (1180 query) and 32 px (phone) overrides are gone.
  - **U-020 / U-060:** same root cause as careerflow's C-001 / C-014; left to careerflow-120 (it also took the GuideBar lock
    `!x.done && i > g.at` leftover).
  - Tests (PC, S:\ls-agents\r4b8, Edge for Chromium + WebKit from F:\ls-dev\pw-wk, headless, Vite only): tsc 0;
    new tests/career-home-r4.spec.ts 18/18 (large, small, webkit: own clan nobody signed; all ten portraits inside the stage
    at 1440/1180/1024/820; watching under League with no rail, still so after the pick went stale). Screenshots looked at.
    Regression (Edge large+small): career, career-ux, career-week, career-live, career-rooms, career-coach, career-team 228/228.
    On the merge with feat14 6716309bc (careerflow in; clean merge): tsc 0, career-home-r4 18/18 incl. WebKit.
  - **Merge note:** careerflow2-120 (WIP, another agent) also drops the rail for "match:" in Career.tsx (ref + watchesOther)
    and conflicts textually with this branch there. Keep this branch's version (state set in `go`, trail, menu, key) and
    careerflow2's careers-side query invalidation; drop its `watching` ref / `watchesOther`.
  - PC scratch S:\ls-agents\r4b8 deleted; nothing of mine running; no slot held (no cargo).

## careerflow2-120 (12-18 Career walkthrough, second half: C-007, C-012, C-015..C-029 + two 12-11 open items; agent 2026-12-18)
- **Branch** careerflow2-120 off feat14-120 (6f410704f), merged with feat14-120 at 4812bfb3d (Career.tsx: B8's watch-page rail
  hiding kept, mine dropped; the careers-list refresh kept). Worktree ~/loner-strike-careerflow2. PC scratch S:\ls-agents\cflow2.
- **Fixed** (root causes):
  - C-007 coach.rs `half_notes`/`pick` (outside `candidates()`): at half-time the "try" is one for the coming half (trades,
    money, practice); a site/plan note about the side just left becomes kind "later", labelled "When you're CT again".
  - C-015 feel.rs: a goal keeps the night that set it (`after`); the result says "Set after Scrim vs Sauna Rush. ..." ; the
    keepSide reasons say "last time". C-025 goal words count one ("1 trade", "hold A 1 time"), co-op contracts too.
  - C-012 mod.rs `week_after`: a semifinal you lose (or a final) no longer moves the week on; the side menu's careers list
    is refetched when the week or the waiting count changes (Career.tsx), so "Week N" matches the card.
  - C-018 League road: the positional week shows from week 1 ("Week 8: by the table"), "Week 1 of 8" from length.weeks.
  - C-027 League road: playoffs and World Finals played without you show the winner's crest ("Final: LBH") or a dash.
  - C-016 NewCareer world/past lines and League history heading use the region's league (past.rs `league`).
  - C-019 deck.json `late` needs benchCount>=1; a "sits out" answer with an empty bench says "Nobody's on the bench, so X
    still plays" (deck::view chip sitOutNoBench).
  - C-020 deck::season_over_words (end of finish_night, after trim_asks): when no league night of yours is left, tonight's
    questions get args.off and the UI's gk picks `_off` texts ("next season" for "sunday"; 15 labels/replies).
  - C-021 Settings: Rival skill shows the league's other clans in the takeover list's strength ("strength 58 to 77"), the
    per-setting numbers dropped; storage chip "Up to 500 MB" from the real cap.
  - C-022 ladder::clans_for: made clans spread over the region's countries (80% of a clan's players from its country);
    handles from regions::handle (region's, ladder's, then made "v3lvet"-style), a number only when all are taken.
  - C-023 takeover preview and the career share a seed: NewCareer sends `seed` to /api/career/world and /new; new career
    applies the code before region_world (a world code typed now also shapes a takeover's region clans).
  - C-024 deck::answered writes a ledger line for any fund answer (more.money.locker with the answer's words), tryout signing
    fee too (more.money.signFee); the Fund shows every ledger entry of the last week and names players/gear by name.
  - C-025: "Do not type that" reworded; live page counts rounds from warmup/knife (no "1 round before you opened");
    "hot form" context; IRC "Now talking in #frag-kitchen" + topic change when the roster is full; Get ready's Server box
    labels the #clan lines; duo partners need 3 nights together in a built clan; glossary term inside an option is plain.
  - C-026 ladderChallenge: a one-map match "right now", no heat (the heat went to the wrong clan).
  - C-028 calendar::fresh re-keys people's memories of the old calendar's nights ("w1" -> "w1_c1"); What it changed lists
    tonight's players and opponents only. 12-11 item: the five's same memory is one line ("Leek 4-18, Nap 15-16 ... remember
    it: lost to Night Shift 4-16").
  - C-029 Why you lost: rows show "Note 1: This cost you", notes numbered once; Replay opened from Career says "Your night
    against X on map (a-b)" and labels the one person "You (name)" (stores/tools careerReplay).
  - 12-11 item: the week strip collapses runs of free days into one card ("Mon - Tue, 2 free days").
- **Tests**: Rust new: coach half_time_try_is_for_the_coming_half, tests::the_week_never_moves_past_your_last_night,
  deck sitting_out_needs_a_bench / questions_after_your_season_ends_say_next_season / fund_answers_are_in_the_ledger,
  calendar memories_keep_their_own_seasons_night, regions made_clans_spread_over_the_region_with_fresh_handles, takeover
  the_preview_shows_the_stars_you_get, feel goal_words_count_one_and_more (+ contracts test). Playwright career-flow2.spec.ts
  (new, 9 tests) + career-week.spec.ts updated (4 cards).
- **Left / decisions** (not built): C-024 "the fund never moves by itself" (chip-in = server + Vent with five) is a balance
  call; C-025 scrimWorst after a winning scrim (story.rs after_night scrim block is careerflow-120's: ask it only when the
  worst had more deaths than kills); C-021's "Hard bots are about 50" scale line kept as written.
- **Gates on 2ad0df911** (PC, slot1, -j 2): cargo career:: 337/337; full 2350 passed / only the 5 known Windows failures;
  mcp_route_coverage pass (no new routes; /api/career/world takes `seed`); tsc 0. Playwright fake suite: Chromium large+small
  258/258 (career-flow2, -week, -coach, -regions, -league, -locker-deck, -ux, -more-league, career.spec); WebKit 36/36
  (career-flow2, -week, -coach, -regions, -locker-deck). Screenshots checked (week strip, result, half-time, season-end road).
  No plugins changed. S:\ls-agents\cflow2 removed after the run.
## zpjoin-120 (zombie modes: no zombie in a round people joined after it began; agent zpjoin, 2026-12-18)
- Off feat14-120 22f20827a, worktree ~/loner-strike-zpjoin. Fix commit 6d9eb6454 (gm_zpbots.sma, docs/GAMEMODES-PLAN.md §4.6,
  new scripts/zp-firstround/check.py). Plugins only; no brain, app or locale change.
- **Cause (ZE, and any ZP 5.0 round on one side):** zp50_gamemodes picks the round's game mode once, 0.1 s after the round
  starts, from whoever is alive; nobody alive -> no mode, and start_game_mode_task never looks again. The app's real path
  (map loads, round starts on an empty server, person + bots join after) hit exactly that. zp5 and ZP 4.3 were rescued by
  the game's own Game_Commencing restart (bots join both sides); ZE's bots all join CT, so it never came: a whole 9-min round
  without an infection (smoke M-002). ZP 4.3 itself re-asks every 2 s and started fine in my repro (first zombie 12 s after
  joining); the smoke's ZP 4.3 run 1 did infect (Sly, 5385 HP, at 01:34:32) but that zombie bot never landed a hit in
  4 minutes on zm_tehina - a brain/climb matter, not the round start (told to the main session for ls-120r4zp).
- **Fix (gm_zpbots, loaded in zombie, zp5 and ze; works with or without the brain):** `gm_zpstart` 1. Once the mode's own
  countdown is over (+3 s), a round with no game mode yet (4.3 zp_has_round_started 0; 5.0 zp_gamemodes_get_current none)
  and 2+ players on T/CT for 3 s in a row is restarted once (sv_restartround 1, logged "[zpstart] ..."). Never a round that
  had its mode; never twice in a row (logged instead); counter resets when a round gets its mode. `gm_zpstart_debug 1` logs
  each stalled second. Base Builder: same round-start-only pattern (roundGood at Round_Start) but its bots join both sides,
  so Game_Commencing restarts it (smoke: 8 releases, kills); gm_zpbots isn't loaded there, left as is.
- **Tests (PC, S:\ls-agents\zpjoin: robocopy of the installed tester server, hidden hlds -nomaster +sv_lan 1 127.0.0.1:27531,
  below normal, standin.py as the person, gm_mode as the app, person joins 18 s after the round is live, then bot_quota 10):**
  amxxpc 1.10 gm_zpbots clean. Before (installed plugin): ZE ze_dustwood_lb 0 infections in 135 s after joining (smoke: 0 in
  9 min, twice). After: ZE person+bots: restart at 30 s, first zombies 20 s after joining (ze: infection started, 2 first
  zombies), more infections follow; ZE bots only: restart at 31 s, first zombie 25 s after the first bot; ZP 4.3 zm_tehina:
  no restart needed (Game_Commencing), first zombie 12 s after joining, next round (players present at start) 9 s;
  zp5 zm_ice_attack3: no restart, first zombie 10 s after joining, 12 zombies within 35 s. No [zpstart] line in zombie/zp5
  (never touched a round that had its mode). AMXX error logs: none new in any run. No cargo/tsc (no app change).
  Results: ~/loner-strike-bench/zpjoin. PC scratch deleted; all my PIDs gone. No brain change, so no coordination needed.
- **1.1.0:** has no ZE mode and no gm_zpbots; its zombie (4.3) and zp5 are healed by Game_Commencing when bots join both
  sides, and zp50_gamemodes/zombie_plague40 round-start code is the same. So 1.1.0 likely does not have this stall in normal
  play; the Discord "broken" report needs its own look.
## Racing M-004 round 2 (race agent, 2026-12-18 11:00-13:50): the whole kart course, past the jump, to the real finish
Brain **ls-120race 5f3a088a** (ls-120r5 913a09d0 merged in at e1fa8794: r4 + surf) + race-120 c3ba37d73 (nav tools) + bf7de205a (gate).
**What was wrong.** Round 1's race ended at the line before he/ka_kart-race's kart jump because the pack's navs stop at the ramp's
lip. The pool below is ~24 units deep: landing in it is the course. After it come the corridor, the room, the track over the lava
and the map's real finish pad (end_scene's trigger_multiple; the map kills everyone 7 s after the winner: one finisher a round).
**Nav (UPLOADED 2026-12-18 after the owner's OK: 4 kart files + list.json, 0 deletes; live list.json c7cd103a8341, surf entries + .lss intact; all checked back over HTTPS by sha256).** race-120 scripts/nav/kart_race_lower.sh: flood.py from the ramp's end (LIMIT box),
floodcut.py leaves out the pits and the lava, navmerge adds 1076 areas to the live navs (old areas unchanged) and links the lip's
drop into the pool; .lsv rebuilt by the brain. Karts to the real pad: 32924 units over 38 checkpoints (was 22910). Staged in
~/loner-strike-sim/navpack-kart-20261218 (README, sha256s) + navpack/fixes/. Upload folder ~/loner-strike-sim/navpack-kart-upload-20261218,
built on the CURRENT live pack (list.json a53d39eff72a, 144 maps, surf's entries + .lss): surf-120's r2-navs.sh --dry-run shows
he/ka .nav + .lsv + list.json up, 286 unchanged, 0 deletes. **Upload only with surf-120's r2-navs.sh** (older copies delete surf's
.lss). A first staging from the 142-map mirror would have deleted surf's 6 files; kept unused as ...-STALE-pre-surf (safe to delete).
**Brain (each change has a bot_ls_race_off bit; 0 = all on):** 4ba11b05 kart jumps: lined up and on the gas off a lip, straight in
the air (64); the finish can be the very end's small trigger, won by getting in it. bca28835 jumps counted (ls_ride stats).
d342751d an open edge ahead eased away from (128); a racer in a pit with no way out restarts after a few seconds (kill; 256).
5d471862 a kart's half-width off walls and drops (512); no checkpoint where a jump lands. 42e3084e df586a91 e450c654 ecfbae8d
dd511709: what is a jump, an edge (a 48+ step: the ring lane's lip) and the air. a32bdadc a jump's landing with someone stopped
in it waited for at the top; no backing up just after landing (1024). 06d80a2a + 5f3a088a a kart hung on a seam or lip (three
tries, gas and back, never 16 units from where it stuck, no kart against it) is left at once for another (4096); a kart nobody
could get into, or hung, is passed over by everyone for a minute (2048).
**Build:** testbench_ubuntu ~/race/bld.sh n17 (ls-rgd11:outpost, glibc_test rc 0), 5.30.0.2550-dev: cs-race.so
a204330ff94658fb3ae624ca68b0f962eb2f3c282bfb24be221faea376fde9ef in ~/loner-strike-bench/racebrain with gm_race.amxx (unchanged
from round 1), SHA256SUMS and the analysis scripts. **No Windows dll:** build ls-120race 5f3a088a on the PC the usual way.
**Measured (testbench_ubuntu, -nomaster +sv_lan 1 127.0.0.1, 10 bots, 360 s runs; ~/race/racepool.py, jumpok.py, ringjam.py,
jamspots.py, holds.py, race-gate.py; results ~/race/res/H_* final, F_* = a32bdadc on r4, j6_* = dd511709):**
| | before (r4 brain, live nav, early finish) | after: 5f3a088a on r5, new nav, real finish (4 runs a map) |
|---|---|---|
| he: course reached, median / mean | 6% / 34% | 86% / 80% |
| he: checkpoints per bot-round, median | 1 of 18 | 32 of 38 |
| he: rounds with a finish | 6/6 at the early line | 8/8 at the real pad |
| he: stuck bot-seconds (zz_reg) | 30.3% | 1.9% |
| he: winner | 125 s (22.9k-unit course) | 160 s (32.9k) |
| ka: course reached, median / mean | 4% / - | 86% / 78% |
| ka: stuck bot-seconds | 33% | 4.4% |
| ka: rounds with a finish / winner | - / 162 s | 6/6 / 164 s |
| jumps landed at the wheel (he / ka) | no jump | 61/61 / 63/65 |
| out of the pool by its east exit in 30 s | - | 93% (53/57) / 88% (51/58) |
race-gate.py: all 8 runs PASS. No crash, no fatal in any log.
**The ring's straight** (the narrow raised lane at y -762 beside the valley; ringjam.py: a racer there that moved < 100 units a
poll for 15 s+; not "no checkpoint", which a racer re-driving it after a pit restart also shows): jams a run n12 2.5, n13 0.8,
n14 (48-step edge) 0 (4 runs), n15 0.4 (8), **final 0.25 (8)**. The spread-out jam along the lane is gone; what was left is one
spot, the lane's west start (-1440 -790, where the lip begins and the way from cp3 crosses it): a kart hung on the seam. Those are
now left in ~8 s for another kart instead of 20-27 s.
**Other repeat spot (same fix):** the trapdoor (trap_dr1, a func_door over a water pit) in the connector at cp 18 (-512 -3328) has no
nav on it; the way runs down 50-unit strips beside it and karts hung on its edges: n15 8 jams / 114 s held in 8 runs, final 2 / 56 s.
**Mixed / watch:** ka's stuck share 4.4% vs n15's 2.9% and 6 rounds in 4 runs vs 8, mostly one racer in H_ka_1 failing to get into
karts 13 times (start room, "17 too high": standing on a kart's hull, not in its seat). That boarding failure is the next root cause
(cs_bot_ls_ride.cpp P_GETIN: a bot over the controls but on the hull never steps down into the seat); not fixed this round.
A first try of the shunning (06d80a2a, one kart per bot) made it worse (n16: 34 failed get-ins in one run, two tilted karts tried
in turn); 5f3a088a makes it everyone's and the hung test strict.
**Gate:** race-gate.py --min-finishers default 0.1 (bf7de205a): these maps allow one finisher a round, so 0.2 failed every
real-finish run. 0.1 is exactly one finisher in 10 bots: a 10-bot run with a round nobody finished fails it.
**Left:** the nav upload (user's OK; surf-120's r2-navs.sh); the Windows dll; the hull boarding failure above; a person to watch a
he_kart-race race to the end (jump, pool, lava track, pad).
## Racing M-004 round 2b (race agent, 2026-12-18 13:55-14:25): racers on a kart's body couldn't get into its seat
Brain **ls-120race e2fb231a** (on 5f3a088a). **Cause:** getting in, a racer that was on the kart and over its controls' box but
too high for them (standing on the body beside the seat well, 11-28 units off the controls' middle) stopped walking and crouched
there (the old "too tall: crouched" step set move off). Crouched on the body its origin is still ~17 over the controls' top, so it
timed out after 15 s, every time, on every kart it tried (H_ka_1: one racer 13 times). Not the approach angle, the use key or how
the seat is found (ControlsSpot/OnControls read the right box; the seat floor is -499 on a parked kart). **Fix (bit 8192):** over
the controls but too high, it keeps walking, crouched, to the seat's middle (that drops it into the well); after 1.5 s still too
high, it slides down into the seat crouched if a crouched body fits there and sits on the controls. A failed get-in's trace now
gives where it stood in the vehicle's frame. **Build** n18 (glibc_test rc 0): cs-race.so 0ba89e671ba37d5e126be8f2ec9b1942e54720770813d74713a46687d0f73a78
in ~/loner-strike-bench/racebrain (+ SHA256SUMS). **Measured** (4 runs a map, ~/race/res/I_* vs H_* = 5f3a088a): ka stuck 4.4% -> 1.2%,
ka rounds 6 -> 8 (all finished), failed get-ins ka 23 -> 4 and he 5 -> 4, none of them the hull case any more (the rest: karts down
in pits, and two on the seat at the controls' edge); he stuck 1.9% -> 2.2%, median course 86%/84%; jams on the course 20 -> 8; the
ring's straight 0.25 -> 0.4 jams a run (3 in 8, noise level); jumps 59/59 + 60/60 at the wheel; all 8 runs pass race-gate; no crash.
Slide-ins used 4 times: the walk to the seat's middle does most of it. Windows dll: build e2fb231a on the PC.
## Racing M-004 round 2c (race agent, 2026-12-18 17:00-18:30): 16 bots (the PC gate's ord13 regrace)
Brain **ls-120race cea410ea** (on e2fb231a) + race-120 9a0d96a90 (gate). **PC gate (r6 494bc249 = e2fb231a, 16 bots, 300 s, one round):** he
3.8% stuck, ka 9.3%; both FAILed the gate only on "6% of bot-rounds finished": one finisher a round is all these maps allow, and
1/16 is under 10%. **Not a PC/Windows thing:** the PC's world model matches the bench (22 movers, 61 switches, 37 checkpoints to the
real pad) and its stuck spots are the bench's (start room, trapdoor, the ring lane's west start); bench 16-bot runs on the same tree
(J_*, n18) gave he 4.6% / ka 4.9% (ka runs 2.6-7.5%: one 300 s PC run is one sample). **Cause: crowding at the karts.** 16 karts
leave one start room; (1) a kart behind another followed it at its pace even when that pace was backwards, so karts behind one
backing out of the pile backed with it into the start room's back wall and were given up there ("wedged": 59 in 8 runs); (2) a kart
held behind a stopped kart backed off at once (losing its place) and every such try counted toward giving the kart up like a wall;
(3) racers walking to a parked kart in the start rows (8 units apart) walked into the next kart's side for 15 s. **Fix (bits):**
2baf0baf queued behind a stopped kart with no room round it waits 4 s first; going nowhere against another driven kart counts apart
(about a minute of it gives the kart up, not 8 tries) (16384); cea410ea never backwards after a backing kart (16384); ea3ca3d9 a kart
approached from beside goes round to its open front or back first, and right by it with no room to stand ducks into the seat (32768).
**Measured (bench, 16 bots, 360 s, 4 runs a map, M_* = cea410ea vs J_* = e2fb231a):** stuck he 4.6% -> 3.3%, ka 4.9% -> 4.1%; karts
given up as wedged 59 -> 27; failed get-ins he 29 -> 15, ka 31 -> 28 (ka's left are mostly racers back from a pit walking to a kart
far off); jams on the course 50 -> 40, start room 12 -> 3; jumps 148/148 at the wheel; 7 of 8 M runs PASS
(M_ka_3 median 49%, want 50%); no crash. Left at 16 bots: the trapdoor connector (6 jams) and the ring lane's middle (5).
Note: a run during a brain build on the bench is worthless (K_*_1: 422 frames over 100 ms); builds now run before a batch, not with it.
Build n21: cs-race.so d78cdf1be580f061b535b959849e212ecb3da0b32844cbfdf53b179858185cd9 in ~/loner-strike-bench/racebrain. Windows dll: build cea410ea.
## Racing M-004 round 2d (race agent, 2026-12-18 18:30-19:50): the trapdoor connector, pit-restart boardings, race-gate reconciled
Brain **ls-120race ae0015c8** (build n24 deec772db3b68795ec67d42506314352d476a13b6516f28753464c0dee4d720b in ~/loner-strike-bench/racebrain).
**race-gate.py (4418afa1f):** integration's racegate-120 452a8936e is the base (one-winner maps: a finisher in every round that
ended, no share); kept from my 9a0d96a90 only the fallback for other maps (a finisher in every round passes the share check);
the map is also read from HLDS's "Mapchange to" line, so bench console logs get the one-winner rule too.
**Pit-restart racers failing to board (most of ka's 28):** not the seat, the path or a taken kart: groundentity outlives a respawn,
so a racer killed back to the start "stood" on its old kart down on the lower course (2000-5000 units off, 1200 below), set off for
it and timed out 15 s, sometimes again. 076ff931: a vehicle counts as under a player only when the player is really on it
(bit 65536). b7e9e6b9: getting in never switches to a kart underfoot that was given up on (one racer took the same kart from under
its feet five times running).
**Trapdoor connector (trap_dr1):** not the nav or the way. Moving the way over the door (076ff931, bit 131072) cut the jams there
(8 -> 2) but karts then hung on the door's north/south seams instead of its sides (hung there 0 -> 4, the same held time): karts
hang wherever a wheel crosses the door/world seam (driver ~13 units low), i.e. func_vehicle's own ground handling on a brush
entity's edge. Taken out again (ae0015c8). A real fix is in vehicle.cpp (the kart's physics, shared with players) - not done
without a go-ahead; the hung-kart exit (4096) keeps it to ~8 s a kart.
**Measured (bench, 16 bots, 360 s, 4 runs a map; P_* = n23 with bit 131072 = ae0015c8's code, vs M_* = cea410ea):** ka failed
get-ins 28 -> 19, those 1500+ units off 14 -> 2 (both maps); he failed get-ins 15 -> 30 (scattered, no racer more than 3, no loop);
stuck he 3.3% -> 3.7%, ka 4.1% -> 4.2% (flat); trapdoor jams 8 -> 2; all 8 runs PASS race-gate; jumps 129/129; no crash.
Windows dll: build ae0015c8.

## Callouts (callouts agent, 2026-12-18 19:00-21:50): "going cat", "go cat", bomb offers, slang, place names for 4 navs
Branch **callouts-cat-120** off feat14-120 dbeaaf8d1 (worktree ~/loner-strike-callouts): e69971453 own route ("going cat" ->
[r_mygo], their word, written only; dust2 MAP_SLANG; a model answer puzzled by a map place gets the written line), 02cf4ba75 "go cat"
was read as Romanian ("cat" = "cât", "go how much") and was no order (a map place + English order word is English now),
6ac552d28 offers ("who wants the bomb" got "u have it": now an offer; the bot that wants it answers and picks it up once dropped;
awp/gun/drop the same; gm_botchat_drop test command), dd4e8bee7 slang for inferno/train/nuke/mirage + gm_botchat's stock site
table: inferno and train A/B as the era had them. gm_botchat_selftest 1440/0 (PC test copy, de_dust2).
**Navs UPLOADED 2026-12-18 ~21:45 (owner's OK via coordinator), surf-120 r2-navs.sh: de_inferno, de_train, de_nuke, de_mirage .nav +
list.json up, 286 unchanged, 0 deletes; live list.json b762e1b57c94 (was c7cd103a8341), 144 maps, surf .lss + kart entries intact;
all 5 checked back over HTTPS by sha256.** .lsv unchanged (ids and centres the same; LsNavKey). Each map's old live sha is in its
"replaces", so installed pack navs update. **These navs and the naming script are now the source for those 4 maps:**
~/loner-strike-sim/navpack-callouts-20261218 (navname.py, seeds per map, .png checks, README, SHA256SUMS). A pack rebuild that
carries Condition Zero's names over again puts inferno's and train's A and B back the wrong way: don't.
- inferno, train: the live navs (CZ names) had A and B swapped against the era (banana is B: radar, 2008-09 drills, spots.ini, the
  app's KNOWN_SITES, AI Conversation's examples). Measured on the PC test copy: "go b" went to the apps/pit site (inferno) and the
  A-front site (train) before, to banana's site and train's B after. Readers by name checked: plans (positions: ZoneAt), .lsv (ids
  and centres), drills and gm_practice (own letters with positions), Career (KNOWN_SITES first), Callouts tool (display) - none break.
- nuke: was unnamed; 12 places from the drills (hut, lobby, ramp, heaven, vents, garage, mini, outside, secret...). mirage: BubkeZ's
  1.6 map, not CS:GO's (palace/tetris/jungle don't exist on it): pit, carpets (A halls), mid, corridor, B halls from its era plans.
- Open: the T-play sim (ls_plan sim 6 book book on the renamed navs) was cut twice when the owner's hl.exe opened; run it next time
  it's closed. Train slang not placed (no positions): connector, pop dog, z, o connector, heaven, hell, el, tree, sandwich, bombtrain,
  olof. "go cat" after a bot's question: no such bug (the language one above was it).
