#!/bin/bash
# seq.sh a.json b.json ...: feelrun_linux one after another (nice 10), then ~/feel/seq.done
cd ~/feel; rm -f seq.done
for q in "$@"; do nice -n 10 python3 -B feelrun_linux.py "$q"; done
echo done > seq.done
