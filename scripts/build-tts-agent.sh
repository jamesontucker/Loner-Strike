#!/usr/bin/env bash
# build-tts-agent.sh
#
# Builds ls-tts (app/tts-agent), bot voices' live lines helper (Qwen3-TTS through qwentts.cpp), for the
# app on a Linux desktop, in Docker: build/linux-tts/ls-tts (the processor build) and ls-tts-vk (the
# graphics card, Vulkan). Both are externalBins of the Linux app, and the same two go into every app's
# resources (app/src-tauri/resources/linux/ls-tts/) for Linux servers: the app sends them over SSH when
# live lines are turned on there (botvoice/linux.rs; the Vulkan one only to a machine with a card),
# checked against the sha256 written here. Built on Ubuntu 22.04 (glibc 2.35, as the app's AppImage needs
# anyway; the Vulkan SDK's shader compiler doesn't run on Debian 11), with the C++ runtime linked in.
# qwentts.cpp and its ggml are fetched by git at the commits app/tts-agent/build.rs pins.
# Needs: Docker (Docker Desktop on a Mac runs the x86_64 image). The release workflow runs this too
# (.github/workflows/release.yml, job server-agent).
#
# Usage: ./scripts/build-tts-agent.sh   (JOBS=<n> to build with fewer cores, on a shared machine)
set -euo pipefail
cd "$(dirname "$0")/.."

# Ubuntu 22.04 pinned by digest, rustup 1.29.3 and LunarG's Vulkan SDK 1.4.363.1 (its headers and glslc
# for ggml's shaders), each checked by sha256; the Vulkan loader is linked from Ubuntu's libvulkan-dev
# and comes at run time with the card's driver (the same as ls-intent-vk, build-voice-agent.sh)
VK_IMAGE="ubuntu:22.04@sha256:b000e69a50ff940390233025e7a337fb8469b509e2334fa4d018ac30f3e18cdb"
OUT=build/linux-tts

command -v docker >/dev/null || { echo "Docker is needed: https://docs.docker.com/get-docker/" >&2; exit 1; }
docker info >/dev/null 2>&1 || { echo "Docker isn't running. Start Docker Desktop and try again." >&2; exit 1; }
mkdir -p "$OUT"
JOBENV=()
[ -n "${JOBS:-}" ] && JOBENV=(-e "CARGO_BUILD_JOBS=$JOBS" -e "NUM_JOBS=$JOBS" -e "CMAKE_BUILD_PARALLEL_LEVEL=$JOBS")

docker run --rm --platform linux/amd64 \
  -v "$PWD/app/tts-agent:/src/app/tts-agent:ro" \
  -v "$PWD/$OUT:/out" \
  -v loner-strike-vk-cargo:/root/.cargo/registry \
  -v loner-strike-tts-target:/target \
  ${JOBENV[@]+"${JOBENV[@]}"} \
  -e GGML_NATIVE=OFF \
  -e RUSTFLAGS="-C link-arg=-static-libstdc++ -C link-arg=-static-libgcc --remap-path-prefix=/src=/src" \
  -w /src/app/tts-agent \
  "$VK_IMAGE" \
  sh -euc "
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null && apt-get install -y -qq curl ca-certificates xz-utils build-essential cmake git libvulkan-dev >/dev/null
    cd /tmp
    curl -fsSL -o rustup-init https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init
    echo 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55  rustup-init' | sha256sum -c - >/dev/null
    chmod +x rustup-init && ./rustup-init -y -q --profile minimal --default-toolchain 1.96.0 >/dev/null
    curl -fsSL -o vk.tar.xz https://sdk.lunarg.com/sdk/download/1.4.363.1/linux/vulkansdk-linux-x86_64-1.4.363.1.tar.xz
    echo 'b7867d8ca658563813af666f34b93db87f1b1c7d9d69d97e924c210c7ba33eb8  vk.tar.xz' | sha256sum -c - >/dev/null
    tar -xJf vk.tar.xz 1.4.363.1/x86_64/bin/glslc 1.4.363.1/x86_64/include 1.4.363.1/x86_64/share/cmake/SPIRV-Headers
    export PATH=/root/.cargo/bin:\$PATH
    cd /src/app/tts-agent
    # the processor build
    CARGO_TARGET_DIR=/target/tts cargo build --release --locked
    cp /target/tts/release/ls-tts /out/ls-tts.new
    chmod 755 /out/ls-tts.new
    # (it runs here with nothing else installed: usage, and exit 2)
    /out/ls-tts.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out/ls-tts.new /out/ls-tts
    # the graphics card build
    export VULKAN_SDK=/tmp/1.4.363.1/x86_64 CMAKE_PREFIX_PATH=/tmp/1.4.363.1/x86_64 PATH=/tmp/1.4.363.1/x86_64/bin:\$PATH
    CARGO_TARGET_DIR=/target/tts-vk cargo build --release --locked --features vulkan
    cp /target/tts-vk/release/ls-tts /out/ls-tts-vk.new
    chmod 755 /out/ls-tts-vk.new
    /out/ls-tts-vk.new >/dev/null 2>&1 || [ \$? -eq 2 ]
    mv -f /out/ls-tts-vk.new /out/ls-tts-vk
  "

RES=app/src-tauri/resources/linux/ls-tts
mkdir -p "$RES"
for p in ls-tts ls-tts-vk; do
  head -c 20 "$OUT/$p" | od -An -tx1 | tr -d ' \n' | grep -q '^7f454c46020101' || { echo "$p isn't a 64-bit Linux program." >&2; exit 1; }
  if command -v sha256sum >/dev/null; then sum=$(sha256sum "$OUT/$p" | cut -c1-64); else sum=$(shasum -a 256 "$OUT/$p" | cut -c1-64); fi
  printf '%s  %s\n' "$sum" "$p" > "$OUT/$p.sha256"
  # (and for Linux servers: glibc 2.35, so Ubuntu 22.04, Debian 12 or newer; the app says so on older ones)
  cp "$OUT/$p" "$RES/$p.new" && mv -f "$RES/$p.new" "$RES/$p"
  cp "$OUT/$p.sha256" "$RES/$p.sha256"
  echo "Built $OUT/$p ($(wc -c < "$OUT/$p" | tr -d ' ') bytes, sha256 $sum)"
done
