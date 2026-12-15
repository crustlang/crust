#!/bin/bash
# Every UI test through the converter, 24 at a time; one line each in results.txt, then a summary.
# UI 시험 전부를 변환기에 통과시킨다. 24개씩 함께, 결과는 results.txt 에 한 줄씩, 끝에 요약.
set -u
UI="${HOME}/Works/CRust/rustc/tests/ui"
WORK="${HOME}/tmp/crust/roundtrip"
JOBS=24

mkdir -p "${WORK}/out"
cd "${UI}" || exit 1
date '+start %T'
find . -name '*.rs' -not -path '*/auxiliary/*' | sort | xargs -P "${JOBS}" -n 1 bash "$(cd "$(dirname "$0")" && pwd)/one.sh" > "${WORK}/results.txt" 2> "${WORK}/runner.err"
date '+end %T'
cut -d' ' -f1 "${WORK}/results.txt" | sort | uniq -c | sort -rn
