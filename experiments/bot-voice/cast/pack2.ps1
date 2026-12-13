# pack2.ps1: the pack 2 takes on this PC's card, with F:\gpu-lock taken the agreed way and given back whenever
# someone asks (F:\gpu-want) or the user plays; resumes where it stopped. Output S:\ls-agents\voicefix\pack2\gm_botvoice
param([string]$Voices = "")
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$o='S:\ls-agents\voicefix'; $D="$o\pack2"; $m='S:\ls-agents\voices\conv\models'; $src="$o\appdir\bot-voices\pack-1\gm_botvoice"
New-Item -ItemType Directory -Force "$D\gm_botvoice" | Out-Null
$log="$D\run.log"
function game { Get-Process hl -ea 0 | ?{ $_.Path -like '*steamapps*' } }
function vram { [int]((nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits) | select -First 1) }
$deadline=(Get-Date).AddHours(20)
while((Get-Date) -lt $deadline){
  # the card free (nobody's lock, under 2 GB in use), no user game, then the lock
  $got=$false
  # (asking the holder to yield, as agreed: F:\gpu-want, ours while we wait; others' wants we leave alone)
  if (-not (Test-Path F:\gpu-want)) { "voicefix agent: voice pack 2 takes (about 2 h, gives the card back between voices when asked), $(Get-Date -f 'yyyy-MM-dd HH:mm')" | Out-File F:\gpu-want }
  while(-not $got -and (Get-Date) -lt $deadline){
    $othersWant = (Test-Path F:\gpu-want) -and -not ((Get-Content F:\gpu-want -ea 0) -match 'voicefix agent')
    if(-not (Test-Path F:\gpu-lock) -and -not $othersWant -and (vram) -lt 2000 -and -not (game)){
      try { $f=[IO.File]::Open('F:\gpu-lock','CreateNew','Write'); $b=[Text.Encoding]::UTF8.GetBytes("voicefix agent (voice pack 2 takes; gives it back on F:\gpu-want between voices), $(Get-Date -f 'yyyy-MM-dd HH:mm')"); $f.Write($b,0,$b.Length); $f.Close(); $got=$true } catch {}
    }
    if(-not $got){ Start-Sleep 60 }
  }
  if ((Get-Content F:\gpu-want -ea 0) -match 'voicefix agent') { Remove-Item F:\gpu-want -ea 0 }
  if(-not $got){ "NO GPU before the deadline" | Out-File -Append $log; break }
  "lock $(Get-Date -f HH:mm)" | Out-File -Append $log
  $rc=1
  try {
    $p = Start-Process -PassThru -NoNewWindow -FilePath "$o\repo\app\tts-agent\target\release\ls-tts-vk.exe" -ArgumentList "--talker $m\qwen-talker-1.7b-customvoice-Q8_0.gguf --codec $m\qwen-tokenizer-12hz-Q8_0.gguf --voices $src --port 27248 --takes 2 --wait 20000" -RedirectStandardOutput "$D\tts.out" -RedirectStandardError "$D\tts.err"
    $t=(Get-Date).AddMinutes(4); while(-not (Select-String "$D\tts.out" -Pattern 'ready' -Quiet -ea 0) -and (Get-Date) -lt $t){ Start-Sleep 3 }
    $env:PYTHONUTF8="1"
    cmd /c "F:\ls-tts\venv\Scripts\python.exe $D\pack2.py $src $D\gm_botvoice 27248 $Voices >> $log 2>&1"
    $rc=$LASTEXITCODE
    Stop-Process -Id $p.Id -Force -ea 0
  } finally { if((Get-Content F:\gpu-lock -ea 0) -match 'voicefix agent'){ Remove-Item F:\gpu-lock }; "lock released $(Get-Date -f HH:mm) rc $rc" | Out-File -Append $log }
  if($rc -eq 0){
    "PACK2 TAKES DONE $(Get-Date -f HH:mm)" | Out-File -Append $log
    if (-not $Voices) { cmd /c "F:\ls-tts\venv\Scripts\python.exe $D\pack2zip.py $src $D\gm_botvoice $D\gm_botvoice-2.zip >> $log 2>&1"; "ZIPPED $(Get-Date -f HH:mm)" | Out-File -Append $log }
    break
  }
  if($rc -ne 75){ "pack2.py failed rc $rc" | Out-File -Append $log; break }
  Start-Sleep 600
}
