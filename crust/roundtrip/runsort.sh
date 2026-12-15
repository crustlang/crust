#!/bin/bash
# Sorts the run differences: a test whose own .rs prints differently from run to run (threads, hashing, time,
# addresses) is "moves by itself"; otherwise the first line where the .rs and the .crs part is shown.
# 실행 차이를 가른다. 원본 .rs 가 돌 때마다 다르게 찍으면 "원래 흔들림", 아니면 처음 갈라지는 줄을 보여 준다.
set -u
WORK="${HOME}/tmp/crust/roundtrip"
LIBS="${HOME}/Works/CRust/toolchain/lib/rustlib/x86_64-unknown-linux-gnu/lib"
cd "${WORK}/out" || exit 1
for name in $(grep -E '^RUN ' "${WORK}/results.txt" | cut -d' ' -f2); do
    base="$(echo "${name%.rs}" | tr '/' '_')"
    one="$(LD_LIBRARY_PATH="${LIBS}" timeout 10 "./${base}.rbin" 2>&1; echo "exit $?")"
    two="$(LD_LIBRARY_PATH="${LIBS}" timeout 10 "./${base}.rbin" 2>&1; echo "exit $?")"
    crs="$(LD_LIBRARY_PATH="${LIBS}" timeout 10 "./${base}.cbin" 2>&1; echo "exit $?")"
    if [ "${one}" != "${two}" ]; then
        echo "moves-by-itself ${name}"
    else
        first="$(diff <(echo "${one}") <(echo "${crs}") | grep -m2 -E '^[<>]' | tr '\n' ' ' | cut -c1-150)"
        echo "differs ${name} :: ${first}"
    fi
done
