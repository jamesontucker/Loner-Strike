#!/bin/bash
# sync.sh [game]: plugins/scripting (and with "game", plugins/game) of the worktree -> F:\ls-feelp\src (\game)
set -e
cd ~/loner-strike-career-feel
D=/private/tmp/claude-501/-Users-jameson/a1c85d27-df33-445d-9b50-85a20aff9c24/scratchpad/feelpc
COPYFILE_DISABLE=1 tar czf $D/src.tgz -C plugins/scripting .
scp -q $D/src.tgz jameson_pc:F:/ls-feelp/src.tgz
ssh jameson_pc "if exist F:\\ls-feelp\\src rmdir /s /q F:\\ls-feelp\\src" 
ssh jameson_pc "mkdir F:\\ls-feelp\\src && cd /d F:\\ls-feelp\\src && tar xzf F:/ls-feelp/src.tgz && echo src-ok"
if [ "$1" = game ]; then
COPYFILE_DISABLE=1 tar czf $D/game.tgz -C plugins/game .
scp -q $D/game.tgz jameson_pc:F:/ls-feelp/game.tgz
ssh jameson_pc "if exist F:\\ls-feelp\\game rmdir /s /q F:\\ls-feelp\\game"
ssh jameson_pc "mkdir F:\\ls-feelp\\game && cd /d F:\\ls-feelp\\game && tar xzf F:/ls-feelp/game.tgz && echo game-ok"
fi
