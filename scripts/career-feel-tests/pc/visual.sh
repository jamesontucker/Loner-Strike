#!/bin/bash
# visual.sh: the real-client HUD check (needs the user's OK for a game window on the PC desktop: ask first).
# 1) calibration: every HUD source alone (ls_hudcal) with a screenshot before and after it;
# 2) everything at once on a Career night (feel_test all + admin lines, center print, chat, hint, menu,
#    kill feed) with shots over 12 s; 3) hudan.py: boxes per source, then any two lit at once that touch.
set -e
D=/private/tmp/claude-501/-Users-jameson/a1c85d27-df33-445d-9b50-85a20aff9c24/scratchpad/feelpc
OUT=~/loner-strike-bench/season-mockup/feel/visual; mkdir -p $OUT
rc() { $D/rc.sh srv2 "$@" >/dev/null 2>&1 || true; }
shot() { $D/shot.sh "$1"; }
ssh jameson_pc 'echo 27721> F:\ls-feelp\client.port'
ssh jameson_pc 'powershell -NoProfile -ExecutionPolicy Bypass -File F:\ls-feelp\go.ps1 V1.json'
sleep 30
$D/pcstart.sh $D/client.ps1; sleep 45
rc "hudcal join"; sleep 3; rc "hudcal freeze"; sleep 2
shot noise_a; sleep 1; shot noise_b
for s in $(cat $D/sources.txt); do
  rc "hudcal clear"; sleep 1.2; shot base_$s; rc "hudcal $s"; sleep 1.0; shot $s; sleep 6.5
done
rc "hudcal clear"; sleep 2; shot base_all
# everything at once (the Career night's queue decides what waits)
rc "feel_test all"; rc "amx_csay red overlap test from an admin"; rc "amx_tsay yellow overlap test on the left"
rc "hudcal center2"; rc "hudcal chat"; rc "hudcal hint"; rc "hudcal feed"; rc "hudcal status"
for t in 1 2 3 4 5 6 7 8 9 10 11 12; do shot all_$t; sleep 1; done
ssh jameson_pc 'echo quit> F:\ls-feelp\shot.req & echo x> F:\ls-feelp\STOP_srv2'
scp -q "jameson_pc:F:/ls-feelp/shots/*.png" $OUT/
python3 ~/loner-strike-career-feel/scripts/career-feel-tests/hudan.py calib $OUT
python3 ~/loner-strike-career-feel/scripts/career-feel-tests/hudan.py check $OUT $OUT/calib.json $(cd $OUT; ls all_*.png)
python3 ~/loner-strike-career-feel/scripts/career-feel-tests/hudan.py sheet $OUT $OUT/calib.json $OUT/sheet.png
