#!/bin/bash
# Builds and tests crates from the cargo cache as they are (Rust), with the crust toolchain.
# Prints one line per crate: how many tests passed and failed.
#   bash crust/crates/rs.sh itertools-0.16.0 rayon-1.12.0
set -u
REG="$(ls -d "${HOME}"/.cargo/registry/src/index.crates.io-*/ | head -1)"
OUT="${HOME}/tmp/crust/crates3/rs"
export PATH="${HOME}/.cargo/bin:${PATH}"

mkdir -p "${OUT}"
for crate in "$@"; do
    dir="${OUT}/${crate}"
    [ -e "${dir}" ] || { cp -r "${REG}/${crate}" "${dir}" && chmod -R u+w "${dir}"; }
    cd "${dir}" || continue
    cargo +crust test --no-fail-fast > "${OUT}/${crate}.log" 2>&1
    code=$?
    passed="$(grep -E '^test result' "${OUT}/${crate}.log" | awk '{s += $4} END {print s + 0}')"
    failed="$(grep -E '^test result' "${OUT}/${crate}.log" | awk '{s += $6} END {print s + 0}')"
    echo "${crate}: exit ${code}, ${passed} passed, ${failed} failed"
done
