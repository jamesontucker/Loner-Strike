# amxc.ps1 <plugin names...>: compile with the PC's amxxpc (AMX Mod X includes + the repo's), output to amxx\out
param([string[]]$names)
$r='S:\ls-agents\voicelangs2'
New-Item -ItemType Directory -Force "$r\amxx\out" | Out-Null
Set-Location "$r\src\plugins\scripting"
foreach($n in $names){
  $o = & "$r\amxx\amxxpc.exe" "$n.sma" "-i$r\src\plugins\scripting\include" "-i$r\amxx\include" "-o$r\amxx\out\$n.amxx" 2>&1
  "== $n"; $o | Select-String -Pattern 'error|warning|Done|Code size' | ForEach-Object { "  $_" }
}
