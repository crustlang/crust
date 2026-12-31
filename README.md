<p align="center"><img src="crust/docs/logo.png" alt="CRust: a chick coming out of its crust" width="220"></p>

<h1 align="center">CRust</h1>

<p align="center"><b>Strict syntax. Safe memory. Explicit intent.</b><br>
C-ordered syntax on top of Rust, built into rustc itself.</p>

<p align="center">
  <a href="https://github.com/crustlang/crust/releases/latest"><img src="https://img.shields.io/github/v/release/crustlang/crust?label=release&color=d97706" alt="latest release"></a>
  <img src="https://img.shields.io/badge/platform-Linux%20x86__64-475569" alt="Linux x86_64">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-475569" alt="MIT OR Apache-2.0">
</p>

<p align="center"><b>English</b> · <a href="#한국어">한국어</a></p>

---

Types come before names. Every new name is declared where it is made. Everything else is rustc, unchanged:
type checks, ownership, borrowing, lifetimes, optimisation, and the whole standard library.

<table>
<tr><th>Rust</th><th>CRust</th></tr>
<tr><td>

```rust
use std::collections::HashMap;

fn kind(c: char) -> &'static str {
    match c {
        'a'..='z' | 'A'..='Z' | '_' => "letter",
        '0'..='9' => "digit",
        _ => "other",
    }
}

fn main() {
    let text = "port = 8080;";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for c in text.chars().filter(|c| !c.is_whitespace()) {
        *counts.entry(kind(c)).or_insert(0) += 1;
    }

    let Some(letters) = counts.get("letter") else {
        println!("no letters");
        return;
    };
    println!("{letters} letters, {} digits", counts["digit"]);
}
```

</td><td>

```c
use std::collections::HashMap;

&'static str kind(char c) {
    return(choose(c) {
        'a'..='z' | 'A'..='Z' | '_' => "letter",
        '0'..='9' => "digit",
        _ => "other",
    });
}

void main() {
    &str text = "port = 8080;";
    mut HashMap<&str, u32> counts = HashMap::new();

    for(char c in text.chars().filter((&char c) -> !c.is_whitespace())) {
        *counts.entry(kind(c)).or_insert(0) += 1;
    }

    require &u32 letters = counts.get("letter") else {
        println!("no letters");
        return;
    }
    println!("{letters} letters, {} digits", counts["digit"]);
}
```

</td></tr>
</table>

Both print `4 letters, 4 digits`. The right side is what the converter writes for the left, with the types
filled in by hand.

## How it works

