param([string]$tag='fix')
$D=$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$P="$D\srv\cstrike\addons\amxmodx\plugins\gm_botbuild.amxx"
Copy-Item "$D\builds\gm_botbuild-$tag.amxx" $P -Force
"$tag " + (Get-FileHash $P).Hash.Substring(0,12)
