#!/usr/bin/env bash
# Fails when a plugin we ship calls server_exec(). It runs the engine's WHOLE command queue, and a
# map change waiting there (engine_changelevel and the game's end of map only queue "changelevel")
# then happens inside the plugin's call: every plugin is unloaded under it and the server crashes
# when the call returns (the 1.2 map change crash). Ask the brain with ls_brain_now(), apply a .cfg
# with ls_apply_cfg() (plugins/scripting/include/ls_cmd.inc), or just queue the command.
#
# A real need for it goes in ALLOW below as "path:reason" - and needs a reason it can't happen with
# a map change queued.
set -euo pipefail
cd "$(dirname "$0")/.."
ALLOW=(
)
bad=0
while IFS= read -r hit; do
  file=${hit%%:*}; rest=${hit#*:}; code=${rest#*:}
  # (in a comment: not a call)
  pre=${code%%server_exec*}
  case "$pre" in *//*) continue ;; esac
  trimmed=$(printf '%s' "$code" | sed -e 's/^[[:space:]]*//')
  case "$trimmed" in '*'*|'/*'*) continue ;; esac
  ok=0
  for a in "${ALLOW[@]+"${ALLOW[@]}"}"; do [ "${a%%:*}" = "$file" ] && ok=1; done
  [ $ok = 1 ] && continue
  echo "server_exec() in a shipped plugin: $hit"
  bad=1
done < <(git ls-files '*.sma' '*.inc' '*.inl' | grep -v '/testdata/' | xargs grep -nE 'server_exec[[:space:]]*\(' /dev/null || true)
if [ $bad = 1 ]; then
  echo "::error::A plugin calls server_exec(): it can run a queued map change inside the plugin and crash the server. Use ls_brain_now / ls_apply_cfg (plugins/scripting/include/ls_cmd.inc) or queue the command."
  exit 1
fi
echo "No server_exec() in the plugins we ship."
