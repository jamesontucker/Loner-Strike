# run.ps1 <script.py> [args]: one voicelangs2 job, detached from ssh by start.ps1; python's output to <script>.log
param([string]$script,[string]$a1='',[string]$a2='',[string]$a3='',[string]$a4='')
. F:\ls-tts\env.ps1
[Diagnostics.Process]::GetCurrentProcess().PriorityClass='BelowNormal'
$log="S:\ls-agents\voicelangs2\$([IO.Path]::GetFileNameWithoutExtension($script)).log"
"=== start $(Get-Date -f 'yyyy-MM-dd HH:mm:ss') $script $a1 $a2 $a3 $a4" | Out-File -Append -Encoding utf8 $log
cmd /c "F:\ls-tts\venv\Scripts\python.exe -u S:\ls-agents\voicelangs2\$script $a1 $a2 $a3 $a4 >> $log 2>&1"
"=== end $(Get-Date -f 'yyyy-MM-dd HH:mm:ss') exit $LASTEXITCODE" | Out-File -Append -Encoding utf8 $log
