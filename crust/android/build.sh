#!/bin/bash
# Builds what every CRust Android app stands on: the Android classes written out as CRust (generate.mjs), built as
# the library `sdk` for the emulator (x86_64) and for phones (arm64), and the two small Java classes as classes.dex.
# An app's own build.sh calls this first; a part that is there already is not built again.
# CRust 안드로이드 앱이 딛고 서는 것을 만든다: CRust 로 찍어 낸 안드로이드 클래스들(라이브러리 sdk)과
# 작은 자바 클래스 둘(classes.dex). 앱의 build.sh 가 먼저 부른다. 이미 있는 것은 다시 만들지 않는다.
#   bash build.sh          build/<abi>/libsdk.rlib, build/classes.dex
#   bash build.sh again    throws the old ones away first
set -eu
SDK="${HOME}/Android/Sdk"
RUSTC="${HOME}/Works/CRust/toolchain/bin/rustc"
JAVA_HOME="${HOME}/.local/opt/android-studio/jbr"
API="24"

HERE="$(cd "$(dirname "$0")" && pwd)"
NDK="$(ls -d "${SDK}"/ndk/* | sort -V | tail -1)"
TOOLS="$(ls -d "${SDK}"/build-tools/* | sort -V | tail -1)"
PLATFORM="$(ls -d "${SDK}"/platforms/android-* | sort -V | tail -1)"
CLANG="${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin"
NODE="$(command -v node || ls -d "${HOME}"/.nvm/versions/node/*/bin/node | tail -1)"
OUT="${HERE}/build"
export JAVA_HOME PATH="${JAVA_HOME}/bin:${PATH}"

if [ "${1:-}" = "again" ]; then
    mv "${OUT}" "${OUT}.old.$(date +%H%M%S)"
fi
mkdir -p "${OUT}/classes" "${OUT}/x86_64" "${OUT}/arm64-v8a"

# 1. the classes as CRust
if [ ! -f "${HERE}/src/lib.crs" ]; then
    "${NODE}" "${HERE}/generate.mjs" "${PLATFORM}/android.jar" "${HERE}/src"
fi

# 2. the library, once for each kind of processor
build() {
    target="$1"
    abi="$2"
    if [ ! -f "${OUT}/${abi}/libsdk.rlib" ]; then
        env -u LD_LIBRARY_PATH "${RUSTC}" --edition 2024 --crate-type rlib --crate-name sdk -C opt-level=2 \
            --target "${target}" -C linker="${CLANG}/${target}${API}-clang" "${HERE}/src/lib.crs" \
            --out-dir "${OUT}/${abi}"
    fi
}
build x86_64-linux-android x86_64
build aarch64-linux-android arm64-v8a

# 3. the Java door and the handler: compiled against Android's own classes, then turned into dex
if [ ! -f "${OUT}/classes.dex" ]; then
    javac -nowarn -source 11 -target 11 -Xlint:-options -cp "${PLATFORM}/android.jar" -d "${OUT}/classes" \
        "${HERE}"/java/dev/crust/*.java
    "${TOOLS}/d8" --lib "${PLATFORM}/android.jar" --min-api "${API}" --output "${OUT}" \
        "${OUT}"/classes/dev/crust/*.class
fi
echo "ready: ${OUT}"
