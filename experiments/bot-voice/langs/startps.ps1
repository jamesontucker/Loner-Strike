# startps.ps1 <script.ps1>: a voicelangs2 PowerShell job detached (WMI: no window, outlives ssh); output to <script>.log
param([string]$script)
$r='S:\ls-agents\voicelangs2'
$log="$r\$([IO.Path]::GetFileNameWithoutExtension($script)).log"
$c="cmd /c powershell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File $r\$script > $log 2>&1"
Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{CommandLine=$c;CurrentDirectory=$r} | Select-Object ProcessId,ReturnValue | Format-List
