#!/bin/bash
# The changes to rustc itself, run again on a new rustc checkout (on this branch they are already in).
# Each script leaves a file alone when it is already changed.
# rustc 본체의 수정을 새 rustc 소스에 다시 적용한다. 이 브랜치에는 이미 들어 있다. 이미 바뀐 파일은 건너뛴다.
set -euo pipefail
export PATH="${HOME}/.nvm/versions/node/v24.15.0/bin:${PATH}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
cd "${ROOT}"
if ! grep -q 'rustc_crs' compiler/rustc_interface/Cargo.toml; then
    sed -i 's|^rustc_crate_store = { path = "../rustc_crate_store" }|rustc_crate_store = { path = "../rustc_crate_store" }\nrustc_crs = { path = "../rustc_crs" }|' compiler/rustc_interface/Cargo.toml
fi
node "${HERE}/hook.mjs" compiler/rustc_interface/src/passes.rs
node "${HERE}/piece.mjs" compiler/rustc_parse/src/lib.rs
node "${HERE}/module.mjs" "${ROOT}"
node "${HERE}/blockhook.mjs" "${ROOT}"
