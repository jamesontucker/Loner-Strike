# start.ps1 <script.py> [args]: run.ps1 detached (WMI: no window, outlives the ssh session); prints the pid
param([string]$script,[string]$a1='',[string]$a2='',[string]$a3='',[string]$a4='')
$c="powershell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File S:\ls-agents\voicelangs2\run.ps1 $script $a1 $a2 $a3 $a4"
Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{CommandLine=$c;CurrentDirectory='S:\ls-agents\voicelangs2'} | Select-Object ProcessId,ReturnValue | Format-List
