#!/bin/bash
: "${PC:=pc}" "${BENCH:=C:\bb-bench}" "${BENCH_SCP:=C:/bb-bench}" "${RCON:=bench}"  # the bench PC's ssh name, its folder, the servers' rcon_password
# run.sh <variant> <label> [rounds]: fresh server, the bunker from the first round start, N rounds, results in res/<label>.txt
V=$1; LBL=$2; R=${3:-1}
mkdir -p res
ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\stop.ps1" >/dev/null
sleep 2
ssh "$PC" "powershell -NoProfile -Command \"Remove-Item $BENCH\\srv\\cstrike\\addons\\amxmodx\\logs\\bbt.log -EA SilentlyContinue\""
ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\start.ps1" >/dev/null
for i in $(seq 1 20); do sleep 3; ./rc.sh status 2>/dev/null | grep -aq 'map' && break; done
./rc.sh "gm_botbuild_debug 1" "bb_build_time 40" "bb_prep_time 20" "bb_game_time 180" "bot_join_after_player 0" "bbt_allz 1" >/dev/null 2>&1
ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\standin.ps1" >/dev/null
sleep 8
./rc.sh "gm_bots count 10" >/dev/null 2>&1
sleep 10
./rc.sh "bbt_next $V 2100 960 0" >/dev/null 2>&1
: > res/$LBL.txt
for r in $(seq 1 $R); do
  # wait for the bunker of this round, then the round's end (deadline 400 s)
  for i in $(seq 1 80); do sleep 5; ./lg.sh bbt 'bunker' 50 2>/dev/null | grep -c bunker | grep -q "^$r$" && break; done
  for i in $(seq 1 80); do sleep 5; scp -q "$PC:$BENCH_SCP/srv/cstrike/addons/amxmodx/logs/bbt.log" ./bbt.log; python3 ana.py bbt.log --done && break; done
  python3 ana.py bbt.log >> res/$LBL.txt
  [ $r -lt $R ] && ./rc.sh "bbt_next $V 2100 960 0" >/dev/null 2>&1
done
cat res/$LBL.txt
