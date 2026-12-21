# vrchain.ps1: the 2.0 voice remake's GPU chain (S:\ls-agents\voiceremake). Runs the steps of steps.txt in order, each
# again until it says it's done (the steps are resumable), and steps aside for others:
#   - the owner's game (hl.exe from steamapps), F:\gpu-want (someone else's), F:\gpu-lock (someone else's): the running
#     step exits by itself within a batch (YIELD_EXIT: off the card completely), the chain waits until all are gone.
#   - S:\ls-agents\voiceremake\STOP: the step stops at its next batch, the chain ends.
# steps.txt: "name|script.py args|ENV=v;ENV2=v|regex its log says when it's done" (re-read every round: steps can be
# added while it runs). A finished step leaves done\<name>.
$W = 'S:\ls-agents\voiceremake'
. F:\ls-tts\env.ps1
[Diagnostics.Process]::GetCurrentProcess().PriorityClass = 'BelowNormal'
$env:VR_W = 'S:/ls-agents/voiceremake'; $env:YIELD_EXIT = '1'
$log = "$W\vrchain.log"
function L($m) { "$(Get-Date -f 'yyyy-MM-dd HH:mm:ss') $m" | Out-File -Append -Encoding utf8 $log }
function Blocked {
    $g = Get-Process hl -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.ToLower().Contains('steamapps') }
    if ($g) { return 'owner game' }
    if (Test-Path F:\gpu-want) { $t = (Get-Content F:\gpu-want -Raw -ErrorAction SilentlyContinue); if ($t -notmatch 'voiceremake') { return "gpu-want: $t".Trim() } }
    if (Test-Path F:\gpu-lock) { $t = (Get-Content F:\gpu-lock -Raw -ErrorAction SilentlyContinue); if ($t -notmatch 'voiceremake') { return "gpu-lock: $t".Trim() } }
    return $null
}
New-Item -ItemType Directory -Force "$W\done" | Out-Null
L "=== chain start pid $PID"
$deadline = (Get-Date).AddHours(30); $fails = @{}
while ((Get-Date) -lt $deadline) {
    if (Test-Path "$W\STOP") { L 'STOP file: chain ends'; break }
    $steps = Get-Content "$W\steps.txt" -Encoding utf8 | Where-Object { $_.Trim() -and -not $_.StartsWith('#') }
    $next = $null
    foreach ($s in $steps) { $n = $s.Split('|')[0]; if (-not (Test-Path "$W\done\$n")) { $next = $s; break } }
    if (-not $next) { L 'all steps done: chain ends'; break }
    $f = $next.Split('|'); $name = $f[0]; $cmd = $f[1]; $envs = $f[2]; $doneRe = $f[3]
    # wait until clear (at most 4 h a wait; the chain's own deadline above)
    $t0 = Get-Date; $why = Blocked; $said = ''
    while ($why) {
        if ($why -ne $said) { L "waiting: $why"; $said = $why }
        if (((Get-Date) - $t0).TotalHours -gt 4) { L "gave up waiting 4 h: $why"; exit 2 }
        if (Test-Path "$W\STOP") { break }
        Start-Sleep 20; $why = Blocked
    }
    if ($said) { L 'clear' }
    if (Test-Path "$W\STOP") { continue }
    $runs = [int](Get-Content "$W\done\$name.runs" -ErrorAction SilentlyContinue) + 1; Set-Content "$W\done\$name.runs" $runs
    if ($runs -gt 40) { L "step $name ran 40 times without finishing: chain ends"; exit 3 }
    foreach ($e in ($envs.Split(';') | Where-Object { $_ })) { $k, $v = $e.Split('=', 2); Set-Item "env:$k" $v }
    $slog = "$W\$name.log"; $start = (Get-Item $slog -ErrorAction SilentlyContinue).Length; if (-not $start) { $start = 0 }
    L "run $runs of $name : $cmd"
    "=== start $(Get-Date -f 'yyyy-MM-dd HH:mm:ss') $cmd" | Out-File -Append -Encoding utf8 $slog
    cmd /c "F:\ls-tts\venv\Scripts\python.exe -u $W\$cmd >> $slog 2>&1"
    $rc = $LASTEXITCODE
    # (the step's process is gone: its lock, if it left one (killed, crashed), goes too; only ours)
    $lk = Get-Content F:\gpu-lock -Raw -ErrorAction SilentlyContinue
    if ($lk -and $lk -match 'voiceremake') { Remove-Item F:\gpu-lock -ErrorAction SilentlyContinue; L 'released our gpu-lock' }
    "=== end $(Get-Date -f 'yyyy-MM-dd HH:mm:ss') exit $rc" | Out-File -Append -Encoding utf8 $slog
    foreach ($e in ($envs.Split(';') | Where-Object { $_ })) { $k = $e.Split('=', 2)[0]; Remove-Item "env:$k" -ErrorAction SilentlyContinue }
    $fs = [IO.File]::Open($slog, 'Open', 'Read', 'ReadWrite'); $fs.Seek($start, 'Begin') | Out-Null
    $tail = (New-Object IO.StreamReader($fs, [Text.Encoding]::UTF8)).ReadToEnd(); $fs.Close()
    if ($tail -match $doneRe) { L "step $name done (exit $rc)"; Set-Content "$W\done\$name" (Get-Date -f s) }
    elseif ($tail -match 'yielding|STOP') { L "step $name stepped aside (exit $rc)"; Start-Sleep 30 }
    else {
        $fails[$name] = 1 + [int]$fails[$name]; L "step $name FAILED (exit $rc), $($fails[$name]) of 3"
        if ($fails[$name] -ge 3) { L "step $name failed 3 times: chain ends"; exit 4 }
        Start-Sleep 60
    }
}
L '=== chain end'
