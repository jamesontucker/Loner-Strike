# dstart8.ps1 <name> <command line>: dstart.ps1 for voices8: detached (WMI: no window, outlives ssh), output to <name>.log
param([string]$name,[string]$cmdline)
$r='F:\ls-dev\voices8'
$c="cmd /c `"set HF_HOME=$r\hf&& set HF_HUB_OFFLINE=1&& set PYTHONUTF8=1&& set TMP=$r\tmp&& set TEMP=$r\tmp&& set V8_W=F:/ls-dev/voices8&& $cmdline > $r\$name.log 2>&1`""
$p = Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{CommandLine=$c;CurrentDirectory=$r}
Start-Sleep 1
try { (Get-Process -Id $p.ProcessId).PriorityClass='BelowNormal' } catch {}
"pid $($p.ProcessId) rv $($p.ReturnValue)"
