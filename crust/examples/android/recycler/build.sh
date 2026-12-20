#!/bin/bash
# Builds the Recycler CRust app for Android: an app that uses Android libraries from outside Android itself
# (androidx RecyclerView and CardView). The libraries come down from Google's store with what they need
# (fetch.mjs); their resources go into the .apk, their classes into classes.dex, and the classes the app uses are
# written out for CRust (generate.mjs --bind, --extend). No Gradle: only the Android SDK's own tools.
# Recycler CRust 안드로이드 앱을 만든다. 안드로이드 바깥의 라이브러리(androidx)를 쓰는 앱이다. 라이브러리는
# 구글 저장소에서 필요한 것들과 함께 받아 오고, 리소스는 .apk 에, 클래스는 classes.dex 에 넣으며,
# 앱이 쓰는 클래스는 CRust 로 찍어 낸다.
#
# Needs: the Android SDK with an NDK in it, a JDK, the network for the first build, and a crust compiler whose
# standard library was built for the two Android targets (see ../hello/README.md).
#   bash build.sh            build/recycler-crust.apk
#   bash build.sh install    also puts it on the device or emulator that adb sees, and starts it
set -eu
SDK="${HOME}/Android/Sdk"
RUSTC="${HOME}/Works/CRust/toolchain/bin/rustc"
JAVA_HOME="${HOME}/.local/opt/android-studio/jbr"
API="24"
PACKAGE="dev.crust.recycler"
# The libraries the app asks for; what they need comes along.
LIBRARIES="androidx.recyclerview:recyclerview:1.3.2 androidx.cardview:cardview:1.0.0"
# Of all that comes down, the libraries whose classes the app's CRust names.
BOUND="androidx.recyclerview.recyclerview androidx.cardview.cardview"
# The classes of those libraries the app stands above, each with the methods it answers.
EXTENDED='androidx/recyclerview/widget/RecyclerView$Adapter:getItemCount androidx/recyclerview/widget/RecyclerView$ViewHolder:'

HERE="$(cd "$(dirname "$0")" && pwd)"
BASE="$(cd "${HERE}/../../../android" && pwd)"
NDK="$(ls -d "${SDK}"/ndk/* | sort -V | tail -1)"
TOOLS="$(ls -d "${SDK}"/build-tools/* | sort -V | tail -1)"
PLATFORM="$(ls -d "${SDK}"/platforms/android-* | sort -V | tail -1)"
CLANG="${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin"
NODE="$(command -v node || ls -d "${HOME}"/.nvm/versions/node/*/bin/node | tail -1)"
OUT="${HERE}/build"
export JAVA_HOME PATH="${JAVA_HOME}/bin:${PATH}"

mkdir -p "${OUT}/apk/lib/x86_64" "${OUT}/apk/lib/arm64-v8a" "${OUT}/classes" "${OUT}/gen" "${OUT}/jars" "${OUT}/res" "${OUT}/r"

# 1. what the app stands on
bash "${BASE}/build.sh"

# 2. the libraries: brought down once, then taken apart. An .aar holds classes.jar, res/ and a manifest that
#    names the package its resources belong to.
"${NODE}" "${BASE}/fetch.mjs" "${OUT}/libs" ${LIBRARIES} > "${OUT}/libs.txt"
PACKAGES=""
OVERLAYS=""
for file in "${OUT}"/libs/*; do
    name="$(basename "${file}")"
    name="${name%.*}"
    if [ "${file##*.}" = "jar" ]; then
        cp "${file}" "${OUT}/jars/${name}.jar"
        continue
    fi
    mkdir -p "${OUT}/aar/${name}"
    unzip -q -o "${file}" -d "${OUT}/aar/${name}"
    cp "${OUT}/aar/${name}/classes.jar" "${OUT}/jars/${name}.jar"
    PACKAGES="${PACKAGES}:$(sed -n 's/.*package="\([^"]*\)".*/\1/p' "${OUT}/aar/${name}/AndroidManifest.xml" | head -1)"
    if [ -d "${OUT}/aar/${name}/res" ] && [ -n "$(ls "${OUT}/aar/${name}/res")" ]; then
        "${TOOLS}/aapt2" compile --dir "${OUT}/aar/${name}/res" -o "${OUT}/res/${name}.zip"
        OVERLAYS="${OVERLAYS} -R ${OUT}/res/${name}.zip"
    fi
