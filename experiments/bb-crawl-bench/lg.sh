#!/bin/bash
: "${PC:=pc}" "${BENCH:=C:\bb-bench}" "${BENCH_SCP:=C:/bb-bench}" "${RCON:=bench}"  # the bench PC's ssh name, its folder, the servers' rcon_password
# lg.sh <bbt|amx|con> <regex> [n]
ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\g.ps1 -which $1 -pat \"$2\" -n ${3:-40}"
