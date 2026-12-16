# tbuild.ps1: take a cargo build slot (wait up to 2 h), run ls-tts's tests (CPU build) and build ls-tts-vk
# (Vulkan) from S:\ls-agents\voicelangs2\src\app\tts-agent, release the slot. Log: tbuild.log
(Get-Process -Id $PID).PriorityClass='BelowNormal'
$r='S:\ls-agents\voicelangs2'
$slot=$null; $end=(Get-Date).AddHours(2)
while(-not $slot -and (Get-Date) -lt $end){
  foreach($n in 'slot1','slot2'){ try { New-Item -ItemType Directory "F:\ls-buildslots\$n" -ErrorAction Stop | Out-Null; "voicelangs2 agent (ls-tts tests + Vulkan build) $(Get-Date -f 'yyyy-MM-dd HH:mm')" | Out-File "F:\ls-buildslots\$n\owner.txt"; $slot=$n; break } catch {} }
  if(-not $slot){ Start-Sleep 60 }
}
if(-not $slot){ "NO SLOT in 2 h"; exit 1 }
"slot $slot taken $(Get-Date -f HH:mm)"
try {
  $vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -property installationPath
  cmd /c "`"$vs\VC\Auxiliary\Build\vcvars64.bat`" >nul && set" | ForEach-Object { if ($_ -match "^([^=]+)=(.*)$") { Set-Item -Path "env:$($matches[1])" -Value $matches[2] } }
  $env:VULKAN_SDK='C:\VulkanSDK\1.4.363.1'
  $env:PATH="C:\Program Files\CMake\bin;C:\VulkanSDK\1.4.363.1\Bin;$env:PATH;C:\Strawberry\c\bin"
  $env:RUSTFLAGS="-C target-feature=+crt-static"; $env:GGML_NATIVE="OFF"; $env:CARGO_BUILD_JOBS="2"; $env:CMAKE_BUILD_PARALLEL_LEVEL="4"
  Set-Location "$r\src\app\tts-agent"
  $env:CARGO_TARGET_DIR="$r\tc"
  "--- tests (CPU) $(Get-Date -f HH:mm)"
  cmd /c "cargo test --release 2>&1" | Select-String -Pattern 'test result|FAILED|panicked|error(\[|:)|^test |warning: unused' | %{"$_"}
  $env:CMAKE_GENERATOR="Ninja"; $env:CARGO_TARGET_DIR="$r\tv"
  "--- vulkan build $(Get-Date -f HH:mm)"
  cmd /c "cargo build --release --features vulkan 2>&1" | Select -Last 6 | %{"$_"}
  # (a name of its own: the made-ahead lines' workers may be using ls-tts-vk-new.exe)
  if (Test-Path "$r\tv\release\ls-tts.exe") { Copy-Item -Force "$r\tv\release\ls-tts.exe" "$r\ls-tts-vk-final.exe"; "built $r\ls-tts-vk-final.exe $([int]((Get-Item $r\ls-tts-vk-final.exe).Length/1KB)) KB" }
} finally { Remove-Item -Recurse -Force "F:\ls-buildslots\$slot"; "slot released $(Get-Date -f HH:mm)" }
