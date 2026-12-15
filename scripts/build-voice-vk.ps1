# build-voice-vk.ps1
#
# Builds ls-voice with Vulkan (Whisper on the graphics card) on Windows, the way the release workflow
# does: LunarG's Vulkan SDK must be installed (VULKAN_SDK set, or C:\VulkanSDK\<version>), and
# CMake runs with the Ninja generator inside the MSVC environment. With Visual Studio's generator, MSBuild
# runs the steps of ggml's vulkan-shaders-gen ExternalProject in parallel and out of order on a clean
# build (CMP0147's BuildInParallel: "not a CMake build directory", "cannot find the batch label
# specified - VCEnd"). Ninja (pinned, sha256-checked) is fetched into the target directory if not on PATH.
# The target directory is kept short (the root of the repository's drive by default): ggml's nested
# vulkan-shaders-gen build otherwise passes Windows' 250-character limit for an object file's path.
#
# Whisper's own optimisation flags are given as the plain ls-voice build has them (the cmake crate leaves
# out /O2 for MSVC). Bindings to Whisper need libclang (LIBCLANG_PATH, or LLVM on PATH).
#
# Out: app/src-tauri/binaries/ls-voice-vk-x86_64-pc-windows-msvc.exe
# Usage: powershell -ExecutionPolicy Bypass -File scripts\build-voice-vk.ps1 [-TargetDir <dir>]
param([string]$TargetDir = "")
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$root = Split-Path -Parent $PSScriptRoot
if (-not $TargetDir) { $TargetDir = (Split-Path -Qualifier $root) + "\ls-vvk" }
if (-not $env:VULKAN_SDK) {
  $sdk = Get-ChildItem C:\VulkanSDK -Directory -EA SilentlyContinue | Sort-Object Name | Select-Object -Last 1
  if (-not $sdk) { throw "The Vulkan SDK isn't installed (https://vulkan.lunarg.com)" }
  $env:VULKAN_SDK = $sdk.FullName
}
if (-not (Get-Command ninja -EA SilentlyContinue)) {
  $tools = Join-Path $TargetDir "ninja"; New-Item -ItemType Directory -Force $tools | Out-Null
  if (-not (Test-Path "$tools\ninja.exe")) {
    Invoke-WebRequest -UseBasicParsing https://github.com/ninja-build/ninja/releases/download/v1.13.2/ninja-win.zip -OutFile "$tools\ninja-win.zip"
    if ((Get-FileHash "$tools\ninja-win.zip" -Algorithm SHA256).Hash.ToLower() -ne "07fc8261b42b20e71d1720b39068c2e14ffcee6396b76fb7a795fb460b78dc65") { throw "ninja-win.zip sha256" }
    Expand-Archive "$tools\ninja-win.zip" $tools -Force
  }
  $env:PATH = "$tools;" + $env:PATH
}
$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -property installationPath
cmd /c "`"$vs\VC\Auxiliary\Build\vcvars64.bat`" >nul && set" | ForEach-Object { if ($_ -match "^([^=]+)=(.*)$") { Set-Item -Path "env:$($matches[1])" -Value $matches[2] } }
$env:PATH = "$env:VULKAN_SDK\Bin;" + $env:PATH
$env:CMAKE_GENERATOR = "Ninja"; $env:GGML_NATIVE = "OFF"
$env:CMAKE_C_FLAGS_RELEASE = "/O2 /Ob2 /DNDEBUG"; $env:CMAKE_CXX_FLAGS_RELEASE = "/O2 /Ob2 /DNDEBUG"
$env:CMAKE_MSVC_RUNTIME_LIBRARY = "MultiThreaded"; $env:RUSTFLAGS = "-C target-feature=+crt-static"
$env:CARGO_TARGET_DIR = $TargetDir
Push-Location (Join-Path $root "app\voice-agent")
try {
  cargo build --release --locked --features vulkan
  if ($LASTEXITCODE -ne 0) { throw "ls-voice with Vulkan didn't build" }
} finally { Pop-Location }
$out = Join-Path $root "app\src-tauri\binaries"; New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item (Join-Path $TargetDir "release\ls-voice.exe") (Join-Path $out "ls-voice-vk-x86_64-pc-windows-msvc.exe")
"Built $out\ls-voice-vk-x86_64-pc-windows-msvc.exe"
