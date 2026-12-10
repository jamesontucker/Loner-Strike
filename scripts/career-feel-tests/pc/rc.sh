#!/bin/bash
# rc.sh <srvdir> cmd...: rcon to a test server
d=$1; shift; args=""; for a in "$@"; do args="$args \"$a\""; done
ssh jameson_pc "set SRV=$d&& C:\\Users\\Jameson\\AppData\\Local\\Programs\\Python\\Python310\\python.exe -I F:\\ls-feelp\\rc.py $args"
