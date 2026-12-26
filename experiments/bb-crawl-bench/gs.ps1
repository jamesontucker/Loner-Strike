param([string]$srv='srv2',[string]$pat='round over')
$L="$(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })\$srv\cstrike\addons\amxmodx\logs"
Get-ChildItem $L -Filter L*.log | Sort LastWriteTime | ForEach-Object { Select-String -Path $_.FullName -Pattern $pat | ForEach-Object Line }
