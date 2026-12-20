# crust/: the tools around this fork

This repository is rustc with a second front end: it reads `.crs` files with the parser in
`compiler/rustc_crs` (written in CRust itself), and turns that parser's tree into rustc's tree in
`compiler/rustc_crs/src/bridge.crs` (the bridge, in crust too). After that everything is plain rustc.
rustc's own lexer and parser, `compiler/rustc_lexer` and `compiler/rustc_parse`, are .crs too: the converter
(`rustc -Zunpretty=crs`) wrote them over from the .rs, and the rustc built with them passes rustc's whole UI suite.

| file | what it does |
|---|---|
| `GUIDE.md` | the language on one page, written for an AI model to read before it writes CRust; `Crust guide` prints it, and the tests build every program in it |
| `bootstrap.toml.example` | the build settings: copy it to `bootstrap.toml` and point it at a released toolchain |
| `build.sh` | builds the stage 1 compiler, the standard library and rustdoc (log in `build/crust-logs/`) |
| `check.sh` | type-checks `rustc_crs` only (quick) |
| `promote.sh` | runs the language tests with the new build and, when all pass, copies it into the toolchain folder named at its top |
| `check-upstream.sh` | the other way round from `bootstrap-rs.sh`: the crust toolchain builds rust-lang's source, untouched (in `~/Works/CRust/upstream`), and runs a program with it; run before every release. It takes the newest commit that still carries this fork's version; when rust-lang has moved on to the next version it says so in a note, and then it is time to bring rust-lang's changes in |
| `roundtrip/all.sh` | every UI test of rustc (about 21,000 files) through the converter: the .rs must build, its .crs too, and a run test must print the same; `report.sh` groups what fails, `runsort.sh` sorts the run differences; two minutes on chaos |
| `crates/rs.sh`, `crates/crs.sh` | crates from the cargo cache, tested with this toolchain: as they are (Rust), then with every file of `src/` turned into .crs (its `tests/` stay Rust and check the library built from .crs). itertools 0.16.0 and rayon 1.12.0 pass as Rust (666 and 578 tests), and with all of src/ turned into .crs they pass the same tests |
| `tools/diag-lang` | puts rustc's error messages into Korean, Traditional Chinese and Japanese with the OpenAI API (a crust program; the tables are `compiler/rustc_errors/lang/*.json`, and `CRUST_LANG=ko\|zh\|ja\|en` or the system language picks one) |
| `tools/parser-messages.mjs` | the messages of our own parser and bridge are written in Korean and English in the source; `list <file.json>` writes the English ones out, `diag-lang translate <file.json> compiler/rustc_errors/lang zh,ja` puts them into the Chinese and Japanese tables, and `check` (run by the tests) finds a message that has no translation yet |
| `sync.sh` | copies the parser's `.crs` files from a working copy of the parser (the folder given) into `compiler/rustc_crs/src` |
| `patches/` | the changes to rustc itself, as scripts that can be run again on a new rustc checkout |
| `android/` | the classes of the Android SDK written out as CRust (`generate.mjs` reads `android.jar`), on a bridge to Java of our own; the apps are in `examples/android/` |
| `tests/` | the language tests: `bash crust/tests/run.sh` |
| `examples/` | examples, and the parser step by step |
| `cli/` | the `Crust` tool |
| `macros/` | helper macros the tests use (`xprintln!` and friends) |
| `editor/` | Vim and Neovim files |
| `docs/` | design notes (Korean) and the logo |

The usual round: change the parser or `bridge.crs`, then `check.sh`, `build.sh`, `promote.sh`.

The compiler that builds this fork (stage 0) must read `.crs`, since the parser is written in it: it is a build
of the fork itself, such as the toolchain on the Releases page. When the parser starts to use a form that
stage 0 does not know yet, build once with the old form, make that build the new stage 0, and only then
change the parser's own source.
