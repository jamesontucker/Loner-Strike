# Handover: the order model (2026-12-08, 13:00)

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
