# pack2b.ps1: voice pack 2b on this PC's card (pack2b.py: a second Whisper over every pack-2 take, remakes of what
# fails), with F:\gpu-lock taken the agreed way and given back whenever someone asks (F:\gpu-want) or the user plays;
# resumes where it stopped; 6 h deadline. Needs 5 GB of the card free (the user's own app keeps its share: left alone).
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$o='S:\ls-agents\voicefix'; $B="$o\pack2b"; $m='S:\ls-agents\voices\conv\models'; $src="$o\appdir\bot-voices\pack-1\gm_botvoice"
$tag='voice pack 2b agent'
New-Item -ItemType Directory -Force "$B\gm_botvoice" | Out-Null
$log="$B\run.log"
function game { Get-Process hl -ea 0 | ?{ $_.Path -like '*steamapps*' } }
function vfree { [int]((nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits) | select -First 1) }
$deadline=(Get-Date).AddHours(6)
while((Get-Date) -lt $deadline){
  $got=$false
  while(-not $got -and (Get-Date) -lt $deadline){
    $othersWant = (Test-Path F:\gpu-want) -and -not ((Get-Content F:\gpu-want -ea 0) -match $tag)
    if(-not (Test-Path F:\gpu-lock) -and -not $othersWant -and (vfree) -ge 5000 -and -not (game)){
      try { $f=[IO.File]::Open('F:\gpu-lock','CreateNew','Write'); $by=[Text.Encoding]::UTF8.GetBytes("$tag (second-Whisper check + remakes of pack 2; gives it back on F:\gpu-want between voices), $(Get-Date -f 'yyyy-MM-dd HH:mm')"); $f.Write($by,0,$by.Length); $f.Close(); $got=$true } catch {}
    }
    if(-not $got){ Start-Sleep 60 }
  }
  if(-not $got){ "NO GPU before the deadline" | Out-File -Append -Encoding utf8 $log; break }
  "lock $(Get-Date -f HH:mm) free $(vfree) MB" | Out-File -Append -Encoding utf8 $log
  $rc=1
  try {
    $p = Start-Process -PassThru -NoNewWindow -FilePath "$o\repo\app\tts-agent\target\release\ls-tts-vk.exe" -ArgumentList "--talker $m\qwen-talker-1.7b-customvoice-Q8_0.gguf --codec $m\qwen-tokenizer-12hz-Q8_0.gguf --voices $src --port 27249 --takes 2 --wait 20000" -RedirectStandardOutput "$B\tts.out" -RedirectStandardError "$B\tts.err"
    $t=(Get-Date).AddMinutes(4); while(-not (Select-String "$B\tts.out" -Pattern 'ready' -Quiet -ea 0) -and (Get-Date) -lt $t){ Start-Sleep 3 }
    $env:PYTHONUTF8="1"
    cmd /c "F:\ls-tts\venv\Scripts\python.exe $B\pack2b.py $src $o\pack2\gm_botvoice $B\gm_botvoice 27249 >> $B\py.log 2>&1"
    $rc=$LASTEXITCODE
    Stop-Process -Id $p.Id -Force -ea 0
  } finally { if((Get-Content F:\gpu-lock -ea 0) -match $tag){ Remove-Item F:\gpu-lock }; "lock released $(Get-Date -f HH:mm) rc $rc" | Out-File -Append -Encoding utf8 $log }
  if($rc -eq 0){
    "TAKES DONE $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log
    cmd /c "F:\ls-tts\venv\Scripts\python.exe $B\pack2zip.py $src $B\gm_botvoice $B\gm_botvoice-2b.zip >> $B\py.log 2>&1"
    "ZIPPED $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log
    break
  }
  if($rc -ne 75){ "pack2b.py failed rc $rc" | Out-File -Append -Encoding utf8 $log; break }
  Start-Sleep 600
}
"END $(Get-Date -f HH:mm)" | Out-File -Append -Encoding utf8 $log
