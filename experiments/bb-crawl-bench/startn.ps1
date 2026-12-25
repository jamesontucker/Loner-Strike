param([int]$n=1,[string]$map='bb_aztec')
$D=$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$name = if($n -eq 1){'srv'}else{"srv$n"}
$port = 27490 + $n
$pidf="$D\$name.pid"
if(Test-Path $pidf){ $old=Get-Content $pidf; if(Get-Process -Id $old -EA SilentlyContinue){ "already running $old"; exit } }
$cl="`"$D\$name\hlds.exe`" -console -condebug -game cstrike -nomaster -insecure +sv_lan 1 +ip 127.0.0.1 +port $port +maxplayers 16 +log on +map $map"
$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cl; CurrentDirectory = "$D\$name" }
$r.ProcessId | Set-Content $pidf
try { (Get-Process -Id $r.ProcessId).PriorityClass='BelowNormal' } catch {}
"started $name $($r.ProcessId)"