done

# 3. the package: the manifest and the libraries' resources. Each library finds its resources through a class R
#    of its own package, written out here as Java.
"${TOOLS}/aapt2" link -o "${OUT}/base.apk" --manifest "${HERE}/AndroidManifest.xml" -I "${PLATFORM}/android.jar" \
    ${OVERLAYS} --auto-add-overlay --java "${OUT}/r" --extra-packages "${PACKAGES#:}"

# 4. the classes the app's CRust names, and the ones it stands above
BOUND_JARS=""
for prefix in ${BOUND}; do
    BOUND_JARS="${BOUND_JARS} $(ls "${OUT}"/jars/"${prefix}"-*.jar)"
done
"${NODE}" "${BASE}/generate.mjs" "${PLATFORM}/android.jar" --bind "${OUT}/gen" ${BOUND_JARS}
"${NODE}" "${BASE}/generate.mjs" "${PLATFORM}/android.jar" --extend "${OUT}/gen" ${BOUND_JARS} ${EXTENDED}

# 5. the Java side: the door, the classes written out above and the R classes are compiled; then they and
#    every library become dex
CLASSPATH="${PLATFORM}/android.jar$(printf ':%s' "${OUT}"/jars/*.jar)"
javac -nowarn -source 11 -target 11 -Xlint:-options -cp "${CLASSPATH}" -d "${OUT}/classes" \
    "${BASE}"/java/dev/crust/*.java "${OUT}"/gen/java/dev/crust/gen/*.java $(find "${OUT}/r" -name '*.java')
"${TOOLS}/d8" --lib "${PLATFORM}/android.jar" --min-api "${API}" --output "${OUT}/apk" \
    $(find "${OUT}/classes" -name '*.class') "${OUT}"/jars/*.jar

# 6. the app's library, once for each kind of processor
build() {
    target="$1"
    abi="$2"
    env -u LD_LIBRARY_PATH "${RUSTC}" --edition 2024 --crate-type cdylib --crate-name recycler_crust -C opt-level=2 \
        -C strip=symbols --target "${target}" -C linker="${CLANG}/${target}${API}-clang" \
        --extern "sdk=${BASE}/build/${abi}/libsdk.rlib" \
        "${HERE}/src/recycler.crs" -o "${OUT}/apk/lib/${abi}/librecycler_crust.so"
}
build x86_64-linux-android x86_64
build aarch64-linux-android arm64-v8a

# 7. everything into the package
(cd "${OUT}/apk" && cp ../base.apk ../unaligned.apk && zip -q -r ../unaligned.apk classes*.dex lib)
"${TOOLS}/zipalign" -f 4 "${OUT}/unaligned.apk" "${OUT}/recycler-crust.apk"

# 8. the signature: Android takes no package without one. A key for trying things out is made once.
KEY="${OUT}/debug.keystore"
if [ ! -f "${KEY}" ]; then
    keytool -genkeypair -keystore "${KEY}" -storepass android -keypass android -alias debug -keyalg RSA \
        -keysize 2048 -validity 10000 -dname "CN=Recycler CRust debug" > /dev/null 2>&1
fi
"${TOOLS}/apksigner" sign --ks "${KEY}" --ks-pass pass:android --key-pass pass:android "${OUT}/recycler-crust.apk" 2> /dev/null
echo "built: ${OUT}/recycler-crust.apk ($(stat -c %s "${OUT}/recycler-crust.apk") bytes)"

# 9. onto the device, and started
if [ "${1:-}" = "install" ]; then
    ADB="${SDK}/platform-tools/adb"
    "${ADB}" install -r "${OUT}/recycler-crust.apk"
    "${ADB}" shell am start -n "${PACKAGE}/dev.crust.Main"
fi
