# vrstart.ps1: vrchain.ps1 detached (WMI: no window, outlives the ssh session); prints the pid
$c = "powershell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File S:\ls-agents\voiceremake\vrchain.ps1"
Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{CommandLine=$c;CurrentDirectory='S:\ls-agents\voiceremake'} | Select-Object ProcessId,ReturnValue | Format-List
