#!/bin/bash
# Copies a crate from the cargo cache, turns every .rs under src/ into .crs with the converter
# (rustc -Zunpretty=crs), points the lib at src/lib.crs, and tests it with the crust toolchain.
# A file the converter cannot turn stays .rs: a crate may mix both. The crate's own tests/ stay Rust,
# so Rust tests check the library built from .crs.
#   bash crust/crates/crs.sh itertools-0.16.0 rayon-1.12.0
set -u
REG="$(ls -d "${HOME}"/.cargo/registry/src/index.crates.io-*/ | head -1)"
RUSTC="${HOME}/Works/CRust/toolchain/bin/rustc"
OUT="${HOME}/tmp/crust/crates3/crs"
export PATH="${HOME}/.cargo/bin:${PATH}"

mkdir -p "${OUT}/_orig" "${OUT}/_logs"
for crate in "$@"; do
    dir="${OUT}/${crate}"
    [ -e "${dir}" ] && mv "${dir}" "${OUT}/_orig/${crate}-old-$(date +%s)"
    cp -r "${REG}/${crate}" "${dir}"
    chmod -R u+w "${dir}"
    cd "${dir}" || continue
    edition="$(sed -n 's/^edition *= *"\([0-9]*\)".*/\1/p' Cargo.toml | head -1)"
    edition="${edition:-2015}"
    turned=0
    kept=0
    while IFS= read -r file; do
        crs="${file%.rs}.crs"
        err="${OUT}/_logs/${crate}/${file}.err"
        mkdir -p "$(dirname "${err}")" "${OUT}/_orig/${crate}/$(dirname "${file}")"
        if env -u LD_LIBRARY_PATH "${RUSTC}" -Zunpretty=crs --edition "${edition}" "${file}" > "${crs}" 2> "${err}"; then
            mv "${file}" "${OUT}/_orig/${crate}/${file}"
            turned=$((turned + 1))
        else
            mv "${crs}" "${err%.err}.failed.crs"
            kept=$((kept + 1))
        fi
    done < <(find src -name '*.rs' | sort)
    if [ -e src/lib.crs ]; then
        if grep -q '^\[lib\]' Cargo.toml; then
            sed -i '/^path = "src\/lib.rs"/d' Cargo.toml
            sed -i '/^\[lib\]/a path = "src/lib.crs"' Cargo.toml
        else
            printf '\n[lib]\npath = "src/lib.crs"\n' >> Cargo.toml
        fi
    fi
    # An old proc-macro2 that a test dependency asks for switches on nightly features that are gone.
    # 시험 의존성이 부르는 옛 proc-macro2 는 없어진 nightly 기능을 켠다.
    cargo +crust update -q -p proc-macro2 > /dev/null 2>&1
    cargo +crust test --no-fail-fast > "${OUT}/_logs/${crate}.test.log" 2>&1
    code=$?
    passed="$(grep -E '^test result' "${OUT}/_logs/${crate}.test.log" | awk '{s += $4} END {print s + 0}')"
    failed="$(grep -E '^test result' "${OUT}/_logs/${crate}.test.log" | awk '{s += $6} END {print s + 0}')"
    errors="$(grep -c '^error' "${OUT}/_logs/${crate}.test.log")"
    echo "${crate}: ${turned} files .crs, ${kept} kept .rs; exit ${code}, ${errors} errors, ${passed} passed, ${failed} failed"
done
