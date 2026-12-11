#!/bin/bash
# shot.sh <name>: ask the test client for a screenshot, wait for it (max 20 s)
ssh jameson_pc "del F:\\ls-feelp\\shot.ack 2>nul & echo $1> F:\\ls-feelp\\shot.req"
for i in $(seq 1 40); do ssh jameson_pc 'if exist F:\ls-feelp\shot.ack type F:\ls-feelp\shot.ack' 2>/dev/null | grep -q . && { ssh jameson_pc 'type F:\ls-feelp\shot.ack'; exit 0; }; sleep 0.5; done; echo "no ack"
