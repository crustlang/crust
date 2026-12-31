#!/bin/bash
# Builds crustd and its driver into target/release. Run it again after a new compiler was promoted: the driver uses the
# compiler's own libraries, and works with that one build of them only. (With no driver for it, crustd still shows the
# errors on every save.)
#
# The driver is built the way the compiler was: by the stage 0 compiler, against the crates stage 1 was made of. They
# lie in the build folder of the repository after ./x build, and are only read here.
#   bash build.sh                       for the toolchain in use
#   bash build.sh <toolchain> <parts>   for another one, with the stage0-sysroot folder it was made from
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
CRUST="$(cd "${HERE}/../../../.." && pwd)"
TOOLCHAIN="${1:-${CRUST}/toolchain}"
STAGE0="${CRUST}/stage0/bin/rustc"
PARTS="${2:-${CRUST}/rustc/build/host/stage0-sysroot}"
CRATES="${PARTS}/lib/rustlib/x86_64-unknown-linux-gnu/lib"
OUT="${HERE}/target/release"

cd "${HERE}"
env -u LD_LIBRARY_PATH nice cargo build --release --quiet

# The crates have to be the ones the toolchain's compiler came from: the same library, to the byte.
library="$(basename "$(ls "${TOOLCHAIN}"/lib/librustc_driver-*.so)")"

if ! cmp -s "${TOOLCHAIN}/lib/${library}" "${CRATES}/${library}"; then
    echo "crustd is built, the driver is not: ${CRATES} holds the parts of another compiler than ${TOOLCHAIN}." >&2
    echo "Build and promote the compiler (crust/build.sh, crust/promote.sh), then run this again." >&2
    exit 1
fi

env -u LD_LIBRARY_PATH nice "${STAGE0}" --sysroot "${PARTS}" -O -C prefer-dynamic \
    -C "link-arg=-Wl,-rpath,${TOOLCHAIN}/lib" --crate-name crustd_rustc \
    driver/main.crs -o "${OUT}/crustd-rustc.new"
mv "${OUT}/crustd-rustc.new" "${OUT}/crustd-rustc"
stat -c "${library} %s %Y" "${TOOLCHAIN}/lib/${library}" > "${OUT}/crustd-rustc.stamp"
echo "built: ${OUT}/crustd and its driver"
