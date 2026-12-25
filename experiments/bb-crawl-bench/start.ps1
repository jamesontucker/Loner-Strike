param([string]$map='bb_aztec',[int]$port=27491)
$D=$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$pidf="$D\srv.pid"
if(Test-Path $pidf){ $old=Get-Content $pidf; if(Get-Process -Id $old -EA SilentlyContinue){ "already running $old"; exit } }
$cl="`"$D\srv\hlds.exe`" -console -condebug -game cstrike -nomaster -insecure +sv_lan 1 +ip 127.0.0.1 +port $port +maxplayers 16 +log on +map $map"
$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cl; CurrentDirectory = "$D\srv" }
$r.ProcessId | Set-Content $pidf
try { (Get-Process -Id $r.ProcessId).PriorityClass='BelowNormal' } catch {}
"started $($r.ProcessId) rc $($r.ReturnValue)"
