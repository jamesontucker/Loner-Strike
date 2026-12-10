# vchain.ps1: the voice steps in order, each re-run (gpurun waits for the lock/game/memory) until its log says DONE;
# a halt (game, gpu-want, memory, STOP) waits 3 min before trying again so the other job can take the card
$steps=@(@('phase3w.py','p3w.log','PHASE3W DONE',''),@('phase3w.py','p3r.log','PHASE3R DONE','retry'),@('phase4w.py','p4w.log','PHASE4W DONE',''),@('phase5w.py','p5w.log','PHASE5W DONE',''),@('phase3w.py','p3m.log','PHASE3M DONE','men'),@('phase3w.py','p3mr.log','PHASE3MR DONE','menretry'),@('phase4w.py','p4m.log','PHASE4W DONE',''),@('phase5w.py','p5m.log','PHASE5W DONE',''),@('phase5fill.py','p5f.log','PHASE5F DONE',''),@('pack.py','pack.log',' clips ',''))
function done($l,$p){ (Test-Path "F:\ls-tts\$l") -and (Select-String -Path "F:\ls-tts\$l" -Pattern $p -SimpleMatch -Quiet) }
foreach($s in $steps){
  while(-not (done $s[1] $s[2])){
    if(Test-Path F:\ls-tts\STOP){ "STOP file: chain ends $(Get-Date -f HH:mm)" | Out-File -Append F:\ls-tts\vchain.log; exit }
    "start $($s[0]) $(Get-Date -f HH:mm)" | Out-File -Append F:\ls-tts\vchain.log
    & F:\ls-tts\gpurun.ps1 $s[0] $s[3] *>> "F:\ls-tts\$($s[1])"
    if(-not (done $s[1] $s[2])){
      if(done $s[1] 'Traceback'){ "error in $($s[0]): chain ends $(Get-Date -f HH:mm)" | Out-File -Append F:\ls-tts\vchain.log; exit }
      Start-Sleep 180 }
  }
}
"chain done $(Get-Date -f HH:mm)" | Out-File -Append F:\ls-tts\vchain.log
