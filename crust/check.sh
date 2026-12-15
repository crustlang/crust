#!/bin/bash
# Type-checks the bridge crate inside the rustc checkout (quick), and shows the first errors.
# 다리 크레이트만 타입 검사한다(빠르다). 처음 나온 에러를 보여 준다.
export PATH="${HOME}/.local/bin:${HOME}/.cargo/bin:${PATH}"
cd "$(dirname "$0")/.." || exit 1
LOG="build/crust-logs/build.log"
mkdir -p "$(dirname "${LOG}")"
echo "== $(date '+%T') check compiler/rustc_crs" >> "${LOG}"
./x check compiler/rustc_crs >> "${LOG}" 2>&1
code=$?
echo "== $(date '+%T') check done, exit ${code}" >> "${LOG}"
echo "exit ${code}"
tail -n 200 "${LOG}" | grep -n -E "^(error|warning: unused)" -A14 | tail -90 | cut -c1-190
exit ${code}
