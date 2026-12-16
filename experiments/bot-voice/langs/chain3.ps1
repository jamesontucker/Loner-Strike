# chain3.ps1: once design.py is done (waits at most 7 h): distinctness, the after/cast checks, the casts' made-ahead
# lines, pack 2d, the listening page. One GPU job at a time.
. F:\ls-tts\env.ps1
$r='S:\ls-agents\voicelangs2'
Set-Location $r
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$py='F:\ls-tts\venv\Scripts\python.exe'
$end=(Get-Date).AddHours(7)
function design_done { $s=Get-Content "$r\design.log" -Encoding utf8; $i=($s | Select-String '^=== start' | Select-Object -Last 1).LineNumber; [bool]($s[$i..($s.Count)] | Select-String 'DESIGN DONE') }
while(-not (design_done) -and (Get-Date) -lt $end){ Start-Sleep 60 }
if (-not (design_done)) { "design not done by the deadline"; exit 1 }
# (the checks use ls-tts as built from the branch tip: wait for its build, at most 4 h)
$end2=(Get-Date).AddHours(4)
while(-not (Select-String -Path "$r\tbuild.log" -Pattern 'slot released|NO SLOT' -Quiet) -and (Get-Date) -lt $end2){ Start-Sleep 60 }
Get-Content "$r\tbuild.log" | Select-String 'test result|built'
if (-not (Select-String -Path "$r\tbuild.log" -Pattern '^built ' -Quiet)) { "ls-tts wasn't built"; exit 1 }
"=== distinct $(Get-Date -f HH:mm:ss)"; & $py -u distinct.py
"=== mkjobs $(Get-Date -f HH:mm:ss)"; & $py -u mkjobs.py
foreach($k in 'after','cast'){
  if (Test-Path "$r\STOP") { "STOP"; exit }
  "=== $k $(Get-Date -f HH:mm:ss)"
  & $py -u evalsay.py "$r\jobs_$k.json" "$r\res_$k.json" 2>&1 | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|Error|never got|giving up' | %{"$_"}
}
"=== natlines $(Get-Date -f HH:mm:ss)"; & $py -u natlines.py 2>&1 | Select -First 4
if (Test-Path "$r\STOP") { "STOP"; exit }
"=== pack lines $(Get-Date -f HH:mm:ss)"
# (two ls-tts on the card at once, 4 takes a line: the made-ahead lines are ~9,000 clips)
& $py -c "import json; J=json.load(open('jobs_pack.json',encoding='utf-8')); jobs=J['jobs']; [json.dump(dict(J, jobs=jobs[i::2], port=51995+i, takes=4, worker=i), open(f'jobs_pack{i}.json','w',encoding='utf-8'), ensure_ascii=False) for i in (0,1)]"
$w1 = Start-Process -PassThru -WindowStyle Hidden -FilePath $py -ArgumentList '-u','evalsay.py',"$r\jobs_pack1.json","$r\res_pack1.json" -RedirectStandardOutput "$r\pack1.out" -RedirectStandardError "$r\pack1.err"
Start-Sleep 20
& $py -u evalsay.py "$r\jobs_pack0.json" "$r\res_pack0.json" 2>&1 | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|Error|never got|giving up' | %{"$_"}
$w1.WaitForExit(4*3600*1000) | Out-Null
Get-Content "$r\pack1.out" | Select-String -Pattern 'jobs to do|ready|SAY DONE' | %{"worker 1: $_"}
"=== pack2d $(Get-Date -f HH:mm:ss)"; & $py -u pack2d.py "$r\gm_botvoice-2d.zip"
"=== page $(Get-Date -f HH:mm:ss)"; & $py -u mkpage.py "$r\page"
"=== chain3 done $(Get-Date -f HH:mm:ss)"
