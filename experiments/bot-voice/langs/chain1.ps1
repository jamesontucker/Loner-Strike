# chain1.ps1: the placename experiment, then today's path (before) for every language and the unspoken ones,
# then this branch on the unspoken ones (refused)
. F:\ls-tts\env.ps1
$r='S:\ls-agents\voicelangs2'
Set-Location $r
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$py='F:\ls-tts\venv\Scripts\python.exe'
foreach($k in 'callx','unsup_after','before','unsup_before'){
  if (Test-Path "$r\STOP") { "STOP"; break }
  "=== $k $(Get-Date -f HH:mm:ss)"
  & $py -u evalsay.py "$r\jobs_$k.json" "$r\res_$k.json" 2>&1 | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|Error|never got|giving up' | %{"$_"}
}
"=== chain1 done $(Get-Date -f HH:mm:ss)"
