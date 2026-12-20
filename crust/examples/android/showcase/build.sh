#!/bin/bash
# Builds the Showcase CRust app for Android: src/showcase.crs becomes libshowcase_crust.so for the emulator
# (x86_64) and for phones (arm64), on top of crust/android. The app has a view of its own, so the Java class that
# stands below android.view.View is written out first (generate.mjs --extend) and goes into the app's classes.dex
# with the Java door. No Gradle: only the Android SDK's own tools.
# Showcase CRust 안드로이드 앱을 만든다. 앱에 직접 그리는 뷰가 있어서, android.view.View 아래에 서는 자바 클래스를
# 먼저 찍어 낸 뒤(generate.mjs --extend) 문 클래스와 함께 앱의 classes.dex 에 넣는다.
#
# Needs: the Android SDK with an NDK in it, a JDK, and a crust compiler whose standard library was built for the
# two Android targets (see ../hello/README.md).
#   bash build.sh            build/showcase-crust.apk
#   bash build.sh install    also puts it on the device or emulator that adb sees, and starts it
set -eu
SDK="${HOME}/Android/Sdk"
RUSTC="${HOME}/Works/CRust/toolchain/bin/rustc"
JAVA_HOME="${HOME}/.local/opt/android-studio/jbr"
API="24"
PACKAGE="dev.crust.showcase"
# The Java classes this app stands above, each with the methods it answers.
EXTENDED='android/view/View:onDraw,onTouchEvent android/content/BroadcastReceiver:onReceive android/app/Service:onStartCommand android/app/Application:onCreate android/content/ContentProvider:onCreate android/hardware/camera2/CameraDevice$StateCallback:onOpened android/hardware/camera2/CameraCaptureSession$StateCallback:onConfigured'

HERE="$(cd "$(dirname "$0")" && pwd)"
BASE="$(cd "${HERE}/../../../android" && pwd)"
NDK="$(ls -d "${SDK}"/ndk/* | sort -V | tail -1)"
TOOLS="$(ls -d "${SDK}"/build-tools/* | sort -V | tail -1)"
PLATFORM="$(ls -d "${SDK}"/platforms/android-* | sort -V | tail -1)"
CLANG="${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin"
NODE="$(command -v node || ls -d "${HOME}"/.nvm/versions/node/*/bin/node | tail -1)"
OUT="${HERE}/build"
export JAVA_HOME PATH="${JAVA_HOME}/bin:${PATH}"

mkdir -p "${OUT}/apk/lib/x86_64" "${OUT}/apk/lib/arm64-v8a" "${OUT}/classes" "${OUT}/gen" "${OUT}/demo"

# 1. what the app stands on
bash "${BASE}/build.sh"

# 2. a Java library the app brings along (lib/), as a jar, and its classes written out for CRust
javac -nowarn -source 11 -target 11 -Xlint:-options -d "${OUT}/demo" "${HERE}"/lib/dev/crust/demo/*.java
jar cf "${OUT}/demo.jar" -C "${OUT}/demo" .
"${NODE}" "${BASE}/generate.mjs" "${PLATFORM}/android.jar" --bind "${OUT}/gen" "${OUT}/demo.jar"
cp -r "${OUT}/demo/." "${OUT}/classes/"

# 3. the classes the app stands above: Java for Android, CRust for the app
"${NODE}" "${BASE}/generate.mjs" "${PLATFORM}/android.jar" --extend "${OUT}/gen" ${EXTENDED}
javac -nowarn -source 11 -target 11 -Xlint:-options -cp "${PLATFORM}/android.jar" -d "${OUT}/classes" \
    "${BASE}"/java/dev/crust/*.java "${OUT}"/gen/java/dev/crust/gen/*.java
"${TOOLS}/d8" --lib "${PLATFORM}/android.jar" --min-api "${API}" --output "${OUT}/apk" \
    $(find "${OUT}/classes" -name '*.class')

# 4. the app's library, once for each kind of processor
build() {
    target="$1"
    abi="$2"
    env -u LD_LIBRARY_PATH "${RUSTC}" --edition 2024 --crate-type cdylib --crate-name showcase_crust -C opt-level=2 \
        -C strip=symbols --target "${target}" -C linker="${CLANG}/${target}${API}-clang" \
        --extern "sdk=${BASE}/build/${abi}/libsdk.rlib" \
        "${HERE}/src/showcase.crs" -o "${OUT}/apk/lib/${abi}/libshowcase_crust.so"
}
build x86_64-linux-android x86_64
build aarch64-linux-android arm64-v8a

# 5. the package: the manifest first, then the Java classes and the libraries beside it
"${TOOLS}/aapt2" link -o "${OUT}/base.apk" --manifest "${HERE}/AndroidManifest.xml" -I "${PLATFORM}/android.jar"
(cd "${OUT}/apk" && cp ../base.apk ../unaligned.apk && zip -q -r ../unaligned.apk classes.dex lib)
"${TOOLS}/zipalign" -f 4 "${OUT}/unaligned.apk" "${OUT}/showcase-crust.apk"

# 6. the signature: Android takes no package without one. A key for trying things out is made once.
KEY="${OUT}/debug.keystore"
if [ ! -f "${KEY}" ]; then
    keytool -genkeypair -keystore "${KEY}" -storepass android -keypass android -alias debug -keyalg RSA \
        -keysize 2048 -validity 10000 -dname "CN=Showcase CRust debug" > /dev/null 2>&1
fi
"${TOOLS}/apksigner" sign --ks "${KEY}" --ks-pass pass:android --key-pass pass:android "${OUT}/showcase-crust.apk" 2> /dev/null
echo "built: ${OUT}/showcase-crust.apk ($(stat -c %s "${OUT}/showcase-crust.apk") bytes)"

# 7. onto the device, and started
if [ "${1:-}" = "install" ]; then
    ADB="${SDK}/platform-tools/adb"
    "${ADB}" install -r "${OUT}/showcase-crust.apk"
    "${ADB}" shell am start -n "${PACKAGE}/dev.crust.Main"
fi
