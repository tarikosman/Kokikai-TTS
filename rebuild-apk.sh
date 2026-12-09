#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
    cat <<EOF
Usage: $(basename "$0") [debug|release|<gradle-task>]

Runs a clean and complete rebuild of the Kokikai TTS Android APK:
  1. Cleans espeak-ng build dirs, generated jniLibs/assets, Rust target, and Gradle outputs.
  2. Rebuilds espeak-ng (host data + arm64-v8a libespeak-ng.so).
  3. Rebuilds Rust JNI core (arm64-v8a libkokikai_tts.so).
  4. Builds the Android APK via Gradle and copies it to ./kokikai-tts.apk.

Arguments:
  debug            Build debug APK (assembleDebug, default)
  release          Build release APK (assembleRelease)
  <gradle-task>    Any Gradle assemble task (e.g. assembleDebug, assembleRelease)
  -h, --help       Show this help message
EOF
}

case "${1:-debug}" in
    -h|--help)
        usage
        exit 0
        ;;
    debug)
        BUILD_TASK="assembleDebug"
        ;;
    release)
        BUILD_TASK="assembleRelease"
        ;;
    *)
        BUILD_TASK="$1"
        ;;
esac

echo "==> [1/4] Cleaning previous build artifacts..."
rm -rf \
    "${ROOT_DIR}/third_party/build-espeak-host" \
    "${ROOT_DIR}/third_party/build-espeak-android" \
    "${ROOT_DIR}/android/app/src/main/assets/espeak-ng-data" \
    "${ROOT_DIR}/android/app/src/main/jniLibs/arm64-v8a" \
    "${ROOT_DIR}/kokikai-tts.apk" \
    "${ROOT_DIR}/kokoro-tts.apk"

echo "==> [2/4] Cleaning Rust target..."
cargo clean --manifest-path "${ROOT_DIR}/Cargo.toml"

echo "==> [3/4] Cleaning Android Gradle project..."
(cd "${ROOT_DIR}/android" && ./gradlew clean)

echo "==> [4/4] Running full Android build (${BUILD_TASK})..."
"${ROOT_DIR}/scripts/build-android.sh" "${BUILD_TASK}"

APK_PATH=""
case "${BUILD_TASK}" in
    assembleDebug)
        APK_PATH="${ROOT_DIR}/android/app/build/outputs/apk/debug/app-debug.apk"
        ;;
    assembleRelease)
        if [[ -f "${ROOT_DIR}/android/app/build/outputs/apk/release/app-release.apk" ]]; then
            APK_PATH="${ROOT_DIR}/android/app/build/outputs/apk/release/app-release.apk"
        elif [[ -f "${ROOT_DIR}/android/app/build/outputs/apk/release/app-release-unsigned.apk" ]]; then
            echo "ERROR: Only app-release-unsigned.apk was generated. Release builds require a signingConfig." >&2
            exit 1
        fi
        ;;
    *)
        APK_PATH="$(find "${ROOT_DIR}/android/app/build/outputs/apk" -name "*.apk" -type f | head -n 1 || true)"
        ;;
esac

if [[ -n "${APK_PATH}" && -f "${APK_PATH}" ]]; then
    cp "${APK_PATH}" "${ROOT_DIR}/kokikai-tts.apk"
    APKSIGNER="$(command -v apksigner || true)"
    if [[ -z "${APKSIGNER}" ]]; then
        ANDROID_SDK="${ANDROID_HOME:-/home/user/Android/Sdk}"
        APKSIGNER="$(ls -d "${ANDROID_SDK}/build-tools/"*/apksigner 2>/dev/null | sort -V | tail -n 1 || true)"
    fi
    if [[ -n "${APKSIGNER}" && -x "${APKSIGNER}" ]]; then
        echo "==> Verifying APK signature..."
        "${APKSIGNER}" verify "${ROOT_DIR}/kokikai-tts.apk"
    fi
    echo "==> APK copied to: ${ROOT_DIR}/kokikai-tts.apk"
    ls -lh "${ROOT_DIR}/kokikai-tts.apk"
else
    echo "ERROR: Build succeeded, but no APK file was found to copy to ${ROOT_DIR}/kokikai-tts.apk." >&2
    exit 1
fi
