#!/bin/bash
# Builds the Hello CRust app for Android: src/hello.crs becomes libhello_crust.so for the emulator (x86_64) and for
# phones (arm64), and the two go into an .apk with the manifest. No Java, no Gradle and no library of ours: only
# the Android SDK's own packing tools.
# Hello CRust 안드로이드 앱을 만든다. .crs 를 .so 로 빌드해 매니페스트와 함께 .apk 로 묶는다.
#
# Needs: the Android SDK with an NDK in it, and a crust compiler whose standard library was built for the two
# Android targets (see README.md).
#   bash build.sh            build/hello-crust.apk
#   bash build.sh install    also puts it on the device or emulator that adb sees, and starts it
set -eu
SDK="${HOME}/Android/Sdk"
RUSTC="${HOME}/Works/CRust/rustc/build/host/stage1/bin/rustc"
JAVA_HOME="${HOME}/.local/opt/android-studio/jbr"
API="24"
PACKAGE="dev.crust.hello"

HERE="$(cd "$(dirname "$0")" && pwd)"
NDK="$(ls -d "${SDK}"/ndk/* | sort -V | tail -1)"
TOOLS="$(ls -d "${SDK}"/build-tools/* | sort -V | tail -1)"
PLATFORM="$(ls -d "${SDK}"/platforms/android-* | sort -V | tail -1)"
CLANG="${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin"
OUT="${HERE}/build"
export JAVA_HOME PATH="${JAVA_HOME}/bin:${PATH}"

mkdir -p "${OUT}/apk/lib/x86_64" "${OUT}/apk/lib/arm64-v8a"

# 1. the library, once for each kind of processor
build() {
    target="$1"
    abi="$2"
    env -u LD_LIBRARY_PATH "${RUSTC}" --edition 2024 --crate-type cdylib --crate-name hello_crust -C opt-level=2 \
        -C strip=symbols --target "${target}" -C linker="${CLANG}/${target}${API}-clang" \
        "${HERE}/src/hello.crs" -o "${OUT}/apk/lib/${abi}/libhello_crust.so"
}
build x86_64-linux-android x86_64
build aarch64-linux-android arm64-v8a

# 2. the package: the manifest first, then the libraries beside it
"${TOOLS}/aapt2" link -o "${OUT}/base.apk" --manifest "${HERE}/AndroidManifest.xml" -I "${PLATFORM}/android.jar"
(cd "${OUT}/apk" && cp ../base.apk ../unaligned.apk && zip -q -r ../unaligned.apk lib)
"${TOOLS}/zipalign" -f 4 "${OUT}/unaligned.apk" "${OUT}/hello-crust.apk"

# 3. the signature: Android takes no package without one. A key for trying things out is made once.
KEY="${OUT}/debug.keystore"
if [ ! -f "${KEY}" ]; then
    keytool -genkeypair -keystore "${KEY}" -storepass android -keypass android -alias debug -keyalg RSA \
        -keysize 2048 -validity 10000 -dname "CN=Hello CRust debug" > /dev/null 2>&1
fi
"${TOOLS}/apksigner" sign --ks "${KEY}" --ks-pass pass:android --key-pass pass:android "${OUT}/hello-crust.apk"
echo "built: ${OUT}/hello-crust.apk ($(stat -c %s "${OUT}/hello-crust.apk") bytes)"

# 4. onto the device, and started
if [ "${1:-}" = "install" ]; then
    ADB="${SDK}/platform-tools/adb"
    "${ADB}" install -r "${OUT}/hello-crust.apk"
    "${ADB}" shell am start -n "${PACKAGE}/android.app.NativeActivity"
fi
