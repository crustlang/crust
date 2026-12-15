#!/bin/bash
# Builds the stage 1 compiler (with the .crs bridge in it), the standard library and rustdoc.
# 1단계 컴파일러(.crs 다리 포함), 표준 라이브러리, rustdoc 을 빌드한다.
export PATH="${HOME}/.local/bin:${HOME}/.cargo/bin:${PATH}"
cd "$(dirname "$0")/.." || exit 1
LOG="build/crust-logs/build.log"
mkdir -p "$(dirname "${LOG}")"
echo "== $(date '+%T') build stage 1 (compiler with the .crs bridge, std, rustdoc)" >> "${LOG}"
start=$(date +%s)
./x build --stage 1 library src/tools/rustdoc >> "${LOG}" 2>&1
code=$?
echo "== $(date '+%T') build done, exit ${code}, $(( $(date +%s) - start )) seconds" >> "${LOG}"
tail -n 3 "${LOG}"
tail -n 400 "${LOG}" | grep -n -E "^error" -A12 | tail -40 | cut -c1-190
exit ${code}
