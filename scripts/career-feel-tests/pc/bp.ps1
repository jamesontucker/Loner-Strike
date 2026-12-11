param([string]$names)
$s='F:\ls-dev\tsrv\zz-upd\cstrike\addons\amxmodx\scripting'
New-Item -ItemType Directory -Force F:\ls-feelp\out | Out-Null
foreach ($n in $names.Split(',')) {
  Push-Location F:\ls-feelp\src
  $o = & "$s\amxxpc.exe" "$n.sma" "-iF:\ls-feelp\src\include" "-i$s\include" "-oF:\ls-feelp\out\$n.amxx" 2>&1
  Pop-Location
  "$n : " + (($o | Select-String -Pattern 'error|warning|Done' ) -join "`n")
}
