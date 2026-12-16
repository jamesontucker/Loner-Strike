# chain4.ps1: the casts' made-ahead lines (natlines.py whole, then ls-tts), pack 2d, the listening page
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
# (one ls-tts on the card: the installed app's services hold ~4 GB of it, two workers spilled into system memory)
cmd /c "$py -u evalsay.py $r\jobs_pack.json $r\res_pack.json > $r\pack0.out 2>&1"
Get-Content "$r\pack0.out" | Select-String -Pattern 'jobs to do|ready|SAY DONE|Traceback|never got|giving up'
"=== pack2d $(Get-Date -f HH:mm:ss)"; cmd /c "$py -u pack2d.py $r\gm_botvoice-2d.zip 2>&1"
"=== page $(Get-Date -f HH:mm:ss)"; cmd /c "$py -u mkpage.py $r\page 2>&1"
"=== chain4 done $(Get-Date -f HH:mm:ss)"
