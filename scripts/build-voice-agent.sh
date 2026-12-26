#!/usr/bin/env bash
# build-voice-agent.sh
#
# Builds ls-voice (app/voice-agent) and ls-intent (app/intent-agent), Advanced Bot Interaction's
# speech-to-text and understanding helpers, for
# servers on a Linux machine: one Linux x86_64 program, in Docker. Whisper (C++) and Opus are
# built into it and its C++ runtime too, so it needs only glibc 2.31 or newer: Ubuntu 22.04
# and up, Debian 11 and up. (The C++ runtime: whisper-rs-sys and llama-cpp-sys-2 ask for
# libstdc++ by name, and -static-libstdc++ only changes the one g++ itself adds, which a Rust
# link doesn't use. So the link looks in a folder holding only libstdc++.a first, STATIC_CXX, and
# each program is checked to need no libstdc++.so after it's built: B7 on the c12 Linux build.) The app ships it and puts it on the server over SSH when voice is
# turned on there, checked against the sha256 written here.
#
# Out: app/src-tauri/resources/linux/ls-voice/ls-voice and ls-voice.sha256, and the same for
# ls-intent in app/src-tauri/resources/linux/ls-intent/; and build/linux-vk/ls-intent-vk and ls-voice-vk: the
# order model and speech to text on the graphics card (Vulkan), for the app on a Linux desktop (an externalBin there, not a server resource). That one is built on Ubuntu 22.04 (glibc
# 2.35, as the app's AppImage needs anyway): the Vulkan SDK's shader compiler doesn't run on Debian 11.
# And build/linux-vk/ls-voice-app: the Linux app's own ls-voice on the processor. The Linux app's two
# (ls-voice-app and ls-voice-vk) have the microphone in them (Play voice: the `mic` feature, cpal through
# ALSA, so they need libasound.so.2, which every Linux desktop has); the servers' ls-voice never has it.
# Needs: Docker (Docker Desktop on a Mac runs the x86_64 image). The release workflow runs
# this too (.github/workflows/release.yml, job server-agent).
#
# Usage: ./scripts/build-voice-agent.sh   (JOBS=<n> to build with fewer cores, on a shared machine)
set -euo pipefail
cd "$(dirname "$0")/.."

# Rust's official image on Debian 11 (glibc 2.31: the oldest glibc it then needs), pinned by
# digest (`docker buildx imagetools inspect rust:<tag>` shows a tag's digest)
IMAGE="rust:1.96-bullseye"
IMAGE_DIGEST="sha256:21d112adb6ab370d39eef8f861f10b42342419b9569e7a05dac15e19eb65a3b4"
OUT=app/src-tauri/resources/linux/ls-voice
OUT2=app/src-tauri/resources/linux/ls-intent
OUT3=build/linux-vk

command -v docker >/dev/null || { echo "Docker is needed: https://docs.docker.com/get-docker/" >&2; exit 1; }
docker info >/dev/null 2>&1 || { echo "Docker isn't running. Start Docker Desktop and try again." >&2; exit 1; }
mkdir -p "$OUT" "$OUT2" "$OUT3"
ref="$IMAGE@$IMAGE_DIGEST"
JOBENV=()
[ -n "${JOBS:-}" ] && JOBENV=(-e "CARGO_BUILD_JOBS=$JOBS" -e "NUM_JOBS=$JOBS" -e "CMAKE_BUILD_PARALLEL_LEVEL=$JOBS")

# (run in each container, before cargo: a folder with only the toolchain's libstdc++.a in it, which the
# link (RUSTFLAGS -L) looks in before the system's folders, so -lstdc++ finds the static one)
STATIC_CXX='mkdir -p /tmp/static-cxx && a=$(c++ -print-file-name=libstdc++.a) && [ -f "$a" ] && ln -sf "$a" /tmp/static-cxx/libstdc++.a'
# (and after: a program that still needs the system's C++ runtime fails the build)
NO_SHARED_CXX='no_shared_cxx() { if readelf -d "$1" | grep -q "NEEDED.*libstdc++"; then echo "$1 still needs libstdc++.so" >&2; exit 1; fi; }; no_shared_cxx'

