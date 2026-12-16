# apptest.ps1 [filters]: take a cargo build slot (wait up to 2 h), run the app's tests (src-tauri) from the repo copy
# S:\ls-agents\voicelangs2\repo (-j 2), then the ignored MCP route coverage test, release the slot. Log: apptest.log
param([string]$filters='botvoice mcp:: voice::')
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$r='S:\ls-agents\voicelangs2'
$slot=$null; $end=(Get-Date).AddHours(2)
while(-not $slot -and (Get-Date) -lt $end){
  foreach($n in 'slot1','slot2'){ try { New-Item -ItemType Directory "F:\ls-buildslots\$n" -ErrorAction Stop | Out-Null; "voicelangs2 agent (app tests) $(Get-Date -f 'yyyy-MM-dd HH:mm')" | Out-File "F:\ls-buildslots\$n\owner.txt"; $slot=$n; break } catch {} }
  if(-not $slot){ Start-Sleep 60 }
}
if(-not $slot){ "NO SLOT in 2 h"; exit 1 }
"slot $slot taken $(Get-Date -f HH:mm)"
try {
  $env:CARGO_TARGET_DIR="$r\rt"; $env:CARGO_BUILD_JOBS="2"
  Set-Location "$r\repo\app\src-tauri"
  foreach($f in ($filters -split ' ')){
    "--- $f $(Get-Date -f HH:mm)"
    cmd /c "cargo test -j 2 -- $f 2>&1" | Select-String -Pattern 'test result|FAILED|panicked|^error|warning: unused|^test .* \.\.\. (FAILED|ignored)|failures:|left:|right:' | Select -Last 40 | %{"$_"}
  }
  "--- ignored coverage $(Get-Date -f HH:mm)"
  cmd /c "cargo test -j 2 -- --ignored mcp_route_coverage 2>&1" | Select-String -Pattern 'test result|FAILED|panicked|^error' | %{"$_"}
} finally { Remove-Item -Recurse -Force "F:\ls-buildslots\$slot"; "slot released $(Get-Date -f HH:mm)" }
