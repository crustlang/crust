#!/bin/bash
# The round trip's report: counts, the .crs errors grouped with one example line each, and the run differences.
# 왕복 시험 보고서: 개수, 에러 종류별 묶음과 예 한 줄, 실행 차이.
set -u
WORK="${HOME}/tmp/crust/roundtrip"
R="${WORK}/results.txt"
cd "${WORK}" || exit 1
{
    echo "# crust converter round trip over rustc's tests/ui ($(date '+%F %T'))"
    echo
    echo "Each test: the .rs builds with crust's rustc, -Zunpretty=crs writes it as .crs, the .crs must build too,"
    echo "and a run-pass test must print and end the same. Tests leaning on other files are skipped."
    echo
    echo "| result | count |"
    echo "|---|---|"
    for k in OK CRS RUN CONVERT SKIP; do echo "| ${k} | $(grep -c "^${k} " "${R}") |"; done
    echo
    echo "## .crs errors, most common first (count, error, one test, the line it points at)"
    echo
    grep -E '^CRS ' "${R}" | sed 's/^CRS [^ ]* :: //' | sort | uniq -c | sort -rn | head -40 | while read -r count error; do
        test="$(grep -E '^CRS ' "${R}" | grep -F ":: ${error}" | head -1 | cut -d' ' -f2)"
        base="out/$(echo "${test%.rs}" | tr '/' '_')"
        line="$(grep -m1 -A4 -E '^error' "${base}.crserr" | grep -m1 -E '^ *[0-9]+ \|' | sed 's/^ *//')"
        echo "- ${count} \`${error}\` — ${test}"
        echo "  \`${line}\`"
    done
    echo
    echo "## run differences"
    echo
    grep -E '^RUN ' "${R}" | cut -d' ' -f2 | sed 's/^/- /'
} > "${WORK}/REPORT.md"
wc -l "${WORK}/REPORT.md"
