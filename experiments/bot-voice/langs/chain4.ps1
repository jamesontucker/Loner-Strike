# chain4.ps1: the casts' made-ahead lines (natlines.py whole, then two ls-tts workers), pack 2d, the listening page
. F:\ls-tts\env.ps1
$r='S:\ls-agents\voicelangs2'
Set-Location $r
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$py='F:\ls-tts\venv\Scripts\python.exe'
"=== natlines $(Get-Date -f HH:mm:ss)"
# (its whole output to a file: cutting a pipe short stops python before it writes the jobs)
cmd /c "$py -u natlines.py > $r\natlines.out 2>&1"
Get-Content "$r\natlines.out" | Select-String 'new lines|pack jobs|Traceback|Error'
"=== pack lines $(Get-Date -f HH:mm:ss)"
& $py -c "import json; J=json.load(open('jobs_pack.json',encoding='utf-8')); jobs=J['jobs']; [json.dump(dict(J, jobs=jobs[i::2], port=51995+i, takes=4, worker=i), open(f'jobs_pack{i}.json','w',encoding='utf-8'), ensure_ascii=False) for i in (0,1)]; print(len(jobs), 'jobs')"
$w1 = Start-Process -PassThru -WindowStyle Hidden -FilePath $py -ArgumentList '-u','evalsay.py',"$r\jobs_pack1.json","$r\res_pack1.json" -RedirectStandardOutput "$r\pack1.out" -RedirectStandardError "$r\pack1.err"
Start-Sleep 20
cmd /c "$py -u evalsay.py $r\jobs_pack0.json $r\res_pack0.json > $r\pack0.out 2>&1"
Get-Content "$r\pack0.out" | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|never got|giving up'
$w1.WaitForExit(5*3600*1000) | Out-Null
Get-Content "$r\pack1.out" | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback' | %{"worker 1: $_"}
"=== pack2d $(Get-Date -f HH:mm:ss)"; cmd /c "$py -u pack2d.py $r\gm_botvoice-2d.zip 2>&1"
"=== page $(Get-Date -f HH:mm:ss)"; cmd /c "$py -u mkpage.py $r\page 2>&1"
"=== chain4 done $(Get-Date -f HH:mm:ss)"
