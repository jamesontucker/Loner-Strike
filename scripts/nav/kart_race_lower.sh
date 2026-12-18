#!/usr/bin/env bash
# kart_race_lower.sh <map.bsp> <pack nav> <out.nav>: he_kart-race / ka_kart-race's lower course added to the nav pack's nav.
# The learned navs stop at the bottom of the ramp down from the tunnel: past its lip the kart jump drops into the pool
# (a wading pool, 24 deep) and the course goes on through it, along the corridor, round the room, down the track over
# the lava to end_scene's finish pad - none of it in the nav, so the race ended at the ramp. Here: a flood (flood.py) from
# the ramp's end, kept to the lower course, the pits and the lava left out (a fall in them is a fall, never a way), merged
# into the pack's nav (navmerge.py: the old areas kept as they were, the drop off the lip linked into the pool).
# Both maps are the same down there. Then build the map knowledge for it (load the map with the nav and no .lsv).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bsp=$1 nav=$2 out=$3
tmp=$(mktemp -d)
cd "$tmp"
NOSPAWN=1 LIMIT="-2800,-3100,-1900,3000,3700,-1250" MAXC=80000 python3 "$here/flood.py" "$here" "$bsp" -1920 1900 -1240
# pits (-1632..-1792 under the room and beside the track) and the lava's surface: below -1545 (the pool's floor is -1536 at its deepest)
python3 "$here/floodcut.py" flood.json cut.json "-2800,-3100,-1900,3000,3700,-1545"
python3 "$here/navmerge.py" "$here" cut.json "$nav" "$out" 4 "$bsp"
rm -rf "$tmp"
