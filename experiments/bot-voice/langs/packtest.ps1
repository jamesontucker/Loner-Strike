# packtest.ps1: a build slot (wait up to 2 h), the app's botvoice tests and the ignored built-pack test on
# gm_botvoice-2d.zip (LS_PACK_ZIP: unpacks through the app's extractor, pinned sha and size, plugin limits)
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$r='S:\ls-agents\voicelangs2'
$slot=$null; $end=(Get-Date).AddHours(2)
while(-not $slot -and (Get-Date) -lt $end){
  foreach($n in 'slot1','slot2'){ try { New-Item -ItemType Directory "F:\ls-buildslots\$n" -ErrorAction Stop | Out-Null; "voicelangs2 agent (pack 2d tests) $(Get-Date -f 'yyyy-MM-dd HH:mm')" | Out-File "F:\ls-buildslots\$n\owner.txt"; $slot=$n; break } catch {} }
  if(-not $slot){ Start-Sleep 60 }
}
if(-not $slot){ "NO SLOT in 2 h"; exit 1 }
"slot $slot taken $(Get-Date -f HH:mm)"
try {
  $env:CARGO_TARGET_DIR="$r\rt"; $env:CARGO_BUILD_JOBS="2"
  Set-Location "$r\repo\app\src-tauri"
  cmd /c "cargo test -j 2 -- botvoice 2>&1" | Select-String -Pattern 'test result|FAILED|panicked|^error|left:|right:' | %{"$_"}
  $env:LS_PACK_ZIP="$r\gm_botvoice-2d.zip"
  cmd /c "cargo test -j 2 -- --ignored the_built_pack_unpacks 2>&1" | Select-String -Pattern 'test result|FAILED|panicked|^error|left:|right:|ok$' | %{"$_"}
} finally { Remove-Item -Recurse -Force "F:\ls-buildslots\$slot"; "slot released $(Get-Date -f HH:mm)" }
