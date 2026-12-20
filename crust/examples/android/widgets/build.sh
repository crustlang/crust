#!/bin/bash
# Builds the Widgets CRust app for Android: src/widgets.crs becomes libwidgets_crust.so for the emulator (x86_64)
# and for phones (arm64), on top of crust/android (the Android classes as CRust, and the Java door as classes.dex),
# and all of it goes into an .apk with the manifest. No Gradle: only the Android SDK's own tools.
# Widgets CRust 안드로이드 앱을 만든다. .crs 는 crust/android 위에서 .so 가 되고, 매니페스트와 함께 .apk 로 묶인다.
#
# Needs: the Android SDK with an NDK in it, a JDK, and a crust compiler whose standard library was built for the
# two Android targets (see ../hello/README.md).
#   bash build.sh            build/widgets-crust.apk
#   bash build.sh install    also puts it on the device or emulator that adb sees, and starts it
set -eu
SDK="${HOME}/Android/Sdk"
RUSTC="${HOME}/Works/CRust/toolchain/bin/rustc"
JAVA_HOME="${HOME}/.local/opt/android-studio/jbr"
API="24"
PACKAGE="dev.crust.widgets"

HERE="$(cd "$(dirname "$0")" && pwd)"
BASE="$(cd "${HERE}/../../../android" && pwd)"
NDK="$(ls -d "${SDK}"/ndk/* | sort -V | tail -1)"
TOOLS="$(ls -d "${SDK}"/build-tools/* | sort -V | tail -1)"
PLATFORM="$(ls -d "${SDK}"/platforms/android-* | sort -V | tail -1)"
CLANG="${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin"
OUT="${HERE}/build"
export JAVA_HOME PATH="${JAVA_HOME}/bin:${PATH}"

mkdir -p "${OUT}/apk/lib/x86_64" "${OUT}/apk/lib/arm64-v8a"

# 1. what the app stands on
bash "${BASE}/build.sh"

# 2. the app's library, once for each kind of processor
build() {
    target="$1"
    abi="$2"
    env -u LD_LIBRARY_PATH "${RUSTC}" --edition 2024 --crate-type cdylib --crate-name widgets_crust -C opt-level=2 \
        -C strip=symbols --target "${target}" -C linker="${CLANG}/${target}${API}-clang" \
        --extern "sdk=${BASE}/build/${abi}/libsdk.rlib" \
        "${HERE}/src/widgets.crs" -o "${OUT}/apk/lib/${abi}/libwidgets_crust.so"
}
build x86_64-linux-android x86_64
build aarch64-linux-android arm64-v8a

# 3. the package: the manifest first, then the Java door and the libraries beside it
cp "${BASE}/build/classes.dex" "${OUT}/apk/classes.dex"
"${TOOLS}/aapt2" link -o "${OUT}/base.apk" --manifest "${HERE}/AndroidManifest.xml" -I "${PLATFORM}/android.jar"
(cd "${OUT}/apk" && cp ../base.apk ../unaligned.apk && zip -q -r ../unaligned.apk classes.dex lib)
"${TOOLS}/zipalign" -f 4 "${OUT}/unaligned.apk" "${OUT}/widgets-crust.apk"

# 4. the signature: Android takes no package without one. A key for trying things out is made once.
KEY="${OUT}/debug.keystore"
if [ ! -f "${KEY}" ]; then
    keytool -genkeypair -keystore "${KEY}" -storepass android -keypass android -alias debug -keyalg RSA \
        -keysize 2048 -validity 10000 -dname "CN=Widgets CRust debug" > /dev/null 2>&1
fi
"${TOOLS}/apksigner" sign --ks "${KEY}" --ks-pass pass:android --key-pass pass:android "${OUT}/widgets-crust.apk" 2> /dev/null
echo "built: ${OUT}/widgets-crust.apk ($(stat -c %s "${OUT}/widgets-crust.apk") bytes)"

# 5. onto the device, and started
if [ "${1:-}" = "install" ]; then
    ADB="${SDK}/platform-tools/adb"
    "${ADB}" install -r "${OUT}/widgets-crust.apk"
    "${ADB}" shell am start -n "${PACKAGE}/dev.crust.Main"
fi
