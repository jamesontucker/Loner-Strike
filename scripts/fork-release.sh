#!/usr/bin/env bash
# Publishes a release of one of Loner-Strike's forks (ReGameDLL_CS, ReHLDS) from a green
# build of its loner-strike branch, laid out like upstream's releases (bin/win32,
# bin/linux32), and prints the URL and SHA-256 for the app to pin.
#
#   scripts/fork-release.sh regamedll 5.30.0.814-ls1
#   scripts/fork-release.sh rehlds 3.15.0.896-ls1
#
# The build is the newest successful run on the branch (its commit is the release's target).
# BRANCH=ls-next3 takes another branch's newest green build; RUN=<id> one run exactly.
# BUILD_ONLY=1 makes the zip and prints its SHA-256 without publishing anything (to check it,
# or to try it in the re-check before the release).
set -euo pipefail

kind=${1:?regamedll or rehlds}
version=${2:?version, like 5.30.0.814-ls1}
case "$kind" in
  regamedll) repo=jamesontucker/ReGameDLL_CS; name=regamedll ;;
  rehlds)    repo=jamesontucker/ReHLDS; name=rehlds ;;
  *) echo "regamedll or rehlds" >&2; exit 2 ;;
esac

branch=${BRANCH:-loner-strike}
if [ -n "${RUN:-}" ]; then
  run=$RUN
  [ "$(gh run view "$run" -R "$repo" --json conclusion -q .conclusion)" = success ] || { echo "run $run isn't green" >&2; exit 1; }
  sha=$(gh run view "$run" -R "$repo" --json headSha -q .headSha)
else
  run=$(gh run list -R "$repo" -b "$branch" --status success -L 1 --json databaseId,headSha -q '.[0].databaseId')
  sha=$(gh run list -R "$repo" -b "$branch" --status success -L 1 --json headSha -q '.[0].headSha')
fi
[ -n "$run" ] || { echo "no successful build on $branch" >&2; exit 1; }

work=${WORK:-$(mktemp -d)}
gh run download "$run" -R "$repo" -n win32 -D "$work/win32"
gh run download "$run" -R "$repo" -n linux32 -D "$work/linux32"
# Every Linux binary shipped is the CI's Debian 11 build: a build made elsewhere (a newer glibc's, like a test
# bench's) needs symbol versions old servers don't have (GLIBC_2.34's dlopen), and fails to load there. The
# floors are the CI's own glibc_test.sh's (GLIBC 2.11, GLIBCXX 3.4.15, CXXABI 1.3.5): over them, nothing ships.
glibc_floor_check() {
  python3 - "$@" <<'PY'
import re, sys
floor = {'GLIBC': (2, 11), 'GLIBCXX': (3, 4, 15), 'CXXABI': (1, 3, 5)}
bad = []
for f in sys.argv[1:]:
    data = open(f, 'rb').read()
    for k, top in floor.items():
        vs = {tuple(int(x) for x in m.decode().split('.')) for m in re.findall(rb'\b' + k.encode() + rb'_([0-9]+(?:\.[0-9]+)*)', data)}
        hi = max(vs) if vs else None
        if hi and hi > top:
            bad.append('%s: %s_%s (most %s)' % (f, k, '.'.join(map(str, hi)), '.'.join(map(str, top))))
if bad:
    print('glibc floor check failed (not the CI Debian 11 build?):\n  ' + '\n  '.join(bad), file=sys.stderr)
    sys.exit(1)
PY
}
linux_bins=$(find "$work/linux32/bin" -type f -name '*.so')
[ -n "$linux_bins" ] || { echo "no Linux binaries in the CI run's linux32" >&2; exit 1; }
glibc_floor_check $linux_bins
mkdir -p "$work/pkg"
cp -R "$work/win32/bin" "$work/pkg/"
cp -R "$work/linux32/bin/." "$work/pkg/bin/"
# ReGameDLL's releases also carry its dist files (game.cfg, game_init.cfg, delta.lst) beside
# the game DLL, which the build itself doesn't output
if [ "$kind" = regamedll ]; then
  for f in delta.lst game.cfg game_init.cfg; do
    for plat in win32 linux32; do
      gh api "repos/$repo/contents/dist/$f?ref=$sha" -H "Accept: application/vnd.github.raw" > "$work/pkg/bin/$plat/cstrike/$f"
    done
  done
fi
zip="$work/$name-bin-$version.zip"
(cd "$work/pkg" && zip -qr -X "$zip" bin)

if [ "${BUILD_ONLY:-0}" = 1 ]; then
  echo "built (not published): $zip from $sha (CI run $run)"
  echo "sha256: $(shasum -a 256 "$zip" | cut -d' ' -f1)"
  exit 0
fi
if gh release view "$version" -R "$repo" >/dev/null 2>&1; then
  gh release upload "$version" "$zip" -R "$repo" --clobber
else
gh release create "$version" "$zip" -R "$repo" --target "$sha" \
  --title "Loner-Strike $name $version" \
  --notes "Built from the loner-strike branch at $sha (CI run $run), for Loner-Strike. Unsigned. Upstream: https://github.com/rehlds"
fi

echo "url: https://github.com/$repo/releases/download/$version/$(basename "$zip")"
echo "sha256: $(shasum -a 256 "$zip" | cut -d' ' -f1)"
echo "next: pin it in app/src-tauri/src/setup/foundation.rs, then scripts/r2-sync.sh (puts it on"
echo "the download mirror and removes the release it replaces)"
