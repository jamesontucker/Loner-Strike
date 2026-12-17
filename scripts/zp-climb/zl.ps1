# zl.ps1 <queue.json> [server dir] [port]: start zr.py detached (it outlives the ssh session), below normal from its own Popen
param([string]$q, [string]$srv = "srv", [int]$port = 27661)
$py = (Get-Command python).Source
Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{CommandLine="$py S:\ls-agents\zpclimb\zr.py S:\ls-agents\zpclimb\$q $srv $port"; CurrentDirectory='S:\ls-agents\zpclimb'} | ForEach-Object { "zr pid $($_.ProcessId) rc $($_.ReturnValue)" }
