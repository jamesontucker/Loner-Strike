#!/bin/bash
: "${PC:=pc}" "${BENCH:=C:\bb-bench}" "${BENCH_SCP:=C:/bb-bench}" "${RCON:=bench}"  # the bench PC's ssh name, its folder, the servers' rcon_password
# rc.sh "cmd1" "cmd2" ...
for c in "$@"; do ssh "$PC" "python $BENCH\\rcon.py 27491 $RCON $c"; done
