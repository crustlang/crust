#!/bin/bash
# Makes the fork just built the default rustc: runs the language tests with it, and only when all pass
# copies rustc, rustdoc and their libraries into the toolchain folder below (rustup's "crust").
# 방금 빌드한 포크를 기본 rustc 로 올린다. 언어 시험을 먼저 돌리고, 전부 통과할 때만 옮긴다.
set -uo pipefail
STAGE="$(cd "$(dirname "$0")/.." && pwd)/build/host/stage1"
TOOLCHAIN="${HOME}/Works/CRust/toolchain"
RESULT="$(cd "$(dirname "$0")/.." && pwd)/build/crust-logs/tests.txt"
mkdir -p "$(dirname "${RESULT}")"

RUSTC="${STAGE}/bin/rustc" bash "$(dirname "$0")/tests/run.sh" > "${RESULT}"
failed="$(grep -vc '^ok' "${RESULT}")"
if [ "${failed}" != "0" ]; then
    echo "not promoted: ${failed} tests fail"
    grep -v '^ok' "${RESULT}"
    exit 1
fi
if [ ! -x "${STAGE}/bin/rustdoc" ]; then
    echo "not promoted: no rustdoc in ${STAGE}/bin"
    exit 1
fi
rsync -a --delete "${STAGE}/lib/" "${TOOLCHAIN}/lib/"
cp -L "${STAGE}/bin/rustc" "${TOOLCHAIN}/bin/rustc.new" && mv "${TOOLCHAIN}/bin/rustc.new" "${TOOLCHAIN}/bin/rustc"
cp -L "${STAGE}/bin/rustdoc" "${TOOLCHAIN}/bin/rustdoc.new" && mv "${TOOLCHAIN}/bin/rustdoc.new" "${TOOLCHAIN}/bin/rustdoc"
echo "promoted: $(grep -c '^ok' "${RESULT}") tests pass; $("${TOOLCHAIN}/bin/rustc" -V)"
