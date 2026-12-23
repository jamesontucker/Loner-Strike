# amxc4.ps1: this branch's Loner-Strike plugins (the ones the test server copy runs) compiled with the PC's amxxpc into
# S:\ls-agents\voices4\amxx\out (ingame4.py copies them in)
$r='S:\ls-agents\voices4'; $a='S:\ls-agents\voicelangs2\amxx'
New-Item -ItemType Directory -Force "$r\amxx\out" | Out-Null
Set-Location "$r\src\plugins\scripting"
foreach($n in 'gamemodes','gm_people','gm_atmosphere','gm_humanbots','gm_botfun','gm_pubserver','gm_vip','gm_extras','gm_community','gm_botchat','gm_botping','restmenu','gm_content','gm_botapi','gm_customweapons','gm_classes','gm_tactics','gm_trail','gm_botvoice'){
  $o = & "$a\amxxpc.exe" "$n.sma" "-i$r\src\plugins\scripting\include" "-i$a\include" "-o$r\amxx\out\$n.amxx" 2>&1
  "== $n " + (($o | Select-String -Pattern 'error|Done') -join ' | ')
}
