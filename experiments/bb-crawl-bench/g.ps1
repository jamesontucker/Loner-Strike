param([string]$which='bbt',[string]$pat='.',[int]$n=40)
$D = $(if ($env:BB_BENCH) { $env:BB_BENCH } else { 'C:\bb-bench' })
$L = "$D\srv\cstrike\addons\amxmodx\logs"
if($which -eq 'bbt'){ $f="$L\bbt.log" } elseif($which -eq 'con'){ $f="$D\srv\qconsole.log" } else { $f=(Get-ChildItem $L -Filter L*.log | Sort LastWriteTime | Select -Last 1).FullName }
Select-String -Path $f -Pattern $pat | Select -Last $n | ForEach-Object { $l=$_.Line; if($l.Length -gt 25 -and $l.StartsWith('L ')){ $l.Substring(25) } else { $l } }
