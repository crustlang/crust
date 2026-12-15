#!/bin/bash
# Copies the parser's .crs files into rustc_crs. The folder is the first argument, or the parser repo.
# 파서의 .crs 파일들을 rustc_crs 로 복사한다. 폴더는 첫 인자, 없으면 파서 저장소.
set -euo pipefail
FROM="${1:-${HOME}/Works/CRust/parser/src}"
TO="$(cd "$(dirname "$0")/.." && pwd)/compiler/rustc_crs/src"
for name in token lexer tree parser types items patterns generics; do
    cp "${FROM}/${name}.crs" "${TO}/${name}.crs"
done
echo "synced from ${FROM}"
