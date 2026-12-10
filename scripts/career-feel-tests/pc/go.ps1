param([string]$q)
$u = Get-Process hl -EA 0 | Where-Object { $_.Path -notlike 'F:\ls-feelp*' }
if ($u) { 'user hl.exe is open: not now'; exit }
Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{CommandLine="cmd /c start /belownormal /b C:\Users\Jameson\AppData\Local\Programs\Python\Python310\python.exe -I -B F:\ls-feelp\feelrun.py F:\ls-feelp\$q"; CurrentDirectory='F:\ls-feelp'} | ForEach-Object { "pid $($_.ProcessId) rc $($_.ReturnValue)" }
