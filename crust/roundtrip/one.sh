#!/bin/bash
# One UI test through the converter: the .rs must build with our rustc first; then its .crs must build too, and a
# run-pass test must print the same and end the same. Prints one line: OK, SKIP, CONVERT, CRS or RUN.
# UI 시험 하나를 변환기에 통과시킨다. 원본이 먼저 빌드돼야 하고, 바꾼 .crs 도 빌드돼야 하며, run-pass 시험은
# 출력과 끝난 모양까지 같아야 한다.
set -u
UI="${HOME}/Works/CRust/rustc/tests/ui"
RUSTC="${HOME}/Works/CRust/toolchain/bin/rustc"
# The standard library as a shared one, so each run test is a small file (it runs with LIBS on its path).
LIBS="${HOME}/Works/CRust/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/lib"
OUT="${HOME}/tmp/crust/roundtrip/out"
NAME="${1#./}"
SRC="${UI}/${NAME}"
BASE="${OUT}/$(echo "${NAME%.rs}" | tr '/' '_')"

# Tests that lean on other files or on several runs cannot be taken out alone.
if grep -qE '^//@ *(aux-build|aux-crate|aux-bin|proc-macro|revisions|build-aux-docs|run-flags|exec-env|rustc-env)' "${SRC}" \
    || grep -qE '^\s*(pub(\([a-z]+\))? )?mod [A-Za-z_0-9]+;|include(_str|_bytes)?!|#\[path' "${SRC}"; then
    echo "SKIP other-files ${NAME}"
    exit 0
fi
EDITION="$(sed -n 's#^//@ *edition: *\([0-9]*\).*#\1#p' "${SRC}" | head -1)"
EDITION="${EDITION:-2015}"
FLAGS="$(sed -n 's#^//@ *compile-flags: *##p' "${SRC}" | tr '\n' ' ')"
case "${FLAGS}" in
    *aux*|*-L*|*--extern*|*unpretty*|*--test*|*--crate-type*|*-o\ *) echo "SKIP flags ${NAME}"; exit 0 ;;
esac
RUN=0
grep -qE '^//@ *run-pass' "${SRC}" && RUN=1

# rustc with the test's edition and flags; a run test is built, the others only checked.
build() {
    if [ "${RUN}" = "1" ]; then
        env -u LD_LIBRARY_PATH "${RUSTC}" --edition "${EDITION}" ${FLAGS} -A warnings -C prefer-dynamic --crate-name t "$1" -o "$2" 2> "$3"
    else
        env -u LD_LIBRARY_PATH "${RUSTC}" --edition "${EDITION}" ${FLAGS} -A warnings --crate-name t --emit=metadata "$1" -o "$2" 2> "$3"
    fi
}

if ! timeout 60 bash -c "$(declare -f build); RUN=${RUN} RUSTC='${RUSTC}' EDITION='${EDITION}' FLAGS='${FLAGS}' build '${SRC}' '${BASE}.rbin' '${BASE}.rerr'"; then
    echo "SKIP original ${NAME}"
    exit 0
fi
if ! timeout 60 env -u LD_LIBRARY_PATH "${RUSTC}" -Zunpretty=crs --edition "${EDITION}" "${SRC}" > "${BASE}.crs" 2> "${BASE}.cerr"; then
    echo "CONVERT ${NAME} :: $(grep -m1 -E 'error|panicked' "${BASE}.cerr" | cut -c1-160)"
    exit 0
fi
if ! timeout 60 bash -c "$(declare -f build); RUN=${RUN} RUSTC='${RUSTC}' EDITION='${EDITION}' FLAGS='${FLAGS}' build '${BASE}.crs' '${BASE}.cbin' '${BASE}.crserr'"; then
    echo "CRS ${NAME} :: $(grep -m1 -E '^error|panicked' "${BASE}.crserr" | cut -c1-160)"
    exit 0
fi
if [ "${RUN}" = "1" ]; then
    a="$(cd "${OUT}" && LD_LIBRARY_PATH="${LIBS}" timeout 10 "${BASE}.rbin" 2> /dev/null; echo "exit $?")"
    b="$(cd "${OUT}" && LD_LIBRARY_PATH="${LIBS}" timeout 10 "${BASE}.cbin" 2> /dev/null; echo "exit $?")"
    if [ "${a}" != "${b}" ]; then
        echo "RUN ${NAME} :: the .rs and the .crs print or end differently"
        exit 0
    fi
fi
echo "OK ${NAME}"
