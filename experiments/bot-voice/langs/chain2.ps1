# chain2.ps1: after chain1 (waits for it, at most 2 h): the place-name experiment's second round, then the casts'
# design + bakes (design.py), one GPU job at a time
. F:\ls-tts\env.ps1
$r='S:\ls-agents\voicelangs2'
Set-Location $r
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$py='F:\ls-tts\venv\Scripts\python.exe'
$end=(Get-Date).AddHours(2)
while(-not (Select-String -Path "$r\chain1.log" -Pattern 'chain1 done' -Quiet) -and (Get-Date) -lt $end){ Start-Sleep 20 }
"=== callx2 $(Get-Date -f HH:mm:ss)"
& $py -u callx.py round2
& $py -u evalsay.py "$r\jobs_callx2.json" "$r\res_callx2.json" 2>&1 | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|Error|never got|giving up' | %{"$_"}
if (Test-Path "$r\STOP") { "STOP"; exit }
"=== design $(Get-Date -f HH:mm:ss)"
cmd /c "$py -u design.py >> $r\design.log 2>&1"
"=== chain2 done $(Get-Date -f HH:mm:ss)"
