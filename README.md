<p align="center"><img src="crust/docs/logo.png" alt="CRust" width="240"></p>

# CRust

**English** · [한국어](#한국어)

C-ordered syntax on top of Rust. Types come before names, every new name is declared where it is made,
and rustc does all the rest: type checks, ownership, borrowing, lifetimes, optimisation.

> Strict syntax. Safe memory. Explicit intent.

```c
struct Point { i32 x; i32 y; }

i32 distance(&Point p) {
    return(p.x.abs() + p.y.abs());
}

void main() {
    Vec<Point> points = vec![Point { x = 3, y = -4 }, Point { x = 1, y = 1 }];

    for(&Point p in &points) {
        String size = choose(distance(p)) {
            0..=2 => "near".to_string(),
            _ => "far".to_string(),
        };

        println!("{size}");
    }

    require u32 port = "8080".parse::<u32>() catch(auto e) {
        eprintln!("bad port: {e}");
        return;
    }
    println!("listening on {port}");
}
```

This repository is a fork of [rustc](https://github.com/rust-lang/rust) with a second front end: `.crs` files
are read by a parser written in CRust itself (`compiler/rustc_crs`), and its tree is handed to rustc.
`.rs` files are read as before, and the two mix freely in one crate. Rust's own README is
[README-rust.md](README-rust.md).

## Principles

- Rules only take away ambiguity.
- One word does one job: `switch` branches, `choose` picks a value, `require` takes a value out, `is` asks about
  a shape, `in` about values.
- A name is made only where `Type name` or `auto name` stands. Nothing is declared silently.

## Rust and CRust side by side

| Rust | CRust |
|---|---|
| `let x: u32 = 5;` / `let x = 5;` | `u32 x = 5;` / `auto x = 5;` |
| `let mut n = 0;` | `mut auto n = 0;` |
| `fn add(a: i32, b: i32) -> i32` | `i32 add(i32 a, i32 b)` |
| `fn main()` | `void main()` |
| a tail value `a + b` | `return(a + b);` |
| `match` as a statement | `switch(v) { Some(u32 n) => { … } None => {} }` |
| `match` as a value | `choose(v) { Some(u32 n) => n, None => 0 }` |
| `let Some(x) = opt else { … };` | `require u32 x = opt else { … }` |
| `matches!(v, Some(_))` | `v is Some(_)` |
| `matches!(c, 'a'..='z' \| '_')` | `c in ['a'..='z', '_']` |
| `fn f<T: Clone>(…) where U: Copy` | `void f<Clone T>(…) where Copy U` |
| `[0u8; 80]` | `u8 buf[80] = {0};` |
| `\|a: i32\| a + 1` / `\|x\| x + 1` | `(i32 a) -> a + 1` / `(auto x) -> x + 1` |
| `macro_rules! square { ($x:expr) => { $x * $x }; }` | `define square($x:expr) { $x * $x }` |

`?`, `.await`, traits, generics, Rust's own macros (`println!`, `vec!`, derives) and the whole standard library are
the same as in Rust.
Write a Rust form by habit and the error tells you the CRust form, with your line rewritten:

```
error: let statements are not used
 --> wrong.crs:2:5
  |
2 |     let x = 1;
  |     ^^^^^^^^^
help: declare with `Type name = value;` or `auto name = value;`
  |
2 -     let x = 1;
2 +     auto x = 1;
```

Messages come in English or Korean: `CRUST_LANG=en` or `CRUST_LANG=ko`, otherwise the system language decides.

## Getting it

A built toolchain is on the [Releases](../../releases) page: Linux x86_64 with glibc 2.39 or newer
(Ubuntu 24.04, Debian 13, Fedora 40 and later). A C linker (`cc`) is needed, as for Rust.

```sh
sha256sum -c SHA256SUMS
tar -I zstd -xf crust-*-x86_64-unknown-linux-gnu.tar.zst
rustup toolchain link crust "$PWD/crust-toolchain"     # or put crust-toolchain/bin on your PATH

rustc +crust hello.crs && ./hello
```

For Android there is a second, optional file, `crust-*-android-std.tar.zst`: the standard library for
`x86_64-linux-android` and `aarch64-linux-android`. Unpack it in the same folder (it goes into
`crust-toolchain`); the NDK is still needed for its linker. `crust/examples/android/hello` is an app made that way.

In a cargo crate, point the target at a `.crs` file and build with that toolchain (`cargo +crust run`):

```toml
[[bin]]
name = "hello"
path = "src/main.crs"
```

### Tools

- `crust/cli`: `Crust`, which runs a file as a script (`Crust hello.crs`), makes a `.crs` crate (`Crust new`),
  passes `build`, `run`, `test` and `check` on to cargo, and converts files both ways:
  `Crust convert a.rs b.crs` writes `a.crs` and `b.rs` next to them, and `Crust fmt` lays `.crs` files out
  (crustfmt: it moves only line breaks, indents and blank lines, never a token; `--check` for CI). Eight crates from crates.io (itoa, ryu, dissimilar,
  smallvec, either and others) pass their own tests after the trip to `.crs`.
  Build it with `cargo +crust build --release` in `crust/cli`. It calls the `cargo` and `rustc` it finds, so
  put `crust-toolchain/bin` first on your PATH (or `rustup default crust`) before using it.
- `crust/editor`: Vim and Neovim files (colours, indent, `:make`).

## Building from source

The parser is written in CRust, so the first compiler must read `.crs`: use a released toolchain for it.
The build also needs a C and a C++ compiler, Python 3 and git (on Ubuntu or Debian: `apt install gcc g++ python3 git`).

```sh
git clone --depth 50 https://github.com/crustlang/crust && cd crust   # deep enough to reach the last upstream merge, whose LLVM is downloaded
cp crust/bootstrap.toml.example bootstrap.toml       # and set the two paths in it
./x build --stage 1 library                           # about 5 minutes on 32 cores, 10 to 20 on fewer
PATH=/path/to/crust-toolchain/bin:$PATH bash crust/tests/run.sh   # the language tests, with the release's cargo
```

| place | what is there |
|---|---|
| `compiler/rustc_crs` | the parser, the bridge to rustc's tree (`bridge.crs`), the converter's printer and crustfmt, all `.crs` |
| `crust/examples` | examples to read first (a tour of every form, a Korean initial-consonant search, a tokio server), the same programs in three styles (procedural, object oriented, functional), Rust and its converted pair side by side (`from-rust`), an Android app, and the parser itself step by step, from a bare lexer (step 1) to the one in the compiler (step 50) |
| `crust/tests` | the language tests: programs and their output, and errors with the fix they must suggest |
| `crust/docs` | design notes, in Korean, kept from the start (when CRust was still a macro) |
| `crust/macros` | helper macros the tests use (`xprintln!` and friends) |

## The name

`.crs` is `.rs` with a C in front, and so is the name. Not related to tsoding's
[Crust](https://github.com/tsoding/Crust), a set of rules for writing Rust like C.

CRust is not an official Rust project and is not affiliated with or endorsed by the Rust Foundation.
Rust and Cargo are trademarks of the Rust Foundation.

## License

MIT or Apache-2.0, at your choice, the same as Rust.

made by zetop and 삐약이 in chaos

---

## 한국어

Rust 위에 얹은 C 순서의 문법입니다. 타입이 이름 앞에 오고, 새 이름은 생기는 자리마다 선언이 보입니다.
타입 검사, 소유권, 빌림 검사, 라이프타임, 최적화는 모두 rustc가 그대로 합니다.

이 저장소는 [rustc](https://github.com/rust-lang/rust)의 포크입니다. `.crs` 파일은 CRust로 쓴 파서
(`compiler/rustc_crs`)가 읽어서 rustc의 트리로 넘깁니다. `.rs` 파일은 전처럼 읽고, 한 크레이트 안에서 섞어
쓸 수 있습니다.

### 원칙

- 규칙은 모호함을 없애는 데만 씁니다.
- 낱말 하나는 한 가지 일만 합니다: `switch`는 일을 가르고, `choose`는 값을 고르고, `require`는 값을 꺼내고,
  `is`는 모양을, `in`은 값을 묻습니다.
- 이름은 `타입 이름`이나 `auto 이름`이 보이는 자리에서만 생깁니다. 암묵적인 선언은 없습니다.

위의 표(Rust and CRust side by side)가 두 문법의 차이입니다. Rust 형태를 습관대로 쓰면 에러가 CRust 형태를
알려 주고, 쓴 줄을 고친 모양까지 보여 줍니다. 메시지는 `CRUST_LANG=ko`면 한국어, `en`이면 영어이고, 없으면
시스템 언어를 따릅니다.

### 받기

[Releases](../../releases)에 빌드된 도구 묶음이 있습니다. 리눅스 x86_64, glibc 2.39 이상(Ubuntu 24.04,
Debian 13, Fedora 40 이후)에서 돕니다. Rust처럼 C 링커(`cc`)가 필요합니다. 풀고 나서
`rustup toolchain link crust "$PWD/crust-toolchain"`으로 걸면 `rustc +crust hello.crs`, `cargo +crust run`으로 씁니다.
안드로이드용 표준 라이브러리는 따로 받는 파일(`crust-*-android-std.tar.zst`)이고, 같은 폴더에 풀면 됩니다(링커는 NDK 것을 씁니다).

도구 `Crust`(`crust/cli`)는 파일 하나를 스크립트로 돌리고(`Crust hello.crs`), `.crs` 크레이트를 만들고
(`Crust new`), 파일을 양쪽으로 바꿉니다: `Crust convert a.rs b.crs`는 그 옆에 `a.crs`와 `b.rs`를 씁니다.
`Crust fmt`는 `.crs` 파일을 가지런히 다시 배치합니다(crustfmt: 줄바꿈, 들여쓰기, 빈 줄만 고치고 토큰은 건드리지
않습니다. CI 에서는 `--check`).

### 소스에서 빌드

파서가 CRust로 쓰여 있어서, 처음 컴파일러는 `.crs`를 읽을 줄 알아야 합니다. 릴리스의 도구 묶음을 그 자리에
씁니다: `crust/bootstrap.toml.example`을 `bootstrap.toml`로 복사해 두 경로를 고친 뒤 `./x build --stage 1 library`.
빌드에는 C와 C++ 컴파일러, Python 3, git이 필요합니다(Ubuntu나 Debian: `apt install gcc g++ python3 git`).
언어 시험은 릴리스의 cargo를 PATH 앞에 두고 `bash crust/tests/run.sh`입니다.

처음 읽을 것은 `crust/examples`입니다. 모든 형태를 보여 주는 둘러보기, 한글 초성 검색, tokio 서버, 같은 프로그램을
세 가지 스타일(절차, 객체, 함수)로 쓴 예제, Rust 와 변환한 CRust 를 나란히 둔 예제(`from-rust`), 안드로이드 앱이
있고, CRust의 파서를 렉서만 있던 1단계부터 컴파일러 안에 든 50단계까지 단계별로 남겨 두었습니다.

설계 기록(`crust/docs/design-notes.md`)은 CRust가 아직 매크로이던 때부터 적은 것이라 지금과 다른 이야기도 들어 있습니다.

### 이름

`.crs`는 `.rs` 앞에 C를 세운 것이고, 이름도 같은 말장난입니다. tsoding의
[Crust](https://github.com/tsoding/Crust)(Rust를 C처럼 쓰는 규칙 모음)와는 관계없습니다.

CRust는 Rust의 공식 프로젝트가 아니며 Rust 재단과 관계가 없습니다. Rust와 Cargo는 Rust 재단의 상표입니다.

### 라이선스

Rust와 같이 MIT 또는 Apache-2.0 중 고르면 됩니다.

made by zetop and 삐약이 in chaos