This repository is a fork of [rustc](https://github.com/rust-lang/rust) with a second front end: a `.crs` file is
read by its own parser inside the compiler (`compiler/rustc_crs`, written in CRust itself) and goes straight into
rustc's syntax tree, as a `.rs` file does through rustc's parser.

- Errors point at your `.crs` lines, with the fix written in CRust.
- `.rs` and `.crs` files sit side by side in one crate, and crates from crates.io are used as they are.
- Where a CRust form has no exact place in rustc's tree, it has a place of its own further down in the compiler
  (`require` in the type check, `define` in macro expansion).

## Principles

- **Rules only take away ambiguity.** They never police style.
- **One word does one job.** `switch` branches, `choose` picks a value, `require` takes a value out, `is` asks
  about a shape, `in` about values.
- **Nothing is declared silently.** A name is made only where `Type name` or `auto name` stands.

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

Messages come in English, Korean, Traditional Chinese or Japanese (`CRUST_LANG=en`, `ko`, `zh`, `ja`); otherwise
the system language decides.

## How far it goes

| | |
|---|---|
| **The whole compiler** | The converter turns all 2,011 Rust files of rustc's `compiler/` into `.crs`. That tree builds, builds itself again twice over (stage 2 and stage 3 have the same machine code), and passes rustc's own UI tests (23,128 pass; the 12 that differ only print a file name ending in `.crs`). |
| **Its own parser** | The CRust parser is written in CRust, and so are rustc's lexer and parser in this fork. |
| **Crates** | itertools and rayon pass their own tests with every source file turned into `.crs`. |
| **Android** | Apps written in CRust alone, with no Kotlin and no Java of their own: the 6,435 classes of the Android SDK are written out as CRust types ([`crust/android`](crust/android)), so a screen is `Button::new(&activity)`, `button.setText("…")` and a closure for the click. [`showcase`](crust/examples/android/showcase) uses each part on a real phone: widgets, listeners, a view of its own, a service, the network, the camera. The .apk is 754 KB. Libraries from outside Android (androidx) come down and go in too: [`recycler`](crust/examples/android/recycler). |
| **Both ways** | Official Rust builds the `.rs` set written out from this compiler's `.crs` parts, and this toolchain builds rust-lang's own rustc unchanged. Both are checked before every release. |
| **Tests** | 702 language tests: programs with their output, errors with the fix they must suggest, the formatter, and the parser at each of its 50 steps. |

## Getting it

A built toolchain is on the [Releases](../../releases) page: Linux x86_64 with glibc 2.39 or newer
(Ubuntu 24.04, Debian 13, Fedora 40 and later). A C linker (`cc`) is needed, as for Rust.

```sh
sha256sum -c SHA256SUMS
tar -I zstd -xf crust-*-x86_64-unknown-linux-gnu.tar.zst
rustup toolchain link crust "$PWD/crust-toolchain"     # or put crust-toolchain/bin on your PATH

rustc +crust hello.crs && ./hello
```

In a cargo crate, point the target at a `.crs` file and build with that toolchain (`cargo +crust run`):

```toml
[[bin]]
name = "hello"
path = "src/main.crs"
```

For Android there is a second, optional file, `crust-*-android-std.tar.zst`: the standard library for
`x86_64-linux-android` and `aarch64-linux-android`. Unpack it in the same folder (it goes into
`crust-toolchain`); the NDK is still needed for its linker.

## Where to look first

| | |
|---|---|
| [`crust/examples/syntax`](crust/examples/syntax) | learning the language from the first program on: nineteen short documents that run, for someone new to it |
| [`crust/examples/tour.crs`](crust/examples/tour.crs) | every form in one file |
| [`crust/examples/procedural`](crust/examples/procedural), [`object_oriented`](crust/examples/object_oriented), [`functional`](crust/examples/functional) | the same programs in three styles, from basics to classic algorithms |
| [`crust/examples/from-rust`](crust/examples/from-rust) | Rust and what the converter writes for it, side by side |
| [`crust/examples/parser`](crust/examples/parser) | the parser itself step by step, from a bare lexer (step 1) to the one in the compiler (step 50) |
| [`crust/android`](crust/android) | the Android SDK as CRust: how Java comes over, and what is here |
| [`crust/android/docs`](crust/android/docs/classes-and-callbacks.md) | how callbacks and extended Java classes are written in CRust (Korean) |
| [`crust/examples/android`](crust/examples/android) | six Android apps, from one that paints its own pixels (`hello`) to `showcase` and `recycler` (androidx) |
| [`crust/docs/design-notes.md`](crust/docs/design-notes.md) | why each form is the way it is (Korean), kept from the start |

## Tools

- **`Crust`** (`crust/cli`) runs a file as a script (`Crust hello.crs`), makes a `.crs` crate (`Crust new`), and
  passes `build`, `run`, `test` and `check` on to cargo.
- **`Crust convert`** moves code both ways: `Crust convert a.rs b.crs` writes `a.crs` and `b.rs` next to them.
- **`Crust fmt`** lays `.crs` files out (crustfmt). It moves only line breaks, indents and blank lines, never a
  token; `--check` for CI.
- **`Crust guide`** prints the language on one page ([`crust/GUIDE.md`](crust/GUIDE.md)), written for an AI model:
  paste it into a conversation and the model writes CRust. The tests build every program in it.
- **`crust/editor`** has the Vim and Neovim files (colours, indent, `:make`).
- **`crustd`** ([`crust/tools/crustd`](crust/tools/crustd)) is the language server. Built with a released toolchain it shows
  errors with their fixes on every save and lays files out; errors while typing, go to definition, hover and
  completion need its driver, which is built against a compiler you have built from this source.

Build `Crust` with `cargo +crust build --release` in `crust/cli`. It calls the `cargo` and `rustc` it finds, so put
`crust-toolchain/bin` first on your PATH (or `rustup default crust`) before using it.

<details>
<summary><b>Building from source</b></summary>

<br>

The parser is written in CRust, so the first compiler must read `.crs`: use the newest released toolchain for it.
The build also needs a C and a C++ compiler, Python 3 and git (on Ubuntu or Debian: `apt install gcc g++ python3 git`).

```sh
git clone --depth 50 https://github.com/crustlang/crust && cd crust   # deep enough to reach the last upstream merge, whose LLVM is downloaded
cp crust/bootstrap.toml.example bootstrap.toml       # and set the path to rustc in it
./x build --stage 1 library                           # about 5 minutes on 32 cores, 10 to 20 on fewer
PATH=/path/to/crust-toolchain/bin:$PATH bash crust/tests/run.sh   # the language tests, with the release's cargo
```

| place | what is there |
|---|---|
| `compiler/rustc_crs` | the parser, the bridge to rustc's tree (`bridge.crs`), the converter's printer and crustfmt, all `.crs` |
| `crust/examples` | the examples above |
| `crust/tests` | the language tests: programs and their output, and errors with the fix they must suggest |
| `crust/docs` | design notes, in Korean, kept from the start (when CRust was still a macro) |
| `crust/macros` | helper macros the tests use (`xprintln!` and friends) |

Rust's own README is [README-rust.md](README-rust.md).

</details>

## The name

`.crs` is `.rs` with a C in front, and so is the name. Not related to tsoding's
[Crust](https://github.com/tsoding/Crust), a set of rules for writing Rust like C.

CRust is not an official Rust project and is not affiliated with or endorsed by the Rust Foundation.
Rust and Cargo are trademarks of the Rust Foundation.

## License

MIT or Apache-2.0, at your choice, the same as Rust.

<p align="center"><i>Linux has a penguin. We have a chick.</i></p>

<p align="center"><sub>made by zetop and 삐약이 in chaos</sub></p>

---

## 한국어

<p align="center"><b>엄격한 문법. 안전한 메모리. 드러나는 의도.</b><br>
Rust 위에 얹은 C 순서의 문법. rustc 안에 들어 있습니다.</p>

<p align="center"><i>리눅스에 펭귄이 있다면, 우리에겐 삐약이가 있습니다.</i></p>

타입이 이름 앞에 오고, 새 이름은 생기는 자리마다 선언이 보입니다. 나머지는 전부 rustc 그대로입니다: 타입 검사,
소유권, 빌림 검사, 라이프타임, 최적화, 표준 라이브러리.

### 동작 방식

이 저장소는 [rustc](https://github.com/rust-lang/rust)의 포크이고, 프런트엔드가 하나 더 있습니다. `.crs` 파일은 컴파일러 안의 전용 파서(`compiler/rustc_crs`, CRust로 썼습니다)가
읽어서 rustc의 구문 트리로 바로 들어갑니다. `.rs` 파일이 rustc의 파서를 거쳐 들어가는 것과 같은 자리입니다.

- 에러는 쓴 `.crs`의 줄을 짚고, 고친 모양도 CRust로 보여 줍니다.
- 한 크레이트 안에서 `.rs`와 `.crs`를 섞어 쓸 수 있고, crates.io의 크레이트는 그대로 씁니다.
- rustc의 트리에 정확한 자리가 없는 형태는 컴파일러의 더 아래에 제 자리를 둡니다(`require`는 타입 검사,
  `define`은 매크로 펼치기).

### 원칙

- **규칙은 모호함을 없애는 데만 씁니다.** 스타일은 간섭하지 않습니다.
- **낱말 하나는 한 가지 일만 합니다.** `switch`는 일을 가르고, `choose`는 값을 고르고, `require`는 값을 꺼내고,
  `is`는 모양을, `in`은 값을 묻습니다.
- **암묵적인 선언은 없습니다.** 이름은 `타입 이름`이나 `auto 이름`이 보이는 자리에서만 생깁니다.

두 문법의 차이는 위의 표(Rust and CRust side by side)에 있습니다. Rust 형태를 습관대로 쓰면 에러가 CRust 형태를
알려 주고, 쓴 줄을 고친 모양까지 보여 줍니다. 메시지는 한국어, 영어, 중국어(번체), 일본어로 나옵니다
(`CRUST_LANG=ko`, `en`, `zh`, `ja`). 정하지 않으면 시스템 언어를 따릅니다.

### 어디까지 되나

| | |
|---|---|
| **컴파일러 전체** | 변환기가 rustc `compiler/`의 Rust 파일 2,011개를 전부 `.crs`로 바꿉니다. 그 트리가 빌드되고, 자기 자신을 두 번 더 빌드하고(2단계와 3단계의 기계어가 같습니다), rustc 자체 UI 테스트를 통과합니다(23,128개 통과, 다른 12개는 출력의 파일 이름이 `.crs`로 끝나는 차이뿐). |
| **자기 파서** | CRust 파서는 CRust로 쓰여 있습니다. 이 포크에서는 rustc의 렉서와 파서도 `.crs`입니다. |
| **크레이트** | itertools와 rayon이 소스 전체를 `.crs`로 바꾼 채 자기 테스트를 통과합니다. |
| **안드로이드** | CRust만으로 쓰는 앱. Kotlin도, 앱이 쓴 Java도 없습니다. 안드로이드 SDK의 클래스 6,435개를 CRust 타입으로 찍어 내서([`crust/android`](crust/android)), 화면은 `Button::new(&activity)`, `button.setText("…")`, 클릭을 받는 클로저로 씁니다. [`showcase`](crust/examples/android/showcase)가 실제 폰에서 부분마다 씁니다: 위젯, 리스너, 직접 그리는 뷰, 서비스, 통신, 카메라. APK는 754 KB입니다. 안드로이드 바깥의 라이브러리(androidx)도 받아서 씁니다: [`recycler`](crust/examples/android/recycler). |
| **양방향** | 이 컴파일러의 `.crs` 부분을 `.rs`로 써낸 묶음을 공식 Rust가 빌드하고, 이 툴체인이 rust-lang의 rustc를 그대로 빌드합니다. 릴리스마다 둘 다 확인합니다. |
| **테스트** | 언어 테스트 702개: 프로그램과 출력, 에러와 고친 모양, 포매터, 그리고 파서의 50개 단계. |

### 받기

[Releases](../../releases)에 빌드된 툴체인이 있습니다. 리눅스 x86_64, glibc 2.39 이상(Ubuntu 24.04, Debian 13,
Fedora 40 이후)에서 돕니다. Rust처럼 C 링커(`cc`)가 필요합니다.

```sh
sha256sum -c SHA256SUMS
tar -I zstd -xf crust-*-x86_64-unknown-linux-gnu.tar.zst
rustup toolchain link crust "$PWD/crust-toolchain"

rustc +crust hello.crs && ./hello
```

cargo 크레이트에서는 `cargo +crust run`으로 씁니다. 안드로이드용 표준 라이브러리는 따로 받는 파일
(`crust-*-android-std.tar.zst`)이고, 같은 폴더에 풀면 됩니다(링커는 NDK 것을 씁니다).

### 처음 볼 것

- [`crust/examples/syntax`](crust/examples/syntax): 첫 프로그램부터 차례로 배웁니다. 처음 보는 사람을 위한 짧은 문서 열아홉 개이고, 모두 돌아가는 프로그램입니다.
- [`crust/examples/tour.crs`](crust/examples/tour.crs): 모든 형태를 한 파일에서 둘러봅니다.
- [`crust/GUIDE.md`](crust/GUIDE.md): AI 모델에게 읽히는 한 장짜리 언어 안내서입니다. 대화에 붙여 넣으면 그 모델이
  CRust를 씁니다. `Crust guide`로도 출력되고, 안에 든 프로그램은 전부 테스트가 빌드합니다.
- [`procedural`](crust/examples/procedural), [`object_oriented`](crust/examples/object_oriented),
  [`functional`](crust/examples/functional): 같은 프로그램을 세 가지 스타일로 썼습니다. 기초부터 알고리즘까지 있습니다.
- [`from-rust`](crust/examples/from-rust): Rust 코드와 변환기가 써 준 CRust를 나란히 둡니다.
- [`parser`](crust/examples/parser): 파서를 렉서만 있던 1단계부터 컴파일러 안에 든 50단계까지 단계별로 남겼습니다.
- [`crust/docs/design-notes.md`](crust/docs/design-notes.md): 형태마다 왜 그렇게 정했는지 적은 설계 기록입니다.
  CRust가 아직 매크로이던 때부터 적은 것이라 지금과 다른 이야기도 들어 있습니다.

### 도구

- **`Crust`**(`crust/cli`): 파일 하나를 스크립트로 돌리고(`Crust hello.crs`), `.crs` 크레이트를 만듭니다(`Crust new`).
- **`Crust convert`**: 파일을 양쪽으로 바꿉니다. `Crust convert a.rs b.crs`는 그 옆에 `a.crs`와 `b.rs`를 씁니다.
- **`Crust fmt`**: `.crs` 파일을 가지런히 배치합니다. 줄바꿈, 들여쓰기, 빈 줄만 고치고 토큰은 건드리지 않습니다.
- **`crustd`**([`crust/tools/crustd`](crust/tools/crustd)): 언어 서버입니다. 릴리스 툴체인으로 빌드하면 저장할 때마다 에러와
  고친 모양을 보여 주고 파일을 배치합니다. 입력하는 동안의 에러, 정의로 가기, 타입 보기, 자동 완성은 이 소스에서 직접
  빌드한 컴파일러에 맞춘 드라이버가 있어야 합니다.

### 소스에서 빌드

파서가 CRust로 쓰여 있어서, 처음 컴파일러는 `.crs`를 읽을 줄 알아야 합니다. 가장 최근 릴리스의 툴체인을 그 자리에
씁니다. `crust/bootstrap.toml.example`을 `bootstrap.toml`로 복사해 rustc 경로를 고친 뒤 `./x build --stage 1 library`를
돌립니다. C와 C++ 컴파일러, Python 3, git이 필요합니다(Ubuntu나 Debian: `apt install gcc g++ python3 git`).
언어 테스트는 릴리스의 cargo를 PATH 앞에 두고 `bash crust/tests/run.sh`입니다.

### 이름

`.crs`는 `.rs` 앞에 C를 세운 것이고, 이름도 같은 말장난입니다. tsoding의
[Crust](https://github.com/tsoding/Crust)(Rust를 C처럼 쓰는 규칙 모음)와는 관계없습니다.

CRust는 Rust의 공식 프로젝트가 아니며 Rust 재단과 관계가 없습니다. Rust와 Cargo는 Rust 재단의 상표입니다.

### 라이선스

Rust와 같이 MIT 또는 Apache-2.0 중 고르면 됩니다.

<p align="center"><sub>made by zetop and 삐약이 in chaos</sub></p>