docker run --rm --platform linux/amd64 \
  -v "$PWD/app/voice-agent:/src/app/voice-agent:ro" \
  -v "$PWD/app/intent-agent:/src/app/intent-agent:ro" \
  -v "$PWD/$OUT:/out" \
  -v "$PWD/$OUT2:/out2" \
  -v loner-strike-voice-cargo:/usr/local/cargo/registry \
  -v loner-strike-voice-target:/target \
  -e CARGO_TARGET_DIR=/target \
  ${JOBENV[@]+"${JOBENV[@]}"} \
  -e GGML_NATIVE=OFF \
  -e RUSTFLAGS="-L native=/tmp/static-cxx -C link-arg=-static-libgcc --remap-path-prefix=/src=/src --remap-path-prefix=/usr/local/cargo=/cargo" \
  -w /src/app/voice-agent \
  "$ref" \
  sh -euc "
    # (cmake builds Whisper and Opus; clang is for the bindings to Whisper)
    # (Debian 11's packages live on its archive now)
    printf 'deb http://archive.debian.org/debian bullseye main\ndeb http://archive.debian.org/debian-security bullseye-security main\n' > /etc/apt/sources.list
    rm -f /etc/apt/sources.list.d/*
    apt-get -o Acquire::Check-Valid-Until=false update -qq >/dev/null && apt-get install -y -qq cmake clang libclang-dev >/dev/null
    $STATIC_CXX
    cargo build --release --locked
    cp /target/release/ls-voice /out/ls-voice.new
    chmod 755 /out/ls-voice.new
    $NO_SHARED_CXX /out/ls-voice.new
    # (a server has no sound libraries: the servers' build never needs one)
    if readelf -d /out/ls-voice.new | grep -q 'NEEDED.*libasound'; then echo 'the servers ls-voice needs libasound' >&2; exit 1; fi
    # (it runs with nothing else installed: usage, and exit 2)
    /out/ls-voice.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out/ls-voice.new /out/ls-voice
    cd /src/app/intent-agent
    CARGO_TARGET_DIR=/target/intent cargo build --release --locked
    cp /target/intent/release/ls-intent /out2/ls-intent.new
    chmod 755 /out2/ls-intent.new
    $NO_SHARED_CXX /out2/ls-intent.new
    /out2/ls-intent.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out2/ls-intent.new /out2/ls-intent
  "

# ls-intent with Vulkan: Ubuntu 22.04 pinned by digest, rustup 1.29.3 and LunarG's Vulkan SDK
# 1.4.363.1 (its headers and glslc for ggml's shaders), each checked by sha256; the Vulkan loader is
# linked from Ubuntu's libvulkan-dev and comes at run time with the card's driver
VK_IMAGE="ubuntu:22.04@sha256:b000e69a50ff940390233025e7a337fb8469b509e2334fa4d018ac30f3e18cdb"
docker run --rm --platform linux/amd64 \
  -v "$PWD/app/intent-agent:/src/app/intent-agent:ro" \
  -v "$PWD/app/voice-agent:/src/app/voice-agent:ro" \
  -v "$PWD/$OUT3:/out3" \
  -v loner-strike-vk-cargo:/root/.cargo/registry \
  -v loner-strike-vk-target:/target \
  -e CARGO_TARGET_DIR=/target/intent-vk \
  ${JOBENV[@]+"${JOBENV[@]}"} \
  -e GGML_NATIVE=OFF \
  -e RUSTFLAGS="-L native=/tmp/static-cxx -C link-arg=-static-libgcc --remap-path-prefix=/src=/src" \
  -w /src/app/intent-agent \
  "$VK_IMAGE" \
  sh -euc "
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null && apt-get install -y -qq curl ca-certificates xz-utils build-essential cmake clang libclang-dev libvulkan-dev libasound2-dev pkg-config >/dev/null
    cd /tmp
    curl -fsSL -o rustup-init https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init
    echo 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55  rustup-init' | sha256sum -c - >/dev/null
    chmod +x rustup-init && ./rustup-init -y -q --profile minimal --default-toolchain 1.96.0 >/dev/null
    curl -fsSL -o vk.tar.xz https://sdk.lunarg.com/sdk/download/1.4.363.1/linux/vulkansdk-linux-x86_64-1.4.363.1.tar.xz
    echo 'b7867d8ca658563813af666f34b93db87f1b1c7d9d69d97e924c210c7ba33eb8  vk.tar.xz' | sha256sum -c - >/dev/null
    tar -xJf vk.tar.xz 1.4.363.1/x86_64/bin/glslc 1.4.363.1/x86_64/include 1.4.363.1/x86_64/share/cmake/SPIRV-Headers
    export VULKAN_SDK=/tmp/1.4.363.1/x86_64 CMAKE_PREFIX_PATH=/tmp/1.4.363.1/x86_64 PATH=/tmp/1.4.363.1/x86_64/bin:/root/.cargo/bin:\$PATH
    cd /src/app/intent-agent
    $STATIC_CXX
    cargo build --release --locked --features vulkan
    cp /target/intent-vk/release/ls-intent /out3/ls-intent-vk.new
    chmod 755 /out3/ls-intent-vk.new
    $NO_SHARED_CXX /out3/ls-intent-vk.new
    # (it runs here with only the Vulkan loader: usage, and exit 2)
    /out3/ls-intent-vk.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out3/ls-intent-vk.new /out3/ls-intent-vk
    # (speech to text on the graphics card: ls-voice with Vulkan, the same way, with the microphone)
    cd /src/app/voice-agent
    CARGO_TARGET_DIR=/target/voice-vk cargo build --release --locked --features vulkan,mic
    cp /target/voice-vk/release/ls-voice /out3/ls-voice-vk.new
    chmod 755 /out3/ls-voice-vk.new
    $NO_SHARED_CXX /out3/ls-voice-vk.new
    /out3/ls-voice-vk.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out3/ls-voice-vk.new /out3/ls-voice-vk
    # (and the Linux app's ls-voice on the processor: the servers' program with the microphone added)
    CARGO_TARGET_DIR=/target/voice-app cargo build --release --locked --features mic
    cp /target/voice-app/release/ls-voice /out3/ls-voice-app.new
    chmod 755 /out3/ls-voice-app.new
    $NO_SHARED_CXX /out3/ls-voice-app.new
    /out3/ls-voice-app.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out3/ls-voice-app.new /out3/ls-voice-app
    # (both have the microphone: they need ALSA's library)
    for f in /out3/ls-voice-vk /out3/ls-voice-app; do readelf -d \$f | grep -q 'NEEDED.*libasound.so.2' || { echo \"\$f has no microphone\" >&2; exit 1; }; done
  "

head -c 20 "$OUT/ls-voice" | od -An -tx1 | tr -d ' \n' | grep -q '^7f454c46020101' || { echo "ls-voice isn't a 64-bit Linux program." >&2; exit 1; }
if command -v sha256sum >/dev/null; then sum=$(sha256sum "$OUT/ls-voice" | cut -c1-64); else sum=$(shasum -a 256 "$OUT/ls-voice" | cut -c1-64); fi
printf '%s  ls-voice\n' "$sum" > "$OUT/ls-voice.sha256"
echo "Built $OUT/ls-voice ($(wc -c < "$OUT/ls-voice" | tr -d ' ') bytes, sha256 $sum)"
head -c 20 "$OUT2/ls-intent" | od -An -tx1 | tr -d ' \n' | grep -q '^7f454c46020101' || { echo "ls-intent isn't a 64-bit Linux program." >&2; exit 1; }
if command -v sha256sum >/dev/null; then sum=$(sha256sum "$OUT2/ls-intent" | cut -c1-64); else sum=$(shasum -a 256 "$OUT2/ls-intent" | cut -c1-64); fi
printf '%s  ls-intent\n' "$sum" > "$OUT2/ls-intent.sha256"
echo "Built $OUT2/ls-intent ($(wc -c < "$OUT2/ls-intent" | tr -d ' ') bytes, sha256 $sum)"
head -c 20 "$OUT3/ls-intent-vk" | od -An -tx1 | tr -d ' \n' | grep -q '^7f454c46020101' || { echo "ls-intent-vk isn't a 64-bit Linux program." >&2; exit 1; }
if command -v sha256sum >/dev/null; then sum=$(sha256sum "$OUT3/ls-intent-vk" | cut -c1-64); else sum=$(shasum -a 256 "$OUT3/ls-intent-vk" | cut -c1-64); fi
printf '%s  ls-intent-vk\n' "$sum" > "$OUT3/ls-intent-vk.sha256"
echo "Built $OUT3/ls-intent-vk ($(wc -c < "$OUT3/ls-intent-vk" | tr -d ' ') bytes, sha256 $sum)"
head -c 20 "$OUT3/ls-voice-vk" | od -An -tx1 | tr -d ' \n' | grep -q '^7f454c46020101' || { echo "ls-voice-vk isn't a 64-bit Linux program." >&2; exit 1; }
if command -v sha256sum >/dev/null; then sum=$(sha256sum "$OUT3/ls-voice-vk" | cut -c1-64); else sum=$(shasum -a 256 "$OUT3/ls-voice-vk" | cut -c1-64); fi
printf '%s  ls-voice-vk\n' "$sum" > "$OUT3/ls-voice-vk.sha256"
echo "Built $OUT3/ls-voice-vk ($(wc -c < "$OUT3/ls-voice-vk" | tr -d ' ') bytes, sha256 $sum)"
head -c 20 "$OUT3/ls-voice-app" | od -An -tx1 | tr -d ' \n' | grep -q '^7f454c46020101' || { echo "ls-voice-app isn't a 64-bit Linux program." >&2; exit 1; }
if command -v sha256sum >/dev/null; then sum=$(sha256sum "$OUT3/ls-voice-app" | cut -c1-64); else sum=$(shasum -a 256 "$OUT3/ls-voice-app" | cut -c1-64); fi
printf '%s  ls-voice-app\n' "$sum" > "$OUT3/ls-voice-app.sha256"
echo "Built $OUT3/ls-voice-app ($(wc -c < "$OUT3/ls-voice-app" | tr -d ' ') bytes, sha256 $sum)"
