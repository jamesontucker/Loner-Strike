param([string]$list)
$u = Get-Process hl -EA 0 | Where-Object { $_.Path -notlike 'F:\ls-feelp*' }
if ($u) { 'user hl.exe is open: not now'; exit }
Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{CommandLine="cmd /c start /belownormal /b F:\ls-feelp\seq.cmd $list"; CurrentDirectory='F:\ls-feelp'} | ForEach-Object { "pid $($_.ProcessId) rc $($_.ReturnValue)" }
