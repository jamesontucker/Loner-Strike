param([int]$port=27491,[int]$secs=3000)
$D=$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$py = (Get-Command python).Source
$cl = "cmd.exe /c `"`"$py`" -u `"$D\standin.py`" $port Tester --secs $secs --script `"2:jointeam 2;2.5:joinclass 5`" > `"$D\standin.out`" 2>&1`""
$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cl; CurrentDirectory = $D }
$r.ProcessId | Set-Content "$D\standin.pid"
"standin $($r.ProcessId) rc $($r.ReturnValue)"
