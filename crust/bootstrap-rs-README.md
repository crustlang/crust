# crust bootstrap set: the .crs crates as plain Rust

crust's repository holds three crates written in crust itself: the crust parser (`compiler/rustc_crs/src/*.crs`),
rustc's own lexer (`compiler/rustc_lexer`) and parser (`compiler/rustc_parse`). Only a compiler that reads .crs can
build them, and the released one is for Linux x86_64 only. This set is the same three crates as plain Rust, so the official Rust can build a first
crust on any system rustc runs on (Windows, macOS, …). After that, crust builds itself.

crust 저장소에는 crust 로 쓴 크레이트가 셋 있어서 .crs 를 읽는 컴파일러로만 빌드됩니다. 이 묶음은 그 셋을 보통의
Rust 로 바꾼 것입니다. 공식 Rust 로 첫 crust 를 만들 수 있고, 그 뒤로는 crust 가 자기를 빌드합니다.

Made from crust main b56e350c1ea (rustc_crs: written out by the converter, -Zunpretty=normal; rustc_parse and
rustc_lexer: rustc's own .rs from the commit before each became .crs). Checked on Linux: official Rust beta 1.101 as stage 0 built it in
under 4 minutes, and the result passes crust's 89 language tests.

## Steps

1. Clone crust (`git clone --depth 50 https://github.com/crustlang/crust`) and go into it.
2. Take out the .crs files of the three crates: `compiler/rustc_crs/src/*.crs`, `compiler/rustc_lexer/src/*.crs`
   and `compiler/rustc_parse/src/**/*.crs`.
3. Copy this set over the clone (`compiler/` here goes onto `compiler/` there; the Cargo.toml files too).
4. A `bootstrap.toml` with no `[build] rustc`, so bootstrap downloads the official Rust it wants:

       profile = "compiler"
       change-id = "ignore"

5. `./x build --stage 1 library` (`x.ps1` on Windows). `build/host/stage1` is now a crust toolchain.
6. Put the clone back as it was (`git checkout -- . && git clean -fd compiler`), point `bootstrap.toml` at that
   toolchain (`[build] rustc = …/stage1/bin/rustc`, `cargo = …`, `local-rebuild = true`; see
   `crust/bootstrap.toml.example`), and build crust from its own .crs sources.
