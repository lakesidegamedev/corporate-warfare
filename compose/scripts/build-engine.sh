#!/usr/bin/env bash
# Build the Rust engine for the Compose apps and generate its Kotlin bindings.
#
#   compose/scripts/build-engine.sh android   arm64-v8a and x86_64 libraries for the APK
#   compose/scripts/build-engine.sh desktop   the host library for the desktop app
#
# Outputs go to compose/build/engine (never committed): jniLibs/<abi>/libcw_ffi.so for Android,
# desktop/<jna-platform>/ for the desktop, and kotlin/ for the bindings.
set -euo pipefail
cd "$(dirname "$0")/../.."
OUT=compose/build/engine
mkdir -p "$OUT/resources" "$OUT/desktop"
# The world map is the iPhone app's own file; both Compose targets read it as a resource.
cp apple/Resources/world-map.json "$OUT/resources/"
cp apple/Resources/world-map.json "$OUT/desktop/"
cp apple/Resources/scenarios/*.png "$OUT/resources/"
cp apple/Resources/scenarios/*.png "$OUT/desktop/"
cp apple/Resources/clouds*.webp "$OUT/resources/"
cp apple/Resources/clouds*.webp "$OUT/desktop/"
cp apple/Resources/earth*.jpg apple/Resources/earth-land*.png "$OUT/resources/"
cp apple/Resources/earth*.jpg apple/Resources/earth-land*.png "$OUT/desktop/"
cp apple/Resources/Silkscreen-*.ttf "$OUT/resources/"
cp apple/Resources/Silkscreen-*.ttf "$OUT/desktop/"
cp apple/Resources/voxels*.png apple/Resources/voxels.json "$OUT/resources/"
cp apple/Resources/voxels*.png apple/Resources/voxels.json "$OUT/desktop/"
cp apple/Resources/voxel-models.json "$OUT/resources/"
cp apple/Resources/voxel-models.json "$OUT/desktop/"
cp apple/Resources/vehicles*.png apple/Resources/vehicles.json "$OUT/resources/"
cp apple/Resources/vehicles*.png apple/Resources/vehicles.json "$OUT/desktop/"
cp apple/Resources/sector-icons.json "$OUT/resources/"
cp apple/Resources/sector-icons.json "$OUT/desktop/"
cp apple/Resources/cw-logo.json "$OUT/resources/"
cp apple/Resources/cw-logo.json "$OUT/desktop/"
cp apple/Resources/pixel-icons.json "$OUT/resources/"
cp apple/Resources/pixel-icons.json "$OUT/desktop/"
cp apple/Resources/cast-portraits.json "$OUT/resources/"
cp apple/Resources/cast-portraits.json "$OUT/desktop/"
cp apple/Resources/office-room.json "$OUT/resources/"
cp apple/Resources/office-room.json "$OUT/desktop/"
# Procedural sound bank (tools/gen_sounds.py), tiny WAV clips for desktop and Android.
mkdir -p "$OUT/resources/sounds" "$OUT/desktop/sounds"
cp apple/Resources/sounds/*.wav "$OUT/resources/sounds/"
cp apple/Resources/sounds/*.wav "$OUT/desktop/sounds/"
# The desktop GPU map reads its baked terrain and city outlines from the same folder.
cp crates/cw-render/assets/*.cwh crates/cw-render/assets/urban-*.json "$OUT/desktop/"

android() {
  local ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
  if [[ -z "$ndk" ]]; then
    local sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
    ndk="$(ls -d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1)"
  fi
  [[ -d "$ndk" ]] || { echo "Android NDK not found; set ANDROID_NDK_HOME" >&2; exit 2; }
  local host
  host="$(ls "$ndk/toolchains/llvm/prebuilt" | head -1)"
  local bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
  # API 26 is the app's minSdk.
  for pair in "aarch64-linux-android:arm64-v8a" "x86_64-linux-android:x86_64"; do
    local triple="${pair%%:*}" abi="${pair##*:}"
    local env_triple="${triple//-/_}"
    local upper
    upper="$(echo "$env_triple" | tr '[:lower:]' '[:upper:]')"
    rustup target add "$triple" >/dev/null
    export "CARGO_TARGET_${upper}_LINKER=$bin/${triple}26-clang"
    export "CC_${env_triple}=$bin/${triple}26-clang"
    export "AR_${env_triple}=$bin/llvm-ar"
    cargo build --locked -p cw-ffi --profile small --target "$triple"
    mkdir -p "$OUT/jniLibs/$abi"
    cp "${CARGO_TARGET_DIR:-target}/$triple/small/libcw_ffi.so" "$OUT/jniLibs/$abi/"
  done
  bindings libcw_ffi.so
}

desktop() {
  # The desktop library also carries the GPU map (wgpu: Direct3D 12 and Vulkan, no extra installs).
  cargo build --locked -p cw-ffi --profile small --features gpu-map
  local lib platform
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) lib=libcw_ffi.so; platform=linux-x86-64 ;;
    Linux-aarch64) lib=libcw_ffi.so; platform=linux-aarch64 ;;
    Darwin-arm64) lib=libcw_ffi.dylib; platform=darwin-aarch64 ;;
    Darwin-x86_64) lib=libcw_ffi.dylib; platform=darwin-x86-64 ;;
    MINGW*|MSYS*|CYGWIN*) lib=cw_ffi.dll; platform=win32-x86-64 ;;
    *) echo "unsupported host $(uname -s)-$(uname -m)" >&2; exit 2 ;;
  esac
  # JNA finds a library on the classpath under its platform folder.
  mkdir -p "$OUT/desktop/$platform"
  cp "${CARGO_TARGET_DIR:-target}/small/$lib" "$OUT/desktop/$platform/"
  bindings "$lib"
}

# The shipped libraries are stripped, which removes the metadata the generator reads, so the
# bindings come from a debug build of the same code (a host library; the metadata is the same).
bindings() {
  cargo build --locked -p cw-ffi
  rm -rf "$OUT/kotlin"
  cargo run --locked -p cw-bindgen -- generate "${CARGO_TARGET_DIR:-target}/debug/$1" --language kotlin --no-format --out-dir "$OUT/kotlin"
}

case "${1:-android}" in
  android) android ;;
  desktop) desktop ;;
  *) echo "usage: $0 [android|desktop]" >&2; exit 2 ;;
esac
