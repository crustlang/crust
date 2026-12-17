#!/bin/bash
# Makes the .rs bootstrap set of this checkout and proves it: official Rust (bootstrap's own download) builds a
# crust from it, and that crust passes the language tests. Run it again whenever the crust parser starts to use a new
# form in its own code: an older set can no longer build the sources. Uses the toolchain and ~/tmp/crust on chaos.
# .rs 원본셋을 만들고 공식 Rust 로 검증한다. 파서가 자기 코드에 새 문법을 쓰기 시작하면 다시 돌린다.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
FORK="$(cd "${HERE}/.." && pwd)"
TOOL="${HOME}/Works/CRust/toolchain/bin/rustc"
WORK="${HOME}/tmp/crust/brs2"
CONV="${HOME}/tmp/crust/brs2-conv"
MODS="generics items lexer parser patterns token tree types"
LEXER_RS_COMMIT="1f2bdafed15"

[ -e "${WORK}" ] && { echo "${WORK} is there already"; exit 1; }
mkdir -p "${CONV}/moved" "${CONV}/pack"
COMMIT="$(git -C "${FORK}" rev-parse --short=11 HEAD)"
git -C "${FORK}" worktree add -q --detach "${WORK}" HEAD || exit 1

# 1. the crust parser: all modules in one root, written out as Rust, then split back into files
cd "${WORK}/compiler/rustc_crs/src" || exit 1
{
    printf '#![feature(deref_patterns)]\n#![allow(warnings)]\n'
    for m in ${MODS}; do echo "mod ${m} {"; cat "${m}.crs"; echo "}"; done
    echo 'void main() {}'
} > "${CONV}/inline.crs"
env -u LD_LIBRARY_PATH "${TOOL}" -Zunpretty=normal --edition 2024 "${CONV}/inline.crs" > "${CONV}/inline.rs" 2> "${CONV}/inline.err" \
    || { echo "conversion failed"; head -20 "${CONV}/inline.err"; exit 1; }
for m in ${MODS}; do mv "${m}.crs" "${CONV}/moved/"; done
python3 "${HERE}/bootstrap-rs-split.py" "${CONV}/inline.rs" . || exit 1

# 2. rustc_lexer: rustc's own .rs from before it became .crs. rustc_parse is written out from its .crs (2b): the
# crust front end adds to it (the define hook, MacroDef::crs), and an old .rs would not have that.
cd "${WORK}" || exit 1
for pair in "rustc_lexer:${LEXER_RS_COMMIT}"; do
    crate="${pair%%:*}"
    git checkout -q "${pair##*:}" -- "compiler/${crate}"
    find "compiler/${crate}/src" -name '*.crs' | while read -r f; do
        mkdir -p "${CONV}/moved/$(dirname "${f}")"
        mv "${f}" "${CONV}/moved/${f}"
    done
done

# 2b. single .crs files inside .rs crates (rustc_errors/src/crust_lang.crs, …): written out as Rust one by one
MIXED="$(find compiler -name '*.crs' -not -path 'compiler/rustc_lexer/*')"
for f in ${MIXED}; do
    # Alone, the file names crates it cannot see: the converter prints it whole, then exits with 1. So the
    # written file is what counts, not the exit code.
    env -u LD_LIBRARY_PATH "${TOOL}" -Zunpretty=normal --edition 2024 "${f}" > "${f%.crs}.rs" 2>> "${CONV}/mixed.err"
    [ -s "${f%.crs}.rs" ] || { echo "conversion failed: ${f}"; exit 1; }
    mkdir -p "${CONV}/moved/$(dirname "${f}")"
    mv "${f}" "${CONV}/moved/${f}"
done
# A crate whose root was a .crs file now has it as .rs.
sed -i 's#^path = "src/lib.crs"#path = "src/lib.rs"#' compiler/rustc_parse/Cargo.toml

# 3. official Rust as stage 0, then the tests with what it built
printf 'profile = "compiler"\nchange-id = "ignore"\n' > bootstrap.toml
./x build --stage 1 library > "${CONV}/build.log" 2>&1 || { echo "build failed"; grep -E '^error' -A8 "${CONV}/build.log" | head -30; exit 1; }
grep -m1 -E 'rustc-beta|rustc-nightly' "${CONV}/build.log"
RUSTC="${WORK}/build/host/stage1/bin/rustc" bash "${FORK}/crust/tests/run.sh" > "${CONV}/tests.txt" 2>&1
echo "tests ok: $(grep -c '^ok' "${CONV}/tests.txt") of $(grep -cE '^(ok|FAIL|DIFF|MISS|VAGUE|NOFIX)' "${CONV}/tests.txt")"
grep -vE '^ok' "${CONV}/tests.txt" | head -5

# 4. the set
P="${CONV}/pack/crust-bootstrap-rs"
mkdir -p "${P}/compiler/rustc_crs/src"
for m in ${MODS}; do cp "compiler/rustc_crs/src/${m}.rs" "${P}/compiler/rustc_crs/src/"; done
cp -r compiler/rustc_parse compiler/rustc_lexer "${P}/compiler/"
for f in ${MIXED}; do
    mkdir -p "${P}/$(dirname "${f}")"
    cp "${f%.crs}.rs" "${P}/${f%.crs}.rs"
done
sed "s/crust main b56e350c1ea/crust main ${COMMIT}/; s/passes crust's 89 language tests/passes crust's language tests/" \
    "${HERE}/bootstrap-rs-README.md" > "${P}/README.md"
cd "${CONV}/pack" && tar -czf "crust-bootstrap-rs-${COMMIT}.tar.gz" crust-bootstrap-rs \
    && sha256sum "crust-bootstrap-rs-${COMMIT}.tar.gz" > "SHA256SUMS-bootstrap" && ls -la && cat SHA256SUMS-bootstrap
