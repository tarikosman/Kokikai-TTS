#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
THIRD_PARTY_DIR="${ROOT_DIR}/third_party"
ESPEAK_SRC="${THIRD_PARTY_DIR}/espeak-ng"
ESPEAK_HOST_BUILD="${THIRD_PARTY_DIR}/build-espeak-host"
ESPEAK_ANDROID_BUILD="${THIRD_PARTY_DIR}/build-espeak-android"

ANDROID_SDK="${ANDROID_HOME:-/home/user/Android/Sdk}"
NDK_DIR="${ANDROID_NDK_HOME:-${ANDROID_SDK}/ndk/28.2.13676358}"
if [[ ! -d "${NDK_DIR}" ]]; then
    NDK_DIR="$(ls -d "${ANDROID_SDK}/ndk/"* 2>/dev/null | sort -V | tail -n 1 || true)"
fi
if [[ -z "${NDK_DIR}" || ! -d "${NDK_DIR}" ]]; then
    echo "ERROR: Android NDK not found under ${ANDROID_SDK}/ndk" >&2
    exit 1
fi

ASSETS_DATA_DIR="${ROOT_DIR}/android/app/src/main/assets/espeak-ng-data"
JNILIBS_DIR="${ROOT_DIR}/android/app/src/main/jniLibs/arm64-v8a"

mkdir -p "${THIRD_PARTY_DIR}" "${ASSETS_DATA_DIR}" "${JNILIBS_DIR}"

if [[ ! -d "${ESPEAK_SRC}/.git" ]]; then
    echo "==> Cloning espeak-ng 1.52.0..."
    git clone --depth 1 --branch 1.52.0 https://github.com/espeak-ng/espeak-ng.git "${ESPEAK_SRC}"
fi

echo "==> Building espeak-ng on host to compile espeak-ng-data..."
cmake -S "${ESPEAK_SRC}" -B "${ESPEAK_HOST_BUILD}" -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_SHARED_LIBS=OFF \
    -DUSE_ASYNC=OFF \
    -DUSE_MBROLA=OFF \
    -DUSE_LIBSONIC=OFF \
    -DUSE_LIBPCAUDIO=OFF \
    -DUSE_KLATT=OFF \
    -DUSE_SPEECHPLAYER=OFF \
    -DEXTRA_cmn=ON \
    -DCOMPILE_DATA=ON
cmake --build "${ESPEAK_HOST_BUILD}" --parallel

DATA_SRC="${ESPEAK_HOST_BUILD}/espeak-ng-data"
if [[ ! -d "${DATA_SRC}" ]]; then
    echo "ERROR: Compiled espeak-ng-data not found at ${DATA_SRC}" >&2
    exit 1
fi

echo "==> Copying compiled espeak-ng-data to Android assets..."
rm -rf "${ASSETS_DATA_DIR}"
mkdir -p "${ASSETS_DATA_DIR}"
cp -R "${DATA_SRC}/." "${ASSETS_DATA_DIR}/"
(cd "${ASSETS_DATA_DIR}" && find . -type f | sed 's|^\./||' | sort > manifest.txt)

echo "==> Cross-compiling libespeak-ng.so for arm64-v8a (16KB page aligned)..."
cmake -S "${ESPEAK_SRC}" -B "${ESPEAK_ANDROID_BUILD}" -G Ninja \
    -DCMAKE_TOOLCHAIN_FILE="${NDK_DIR}/build/cmake/android.toolchain.cmake" \
    -DANDROID_ABI=arm64-v8a \
    -DANDROID_PLATFORM=android-29 \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_SHARED_LIBS=ON \
    -DUSE_ASYNC=OFF \
    -DUSE_MBROLA=OFF \
    -DUSE_LIBSONIC=OFF \
    -DUSE_LIBPCAUDIO=OFF \
    -DUSE_KLATT=OFF \
    -DUSE_SPEECHPLAYER=OFF \
    -DCOMPILE_DATA=OFF \
    -DCMAKE_SHARED_LINKER_FLAGS="-Wl,-z,max-page-size=16384"
cmake --build "${ESPEAK_ANDROID_BUILD}" --target espeak-ng --parallel

LIB_PATH="$(find "${ESPEAK_ANDROID_BUILD}" -name "libespeak-ng.so" -type f | head -n 1)"
if [[ -z "${LIB_PATH}" ]]; then
    echo "ERROR: libespeak-ng.so not produced" >&2
    exit 1
fi

cp -L "${LIB_PATH}" "${JNILIBS_DIR}/libespeak-ng.so"
echo "==> Verifying 16KB ELF alignment of libespeak-ng.so:"
readelf -l "${JNILIBS_DIR}/libespeak-ng.so" | grep -E "LOAD|Align" || true
echo "==> Done building espeak-ng."
