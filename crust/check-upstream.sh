#!/bin/bash
# The other way round from bootstrap-rs.sh: the crust toolchain builds pure Rust, rust-lang's own latest source,
# untouched, as stage 0. However much of rustc turns into crust, crust must still be able to bring its parent
# back. Run it before every release. When it fails because rust-lang moved to a new version, that is the sign
# to bring rust-lang's changes into crust.
# bootstrap-rs.sh 의 반대 방향: crust 툴체인으로 손대지 않은 최신 rust-lang 원본을 빌드한다. rustc 를 아무리 crust 로
# 바꿔도 crust 는 조상 Rust 를 되살릴 수 있어야 한다. 릴리스 전에 돌린다. rust-lang 이 버전을 올려서 실패하면,
# 그게 업스트림을 받아 올 때라는 신호다.
set -u
UPSTREAM="${HOME}/Works/CRust/upstream"
TOOLCHAIN="${HOME}/Works/CRust/toolchain"
CARGO="${HOME}/Works/CRust/stage0/bin/cargo"
WORK="${HOME}/tmp/crust/upstream-check"
REPO="https://github.com/rust-lang/rust"

mkdir -p "${WORK}"
[ -d "${UPSTREAM}" ] || git clone -q --depth 50 "${REPO}" "${UPSTREAM}" || exit 1

# 1. the latest rust-lang source, exactly as it is there
cd "${UPSTREAM}" || exit 1
git fetch -q --depth 50 origin main && git checkout -q --detach FETCH_HEAD || exit 1
echo "rust-lang $(git log -1 --format='%h %cd' --date=short), version $(cat src/version)"
echo "crust     $(env -u LD_LIBRARY_PATH "${TOOLCHAIN}/bin/rustc" -V)"

# 2. the crust toolchain as stage 0 (bootstrap.toml is not tracked there, so the source stays untouched)
printf 'profile = "compiler"\nchange-id = "ignore"\n\n[build]\nrustc = "%s"\ncargo = "%s"\nlocal-rebuild = true\n' \
    "${TOOLCHAIN}/bin/rustc" "${CARGO}" > bootstrap.toml
if ! ./x build --stage 1 library > "${WORK}/build.log" 2>&1; then
    echo "FAIL: crust could not build rust-lang's rustc (${WORK}/build.log)"
    grep -E '^error' -A6 "${WORK}/build.log" | head -20
    exit 1
fi

# 3. what it built runs a program
printf 'fn main() {\n    println!("hello from pure Rust, built by crust");\n}\n' > "${WORK}/hello.rs"
env -u LD_LIBRARY_PATH "${UPSTREAM}/build/host/stage1/bin/rustc" "${WORK}/hello.rs" -o "${WORK}/hello" || exit 1
"${WORK}/hello"
echo "ok: crust builds pure Rust"
