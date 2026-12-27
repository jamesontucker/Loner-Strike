#!/bin/bash
# lane.sh <slot> <label> <jmpdir> <outdir> <mapsfile>: jcheck2 one map at a time (a crash on one map costs only that map);
# waits while the bench's 1-minute load is over 8 (at most 20 min a map), skips maps already in outdir.
slot=$1; label=$2; jdir=$3; odir=$4; list=$5
cd ~/jumps201
export JC_ZOMBIE=${JC_ZOMBIE:-1}   # (bot_zombie: the bots do only what gm_botnav steers - no fights)
while read -r m; do
  [ -z "$m" ] && continue
  [ -f "$odir/$m.json" ] && continue
  [ -f STOP ] && { echo "$(date +%T) STOP file" >> res/$label.lane; break; }
  w=0
  while [ "$(awk '{print int($1)}' /proc/loadavg)" -gt 8 ] && [ $w -lt 1200 ]; do sleep 30; w=$((w+30)); done
  n=$(grep -vc '^#' "$jdir/$m.jmp")
  echo "$(date +%T) $m $n links (waited $w s, load $(cut -d' ' -f1 /proc/loadavg))" >> res/$label.lane
  timeout $((n * 4 + 400)) python3 jcheck2.py $slot ${label}_$m $jdir $odir $m > /dev/null 2>&1
  echo "$(date +%T) $m rc $? $(tail -2 res/${label}_$m.log | head -1)" >> res/$label.lane
done < "$list"
echo "$(date +%T) LANE DONE" >> res/$label.lane
