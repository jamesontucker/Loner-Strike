param([string]$tag='fix')
$D=$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$S="$D\srv\cstrike\addons\amxmodx\scripting"
Remove-Item -Recurse -Force "$D\src" -EA SilentlyContinue
New-Item -ItemType Directory -Force "$D\src","$D\builds" | Out-Null
tar -xzf "$D\src.tgz" -C "$D\src"
Push-Location "$D\src"
& "$S\amxxpc.exe" gm_botbuild.sma "-i$D\src\include" "-i$S\include" "-o$D\builds\gm_botbuild-$tag.amxx" 2>&1 | Select -Last 3
Pop-Location
if(-not (Test-Path "$D\builds\gm_botbuild-orig.amxx")){ Copy-Item "$D\gm_botbuild.orig.amxx" "$D\builds\gm_botbuild-orig.amxx" }
