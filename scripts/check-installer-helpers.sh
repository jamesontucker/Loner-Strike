#!/usr/bin/env bash
# Fails when the Windows installer's hooks (app/src-tauri/nsis/hooks.nsh, LS_STOP_HELPERS) don't stop
# exactly the programs the Windows build ships beside the app (externalBin). A helper the installer
# doesn't stop keeps running through an update or an uninstall, and a running program can't be
# replaced or removed: "Error opening file for writing", a half-installed app, a folder that won't go.
#
# The Windows build's externalBin is release.yml's: the base list in tauri-action's --config, plus
# the windows-latest matrix entry's extra_bins. Each "binaries/NAME" there ships as NAME.exe, and
# hooks.nsh needs one `taskkill /F /T /IM NAME.exe` line for it.
set -euo pipefail
cd "$(dirname "$0")/.."
WF=.github/workflows/release.yml
HOOKS=app/src-tauri/nsis/hooks.nsh

fail() { echo "::error::$1"; exit 1; }

# externalBin set in the app's own config would ship too, and isn't read below
for c in app/src-tauri/tauri.conf.json app/src-tauri/tauri.windows.conf.json; do
  if grep -q '"externalBin"' "$c"; then
    fail "$c sets externalBin: add it to scripts/check-installer-helpers.sh so the installer's helper list is checked against it."
  fi
done

base=$(grep -o '"externalBin":\[[^]]*' "$WF" | grep -o 'binaries/[A-Za-z0-9_.-]*' || true)
[ -n "$base" ] || fail "No externalBin list found in $WF (tauri-action's --config)."
[ "$(grep -c '"externalBin":\[' "$WF")" = 1 ] || fail "More than one externalBin list in $WF: extend scripts/check-installer-helpers.sh."

# the windows-latest matrix entry: its lines up to the next "- platform:"
win=$(awk '/- platform:/ { inwin = ($0 ~ /windows-latest/) } inwin && /extra_bins:/' "$WF" | grep -o 'binaries/[A-Za-z0-9_.-]*' || true)
grep -q -- '- platform: windows-latest' "$WF" || fail "No windows-latest entry in $WF's build matrix."

want=$(printf '%s\n%s\n' "$base" "$win" | sed -n 's#^binaries/##p' | sed 's/$/.exe/' | sort -u)

# LS_STOP_HELPERS' taskkill lines
have=$(awk '/^!macro LS_STOP_HELPERS/ { on = 1; next } /^!macroend/ { on = 0 } on' "$HOOKS" \
  | grep -o 'taskkill /F /T /IM [A-Za-z0-9_.-]*' | sed 's#.* ##' | sort -u)
[ -n "$have" ] || fail "No taskkill lines found in $HOOKS's LS_STOP_HELPERS."

missing=$(comm -23 <(echo "$want") <(echo "$have"))
extra=$(comm -13 <(echo "$want") <(echo "$have"))
if [ -n "$missing" ] || [ -n "$extra" ]; then
  [ -n "$missing" ] && echo "Shipped on Windows but not stopped by the installer: $(echo $missing)"
  [ -n "$extra" ] && echo "Stopped by the installer but not shipped on Windows: $(echo $extra)"
  fail "$HOOKS LS_STOP_HELPERS must stop exactly the Windows externalBin programs: add or remove its 'nsExec::Exec 'taskkill /F /T /IM NAME.exe'' + 'Pop \$0' lines."
fi
echo "Installer helpers match the Windows externalBin: $(echo $want)"
