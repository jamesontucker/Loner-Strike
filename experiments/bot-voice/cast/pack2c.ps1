# pack2c.ps1: voice pack 2c on this PC's card (pack2c.py: ez and brb from other input text). Waits for F:\gpu-lock to be
# free for 10 minutes in a row (never asks the holder to yield: no F:\gpu-want, no NEED_GPU), 5 GB of the card free and
# no user game; gives the card back on someone else's F:\gpu-want or the user's game between voices; resumes; gives up
# after 8 h. Starts from the 2b takes (copied once).
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$o='S:\ls-agents\voicefix'; $C="$o\pack2c"; $m='S:\ls-agents\voices\conv\models'; $src="$o\appdir\bot-voices\pack-1\gm_botvoice"
$tag='voice pack 2c agent'
$log="$C\run.log"
if (-not (Test-Path "$C\gm_botvoice\dad")) { robocopy "$o\pack2b\gm_botvoice" "$C\gm_botvoice" *.lsv /E /MT:8 /NFL /NDL /NJH /NJS /NP | Out-Null; "copied 2b takes $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log }
function game { Get-Process hl -ea 0 | ?{ $_.Path -like '*steamapps*' } }
function vfree { [int]((nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits) | select -First 1) }
function freeNow { -not (Test-Path F:\gpu-lock) -and -not (Test-Path F:\gpu-want) -and -not (game) }
"waiting $(Get-Date -f 'yyyy-MM-dd HH:mm')" | Out-File -Append -Encoding utf8 $log
$deadline=(Get-Date).AddHours(8)
$done=$false
while(-not $done -and (Get-Date) -lt $deadline){
  $got=$false; $freeSince=$null
  while(-not $got -and (Get-Date) -lt $deadline){
    if (freeNow) { if (-not $freeSince) { $freeSince=Get-Date } } else { $freeSince=$null }
    if ($freeSince -and ((Get-Date) - $freeSince).TotalMinutes -ge 10 -and (vfree) -ge 5000) {
      try { $f=[IO.File]::Open('F:\gpu-lock','CreateNew','Write'); $by=[Text.Encoding]::UTF8.GetBytes("$tag (ez/brb remakes for voice pack 2c, ~30 min; gives it back on F:\gpu-want between voices), $(Get-Date -f 'yyyy-MM-dd HH:mm')"); $f.Write($by,0,$by.Length); $f.Close(); $got=$true } catch {}
    }
    if(-not $got){ Start-Sleep 60 }
  }
  if(-not $got){ "GAVE UP: no GPU in 8 h" | Out-File -Append -Encoding utf8 $log; break }
  "lock $(Get-Date -f HH:mm) free $(vfree) MB" | Out-File -Append -Encoding utf8 $log
  $rc=1
  try {
    $p = Start-Process -PassThru -NoNewWindow -FilePath "$o\repo\app\tts-agent\target\release\ls-tts-vk.exe" -ArgumentList "--talker $m\qwen-talker-1.7b-customvoice-Q8_0.gguf --codec $m\qwen-tokenizer-12hz-Q8_0.gguf --voices $src --port 27250 --takes 2 --wait 20000" -RedirectStandardOutput "$C\tts.out" -RedirectStandardError "$C\tts.err"
    $t=(Get-Date).AddMinutes(4); while(-not (Select-String "$C\tts.out" -Pattern 'ready' -Quiet -ea 0) -and (Get-Date) -lt $t){ Start-Sleep 3 }
    $env:PYTHONUTF8="1"
    cmd /c "F:\ls-tts\venv\Scripts\python.exe $C\pack2c.py $src $o\pack2b\gm_botvoice $C\gm_botvoice 27250 >> $C\py.log 2>&1"
    $rc=$LASTEXITCODE
    Stop-Process -Id $p.Id -Force -ea 0
  } finally { if((Get-Content F:\gpu-lock -ea 0) -match $tag){ Remove-Item F:\gpu-lock }; "lock released $(Get-Date -f HH:mm) rc $rc" | Out-File -Append -Encoding utf8 $log }
  if($rc -eq 0){
    "TAKES DONE $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log
    cmd /c "F:\ls-tts\venv\Scripts\python.exe $C\pack2zip.py $src $C\gm_botvoice $C\gm_botvoice-2c.zip >> $C\py.log 2>&1"
    "ZIPPED $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log
    $done=$true
  } elseif($rc -ne 75){ "pack2c.py failed rc $rc" | Out-File -Append -Encoding utf8 $log; break }
}
"END $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log
