# chain6.ps1: after chain5 (waits at most 2 h): the made-ahead lines again for the ones that failed or weren't reached
# (ls-tts crashed: the card's driver lost the device), then pack 2d
. F:\ls-tts\env.ps1
$r='S:\ls-agents\voicelangs2'
Set-Location $r
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$py='F:\ls-tts\venv\Scripts\python.exe'
$end=(Get-Date).AddHours(2)
while(-not (Select-String -Path "$r\chain5.log" -Pattern 'chain5 done' -Quiet) -and (Get-Date) -lt $end){ Start-Sleep 30 }
"=== pack lines again $(Get-Date -f HH:mm:ss)"
& $py -c "import json; R=json.load(open('res_pack.json',encoding='utf-8')); K={k:v for k,v in R.items() if v.get('ok')}; json.dump(K, open('res_pack.json','w',encoding='utf-8'), ensure_ascii=False, indent=1); print(len(K), 'kept of', len(R))"
cmd /c "$py -u evalsay.py $r\jobs_pack.json $r\res_pack.json > $r\pack2.out 2>&1"
Get-Content "$r\pack2.out" | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|went away'
"=== pack2d $(Get-Date -f HH:mm:ss)"; cmd /c "$py -u pack2d.py $r\gm_botvoice-2d.zip 2>&1"
"=== chain6 done $(Get-Date -f HH:mm:ss)"
