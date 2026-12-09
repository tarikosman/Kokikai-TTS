#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_SDK="${ANDROID_HOME:-/home/user/Android/Sdk}"
NDK_DIR="${ANDROID_NDK_HOME:-${ANDROID_SDK}/ndk/28.2.13676358}"
if [[ ! -d "${NDK_DIR}" ]]; then
    NDK_DIR="$(ls -d "${ANDROID_SDK}/ndk/"* 2>/dev/null | sort -V | tail -n 1 || true)"
fi
if [[ -z "${NDK_DIR}" || ! -d "${NDK_DIR}" ]]; then
    echo "ERROR: Android NDK not found under ${ANDROID_SDK}/ndk" >&2
    exit 1
fi

JNILIBS_DIR="${ROOT_DIR}/android/app/src/main/jniLibs/arm64-v8a"
ASSETS_DIR="${ROOT_DIR}/android/app/src/main/assets/espeak-ng-data"

if [[ ! -f "${JNILIBS_DIR}/libespeak-ng.so" || ! -f "${ASSETS_DIR}/manifest.txt" ]]; then
    echo "==> espeak-ng artifacts missing; running build-espeak-ng.sh..."
    "${ROOT_DIR}/scripts/build-espeak-ng.sh"
fi

TOOLCHAIN="${NDK_DIR}/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CC_aarch64_linux_android="${TOOLCHAIN}/aarch64-linux-android29-clang"
export AR_aarch64_linux_android="${TOOLCHAIN}/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="${TOOLCHAIN}/aarch64-linux-android29-clang"
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"

echo "==> Building kokikai-android-jni (libkokikai_tts.so) for aarch64-linux-android..."
cargo build --manifest-path "${ROOT_DIR}/Cargo.toml" \
    -p kokikai-android-jni \
    --release \
    --target aarch64-linux-android

mkdir -p "${JNILIBS_DIR}"
cp "${ROOT_DIR}/target/aarch64-linux-android/release/libkokikai_tts.so" "${JNILIBS_DIR}/libkokikai_tts.so"

echo "==> Verifying 16KB ELF alignment:"
readelf -l -W "${JNILIBS_DIR}/libkokikai_tts.so" | grep LOAD
readelf -l -W "${JNILIBS_DIR}/libespeak-ng.so" | grep LOAD

BUILD_TASK="${1:-assembleDebug}"
echo "==> Building Android APK via Gradle (${BUILD_TASK})..."
(cd "${ROOT_DIR}/android" && ./gradlew "${BUILD_TASK}")

echo "==> Build complete."
