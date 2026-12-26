#!/bin/bash
: "${PC:=pc}" "${BENCH:=C:\bb-bench}" "${BENCH_SCP:=C:/bb-bench}" "${RCON:=bench}"  # the bench PC's ssh name, its folder, the servers' rcon_password
# gate.sh <1|2> <map> <label> <rounds>: the instance's server on <map>, 16 bots, timescale 2, default style draws; waits for <rounds> rounds
I=$1; M=$2; LBL=$3; N=$4
P=$((27490 + I)); S=srv; [ "$I" != 1 ] && S=srv$I
ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\startn.ps1 -n $I -map $M"; sleep 30
rc() { for c in "$@"; do ssh "$PC" "python $BENCH\\rcon.py $P $RCON $c" >/dev/null 2>&1; done; }
rc "changelevel $M"
sleep 40
rc "mp_timelimit 0" "gm_modevote 0" "gm_modevote_every 0" "bot_join_after_player 0" "gm_botbuild_debug 1" "gm_botbuild_layered 35" "bbt_allz 0" "sys_timescale 2" "gm_bots count 16"
ssh "$PC" "python $BENCH\\rcon.py $P $RCON gm_botbuild_doors mixed" >/dev/null 2>&1
sleep 5
T0=$(date "+%m/%d/%Y - %H:%M:%S")
echo "$LBL start $T0" >> gates.txt
for i in $(seq 1 400); do
  sleep 60
  n=$(ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\gs.ps1 -srv $S -pat \"round over\"" | python3 -c "
import sys
t0=sys.argv[1]
def key(l): return l[2:23]
print(sum(1 for l in sys.stdin if l.startswith('L ') and l[2:23] > t0))" "$T0")
  # (the map must stay, with its bots)
  st=$(ssh "$PC" "python $BENCH\\rcon.py $P $RCON status" 2>/dev/null)
  if ! echo "$st" | grep -aq "map     :  $M" || echo "$st" | grep -aq "players :  0 "; then echo "$(date +%T) map or bots gone, back"; rc "changelevel $M"; sleep 40; rc "mp_timelimit 0" "bot_join_after_player 0" "gm_botbuild_debug 1" "sys_timescale 2" "gm_bots count 16"; fi
  echo "$(date +%T) $LBL rounds $n"
  [ "$n" -ge "$N" ] && break
done
rc "sys_timescale 1"
echo "GATE DONE $LBL"
