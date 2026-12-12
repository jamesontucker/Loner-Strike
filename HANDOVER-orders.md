# Handover: the order model (2026-12-08 13:00; update 2026-12-09 06:30 at the end)

What it is: a small model (ls-intent, `app/intent-agent`) reads lines said or typed to the bots when gm_botchat's
phrase matcher doesn't explain the whole line. Comes with bot voice commands or AI Conversation (no switch of its own).
Strict matcher while the model's there for a line, loose otherwise (classic-120's `g_OrdersStrict`, set from `orders_there`).
Veto: model >= 95% sure a line it was asked about is no order -> the matcher's partial reading is dropped.

## Branch and commits (worktree /Users/jameson/loner-strike-intent120, branch intent-120, local only, nothing pushed)
- aed0ebedc: in the 04:30 cut of 2026-12-08 (test-120 1fa5afe28 merged). Small model = run 3.
- b19830c84: + "never 0 MB" size fix on the AI & voice tab (orders.rs shown_bytes, OrderFiles.tsx, lineLocal string).
  Not yet compiled/tested on Windows. Code otherwise identical to aed0ebedc.
- Reverted experiments (in history, all measured, none kept): small-talk skips 4b29609ab / 9d99837ce / 673638a2f
  (they skipped real orders), parallel chat 3dc51f2e4 (no measurable delay gain over the bots' ~3 s typing delay).
- Run 3's small model: F:\ls-orders\loner-orders-small-1-Q4_K_M.gguf (= F:\ls-train2\run3\q4.gguf),
  sha256 3f94348453d0ad8f26a540ac7a19a56e6cd729b2fbe41aaa39f1598022823268, 396,704,608 bytes (filled in orders.rs SMALL).
  Not uploaded: hosting on dl.lonerstrike.com is a release step with the user. BIG has a zero sha = not offered.

## The bar (fresh blind test ~/loner-strike-sim/intent2/blind2.tsv; never read its lines, report totals only)
- With the model: >= 124 of 150 orders right AND 0 false of 100, three runs in a row. Run 3: 126, 125, 124; 0 false each.
- Without the model (loose fallback): >= 105 right, <= 7 false. aed0ebedc: 106 / 4.
- Run 4 (more "with me" data) failed: 124 x3 but 2 false each. Run 3 stays until a run passes three times.

## How to test (Ubuntu bench testbench_ubuntu, ~/int120; one server at a time; model runs on the PC)
1. Compile the plugin for the bench: copy plugins/scripting to ~/int120-src3, `python3 ~/int120/bench_src.py <sma>`
   (lifts the spam limit only), amxxpc as in ~/int120/c.sh, copy the .amxx to ~/int120/srv/cstrike/addons/amxmodx/plugins/gm_botchat.amxx.
2. Model on the PC, tunnelled: `ssh -L 27499:127.0.0.1:27499 jameson_pc 'F:\ls-train2\t\release\ls-intent.exe --model F:\ls-train2\runX\q4.gguf --port 27499 --threads 2 --gate 0.8'`
   then `ssh -R 27499:127.0.0.1:27499 testbench_ubuntu '...'`.
3. On the bench: `bash run.sh de_dust2 1 "mp_autoteambalance 0;mp_round_infinite 1"; sleep 38; python3 -u t6.py live3.json` (x3, rename live3.out each time), `bash stop.sh`.
   t6n.py = no model; t6h.py = a model that never answers (hang.py on 27497).
4. On the Mac: `cd ~/loner-strike-sim/intent2; PYTHONDONTWRITEBYTECODE=1 python3 live.py live3.json <out>`.
   Dev lines: live2.json; 779 natural non-orders: live4.json. Offline (no game): score.py ask -> pc\eval.ps1 -> score.py <answers> 0.8.
- Kill your own ls-intent on the PC afterwards (tasklist /fi "imagename eq ls-intent.exe"); the Console-session one is the installed app's: leave it.

## The training chain on the PC (F:\ls-train2, Windows-native, never WSL, nothing on C:)
- Running now: pc\chain5b.ps1 (log F:\ls-train2\chain5.txt). Waits for run 5a's training (super.py run5a) to end
  (~13:20), makes its gguf, creates F:\ls-train3\GO_DPO2 (AI Conversation's DPO), waits for F:\ls-train3 jobs to end,
  then run5b (seed 12), run5c (seed 13), then the big model run17 (Qwen3-1.7B, LS_MB=4, ~several hours).
  F:\ls-train2\STOP5 stops it between steps; a run's own F:\ls-train2\runX\STOP pauses that run (checkpoint kept).
- Each run: train5.jsonl (run 4's data + 33 hard negatives x20), checkpoint chosen by dev score on dev-select.json
  (right - 3 x false; best.txt / lora-<step>), pauses while hl.exe is open (super.py), resumes 2 min after.
- Each finished run: F:\ls-train2\runX\q4.gguf. Test it against the bar three times before it replaces run 3;
  if it does: copy to F:\ls-orders under the small name, put its sha/size in orders.rs SMALL, rebuild nothing else.
- Big model: same bar and tests; when it passes, fill BIG in orders.rs (file loner-orders-big-1-Q4_K_M.gguf).
  It's offered where a line waits under 1 s (WAIT_MS 1000, game waits 1.5 s for it).
- GPU turns: AI Conversation (F:\ls-train3) is coordinated by the coordinator; never 04:30-06:00 (build window).

## Open items
- "Heading to B with me" -> follow + go B: run 4 learned it, run 3 doesn't. Run 5 has the same data: check it.
- AI & voice tab: integration checked aed0ebedc live (works). b19830c84's size fix needs a Windows build + a look.
- Vulkan GPU speed test (not run: GPU busy): llama.cpp b12858 vulkan build is downloaded and checked at
  F:\ls-train2\llama\vk (37 MB zip); run pc\vk.ps1 when the GPU is idle (small, big, AI Conversation's Full; VRAM).
  Frame-rate effect needs the user's game running.
- Small talk still waits for the model (~0.3-0.6 s, hidden in the bots' ~3 s typing delay); no fix kept.
- For the orders agent: matcher-false.tsv / matcher-false2.tsv in ~/loner-strike-sim/intent2; "go tunnels" on dust2.
- Other languages stay on the matcher (the model isn't asked outside English).
- Licenses: Qwen3 0.6B / 1.7B Apache 2.0 (CREDITS.md updated); the old Gemma model is gone from the app.

## Update 2026-12-09 06:30
Commits on intent-120 since 84da8fa51 (local, none pushed; all merge cleanly into test-120 f2d07e1e8):
- 216157078 English lines no longer read as another language for one word (english_hits in detect_lang); bomb question rules; gm_botchat_lang.
- 8182e21ae grenade damage reports never grenade orders (nade_hurt).
- ddf219e81 (replaces 5cd90cce2) a sure model order is never swallowed: orders_cant (r_req_cant / r_req_you_dead / r_req_mode); a
  name only in a question doesn't make the model's order give way.
- cc53bbf67 review fixes: "follow who lol" only for a dead person's follow/come; small talk goes to chat instead of "cant".
- b3d20bf6c ls-intent: reads the line whole up to 2 s; optional vulkan feature + --gpu <layers> (needs the Vulkan SDK to build; not built).
- 9fa157a1f back-off 10 s + probe every 2 s; TASK_ORDERS 1970000 (was 9710, ran into TASK_GUNOUT).
banter-120: c99d7a328 ("he" after a line about a teammate), 3f4b208cd ("<name>, where are you?" not a teammate question). In test-120.

Bar results (bench; plugin = test-120 d35/f2d07e1e8 + the intent-120 commits; scores via live.py, blind lines never read):
- no model: 106 / 4 x3 (every build since 216157078).
- run 3 with model: 124/0, 126/0, 126/0 (d35 + cc53bbf67).
- fair retest on the idle GPU (d35 + banter fix): run3 124/0 123/0 123/0; 5a 127-128 / 3 (model's); 5b 124-127 / 1; 5c 126 / 1-2. None pass.
- run 6 (train6 = train5 + gen6.py hard negatives/contrast positives x2, dev-select6 with "save your gun" = p_survive), first
  test with v4 on the GPU: 130/0, 129/0, 129/1 (the 1 = row 162, matcher-only, model not asked). Model's own false 0 in all.
  NEXT: run 6 fair retest x3 when the GPU is idle; if it holds 0 false: prepare it to replace run 3 (F:\ls-train2\run6\q4.gguf,
  sha256 + size into orders.rs SMALL, copy to F:\ls-orders under the small name) and tell the coordinator; don't install/upload.
- Row 162/183 (non-orders): read as info/play by the matcher when the model isn't asked: after a back-off (2 timeouts), or rarely
  (once in ~12 runs) for a state-dependent reason not yet found (debug build gm_botchat-d35dbg2 on the bench prints why).

PC chain: F:\ls-train2\pc\chain5e.ps1 (log chain5.txt): run6 done 05:09 -> GO_V4 (AI Conversation v4 + Light, its agent writes
F:\ls-train3\V4_LIGHT_DONE) -> run17 (big model, train6, seed 21). STOP5C stops it between steps.
Vulkan speed (vk.ps1, 2026-12-09 01:56): small model 306 tok/s generation on the GPU vs 22-28 on 2-4 CPU threads; big 164 vs 8-9.
Bench tools (testbench_ubuntu ~/int120): run.sh (disk guard 5 GB), t6.py/t6n.py/t6r.py (row marks), pa.py, pq.py, st.py (selftest),
lf.py (gm_lang_file, bench-only build via bench_lang.py), configs botchat-requests.d35.ini / .int120.ini to swap in.
Mac-side scripts (t5.sh, tn.sh, fair.sh, ab.sh, rp*.sh...): ~/loner-strike-sim/intent2/bench-scripts (paths inside point at an old scratchpad: fix S=).

## Update 2026-12-09 12:45
- Run 6 replaces run 3: e0c17d5de (orders.rs SMALL = loner-orders-small-2-Q4_K_M.gguf, sha256 99dd0851..., 396,704,608 bytes,
  staged at F:\ls-orders\; not uploaded: upload needs the user's OK at release prep) + 619ad1cd1 (SMALL.wait 1.5).
- More commits: 63fcb0d53 (bot names: clan tags, everyday-word parts, veto "said again" needs the same line, g_NoNames selftest),
  2e3fc45f7 (ls-intent ready line: gpu/cpu), 460048457 (bomb requests answered at once; freeze drop at the feet; order-word names
  need "@name"/"name,"), 3ed09582d (order model fetched when AI Conversation/voice on but missing; replayed lines not re-asked).
  Cuts: test-120 08186f0e3 / 9dec096ca contain them (bar: run 6 130/128/127 0 false; no model 106/4; selftest 1035).
- Bars with AI Conversation on (banter 958fc5a13, chat model out of orders): 130/0, 128/0, 131/0; 0 orders from the chat model.
- Vulkan: SDK 1.4.363.1 installed on the PC (C:\VulkanSDK); ls-intent --features vulkan builds (F:\ls-train2\t-vk, pc\buildvk2.ps1).
  NEXT, when the GPU is idle (chain5f writes "GPU idle: run 6 retest", ends on F:\ls-train2\GO_RUN17 or 2 h): run 6 fair retest x3,
  Vulkan speed/VRAM/GPU-busy (pc\gputest.py: CPU vs --gpu 99, answers must match), then write GO_RUN17. Then packaging
  (two binaries, app picks Vulkan when vulkan-1.dll + ready line says gpu, CPU fallback per session, shown in AI & voice).
- Mac Metal ls-intent build: only when FL Studio (OsxFL) isn't running, the heavy-lock is free and disk allows (macslots/RULES.md).
- PC process handling: only this agent's processes, by port (pc\killmine.ps1, pc\primine.ps1): 27499 ls-intent, 27496 llama-server.

## Update 2026-12-09 15:50 (full state for a fresh agent)
Small model = RUN 6 (confirmed): F:\ls-orders\loner-orders-small-2-Q4_K_M.gguf (= F:\ls-train2\run6\q4.gguf),
sha256 99dd0851901ffb420056588473dd806029fba21876ed872e91d75fbae03a596a, 396,704,608 bytes; orders.rs SMALL (e0c17d5de),
SMALL.wait 1.5 (619ad1cd1). Not uploaded to dl.lonerstrike.com (user's OK at release prep); integration installs point
LONER_STRIKE_ORDERS_MODEL at the staged file. Idle-GPU retest on cut 9dec096ca: CPU 128/131/132, Vulkan 132/132/130, 0 false.
Run 3 (small-1) stays on disk.

intent-120 commits since 84da8fa51 (all local, none pushed, merge cleanly into test-120):
216157078 language guard | 8182e21ae grenade damage | ddf219e81+cc53bbf67 sure orders never swallowed, cant lines |
b3d20bf6c ls-intent 2 s read, --gpu, vulkan feature | 9fa157a1f back-off 10 s + probe | 63fcb0d53 names (tags, everyday
parts, veto same-line, g_NoNames) | e0c17d5de run 6 | 619ad1cd1 wait 1.5 | 2e3fc45f7 ready line gpu/cpu |
460048457 bomb: freeze drop at feet + instant acks, order-word names need "@x"/"x," | 3ed09582d fetch when wanted+missing,
replay guard | 0100d3540 Vulkan/Metal packaging (Windows ls-intent-vk, Mac --features metal, AI & voice "Running on ...") |
e2346fa95 Linux Vulkan (ubuntu:22.04 Docker build -> build/linux-vk, release.yml artifact, libvulkan.so.1 check).
In cuts: up to 3ed09582d (test-120 9dec096ca). Next cut: 0100d3540 (+ e2346fa95 after its test).
banter-120 (mine): c99d7a328, 3f4b208cd; AI Conversation agent's 958fc5a13 (chat model out of orders; bars with it on:
130/128/131, 0 chat-model orders).

Risky bot names (roster regular_names.ini): names that are only order/everyday words need "@name" or "name," now
(Flash, Sniper, follow me, where is bomb, ...); clan tags without brackets and "the real X"/"not X" are handled.
List: ~/loner-strike-sim/intent2/risky-names.json.

Untested: orders.rs/OrderFiles.tsx of 0100d3540, 3ed09582d (no Rust/UI build on the Mac; integration build compiles and
must look at the AI & voice tab); e2346fa95 entirely: build with `./scripts/build-voice-agent.sh` on the Mac's Docker when
macslots/RULES.md allows (heavy-lock, no FL Studio/hl.exe, disk >= 3 GB, clean Docker volumes loner-strike-vk-* after), then
on testbench_ubuntu (Vulkan loader, no GPU): ls-intent-vk must start, print "(cpu)" in its ready line, answer like the CPU
build; keep build tools off the bench. Mac Metal ls-intent: same Mac rules.

Vulkan (PC RTX 2080 Ti, run 6): 32 ms median / 65 ms p95 per answer (CPU 330/605), +573 MB VRAM, burst GPU busy ~47%;
one 8.6 s stall seen once in 1,800 answers (not reproduced); 587/600 same order line, no correctness flips. The Vulkan
build uses the GPU even with --gpu 0, so the CPU fallback is the separate binary. SDK 1.4.363.1 at C:\VulkanSDK on the PC
(user-approved); build: F:\ls-train2\pc\buildvk2.ps1 -> F:\ls-train2\t-vk\release\ls-intent.exe; tests pc\gputest.py.

PC GPU: run17 (big model, Qwen3-1.7B on train6) is HELD (F:\ls-train2\STOP5C; coordinator: voice lines first, not needed for
2.0). chain5g.ps1 is waiting for GO_RUN17 and will stop at STOP5C. To run it later: delete STOP5C, start chain5g (go5g.ps1).
GPU lock protocol (with the voice agent a9c197ea4adb80209): F:\gpu-lock created atomically (CreateNew), one line owner/job/
start; holder uses the GPU; F:\gpu-want asks the voice agent to yield (it stops within ~30 s); chain5g takes/returns the lock.
PC processes: only mine, by port (pc\killmine.ps1 / primine.ps1: 27499 ls-intent, 27496 llama-server).
Stash note: my WIP stash 1b866159f is kept as local branch intent-120-wip-20261209-0642 (superseded; the hook blocks
stash drop, someone may drop it by SHA).
Bench scripts (Mac side): ~/loner-strike-sim/intent2/bench-scripts (fix S= paths); results rep-*.out in intent2/.

- 2026-12-10 03:10: Windows Vulkan CI fix 5b9eb414b (Ninja + vcvars + short target dir; scripts/build-intent-vk.ps1). Verified from scratch on the PC.

## Update 2026-12-11 05:10: run17 started under a stricter guard, waiting on the app
- chain5g replaced by F:\ls-train2\pc\chain5h.ps1 (started with go5h.ps1 at 01:03; STOP5C deleted, GO_RUN17 written).
  super17.py (40 h limit) runs F:\ls-train2\train_win17.py. Output S:\ls-agents\orders\run17 (log.txt, later q4.gguf
  from gguf17.ps1). Seed 21, LS_MB 4, train6, dev-select6.
- guard17.py, checked every second: the user's game (hl.exe from Steam or on the desktop), the app's ls-tts / ls-tts-vk /
  ls-intent / ls-intent-vk / llama-server (a loner-strike.exe parent or desktop session), commit charge > 67 GB
  (start < 64), F:\gpu-want < 2 h old, STOP. On a hit the trainer saves and exits 75 within seconds, mid-dev-check too
  (the step is saved first and its check reruns on resume). F:\gpu-lock is held only while training. Smoke-tested
  with 0.6B (yield mid-train, yield mid-dev, resume, finish).
- 01:03-05:10: never started. The installed app (c8, then c9 from 01:21: F:\ls-dev\inst-c9) hosts a game nonstop and
  keeps ls-intent-vk + llama-server running the whole time. Needs a decision (see the report): keep waiting, or yield
  to those two only while a person plays.
- Bench: ~/int120/gm_botchat-t120.amxx built from test-120 (not swapped in yet); botchat-friends/memory.ini copied.
  Bench has 4.4 GB free (run.sh guard: 5 GB).

## Update 2026-12-11 13:00: run17 (big) trained, FAILS the bar; why; next run
- Guard choice B (coordinator): ls-tts always; the app's ls-intent / llama-server only while hl.exe runs. Supervisor
  restarted 05:05, trained 05:07-07:42 with no pauses (1.84 s/step, 6.2 GB on the card). Training dev-select6:
  4763 274 (298 right, 8 false); run 6 was 235 (286 / 17).
- Files: S:\ls-agents\orders\run17\q4.gguf 1,107,408,736 B sha256 e2ccbd6bf9f0237b0e70488ebb073b66300a02dca13fca40c350ad0108cbd5ab
  (q8/f16/merged/lora-* there too). NOT copied to F:\ls-orders; BIG in orders.rs stays zero (not offered).
- Bench servers (~/int120/run.sh, ~/ord120/run.sh) start with -nomaster (coordinator 2026-12-11: sv_lan alone still lists them on Steam), +sv_lan 1 and 127.0.0.1 kept.
- Bench plugin now test-120 (cfcf35ba4-era) gm_botchat (~/int120/gm_botchat-t120.amxx; old one gm_botchat-prev1211.amxx);
  run.sh disk guard lowered to 2 GB (bench is at ~3 GB free from other agents). Mac script: scratchpad o17/fair17.sh.
- Blind2 (bar: >= 124 right, 0 false, x3), same plugin, PC idle GPU:
    big  Vulkan: 125/2, 125/2, 128/0    big  CPU: 126/2, 126/1, 126/1   (all falses are the model's own)
    small run 6 Vulkan: 130/0 x3 (reference; matches 9 Dec)
- Dev in the game (live2.json, Vulkan): big 315 right / 10 false (model's 4); small 294 / 7 (model's 3).
  Score right - 3 x false: big 285, small 273. Natural non-orders (live4) not run: the user started playing.
- Offline (score.py, all dev/test sets, Vulkan): gate 0.8 big 902/1290 right, 5 made up; small 792/1290, 11 made up.
  Big at 0.9: 839 / 2. Big is far better at other languages (phrases 60-86% vs 47-76%).
- WHY it fails in the game: a false model order changes game state, and the matcher then reads more lines as orders
  without asking the model (dev: "You guys stand around like statues all game anyway." -> "everyone, play statues"
  0.92, then "come on!" / "come on guys" read as play by the matcher). Root cause in the data: fun/game words almost
  only appear in real orders in train6: lines with the word that are none: statue 6%, nade party 0%, sing 2%,
  spin 11%, conga 13%, teabag 15%, chase 15%, hide 15%, moonwalk 21% (classic words rush/follow/knife ~45-50%).
  The 1.7B learns that shortcut harder than the 0.6B.
- NEXT RUN (proposal, not started): gen7.py like gen6 (fresh lines, any match with blind2/live4/dev-select dropped):
  hard negatives for every fun word under ~30% none (complaints/comparisons "like statues", past/narration, about
  the enemy, reactions, rules questions, quoting) to ~40% none, plus contrast positives; dev-select7 = dev-select6 +
  fresh natural non-orders of this kind (so checkpoint choice sees them). Train run18 (1.7B, same settings) and a
  small run 7 on the same data. Pick the big gate on dev data (offline: big@0.9 beats small@0.8 on right and false),
  set BIG.gate to it, then blind2 x3 + live4 + live2.
- Speed (PC 2080 Ti, 13:00, other agents' jobs on the CPU; gputest.py, ls-intent builds of 9 Dec = c9's):
    CPU 2 threads, 200 eval lines: small 474 ms median / 790 p95; big 1270 / 2111 (2.7x)
    CPU, the app's 5 measurement lines: small 292 ms; big 644 ms (2.2x; BIG_TIMES 34 = 3.4x is on the safe side)
    Vulkan --gpu 99, 600 lines: small 35 / 73 ms, VRAM +573 MB; big 40 / 80 ms, VRAM +1253 MB. Big CPU vs Vulkan: same order line 198/200.
  For when a big model passes: the app's estimate is fine on the card; on a busy CPU the measurement lines are
  shorter than real ones (big real median 1.27 s > WAIT_MS). Also orders_ms is kept once, whatever place measured it:
  measured on the card, then the card build fails (processor fallback), big would still be picked and run ~1.3 s
  median / 2.1 s p95 against the game's 1.5 s wait. Fix then: keep the measurement per place (card/cpu), or pick big
  only while runs_on is a gpu.
- Run17 files kept on S:\ls-agents\orders\run17 (~8.5 GB, S: has ~900 GB free). PC scripts: pc\guard17.py, super17.py,
  chain5h.ps1, go5h.ps1, gguf17.ps1, speed17.ps1, off17.ps1, lock17.ps1, F:\ls-train2\train_win17.py; eval outputs
  F:\ls-train2\eval\o17-*.tsv, s17-*.tsv. No branch made (ordersbig-120 not needed); nothing committed, pushed or uploaded.

## Update 2026-12-11 13:45: follow-up fix, gen7 data, run18 + small run 7 queued, speed fix (in progress)
- Branch ordersbig-120 (off test-120 cfcf35ba4; sparse worktree /Users/jameson/loner-strike-ordersbig: plugins/scripting +
  app/src-tauri/src only; local, nothing pushed):
  - 3e8fd6066 gm_botchat: "come on"/"cmon"/"come on guys"/"come on man"/"well" repeat the last order only when the
    matcher read that order whole itself (g_LastOrderSure); after the model's order (or a matcher order in a line the
    model was asked about and didn't take) they go on as their own line. "again"/"do it"/"one more time" repeat any
    order. Same rule for a bare "hold on"/"come"/"flash" within 8 s of an order (weak_follows). Selftest 1047/0.
    Bar, run 6 Vulkan, bench plugin gm_botchat-ob.amxx: 129/0, 129/0, 128/0 (model's false 0) -> still passes.
  - 4c8c204dc orders.rs: speed kept per place (settings orders_ms_on {"gpu","cpu"} from the ready line), big picked by
    the time where it runs now; old orders_ms counts for gpu only; big too slow where it runs -> small (fetched in the
    background, big meanwhile). Test speed_is_kept_apart_for_card_and_processor. PC cargo test: S:\ls-agents\orders\ct.ps1.
- Data: ~/loner-strike-sim/intent2/gen7.py -> F:\ls-train2\hn7.jsonl (2964 unique: 2460 none in 8 kinds + 504 contrast
  orders; 0 test lines matched), train7.jsonl = train6 + hn7 x2 (158,368). dev-select7.json = dev-select6 + 96 fresh
  (76 none). Gate tool: intent2/gate7.py (dev-select7 + dev-natural only; pick = most right - 5 x false).
- PC: chain18.ps1 (go18.ps1 / re18.ps1) -> run18 (1.7B, seed 21, MB 4) then run7s (0.6B, seed 14, MB 8), both on
  train7, LS_DEV dev-select7, outputs S:\ls-agents\orders\run18 / run7s. super18/train_win18/guard18 = run17's with
  lock owner "order-model agent, run18/run7". guard18 now counts only the Steam-path hl.exe as the user's game
  (careerfix's test client S:\ls-agents\careerfix\hl\hl.exe on the desktop had stalled it). Still yields to the app's
  ls-tts always; the installed app (inst-c9) keeps ls-tts-vk up while it hosts, so training waits on it.
  STOP: F:\ls-train2\STOP18 (between runs) or <run>\STOP.

## Update 2026-12-11 17:35: state at hand-back
- Done: follow-up fix 3e8fd6066 (bar with run 6: 129/0, 129/0, 128/0, Vulkan, bench plugin gm_botchat-ob.amxx left in
  ~/int120/srv); speed fix 4c8c204dc (PC cargo test, S:\ls-agents\orders\repo: the 5 orders:: tests pass, incl.
  a_start_never_waits_on_its_own_lock; no new warnings). Both on ordersbig-120, local only.
- NOT trained: run18 and run7s never started 13:17-17:35. The installed app (F:\ls-dev\inst-c9) keeps ls-tts-vk up
  while it hosts (restarted with each map: 13:20, 17:19, 17:25) and the rule is "always yield to the app's ls-tts".
  chain18 is still waiting (super18, 30 h limit from 13:34; stops itself; STOP: S:\ls-agents\orders\run18\STOP or
  F:\ls-train2\STOP18; restart after a guard change with F:\ls-train2\pc\re18.ps1). Needs a decision: yield to ls-tts
  only while the user's game (Steam hl.exe) runs, like ls-intent/llama-server, or pause the app's hosting/bot voices.
  Edit WHILE_PLAYING/VOICE in F:\ls-train2\pc\guard18.py, then re18.ps1.
- Gate rule fixed in advance (intent2/gate7.py, dev-select7 + dev-natural only): most right - 20 x false. Run 6 for
  reference: pick 0.85 (336 right, 0 false); at its shipped 0.8: 354 / 2. Ask a model: F:\ls-train2\pc\gask.ps1 <run dir>
  <tag> -> F:\ls-train2\eval\g7-<tag>.tsv, then gate7.py <that file>. Bar for each new run: GATE=<pick>
  ~/loner-strike-sim/intent2/bench-scripts/fair18.sh <label> <S:\ls-agents\orders\runX\q4.gguf> vk live3 3, then live4 and live2 (1 each).
  Ship small run 7 only if it beats run 6 at 0 false; big only if it passes (then BIG sha/size/gate on ordersbig-120
  and an upload script like ~/loner-strike-sim/voices-upload/gm_botvoice-20261210/upload.sh; no upload).

## Update 2026-12-11 20:15: coordinator's narrower rule in; small run 7 trained, fails; run18 training
- guard18.py (coordinator 17:35): the app's ls-tts / ls-tts-vk now yield like ls-intent / llama-server (only while the
  Steam-path hl.exe runs) plus whenever it's making lines: a connection on its port, > 2 s of its processor time or
  > 2% of the card (PDH "GPU Engine" by pid) in the last minute. Commit charge, gpu-want, STOP unchanged. Tested on
  stand-ins (dwm on the card, a busy process); in use it paused run 7 once at step 837 ("5% of the card") and resumed.
  super18.py: card-in-use limit from LS_MAXCARD (was 3000 MB fixed).
- Small run 7 (S:\ls-agents\orders\run7s, chain18 17:38-19:13): best step 4000, dev-select7 252 (297 right, 15 false).
  q4.gguf 396,704,608 B sha256 863f3588a7dac8b8cb9ce799686891f8127d18601d54befb3f3ad18ffba746df.
  Gate from dev (gate7.py, most right - 20 x false): 0.50 (414 right, 4 false; its false stay 2-4 at every gate up to
  0.96: sure sarcasm like "Derek, flash me again" 0.98, "don't you dare shoot me" 0.96).
  Bar, processor build (the card trains run18), plugin ob: run 7 @0.50: 134/1, 131/1, 131/1 (model's false each) -> FAILS.
  Run 6 @0.8 same setup: 131/0 x3. live4 (779 natural non-orders): run 7 6 false (model's 2). live2: run 7 330 right,
  10 false (model's 6). Run 7 does not beat run 6 at 0 false: NOT shipped; run 6 stays SMALL.
- run18 (chain18b.ps1, started 19:15): LS_MB 2 (same 32-line steps; MB 4 needs ~6.2 GB and the app's hosted helpers hold
  ~5 GB of the card), LS_MAXCARD 5400. ~3.9 s/step, 4949 steps: done around 01:00-01:30 incl. dev checks, then gguf.
  Then: gask.ps1 S:\ls-agents\orders\run18 run18 -> gate7.py, bar x3 + live4 + live2 (fair18.sh, Vulkan once the card is free).
- Note: re18.ps1's match (chain18\.ps1|super18\.py) also stops chain18b's super18 (refuses while training runs).
