param([int]$n=1)
$D=$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$name = if($n -eq 1){'srv'}else{"srv$n"}
$f="$D\$name.pid"
if(Test-Path $f){ $id=[int](Get-Content $f); Get-CimInstance Win32_Process | Where-Object { $_.ParentProcessId -eq $id } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -EA SilentlyContinue }; $p=Get-Process -Id $id -EA SilentlyContinue; if($p){ Stop-Process -Id $id -Force; "stopped $name $id" }; Remove-Item $f }
