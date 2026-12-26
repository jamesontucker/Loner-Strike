# restart8.ps1: stops this job's own chain and step (by their command lines: v8chain.py, chain8.cmd, v8*.py under voices8),
# drops F:\gpu-lock only when it names this job, keeps the old log, and starts chain8.cmd again (dstart8.ps1)
$me = 'voices8 (pack 2g bot voices'
Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*v8chain.py*' -or $_.CommandLine -like '*chain8.cmd*' -or ($_.CommandLine -like '*voices8*' -and $_.CommandLine -match '(v8(uz|vc|vox|mtl)|rejudge8)\.py') } | ForEach-Object { "stop $($_.ProcessId) $($_.Name)"; Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
Start-Sleep 3
if ((Test-Path F:\gpu-lock) -and ((Get-Content F:\gpu-lock -Raw) -like "*$me*")) { Remove-Item F:\gpu-lock; 'dropped our gpu-lock' } elseif (Test-Path F:\gpu-lock) { 'gpu-lock is someone else''s: kept' }
$stamp = Get-Date -f 'MMdd-HHmm'
if (Test-Path F:\ls-dev\voices8\chain8.log) { Move-Item F:\ls-dev\voices8\chain8.log "F:\ls-dev\voices8\chain8-$stamp.log" }
& powershell -NoProfile -ExecutionPolicy Bypass -File F:\ls-dev\voices8\dstart8.ps1 chain8 F:\ls-dev\voices8\chain8.cmd
