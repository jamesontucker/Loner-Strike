# chain5.ps1: after chain4 (waits at most 4 h): the after set again with the final ls-tts (the branch tip's build), the
# same checks, then the listening page from it
. F:\ls-tts\env.ps1
$r='S:\ls-agents\voicelangs2'
Set-Location $r
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$py='F:\ls-tts\venv\Scripts\python.exe'
$end=(Get-Date).AddHours(4)
while(-not (Select-String -Path "$r\chain4.log" -Pattern 'chain4 done' -Quiet) -and (Get-Date) -lt $end){ Start-Sleep 60 }
"=== after (final ls-tts) $(Get-Date -f HH:mm:ss)"
Move-Item -Force "$r\res_after.json" "$r\res_after_prebuild.json"
if (Test-Path "$r\out\res_after") { Move-Item -Force "$r\out\res_after" "$r\out\res_after_prebuild" }
& $py -c "import json; J=json.load(open('jobs_after.json',encoding='utf-8')); J['exe']=r'S:/ls-agents/voicelangs2/ls-tts-vk-final.exe'; json.dump(J, open('jobs_after.json','w',encoding='utf-8'), ensure_ascii=False, indent=1)"
cmd /c "$py -u evalsay.py $r\jobs_after.json $r\res_after.json > $r\after2.out 2>&1"
Get-Content "$r\after2.out" | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback'
cmd /c "$py -u rescore.py res_before.json res_after.json res_cast.json res_unsup_before.json 2>&1"
"=== page $(Get-Date -f HH:mm:ss)"; Remove-Item -Recurse -Force "$r\page" -ErrorAction SilentlyContinue; cmd /c "$py -u mkpage.py $r\page 2>&1"
"=== chain5 done $(Get-Date -f HH:mm:ss)"
