# pwtest.ps1: the app UI's Playwright specs for bot voices (and the Career voice box) from the repo copy; npm ci once
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$r='S:\ls-agents\voicelangs2'
Set-Location "$r\repo\app\ui"
if (-not (Test-Path node_modules)) { "--- npm ci $(Get-Date -f HH:mm)"; cmd /c "npm ci --no-audit --no-fund 2>&1" | Select -Last 3 | %{"$_"} }
$env:LS_VITE_PORT="5293"; $env:PLAYWRIGHT_BROWSERS_PATH="S:\ls-agents\voices\pw"; $env:LS_SHOTS="$r\shots"
New-Item -ItemType Directory -Force $env:LS_SHOTS | Out-Null
"--- playwright $(Get-Date -f HH:mm)"
cmd /c "npx playwright test -c tests/bots.config.ts bot-voices career-more-people --project=large --reporter=line 2>&1" | Select -Last 15 | %{"$_"}
"--- done $(Get-Date -f HH:mm)"
