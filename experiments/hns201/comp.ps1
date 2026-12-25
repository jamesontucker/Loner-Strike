# comp.ps1 <out-folder-name> <sma...> : compile with the template's amxxpc, our includes first
param([string]$out, [Parameter(ValueFromRemainingArguments=$true)][string[]]$files)
$B='S:\ls-agents\hns201'; $S="$B\tpl\cstrike\addons\amxmodx\scripting"
New-Item -ItemType Directory -Force "$B\$out" | Out-Null
foreach ($f in $files) {
  $n=[IO.Path]::GetFileNameWithoutExtension($f)
  $r = & "$S\amxxpc.exe" "$B\src\$f" "-i$B\src\include" "-i$S\include" "-o$B\$out\$n.amxx" 2>&1
  $last = ($r | Select-String -Pattern 'error|Done|Could not' | Select-Object -Last 4) -join ' / '
  "$n : $last"
}
