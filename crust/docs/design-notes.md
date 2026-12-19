# CRust 설계 기록

이 문서는 CRust가 아직 절차적 매크로(`xenlang!`)와 번역기(`xenc`)로 돌던 때부터 적은 설계 기록이다. 문법을
정한 까닭과 날짜가 남아 있어서 그대로 둔다. 매크로와 번역기는 지금 없고, 지금은 rustc 포크가 `.crs`를 직접
읽는다. 그 시절의 이야기(매크로 안팎, `syn`, `xenc`)는 지난 일로 읽으면 된다. 언어의 옛 이름은 xenLang이었다.

- 버전: 0.2 (초안)
- 날짜: 2026-12-08

> **Rust의 안전성, C의 문법, 드러나는 의도.**
> 안전성은 필수이고, 문법은 선택이다. 짧은 것보다 한결같은 것을 고른다.

CRust는 새 언어가 아니라 **Rust의 겉문법**이다. 타입 검사, 소유권, 빌림 검사, 라이프타임, 최적화는 모두
rustc가 한다. CRust는 절차적 매크로로 C 모양의 글을 표준 Rust 토큰으로 바꿔 넘기기만 한다.

---

## 1. 원칙

1. **같은 일은 같은 모양으로.** 선언은 어디서나 `[pub] [수식어] 타입 이름` 순서로 쓴다.
2. **생략보다 명시.** 함수의 값은 `return`으로 돌려주고, 블록은 한 줄이라도 중괄호로 감싼다.
3. **검증된 문법을 빌려 온다.** C의 선언, SQL의 `CASE`처럼 이미 손에 익은 모양을 쓴다.
4. **Rust의 안전 규칙은 건드리지 않는다.** 문법을 바꾸느라 검사를 피해 가는 길을 만들지 않는다.
5. **실행 비용은 0.** 모든 변환은 컴파일할 때 끝난다.
6. **우리 형태가 있으면 그것만 받는다.** [2026-12-14] 같은 것을 쓰는 길이 둘이면 Rust 형태는 오류다: 함수, const/static,
   타입 별명, struct와 variant의 필드, 제네릭과 where의 조건. Rust와 우리가 똑같이 쓰는 것(`use`, `mod`, 튜플 구조체)과
   매크로 본문은 그대로다. 함수 본문 안도 같다: `let`, `if let`, `match`, 괄호 없는 `if`/`while`/`for`,
   구조체 값과 패턴의 `이름: 값`은 오류다(4.1).
7. **이름은 Rust 것을 그대로.** `u8`, `i32`, `String`을 쓴다. `uint8_t`로 바꾸지 않는다.

## 2. 상태 표시

이 문서의 각 문법에는 상태를 붙인다.

| 표시 | 뜻 |
|---|---|
| **[구현]** | 코드가 있고 테스트가 통과한다 |
| **[확정]** | 모양은 정했고 아직 구현 전이다 |
| **[후보]** | 유력하지만 써 보고 정한다 |
| **[미정]** | 아직 고르지 않았다 |
| **[제외]** | 하지 않기로 했다 (이유를 적는다) |

---

## 3. 구조

### 3.1 매크로 세 개

| 매크로 | 하는 일 | 상태 |
|---|---|---|
| `xenlang! { ... }` | CRust 선언을 Rust 선언으로 바꾼다 | [구현] 함수 선언만 |
| `xformat!("...")` | `{self.name}` 같은 식이 들어가는 `format!` | [구현] |
| `xwrite!(out, "...")` | `out`(`Vec<u8>`, `String`)에 바로 쓰는 `write!` | [구현] |
| `xwriteln!(out, "...")` | 끝에 `\n`을 붙이는 `xwrite!` (표준 `writeln!`과 같다) | [구현] |
| `xline!(out, "...")` | 텔넷 한 줄: 앞에 `\r`, 끝에 `\r\n`을 붙이는 `xwrite!` | [구현] |
| `xprompt!(out, "...")` | 앞에 `\r`을 넣는 `xwrite!` (프롬프트를 줄 맨 앞에서) | [구현] |

```text
src/
    lib.rs          매크로 등록
    format.rs       xformat!, xwrite!, xwriteln!, xline!, xprompt!
    xenlang/mod.rs  xenlang!
tests/
    format.rs  write.rs  xenlang.rs
```

파일은 기능이 커질 때 나눈다(`parser.rs`, `codegen.rs` 등). 미리 쪼개 두지 않는다.

### 3.2 변환 흐름

```text
xenlang! { 글 }  →  토큰  →  CRust 파서  →  Rust 토큰  →  rustc
```

빌드 명령은 따로 없다. `cargo build`, `cargo test`, `cargo run` 그대로다.

### 3.3 xenc: 파일을 통째로 바꾸는 도구 [첫 판, 2026-12-12]

```text
world.crs  →  토큰  →  같은 CRust 파서  →  Rust 토큰  →  rustfmt  →  world.rs  →  rustc
```

```
xenc src/world.crs            # 그 옆에 src/world.rs 를 쓴다
xenc src/*.crs src/mud/*.crs   # 여럿을 한 번에
```

- `xenlang! { }` 껍데기 없이 파일 전체를 CRust로 쓴다. `use`, `mod`, 매크로 호출은 Rust와 같으니 그대로 적는다.
- 바꾸는 코드는 매크로와 같은 것이다(`xen-macros/src/CRust`의 `run`). 도구 자체도 CRust로 썼다.
- 틀린 곳은 원본 파일의 줄과 열로 알려 준다: `world.crs:12:5: if의 조건은 ( )로 감쌉니다…`.
  매크로에서는 rustc가 알려 주던 것(`compile_error!`)을 도구가 골라내서 낸다.
- 파일 맨 위의 `//!` 설명과 `#![allow(…)]`는 그대로 맨 위로 간다.
- 확인한 것(2026-12-12): xenWorld 복사본의 파일 16개(2천여 줄)를 `.crs`로 바꿔 xenc로 돌리고 빌드해서, 접속·이동·말하기까지 돌렸다.
- **거꾸로** [첫 판, 2026-12-12]: `xenc --from-rust world.rs`는 Rust 파일을 CRust 꼴로 고쳐 그 옆에 `world.crs`을 쓴다.
  - 항목마다 CRust 꼴로 써 보고, 번역기를 통과하고 원본과 뜻이 같을 때만 그 꼴을 쓴다. 아니면 CRust 꼴을
    줄여서 다시 써 보고, 끝내 안 되면 그 항목은 Rust 꼴 그대로 둔다. 결과에 "M개는 옮기지 못해 Rust 형태로 남았습니다"로 알려 준다.
    Rust 형태로 남은 함수는 번역기가 받지 않으므로(5.1), 그 파일은 남은 함수를 손으로 옮겨야 빌드된다 [2026-12-14].
  - "뜻이 같다"는 번역기가 낸 Rust를 원본과 맞대 보는 것이다. 읽히기만 하고 뜻이 바뀌는 경우가 실제로 있다:
    `quote! { a in b }`의 `in`, `quote! { if let … }`에 들어간 괄호. 그런 함수는 Rust 꼴로 남는다.
  - `//` 주석과 빈 줄은 원본 자리에 다시 넣는다. 글은 xenc가 직접 줄을 맞춰 찍는다(rustfmt는 Rust만 읽는다).
  - 쓰기 전에 두 가지를 확인한다. 찍은 글을 다시 읽으면 토큰이 그대로인지, 그 글이 번역기를 다시 통과하는지.
    하나라도 아니면 쓰지 않는다. 이미 있는 `.crs`은 `--force` 없이는 덮어쓰지 않는다.
  - 확인한 것: xen-macros 자신의 소스 8개 파일(3천여 줄)을 `.crs`로 바꿨다가 다시 Rust로 돌려 빌드하고, 테스트 15묶음을
    전부 통과시켰다. rustc의 폴더 넷(26개 파일, 1만 5천 줄)은 25개가 바뀌었고 1개는 "다시 읽히지 않는다"로 거절됐다
    (이쪽은 빌드해 본 것이 아니다).
- 첫 판의 한계:
  - rustc가 내는 에러(타입, 빌림)는 만들어진 `.rs`의 줄로 찍힌다. rustfmt가 줄을 다시 짜서 원본과 줄이 다르다.
  - `//` 주석은 `.rs`에 안 남는다(토큰이 아니다). `///` 문서 주석은 남는다. 원본 `.crs`에는 그대로 있다.
  - 매크로 안에서는 안 뜨던 경고가 뜬다: `require`가 풀린 코드의 "쓸데없는 괄호" 같은 것.
  - 확장자는 아직 정한 게 아니다. `.rs`만 아니면 무엇이든 받는다.

---

#### 3.3.1 파일 안의 모듈 [구현, 2026-12-13]

`mod name { … }`으로 파일 안에 풀어 쓴 모듈의 항목도 파일의 항목과 똑같이 읽는다. 테스트 모듈을 그대로 쓴다.

```c
pub u64 add(u64 left, u64 right) {
    return left + right;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    void itWorks() {
        u64 result = add(2, 2);

        assert_eq!(result, 4);
    }
}
```

`mod name;`(다른 파일을 가리키는 것)은 Rust 그대로다.

### 3.4 Crust: 크레이트 관리자 [첫 판, 2026-12-12]

`.crs` 파일이 소스인 크레이트를 빌드한다. 명령은 `crust`이고 `xenc` 안에 들어 있다(`xenc/src/manage.rs`).
이름은 Crust: Cargo 자리에 서는 도구이고, 언어 CRust와는 r 하나로 갈린다.

```
crust build | run | test | check [cargo에 넘길 말…]
```

- `src/` 아래의 `.crs`을 전부 Rust로 바꿔 `target/crust/src/`에 둔다. `.crs`이 아닌 파일(`.rs`, 글 파일)은 그대로
  베낀다. 같은 이름의 `.crs`이 있는 `.rs`는 뺀다. 소스가 없어진 파일은 치운다. 내용이 바뀐 것만 다시 쓴다.
- `Cargo.toml`이 그 자리를 가리켜야 한다: `[[bin]] name = "…" path = "target/crust/src/main.rs"`. 없으면 넣을 줄을
  알려 주고 멈춘다. 의존성, `Cargo.lock`, crates.io는 cargo 것을 그대로 쓴다.
- 만든 Rust는 낱말마다 `.crs`에서 온 그 줄에 놓는다. 그래서 줄 번호가 같고, rustc가 하는 말의 파일 이름만
  `.crs`로 바꾸면 된다. 보여 주는 소스 줄도 `.crs`의 줄로 바꾼다. 열은 맞지 않아서 `^` 표시는 자리 없이 말만 남는다.
- 번역기가 거절한 것(CRust 문법 에러)은 cargo를 부르기 전에 `파일.crs:줄:열: 말`로 나온다.
- 아직 없는 것: 색, 열 맞춘 `^`, `help:` 아래의 고쳐 쓴 줄(Rust 꼴로 나온다), 편집기 연동.

`Crust new <이름> [--lib]`은 소스가 `.crs`인 새 크레이트를 만든다(2026-12-13). 크레이트는 `cargo new`가 만들고,
그 뒤에 `src/main.rs`(라이브러리면 `src/lib.rs`)를 `.crs`로 바꾸고 `Cargo.toml`에 만든 Rust의 경로를 적어 넣는다.
바로 `Crust run`(라이브러리면 `Crust test`)이 된다.

### 3.5 스크립트로 돌리기 [첫 판, 2026-12-14]

파일 하나를 폴더도 `Cargo.toml`도 없이 바로 돌린다.

```c
#!/usr/bin/env Crust
use xen_macros::xprintln;

void main() {
    Vec<String> names = std::env::args().skip(1).collect();

    xprintln!("{names.len()} files");
}
```

```
Crust hello.crs a.txt b.txt        # 또는 chmod +x 한 뒤 ./hello.crs a.txt b.txt
```

- `Crust`라는 이름으로 부르고 첫 인자가 `.crs` 파일이면 스크립트로 돌린다. 뒤의 인자는 스크립트의 것이다.
  (`xenc hello.crs`는 전처럼 그 옆에 `hello.rs`를 쓴다.)
- 숨은 크레이트를 `~/.cache/crust/scripts/crs-<이름>-<경로로 만든 숫자>/`에 차리고 cargo로 빌드한다.
  빌드 결과는 모든 스크립트가 `~/.cache/crust/scripts/target` 하나를 같이 써서, 같이 쓰는 크레이트는 한 번만 빌드된다.
- 빌드해 둔 것이 스크립트보다도 Crust 자신보다도 새것이면 빌드 없이 바로 돈다. 처음 한 번은 몇 초(2026-12-14에 3.2초),
  그 뒤로는 기다림이 없다.
- 빌드가 끝나면 스크립트가 프로세스를 이어받는다(exec). 출력, 종료 코드, 작업 폴더, Ctrl+C가 전부 스크립트의 것이다.
- 첫 줄의 `#!…`는 줄 번호가 안 밀리게 빈 줄로 바꿔 읽는다. 오류는 `src/hello.crs:3:5`처럼 스크립트의 이름으로 나온다.
- `xen-macros`(`xprintln!` 등)는 그 Crust가 빌드된 저장소의 것을 쓴다.
- 아직 없는 것: `use` 없이 `xprintln!` 쓰기, 한 줄씩 쳐 보는 것(REPL).

**크레이트는 `use`가 불러온다.** Go의 import처럼, 파일 맨 바깥의 `use 이름::…`이 곧 "이 크레이트를 쓴다"는 말이다.
따로 적는 목록이 없다. 버전이나 기능을 정해야 할 때만 그 `use` 위에 `#[cargo( … )]`를 적는다.

```c
use regex::Regex;                                   // → regex = "*"  (최신 버전, 기본 기능)
#[cargo(version = "1", features = ["full"])]
use tokio::fs;                                      // → tokio = { version = "1", features = ["full"] }
#[cargo(package = "tokio-util", version = "0.7")]
use tokio_util::codec::Framed;                      // 패키지 이름에 - 가 든 경우
use std::collections::HashMap;                      // std, core, alloc 은 받아 오지 않는다
```

- `#[cargo( … )]` 안은 `Cargo.toml`에서 `이름 = { … }`의 중괄호 안에 쓰는 말 그대로다.
- 그 속성은 Crust가 읽고 빈칸으로 바꾼 뒤 넘긴다(rustc는 모르는 속성이다). 줄과 칸은 그대로다.
- 버전을 안 적으면 처음 돌릴 때의 최신 버전을 받고, 숨은 크레이트의 `Cargo.lock`이 그 버전을 붙잡아 둔다.
- 받아 오는 것은 `use`로 적은 것뿐이다. `use` 없이 `serde_json::from_str(…)`만 쓰면 찾지 못한다.
- 같은 파일의 `mod helper { … }`를 `use` 하는 것은 아무것도 받아 오지 않는다.
- 스크립트 전용이다. 크레이트(`Crust run`)에서는 전처럼 `Cargo.toml`에 적는다.

### 3.6 crustfmt: 포매터 [구현, 2026-12-16]

```
Crust fmt                      # 지금 폴더 아래의 .crs 를 모두 (target 과 숨은 폴더는 뺀다)
Crust fmt src/a.crs tests      # 파일이나 폴더를 골라서
Crust fmt --check              # 쓰지 않고, 바뀔 파일만 대고 실패로 끝낸다 (CI 용)
rustc -Zunpretty=crs a.crs     # 같은 포매터. 결과를 표준 출력으로
```

- **구문 트리가 아니라 토큰으로 일한다.** 우리 렉서로 토큰과 주석을 읽고 줄바꿈, 들여쓰기, 빈 줄만 고친다. 토큰은
  하나도 바꾸지 않는다. 끝에 고친 결과를 다시 읽어 토큰열이 같은지 보고, 다르면 원본을 그대로 돌려준다. 그래서 뜻이
  바뀔 수가 없다. (처음에는 변환기의 출력기를 그대로 쓰려 했으나, .crs 를 다리가 풀어 놓은 rustc AST 로 찍으면
  require 와 for 가 풀린 모양으로 나오고 주석이 몰려서 버렸다.)
- 규칙:
  1. 한 줄에 문장 하나. 블록 안의 `a; b;` 는 두 줄이 된다. 한 줄로 쓴 `struct Point { i32 x; i32 y; }` 는 그대로다.
  2. 여러 줄로 깨진 `( … )`, `[ … ]`, 구조체 값과 패턴의 `{ … }` 는 한 줄로 합쳐 100칸 안에 들면 합친다. 바깥부터
     해 보고 안 되면 안쪽을 해 본다.
  3. 일부러 세로로 쓴 것은 둔다: 마지막 항목 뒤에 쉼표가 있고 닫는 괄호가 제 줄에 있는 목록, 여러 줄로 쓴 블록
     (갈래를 한 줄에 하나씩 쓴 `choose`), 주석이 든 묶음, 매크로 인자의 안쪽(`json!`, `macro_rules!` 몸통).
  4. 여러 줄에 걸친 `{ … }` 는 제 줄에서 열고 닫는다. `{{ … }}` (블록을 내는 매크로 갈래)는 한 번만 연다.
  5. 들여쓰기는 네 칸. 괄호 안의 줄은 그 괄호가 열린 줄보다 네 칸 더, 줄을 여는 닫는 괄호는 그 줄로 돌아간다.
     블록 바로 안에서 윗줄의 문장을 잇는 줄(윗줄이 `;` `{` `}` `,` `:` 로 끝나지 않음)은 네 칸 더.
  6. 빈 줄은 한 번에 하나까지, `{` 바로 뒤와 `}` 바로 앞에는 없다. 맨 바깥 항목 사이에는 둘 중 하나가 여러 줄이면 빈 줄을
     둔다(속성 줄은 세지 않는다). 한 줄짜리 항목이 이어지면 쓴 대로 둔다.
  7. 줄 안의 공백과 줄 끝 주석의 자리는 쓴 대로 둔다.
- 변환기(`rustc -Zunpretty=crs a.rs`)도 출력을 이 포매터에 한 번 통과시킨다. 그래서 Rust 에서 옮겨 온 코드도 같은 모양이다.
- 그물: `fmt(fmt(x)) == fmt(x)` 를 예제, 시험, 컴파일러의 .crs 198개에 걸어 본다(0개 다름). `tests/run.sh` 가
  `tests/fmt/NN.crs` → `NN.expected.crs` 와, 손으로 쓴 .crs 가 이미 crustfmt 모양인지를 본다.
- 컴파일러 소스(`compiler/rustc_crs`, `rustc_parse`, `rustc_lexer`)의 .crs 는 아직 돌리지 않았다. 원래 변환기 출력이라
  40개 파일이 바뀌는 큰 커밋이 되므로 따로 정한다.

## 4. 구현 원칙

### 4.1 섞어 쓰는 본문 파서

본문은 토큰 단계에서 바꾼 다음 Rust 블록(`syn::Block`)으로 읽는다(`src/xenlang/body.rs`, 2026-12-09).
지금 바꾸는 것은 선언(6.1, 6.3)과 `if`/`while`의 괄호(10.1)이고, `case` 같은 나머지는 아직 Rust로 써야 한다.

본문 파서는 **문장을 하나씩 보고, CRust 모양이면 바꾸고 아니면 Rust 토큰을 그대로 넘긴다.**
다만 우리 형태가 있는 Rust 형태는 넘기지 않고 오류를 낸다 [2026-12-14]:

| Rust 형태 (오류) | 우리 형태 |
|---|---|
| `let a = 1;`, `let a: u32 = 1;`, `let mut a` | `auto a = 1;`, `u32 a = 1;`, `mut u32 a` |
| `let (a, b) = …;`, `let Point { x, y } = …;` | `(u32 a, u32 b) = …;`(6.1.1), `auto Point { x, y } = …;` |
| `let Some(a) = v else { … };`, `if let` | `require`(11장), `switch` |
| `while let Some(a) = v.pop() { … }` | `while (Some(auto a) = v.pop()) { … }` |
| `match` | `switch`(일), `choose`(값) |
| `if on { }`, `while on { }`, `for a in list { }` | `if (on) { }`, `while (on) { }`, `for (auto a in list) { }` |
| `Point { x: 1 }` (값과 패턴) | `Point { x = 1 }` |

클로저는 `(매개변수) -> 몸통`으로 쓴다(`(auto x) -> x + 1`). Rust의 `|x| …`는 오류다(7.3).
Rust와 우리가 똑같이 쓰는 문장(`loop`, 메서드 호출, 대입)은 그대로 넘긴다.

### 4.2 선언인지 식인지 가리는 규칙

> **타입 다음에 바로 이름이 오면 선언이다.**

C에서는 `T * x;`가 곱셈인지 포인터 선언인지 헷갈린다. Rust의 포인터는 `*`가 아니라 `&`이고,
Rust 식에는 이름 두 개가 연달아 오는 꼴이 없다. 그래서 이 규칙 하나로 충분하다.

```c
i32 hp = 100;            // i32 다음 hp → 선언
Vec<u8> out = Vec::new(); // Vec<u8> 다음 out → 선언
&str name = "xen";       // &str 다음 name → 선언
hp = hp - 1;             // hp 다음 = → 식
```

### 4.3 CRust 글도 Rust 토큰이어야 한다

매크로 안의 글은 Rust의 토큰 규칙을 먼저 통과해야 한다. 괄호 짝이 맞아야 하고, 문자열은 Rust 문자열이어야 한다.
낱말은 예약어여도 토큰으로는 받을 수 있다. 다만 Rust에서 이미 뜻이 있는 낱말은 겹치지 않는지 따져야 한다.

| 낱말 | Rust에서 | CRust에서 쓸 때 |
|---|---|---|
| `auto`, `void`, `noreturn`, `case`, `when`, `then`, `end`, `and`, `or` | 뜻 없음 | 그냥 쓴다 |
| `yield` | 예약어(쓰이지 않음) | 매크로 안에서는 쓸 수 있다 |
| `in` | `for` 문에서 씀 | `case`의 `in (...)`과 자리가 달라 괜찮다 |
| `as` | 형 변환 | `select`의 `as r`과 겹친다 (11.2 참고) |

### 4.4 에러 위치

사용자가 쓴 토큰의 위치 정보(Span)를 끝까지 들고 간다. 그러면 rustc 에러가 CRust 줄을 가리킨다.
새로 만드는 토큰(`fn`, `->`, `let`)에도 원래 토큰의 위치를 달아 준다.

### 4.5 lint

CRust 스타일과 부딪히는 clippy 경고는 끈다. 실제 오류, 안전성, 성능 경고는 그대로 둔다.

```toml
[lints.clippy]
needless_return = "allow"
bool_comparison = "allow"
```

`if (x)`의 괄호는 매크로가 벗겨서 넘긴다. 그대로 넘기면 rustc가 `unused_parens` 경고를 띄운다.

이름은 쓰는 사람 스타일을 따른다(`roomId`, `otherNames`). snake_case는 DB 필드로 충분하다. 매크로가
맨 바깥 항목(구조체, impl, 함수, 그리고 섞어 쓴 Rust `mod`·`trait`·`enum`)마다
`#[allow(non_snake_case)]`를 붙인다. 그래서 그 안의 필드, 지역 변수, 클로저 인자까지 경고가 없다
(2026-12-09 구현). `xenlang!` 밖의 Rust 코드는 Rust 규칙 그대로다.

---

### 4.6 rustc 구조와의 대응 [표, 2026-12-17]

원칙(2026-12-17, 형님): CRust 형태는 같은 뜻의 rustc 구조로 바로 내려서, 임시값 스코프, 강제 변환, const 규칙 같은 rustc의
규칙을 그대로 물려받는다. `match`나 보조 트레이트로 흉내 내지 않는다. 판정은 셋이다: **정확**(rustc 구조 그대로),
**흉내**(같은 뜻을 다른 구조로 꾸민 것, 어긋나는 곳이 있다), **정의**(Rust에 없는 연산이라 뜻을 우리가 정한 것).

| CRust 형태 | 다리가 내리는 것 | 판정 |
|---|---|---|
| `T x = v;`, `auto x = v;` | `let x: T = v;` | 정확 |
| `P = v;` (패턴으로 풀기) | `let P: (패턴에 적은 타입들) = v;` | 정확 |
| `if (c) { } else { }` | `if c { } else { }` | 정확 |
| `if (선언; c) { }` | `{ let …; if c { } }` | 정확 |
| `c => a else b` | `if c { a } else { b }` (값) | 정확 |
| `with (선언, P = v, c) { } else { }` | `if let P = v && c { } else { }` (let 체인) | 정확 |
| `with (P = v) { } catch(E e) { }` | `match v { Ok(P) => { } Err(e) => { } }` | 정확 |
| `while (c)`, `while (c, P = v, d)` | `while c`, `while c && let P = v && d` | 정확 |
| `for (auto x in it)` | `for x in it` | 정확 |
| `loop { }`, `{ } done:`, `goto done;` | `loop`, `'done: { }`, `break 'done;` | 정확 |
| `switch (v) { }` / `choose (v) { }` | `match v { }` (문장 / 값) | 정확 |
| 블록 갈래, `unsafe`, `try` 안의 `yield v;` | 라벨 블록과 `break 'crs_yield_N v` | 정확 |
| `try { …; yield v; }` | rustc의 try 블록 | 정확 |
| `x is P` (조건 안) / (그 밖) | `let P = x` / `match x { P => true, _ => false }` (= `matches!`) | 정확 |
| `Type in [A, B];` (문장) | `let (A \| B): Type;` (빠진 갈래를 rustc가 잡는다) | 정확 |
| `x++`, `x--` | `x += 1`, `x -= 1` | 정확 |
| `return(v)`, `break`, `continue` | 그대로 | 정확 |
| `(T a) -> 몸통` | 클로저 | 정확 |
| `const u32 f()`, `async`, `unsafe`, `extern "C"` 함수 | `const fn` 등 그대로 | 정확 |
| `x in [3, 'a'..='z']`, `x in 0..=9` (정수, 문자, 바이트와 그 범위) | `match x { 3 \| 'a'..='z' => true, _ => false }` (= `matches!`) | 정확 (2026-12-19부터) |
| `x in [a, name, "text"]`, `x in list` (그 밖의 값) | `x == a \|\| x == name`, `list.contains(&x)` | 정의 |
| `require T x = v else { }`, `require T x = v { }` | `let <_>::crs_require(x) = v else { }`, `if let …` (타입 검사가 `Some`/`Ok`를 고른다) | 정확 (2026-12-17부터) |
| `require T x = v catch(E e) { }` | `match v { Ok(x) => …, Err(e) => { } }` | 정확 |
| 패턴 안에서 타입을 적은 이름: `for (&String s in …)`, `Some(u32 n) =>`, `while (Some(u32 n) = …)` | 이름만 묶고 블록 첫머리에 `let n: u32 = n;`, rustc가 그 let을 변환 없이 검사한다 | 정확 (2026-12-17부터) |
| 매크로 인자 안의 `is`와 `in`: `println!("{}", n in 0..=9)` | `match (&(match n { … }),) { (__crs0,) => println!("{}", *__crs0) }` | **흉내** |

흉내였다가 옮긴 것:

- **`require`** (2026-12-17 옮김): 전에는 값을 `Require::open`(우리가 core에 넣은 트레이트)으로 열었다. Option인지
  Result인지는 타입 검사 때에야 알 수 있어서다. 그 트레이트가 const 트레이트로는 불안정해서 const 함수 안의 `require`가
  에러였다(같은 뜻의 Rust `let Some(n) = v else`는 stable에서 된다). `?`처럼 span에 "내부 불안정 기능 허용" 표시를 붙여
  봤지만 const 검사가 통과시켜 주지 않았다. 지금은 rustc 안에 자리를 두었다. 다리는 `let <_>::crs_require(x) = v else`를
  내리고, 타입 검사(`rustc_hir_typeck/src/pat.rs`, `crs_require_ctor`)가 값의 타입을 보고 이 패턴을 `Some(x)`나 `Ok(x)`로
  정한다. `Self::Variant(x)`가 타입을 본 뒤에 정해지는 것과 같은 장치라, 그 뒤(MIR, 빠진 갈래 검사)는 손대지 않았다.
  그래서 Rust의 let-else, if-let 그대로이고 const 함수 안에서도 된다. 참조(`&Option<T>`)는 Rust 패턴의 참조 규칙 그대로라,
  표시 없이 참조가 되는 이름에는 9장의 경고가 뜬다(`require &auto x = &v`). 변환기도 const 함수의 let-else를 `require`로
  쓴다. Rust로 되돌릴 때(bootstrap 묶음)만 공식 Rust에 이 패턴이 없어서 `Some(x)`와 `CrsRequire` 트레이트로 쓴다.

- **패턴 안의 타입** (2026-12-17 옮김): rustc에는 패턴 안에 타입을 적는 자리가 없어서(let 전체 타입만 있다), 다리가
  블록 첫머리에서 같은 이름을 그 타입으로 다시 묶는다(`let n: u32 = n;`). 전에는 이 let이 강제 변환 자리라서 적은 타입이
  검사가 아니라 변환이었다(`for (&str name in names.iter())`가 `&String` 항목을 `&str`로 바꿔 받으며 통과했다).
  형님 결정(2026-12-17): "검사로 달리자 어차피 auto가 있는데 알아서 쓰겠지". 패턴은 이미 있는 값의 모양을 적는
  자리라서, 적은 타입은 값의 타입 그대로여야 한다. 모르거나 묶기 싫으면 `auto`(참조면 `&auto`)를 쓴다. 선언
  `T x = v;`는 값을 받는 자리라 지금처럼 변환이다. 지금은 rustc 타입 검사(`fn_ctxt/checks.rs`, `crs_pattern_type`)가
  다리가 넣은 그 let을 알아보고(let, 이름, 값이 모두 이름 하나의 span에 선다. 손으로 쓴 let에는 없는 모양이다)
  변환 없이 서브타입 관계로만 검사한다. 수명은 Rust처럼 좁혀질 수 있다. 틀리면
  "a type written in a pattern must be the value's own type; `auto` leaves it to the compiler"가 붙은 E0308이 난다.
  바꾼 날 걸린 곳은 모두 `&&str`을 `&str`로 적은 자리였다(참조를 통해 꺼낸 `&str`). 실제 타입 `&&str`로 고쳤다.

흉내로 남은 하나의 어긋남:

- **매크로 인자 안의 `is`**: 매크로 인자는 토큰이라 Rust 파서가 읽는다. 그래서 `is`를 매크로 밖으로 꺼내 match로 감싼다.
  인자를 계산하는 순서와 임시값의 수명이 Rust에서 그 매크로를 직접 쓸 때와 조금 다를 수 있다.


## 5. 함수

### 5.1 선언 [구현]

```c
pub i32 add(i32 x, i32 y) {
    return x + y;
}

pub async u32 fetch(u32 id) {
    return id;
}
```

```rust
pub fn add(x: i32, y: i32) -> i32 { return x + y; }
pub async fn fetch(id: u32) -> u32 { return id; }
```

`pub`, `async`, 타입이 앞에 오는 매개변수, 여러 함수 한꺼번에 변환이 된다.

**Rust 형태의 함수는 받지 않는다** [2026-12-14]. `fn add(x: i32, y: i32) -> i32 { … }`를 `.crs`에 쓰면 오류다.
맨 바깥, impl 안, trait 안, extern 블록 안 모두 같다. 같은 것을 쓰는 길을 하나로 두기 위해서다(원칙 6).

- 예외는 하나다: extern 블록에서 인자를 몇 개든 받는 C 함수(`fn printf(fmt: *const c_char, ...) -> c_int;`).
  `...`의 우리 형태가 아직 없다(8.6).
- 매크로 본문(`macro_rules!` 안)은 Rust 그대로라 그 안의 `fn`은 상관없다.
- 함수가 아닌 항목도 우리 형태가 있으면 Rust 형태는 받지 않는다: `const MAX: usize`(6.2), `type X = Y;`(6.6),
  필드를 `이름: 타입`으로 쓴 struct와 variant(8.1, 8.4), `<T: Clone>`과 `where T: Clone`(5.6).

### 5.2 `void` [구현]

```c
pub void greet(&str name) { ... }
```

`pub fn greet(name: &str) { ... }`로 바꾼다. `-> ()`를 붙이지 않고 화살표를 아예 뺀다. 뜻은 같고 더 깔끔하다.

타입과 값 자리의 `void`는 Rust의 `()`다(2026-12-09 구현). 바로 뒤에 이름이 오는 `void`만 함수의 반환 표시로 읽는다.

```c
pub std::io::Result<void> send(&mut self, Vec<u8> out) {
    return Ok(void);                         // Ok(())
}
```

- Rust의 `()`도 그대로 받는다: `Result<(), String>`, `Ok(())`. 뜻이 하나라 모호할 것이 없어서 쓰는 사람의 취향에
  맡긴다(2026-12-16, 경고도 내지 않는다). 변환기는 `void`로 쓴다.
- 단, 돌려주는 타입이 앞에 서는 자리(함수 선언, 함수 포인터 타입, 클로저)의 `()`는 오류다(2026-12-16):
  `() main() { }`가 아니라 `void main() { }`. C처럼 읽히는 얼굴이 거기 있다. 고친 모양 `void`를 보여 준다.

### 5.2.1 `noreturn` [구현]

```c
pub noreturn serve() {
    loop { ... }
}
```

`pub fn serve() -> ! { ... }`로 바꾼다. C의 `_Noreturn`과 같은 뜻으로, 이 함수는 끝나서 돌아오지 않는다
(무한 `loop`, `panic!`, `process::exit`). rustc가 정말 돌아오지 않는지 검사해 준다.

| C | CRust | Rust |
|---|---|---|
| `void f()` | `void f()` | `fn f()` |
| `_Noreturn void f()` | `noreturn f()` | `fn f() -> !` |
| `void *p` | 다루지 않음 | `*mut c_void` (C 라이브러리를 부를 때만) |

- `void`가 `()`이듯 `noreturn`은 타입이 서는 자리 어디서나 `!`이다: `Option<noreturn>`, `Result<u8, noreturn>`
  [2026-12-16]. 변환기도 `!`를 이렇게 쓴다.

### 5.3 `mut` 매개변수 [구현]

```c
pub void send(mut Vec<u8> out) { ... }    // fn send(mut out: Vec<u8>)
```

변수 선언(6.1)과 같은 자리에 `mut`를 둔다.

### 5.3.1 풀어 받는 매개변수 [구현, 2026-12-12]

```c
i32 added((i32, i32) (a, b)) { … }              // fn added((a, b): (i32, i32))
i32 addedEach((i32 a, i32 b), i32 more) { … }   // fn addedEach((a, b): (i32, i32), more: i32)
i32 spread(Point Point { x, y = top }) { … }    // fn spread(Point { x, y: top }: Point)
i32 first(&(i32, bool) *(n, on)) { … }          // fn first(&(n, on): &(i32, bool))
```

- 매개변수는 `타입 이름`인데, 이름 자리에 패턴을 쓰면 받은 값을 풀어 받는다. Rust의 `패턴: 타입`을 `:`에서 앞뒤로 바꾼 꼴이다.
- 튜플은 선언(6.1.1)처럼 조각마다 타입을 적어도 된다: `(i32 a, i32 b)`. 겹쳐도 된다: `(i32 a, (i32 b, mut i32 c))`.
- 구조체 패턴의 필드는 값을 만들 때처럼 `필드 = 패턴`으로 쓴다(8.2.1).
- 타입이 이름 하나이고 패턴이 `( )`로 시작하면(`Pair (a, b)`) 처음에는 `Fn(a, b)`처럼 인자 달린 타입 하나로 읽힌다.
  그렇게 읽으면 뒤에 이름이 없어 틀린 문장이라, 그때는 이름만 타입으로 삼고 `( )`를 패턴으로 다시 읽는다.
  두 뜻이 다 말이 되는 경우는 없다.

### 5.4 `self` [확정, 2026-12-18]

메서드 호출 방식(`world.tell(...)`)은 Rust 그대로 둔다. 선언 모양만 정하면 된다.

2026-12-18 닫음(형님: "self도 지금 쓰는데로 쓰고"): 지금 쓰는 대로 `&self`, `&mut self`, `self`, `mut self`다(후보 A).

```c
pub void tell(&self, RoomId room)          // 후보 A: Rust 그대로
pub void tell(ref self, RoomId room)       // 후보 B: 참조 문법(9장)을 따름
pub void tell(ref World self, RoomId room) // 후보 C: 타입까지 적음
```

참조 문법(9장)을 정할 때 같이 정한다.

### 5.5 속성 [구현]

`#[tokio::main]`, `#[test]`, `///` 주석은 함수 앞에 그대로 쓰고, 매크로가 그대로 붙여 넘긴다.
함수, 구조체, 필드, 상수, impl 앞 어디에나 붙일 수 있다.

### 5.6 제네릭, 수명, where [구현, 2026-12-12]

제네릭은 Rust와 같은 자리(이름 바로 뒤)에 온다. 그 안의 순서는 CRust다: **갖춰야 할 것이 먼저, 이름이 나중.**
`u32 n`이 "u32인 n"이듯 `Clone T`는 "Clone인 T"다. C++20이 제약 붙은 템플릿을 쓰는 꼴과 같다(`template<std::copyable T>`).

```c
pub T first<T>(T value) { return value; }                      // 요구가 없으면 이름만
pub T picked<Clone T>(&T value) { return value.clone(); }      // Clone인 T
pub String shown<Clone + Debug T>(&T value) { … }              // 요구가 둘
pub u32 summed<IntoIterator<Item = u32> I>(I list) { … }       // 제네릭을 가진 요구
pub u32 applied<Fn(u32) -> u32 F>(F f, u32 x) { … }            // 함수 타입
pub usize counted<const usize N>(u8[N] list) { … }             // 컴파일할 때 정해지는 값
pub &'a str head<'a>(&'a str text) { return text; }            // 수명은 Rust 그대로
pub String both<A, B>(A a, B b) where ToString A, Into<String> + Clone B { … }   // 길면 where로

struct Wrap<T> { T value; }
struct View<'a> { &'a str text; }
struct Ring<Copy + Default T = u8, const usize N = 4> { T slots[N]; }      // 기본값은 이름 뒤에 =
variant Maybe<Clone T> { Nothing, Just(T) }

impl<Clone T> Wrap<T> {
    pub (T, U) with<U>(&self, U other) { … }                   // 메서드는 제 타입 인자를 더 가질 수 있다
}
```

| CRust | Rust |
|---|---|
| `<Clone T>` | `<T: Clone>` |
| `<Clone + Debug T>` | `<T: Clone + Debug>` |
| `<const usize N>` | `<const N: usize>` |
| `<Clone T = u8>` | `<T: Clone = u8>` |
| `where Clone T, Debug Vec<T>` | `where T: Clone, Vec<T>: Debug` |
| `<'a>`, `<'a: 'b>` | 같다 |

- **값 인자에는 `const`를 붙인다.** C++는 `template<size_t N>`처럼 그냥 쓰지만, 매크로는 `usize`가 타입인지 트레이트인지
  알 수 없다. `<usize N>`만으로는 "usize 값 N"인지 "usize를 갖춘 타입 N"인지 모호해서 낱말로 가른다.
- **수명은 뒤집지 않는다.** `'a: 'b`("a가 b보다 오래 산다")는 종류와 이름의 관계가 아니다. rustc 에러 문구도 `'a`로 나온다.
- **`where`는 그대로 `where`다.** C++의 낱말은 `requires`인데, 값을 꺼내는 `require`(11.1.1)와 한 글자 차이라 쓰지 않는다.
- Rust 순서(`<T: Clone>`, `<const N: usize>`, `where T: Clone`)는 받지 않는다 [2026-12-14]. 이름 뒤에 `:`이 있으면 Rust 순서로 보고 오류를 낸다.
  수명끼리의 조건(`'a: 'b`)은 Rust와 똑같이 쓴다. 타입이 수명보다 오래 살아야 한다는 조건은 `where 'a T`로 쓴다.
- 적용되는 곳: 함수, 메서드, struct, variant, impl과 trait의 머리.
- 크기를 몰라도 되는 타입(`?Sized`)은 Rust처럼 `?`를 붙여 요구 자리에 쓴다: `<?Sized + Debug T>`,
  `where ?Sized T` [2026-12-16].
- 연관 타입에 요구를 거는 것은 Rust 그대로 쓴다: `impl IntoIterator<Item: Debug>` [2026-12-16].
  `Item = u32`(정하기)와 나란히 `Item: Debug`(갖추기)다.
- struct는 첫 필드로 가른다(8.5). `struct Wrap<T> { T value; }`는 CRust, `struct Wrap<T> { value: T }`는 Rust.
- rustc 소스로 재 보니 제네릭 하나로 CRust 꼴로 옮겨지는 줄이 63%에서 84%로 올랐다(2026-12-12, 실제 변환).

### 5.7 함수 앞의 낱말, impl Trait, `_` [구현, 2026-12-12]

```c
pub const u32 two() { return 2; }                      // const fn
pub unsafe u8 peeked(*const u8 at) { … }               // unsafe fn
pub extern "C" u32 doubled(u32 n) { return n * 2; }    // extern "C" fn
pub async Option<Fed> read(&mut self) { … }            // async fn (전부터 됨)
pub impl Iterator<Item = u32> upto(u32 n) { return 0..n; }   // impl Trait을 돌려준다
pub u32 ignored(u32 _, u32 kept) { return kept; }      // 아무도 안 읽는 매개변수
```

- 낱말의 순서는 Rust와 같다: `const`, `async`, `unsafe`, `extern "abi"`, 그다음 타입.
- `const u32 TWO = 2;`(상수)와 `const u32 two() { … }`(함수)는 이름 뒤가 `=`인지 `(`인지로 갈린다.
- `impl Player { … }`(블록)와 `impl Iterator<…> upto(…) { … }`(함수)는 "타입, 이름, `(`"로 읽히는지로 갈린다.

---

## 6. 변수와 상수

### 6.1 변수 [구현]

```c
i32 hp = 100;          // let hp: i32 = 100;
mut i32 count = 0;     // let mut count: i32 = 0;
auto name = "xen";     // let name = "xen";
mut auto result = None;
```

Rust처럼 기본은 바꿀 수 없고, `mut`를 붙여야 바꿀 수 있다.

### 6.1.1 튜플 풀기 [구현, 2026-12-11]

```c
(usize idx, &Mob mob) = get_target();              // let (idx, mob): (usize, &Mob) = get_target();
(auto idx, &mut Mob mob) = get_target_mut();       // let (idx, mob): (_, &mut Mob) = …;  일부만 컴파일러에 맡긴다
(usize kept, _) = pair;                            // 버리는 값은 _

for ((usize i, &Mob mob) in mobs.iter().enumerate()) {    // for에서도 같은 꼴
    ...
}
```

- 이름마다 타입이 바로 앞에 붙는다. Rust의 `let (idx, mob): (usize, &Mob)`는 이름과 타입이 떨어져 있어서
  셋만 넘어도 짝을 맞춰 읽어야 한다.
- 조각 하나는 `[mut] Type name`, `[mut] auto name`, `_` 중 하나다. 겹친 튜플도 된다: `(u8 x, (u8 y, auto z)) = …;`.
- 조각이 하나라도 `Type name`이나 `auto name` 꼴이 아니면 선언으로 보지 않는다. 그래서 Rust의
  `(a, b) = (b, a);`(이미 있는 변수에 넣기)와 `(u8, u8) pair = (1, 2);`(타입이 튜플인 선언)는 그대로다.
- 이름마다 표시를 단다: `(auto a, auto b) = …;`. 앞의 `auto` 하나로 전부를 덮는 `auto (a, b) = …;`는 2026-12-16부터 오류다(10.3.2).
- `for`에서는 머리에서 튜플을 풀고, 타입 있는 이름을 본문 맨 앞에서 타입을 붙여 다시 받는다(10.1).

### 6.2 상수와 static [구현, static은 2026-12-10]

```c
pub const u8 IAC = 0xFF;          // pub const IAC: u8 = 0xFF;
const usize MAX_LINE = 4096;
pub static Room ROOMS[5] = {…};   // pub static ROOMS: [Room; 5] = […];
```

값은 함수 본문에서 쓰는 모양 그대로다(구조체는 `name = value`, 배열은 `{ }`, 6.5).
Rust 순서(`const MAX: usize = 4;`, `static NAME: T = …;`)는 받지 않는다 [2026-12-14]. 맨 바깥, impl 안, trait 안, extern 블록 안 모두 같다.

**이름 없는 상수** [구현, 2026-12-12]: 이름 자리에 `_`를 쓴다. 값은 빌드할 때 계산되고 버려진다.

```c
const void _ = assert!(size_of::<Header>() == 16);    // const _: () = assert!(…);
```

- 빌드할 때 검사만 돌리려고 쓰는 꼴이다(C11의 `static_assert`가 하는 일). 새로 정한 문법이 아니라 있는 규칙에서
  그대로 나온다: 상수는 `const 타입 이름 = 값;`, `()`는 `void`, 안 쓰는 이름은 `_`(매개변수의 `u32 _`와 같다).
- `assert!`가 아닌 검사도 같은 꼴이다: `const void _ = Ctxt::LO.assert_is_bottom();`.

### 6.3 배열 [구현]

```c
pub const u8 HELLO[6] = [IAC, WILL, BINARY, IAC, DO, BINARY];   // [u8; 6]
u8 grid[3][4];                                                   // [[u8; 4]; 3]
```

크기는 C처럼 이름 뒤에 둔다.

이름 없이 타입만 서는 자리(반환 타입, 제네릭 인자, 캐스트)에서는 C의 `int[4]`처럼 크기를 타입 뒤에 쓴다:
`T[N]` [구현, 2026-12-17]. 매개변수와 선언에서도 같은 타입으로 쓸 수 있다. Rust의 `[T; N]`은 에러이고,
고치는 법으로 이 형태를 보여 준다.

```c
u8[4] four() { … }                  // fn four() -> [u8; 4]
Vec<String[3]> rows;                // Vec<[String; 3]>
u8[3][4] grid;                      // [[u8; 4]; 3], 바깥 크기가 먼저
&u8[4] refs;                        // [&u8; 4]          참조의 배열
&(u8[4]) key;                       // &[u8; 4]          배열의 참조
&'static u32 fn() get;              // fn() -> &'static u32    참조를 돌려주는 함수 포인터
&(u32 fn()) call;                   // &fn() -> u32      함수 포인터의 참조
u32 fn()[2] calls;                  // [fn() -> u32; 2]  함수 포인터의 배열
```

타입의 결합 규칙(2026-12-17 결정). 괄호, 전위, 후위 순서로 본다.

1. 괄호: 결합 범위를 명시한다. `&(u8[4])`는 배열의 참조이고, `&(u32 fn())`는 함수 포인터의 참조다. 괄호는
   묶기만 하고, rustc에는 안쪽 타입이 그대로 간다.
2. 전위 구성: 참조와 원시 포인터가 먼저 결합한다. `&u8[4]`는 `&u8`이 먼저 묶인 다음 `[4]`가 붙어서 참조의
   배열이다. `&'static u32 fn()`도 `&'static u32`가 먼저 묶여서, 참조를 돌려주는 함수 포인터가 된다.
3. 배열 차원: 연속된 `[N]`은 한 단위이며 바깥쪽 차원부터 표기한다. `u8[3][4]`는 "4칸짜리 배열 3개"
   (`[[u8; 4]; 3]`)이고, 선언 `u8 grid[3][4]`와 같다.
4. 후위 구성: 배열 차원 묶음과 `fn(…)`은 왼쪽부터 차례로 결합한다.
   - `u32 fn()[3]`은 함수 포인터의 배열이다.
   - `u32[3] fn()`은 배열을 돌려주는 함수 포인터다.
   - `u32 fn()[3][4]`는 함수 포인터의 3×4 배열이다.

- 괄호의 투명성: 괄호는 결합 범위만 지정하며 새로운 타입을 만들지 않는다.
- 타입 표기의 일관성: 타입이 사용되는 위치에 따라 해석 규칙이 달라지지 않는다.

아래는 모두 같은 타입, 참조의 배열(`[&u8; 4]`)이다.

```c
&u8 x[4];
&u8[4] x;

typedef &'a u8[4] Refs<'a>;     // typedef 안의 참조는 Rust 처럼 라이프타임을 적는다

Vec<&u8[4]> refs;

void process(&u8[4] refs);
```

crustfmt는 이름이 붙는 자리(변수, 필드, 상수, 매개변수, 패턴 속 이름, typedef)에서 크기를 이름 뒤로 옮겨 C 형태로
정리한다: `&u8[4] x` → `&u8 x[4]`, `u8[3][4] grid` → `u8 grid[3][4]`, `u32 fn()[2] calls` → `u32 fn() calls[2]`.
괄호 안의 크기(`&(u8[4]) key`)와 이름이 없는 자리(`u8[4] four()`, `Vec<u8[2]>`)는 그대로 둔다. 뜻은 바뀌지 않는다.

### 6.4 같은 값으로 채우기 [구현, 2026-12-09]

```c
u8 buf[256] = {0};        // 256칸 전부 0
u16 grid[2][3] = {{7}};   // 배열의 배열은 괄호를 겹친다
```

C의 `= {0}`처럼 쓴다. 길이는 타입에서 가져오므로 크기를 두 번 쓰지 않는다. 구조체 필드 값(8.2)과 상수에서도 똑같이 쓴다.

- 값이 리터럴(`0`, `b' '`, `-1`, `true`)이면 Rust 1.89의 `[0; _]`로 바뀐다. `const`에서도 된다.
- 그 밖의 값(`{Vec::new()}`)은 `::std::array::from_fn(|_| …)`로 바뀌어 칸마다 새로 만든다. `const`에서는 안 된다.

- C와 다른 점: C의 `{1}`은 "첫 칸만 1, 나머지 0"이지만 여기서는 전부 1이다.
- `auto`에는 크기를 직접 적는다: `auto bytes[16] = {MaybeUninit::uninit()};`. 칸의 타입은 컴파일러가 정하고
  길이는 적힌 크기에서 가져온다 (2026-12-15). 크기 없이 `auto x = {0};`은 여전히 안 된다.
- **`= { 값 }`의 뜻은 하나다: 언제나 채우기 (2026-12-12 정함).** 타입이 배열인지 매크로가 따져 보지 않는다.
  따져 보려고 하면 `typedef` 뒤에 숨은 배열에서 뚫리기 때문이다. 묻지 않고 채우는 코드를 내고, 몇 칸인지는
  rustc가 타입에서 가져온다. 그래서 이름 붙인 배열에도 된다:

  ```c
  typedef u8 Line[80];
  Line buf = {0};               // 80칸을 0으로
  const Line BLANK = {b' '};
  ```

  배열이 아닌 데 쓰거나 칸 수가 안 맞으면 rustc가 그 줄에서 막는다("expected an array with a size of 80, …").
- Rust의 `= { 식 }`(값 하나를 감싼 블록)은 CRust에 없다. 벗겨도 뜻이 같으니 그냥 `= 식`으로 쓴다.
  Rust 코드를 옮길 때는 그 `{ }`를 벗긴다. 안에 문장(`;`)이 있는 `{ … }`는 블록이다.

  | 쓴 것 | 뜻 |
  |---|---|
  | `{ 값 }` | 배열을 그 값으로 채운다 |
  | `[ a, b, c ]` | 배열의 칸 목록 (6.5) |
  | `{ 이름 = 값, … }` | 구조체 값 (6.5, 8.2) |
  | `{ 문장; … }` | 블록 |

  `{ a, b, c }`처럼 `{ }`에 여러 칸을 늘어놓는 꼴은 2026-12-15에 없앴다(6.5).

예전 후보였던 `[0 repeat 256]`, `[0]`은 버렸다.

### 6.4.2 식 자리에서 채우기: `{값, 개수}`와 `(T[N]){값}` [구현, 2026-12-18]

```c
usize n = total(&{2, 5});                 // 2를 5칸: Rust 의 [2; 5]
return({None, 3});                        // 돌려주는 값
true => {Some(0), 3},                     // choose 갈래
auto rows = (0..3).map((auto n) -> {n, 2});
auto bytes = (u8[16]){255};               // 타입을 적는 형태(C99 compound literal)
```

- 함수 인자, return, 갈래 값처럼 길이를 줄 타입이 없는 자리에서 쓴다. `{값, 개수}`는 Rust 의 `[값; 개수]`
  (ExprKind::Repeat)로 그대로 내린다. `(T[N]){값}`은 괄호 안의 타입으로 선언할 때처럼 `{값}`을 읽고, 그 값에
  타입을 붙인다(rustc 의 ExprKind::Type, `type_ascribe!`가 쓰는 것). 형님: "둘다 지원하면? 설탕 치기".
- **선언의 `= {값, 개수}`는 에러다.** `u8 a[2] = {1, 2};`를 C 개발자는 "1, 2 두 칸"으로 읽는데, 채우기로 받으면
  크기가 맞아서 에러 없이 1이 두 칸 들어간다. 선언에는 길이가 타입에 있으니 `{값}`이면 되고, 여러 칸은 `[1, 2]`다
  (시험 e40). Rust 의 `[x; n]`을 선언에 쓰면 고칠 방법이 `{x}`, 식 자리에 쓰면 `{x, n}`이다.
- `(u8[4]){0, 4}`는 길이를 두 번 쓴 것이라 에러이고 `(u8[4]){0}`으로 고치라고 한다(시험 e41). 타입 없는 자리의
  `{0}` 하나는 길이를 알 수 없어서 에러다(시험 e42).
- choose 갈래, `c => a else b`의 갈래, 클로저 몸통에서 `{`는 원래 블록이다. 안에 쉼표 하나를 사이에 둔 식 둘만 있으면
  `{값, 개수}`로 읽는다. 쉼표는 문장을 끝내지 않으니 블록은 그렇게 생길 수 없다. 파서가 앞을 읽어 보고 정한다.
- 매크로 인자 안(`println!("{:?}", {0})`)은 지금처럼 토큰이 Rust 쪽으로 갈 수 있다. 매크로 밖에 쓴다.
- 변환기: `[x; n]`을 예전에는 문장 앞으로 빼서 `auto hoisted1[n] = {x};`로 썼고, 클로저나 갈래 안처럼 뺄 수 없는
  자리에서는 다시 읽지 못했다. 이제 그 자리에 `{x, n}`으로 쓴다. 타입 없는 `let grid = [[1u8; 2]; 2];`는 크기를 모두
  적어 `auto grid[2][2] = {{1u8}};`로 쓴다(전에는 안쪽 크기가 빠져 컴파일되지 않았다). 시험 86, from-rust/16.

### 6.4.1 Vec 을 같은 값으로 채우기: `Vec::init` [구현, 2026-12-16]

```c
mut Vec<bool> crossed = Vec::init(false, end);   // let mut crossed = vec![false; end];
Vec<String> names = Vec::init(String::from("x"), 3);
```

- 길이가 실행 중에 정해지는 Vec 에는 6.4 의 `= {값}` 을 쓸 수 없다(길이를 타입에서 가져오기 때문이다).
  그 자리에 Rust 는 `vec![값; 크기]` 를 쓰는데, 대괄호 안의 `;` 는 6.4 에서 버린 `[0; 256]` 과 같은 꼴이다.
- 그래서 우리 std 의 `Vec` 에 `init(값, 크기)` 를 더했다. 문법이 아니라 함수 하나다. 속은 `vec!` 과 같은
  `from_elem_global` 이라 하는 일도 같다(0 이면 calloc 처럼 처음부터 0 인 메모리를 받는다).
- 순서는 값, 크기: `memset`, `vec![v; n]` 과 같다.
- Rust 로 되돌리면(`-Zunpretty=normal`) `vec![값; 크기]` 로 쓴다. 공식 Rust 가 그대로 빌드한다.
- 거꾸로 Rust 를 변환할 때(`-Zunpretty=crs`)는 `vec![값; 크기]` 를 `Vec::init(값, 크기)` 로 쓴다(겹친 것도).
  `vec![a, b]` 와 `vec![]` 는 그대로다. 다른 매크로의 인자 안(`println!("{:?}", vec![0; 3])`)도 토큰 그대로 둔다.
  거기까지 바꾸면 Rust 로 되돌릴 때 그 토큰은 `vec!` 로 돌아오지 못해 공식 Rust 가 빌드하지 못한다.
- 이름을 정한 과정: Rust 에 들어오는 중인 `Vec::repeat(값, n)`(unstable) 은 슬라이스와 문자열의
  `repeat(n)`(목록 전체를 n 번 이어 붙인다)과 낱말이 겹쳐서 버렸고, `filled` 는 뜻이 바로 안 읽혀서 버렸다.
  `init` 은 C 를 하던 눈에 "초기화" 로 읽히고 std 에 같은 이름이 없다.

### 6.5 칸 목록과 구조체 값 [구현, 2026-12-10; 칸 목록은 대괄호로 2026-12-15]

```rust
u16 list[3] = [7, 8, 9];                    // [7, 8, 9]
u8 grid[2][3] = [[1, 2, 3], [4, 5, 6]];     // [[1, 2, 3], [4, 5, 6]]
u8 rows[2][3] = [{0}, {1}];                 // 줄마다 채우기: [[0; 3], [1; 3]]
u8 one[1] = [5];                            // 한 칸짜리 목록
Point p = { x = 1, y = 2 };                 // Point { x: 1, y: 2 }

pub static Room ROOMS[2] = [
    { name = "Town Square", desc = "…", exits = &[("north", 1)] },
    { name = "Old Library", desc = "…", exits = &[("south", 0)] },
];                                          // [Room { name: …, … }, Room { … }]
```

괄호마다 뜻이 하나다.

| 괄호 | 뜻 |
|---|---|
| `[ … ]` | 여러 칸의 목록 (배열) |
| `{ 값 }` | 한 값으로 전부 채우기 (6.4) |
| `{ 이름 = 값, … }` | 구조체 하나의 속 |

- 바깥이 목록이면 `[`이고, 각 칸은 원소 타입의 값이다. 원소가 배열이면 `[ [`, 구조체면 `[ {`, 채우기면 `[ {0}`.
- 칸 하나짜리 목록은 `[x]`다. `{x}`는 언제나 채우기다.
- `{ }` 안에 여러 칸을 늘어놓으면 에러: "칸 목록은 [a, b, c] 로 씁니다. { } 는 한 값으로 채우기({0})와 구조체 값({ x = 1 })에만 씁니다".
  예전의 `{ x, }`(끝에 쉼표를 붙인 한 칸 목록)도 같은 에러다.
- 정한 과정(2026-12-15): `{a, b, c}`와 `[a, b, c]`가 같은 뜻으로 겹쳐 있었고, `{5}`가 채우기인지 한 칸 목록인지
  끝의 쉼표 하나로 갈렸다. 목록은 `[ ]` 하나로 모으고 `{ }`는 "하나를 담는다"로 남겼다. C의 `int a[5] = {1};`은
  첫 칸만 1이지만 여기서 `{1}`은 전부 1이다(6.4). 구조체 값까지 `[ ]`로 쓰는 안은 `[x, y]`가 변수 x, y의
  배열인지 필드 x, y를 줄여 쓴 구조체인지 갈리지 않아서 버렸다.
- `{ name = … }`처럼 `이름 =`으로 시작하는 `{ }`는 선언의 타입(배열이면 칸의 타입)의 구조체 하나다.
  C의 `{ .name = … }`와 같고, 타입 이름은 선언에 이미 있으니 다시 쓰지 않는다. `Room { name = … }`처럼 적어도 된다.
- 타입을 아는 자리(타입을 적은 선언, const, static)에서만 된다. `auto` 선언과 구조체 필드 값에서는 타입을 몰라서
  `Room { … }`처럼 이름을 적는다.
- xenMud의 `ROOMS`를 이렇게 옮겨 빌드하고 접속해서 방을 돌아다녀 봤다(2026-12-10).

### 6.6 typedef [구현, 2026-12-10]

```c
pub typedef usize RoomId;                          // pub type RoomId = usize;
typedef u8 Line[80];                               // type Line = [u8; 80];
typedef Mutex<HashMap<String, RoomId>> WhoMap;     // type WhoMap = Mutex<HashMap<String, RoomId>>;
```

- C처럼 타입이 먼저, 새 이름이 나중이다. 변수 선언(`usize n`)과 같은 순서라서 Rust의 `type RoomId = usize;`보다
  일관된다. Rust의 `=`는 값을 넣는 것처럼 읽혀서 어색했다.
- 배열 크기는 C처럼 이름 뒤에 둔다.
- 새 타입이 아니라 별명이다. `RoomId`와 `usize`는 섞어 써도 된다.
- 이름 끝에 C의 `_t`는 붙이지 않는다. 타입은 대문자로 시작해서 이미 변수와 구분되고, Rust가 경고한다.
- impl 안의 연관 타입도 같다: `typedef u8 Item;`.
- Rust의 `type X = Y;`는 받지 않는다 [2026-12-14]. 맨 바깥, impl 안, trait 안 모두 같다.

---

### 6.7 함수 포인터 타입 [구현, 2026-12-13]

함수 선언과 같은 순서로 쓰고, 이름 자리에 `fn`을 둔다.

```rust
bool isDigit(u8 byte)            // 선언
bool fn(u8)                      // 그 타입.            Rust: fn(u8) -> bool
void fn(&mut Session, &str)      // 돌려주는 게 없다.   Rust: fn(&mut Session, &str)
noreturn fn()                    // 돌아오지 않는다.    Rust: fn() -> !
```

타입이 설 수 있는 자리면 어디든 된다.

```rust
void consumeWhile(&[u8] bytes, &mut Cursor cursor, bool fn(u8) wanted)   // 매개변수
bool fn(u8) check = isDigit;                                              // 변수
typedef void fn(&mut Session, &str) Handler;                             // 이름 붙이기
struct Command { &'static str name; Handler run; }                       // 필드
bool fn(u8) pick(Kind kind) { ... }                                       // 함수가 돌려주는 타입
Vec<bool fn(u8)> list = vec![isDigit, isLetter];                          // < > 안
bool fn(u8) fn(Kind) chooser = pick;                                      // 함수 타입을 돌려주는 함수 타입
```

- 인자는 타입만 나열해도 되고, C처럼 이름을 붙여도 된다: `void fn(u32, u32)`, `void fn(u32 line, u32 column)`.
  이름은 읽는 사람을 위한 것일 뿐이다. 변수가 생기지 않고, 구현 쪽 이름과 달라도 컴파일러는 보지 않는다.
- Rust 형태 `fn(u8) -> bool`은 에러다. `--from-rust` 변환기가 우리 형태로 바꿔 쓴다.
- Rust식 이름 `fn(byte: u8) -> bool`은 에러다. 변환기는 이름을 타입 뒤로 옮겨 쓴다(`bool fn(u8 byte)`).
- `unsafe`, `extern "C"`는 함수 선언처럼 앞에 붙인다: `unsafe extern "C" void fn(i32)`. 어떤 수명이든 되는
  것은 `for<'a>`를 앞에 둔다: `for<'a> &'a str fn(&'a str)` [2026-12-16].
- `&`나 `*` 뒤의 `fn(…)`은 타입 전체에 붙는다: `&str fn(u8)`은 `&str`을 돌려주는 함수 포인터다. 함수 포인터의
  참조는 괄호로 싼다: `&(bool fn(u8))` [2026-12-16].
- 매크로에 넘기는 글 안(`name!( )`, `macro_rules!` 본문)은 Rust 형태를 받는다.
- 필드에 든 함수를 부를 때는 `(command.run)(session, rest)`처럼 괄호로 싼다. `command.run(…)`은 Rust가
  `run`이라는 메서드를 찾는다.
- 주변 변수를 붙잡는 클로저는 이 타입에 들어가지 않는다. 그쪽은 `impl Fn(u8) -> bool`을 Rust 형태로 쓴다(7.3, 미정).
- 구현: 무엇을 읽기도 전에 토큰을 한 번 훑어서 `반환타입 fn( )`을 `fn( ) -> 반환타입`으로 돌려놓는다
  (`mod.rs`의 `fn_types`). 반환 타입의 시작은 `fn`에서 거꾸로 걸어가며 찾는다: `,` `;` `=` `<` 같은
  기호, `{ }` 블록, `pub` `const` `typedef` `as` 같은 키워드에서 멈춘다.

---

## 7. 반환

### 7.1 함수의 값은 `return`으로 [구현]

```c
i32 calc(i32 x) {
    if (x < 0) {
        return 0;
    }
    return x * 2;
}
```

함수 마지막에 `;` 없는 식을 두는 Rust식 반환(꼬리식)은 받지 않는다. 매크로가 마지막 문장을 보고 에러를 낸다.
중간 반환이든 마지막 반환이든 모양이 같다. 돌려줄 값이 없는 함수는 끝에 `return;`을 쓰지 않아도 된다.

```text
error: 꼬리식은 CRust에서 안 받습니다. return을 쓰거나, 그게 싫으면 Rust 원본을 쓰세요.
```

값을 돌려주는 함수라도 맨 끝이 `loop { }`이고 그 안의 `return`으로만 빠져나가면 꼬리식이 아니다(2026-12-09,
xenMud의 `ask_name`). 그 loop가 `break 값`으로 값을 내보내면 꼬리식이라 에러다. 안쪽 loop의 `break 값`도 같이
세는데, 헷갈릴 일이 없게 안전한 쪽으로 둔 것이다.

### 7.2 블록의 값 [후보]

`let a = …`의 오른쪽이나 `match`/`case`의 갈래처럼 블록이 값을 내놓는 자리에서 쓴다. 함수를 끝내는 `return`과
구분된다. 두 안이 있다.

**7.2.1 마지막 문장이 값 [후보, 2026-12-09]**

문장은 언제나 `;`로 끝난다. 값 자리에 놓인 블록은 마지막 문장이 그 블록의 값이 된다. 세미콜론 유무로 뜻이 갈리는
Rust 규칙을 없애려는 안이다.

```c
auto a = if (x > 0) { 1; } else { 2; };
auto kind = match n { 0 => { "zero"; } _ => { "many"; } };
```

- 매크로는 값 자리의 블록에서 마지막 문장의 `;`만 떼어 Rust에 넘긴다(syn이 문장마다 세미콜론 유무를 들고 있다).
- 함수 본문은 값 자리가 아니다. 7.1대로 `return`만 받는다.
- Rust와 반대가 되는 점: Rust의 `{ 1; }`은 값이 없는 블록이지만 CRust에서는 1이다. 섞어 쓸 때 조심한다.

**7.2.2 `yield`로**

블록의 값을 `yield`로 내놓는다.

```c
auto dir = case word
    when "n" | "north" then { yield "north"; }
    else { yield "?"; }
end;
```

갈래가 값 하나뿐일 때 `{ "north" }`도 허용할지는 써 보고 정한다.

### 7.3 클로저 [구현 2026-12-14, 모양 바꿈 2026-12-16]

클로저는 이름 없는 함수다. 함수 선언에서 이름을 뺀 모양으로 쓰고, `->`가 몸통을 가리킨다.

```c
(auto x) -> x + 1                       // 타입은 추론에 맡긴다
(i32 a, i32 b) -> a + b                 // 타입을 쓸 때는 이름 앞에
() -> 42                                // 인자 없음
(i32 x) -> {                            // 블록 몸통은 return 으로 돌려준다
    i32 result = x * 2;
    return(result);
}
(&i32 x) -> *x + 1                      // 참조
move (auto x) -> x + offset             // move 는 맨 앞에
Result<i32, Error> (String raw) -> {    // 돌려주는 타입은 함수처럼 앞에
    i32 parsed = raw.trim().parse()?;
    return(Ok(parsed * 10));
}
((usize at, auto value)) -> value       // 튜플을 풀어 받는다
```

- 매개변수마다 새 이름처럼 표시(`타입 이름`, `auto 이름`)가 붙는다. 이제 표시 없이 이름이 생기는 자리는 없다.
  표시 없는 `(x) -> …`는 오류이고, `(auto x)`로 고치라고 알려 준다.
- Rust의 `->`(반환 타입)는 crust에서 클로저 몸통을 가리킨다. 돌려주는 타입은 함수처럼 앞에 둔다. 앞에 두는 덕에
  `-> Point { x = 1 }`의 `Point { … }`는 언제나 구조체 값 하나로 읽힌다(뒤에 두면 "반환 타입 + 블록"으로도 읽힌다).
- `(usize at, &str text) -> …`는 튜플 풀기 `(usize at, &str text) = pair;`와 앞모양이 같고 `)` 바로 뒤의 `->`와
  `=`가 가른다. 둘 다 "받은 값으로 이름을 만든다"는 뜻이라 같은 모양을 쓴다.
- Rust의 `| |`를 버린 까닭: C 눈에 `|`는 비트 OR이고, 인자 없는 `||`는 논리 OR과 글자가 같다. `=>`는 갈래와
  고르기 식(`a => x else y`)에 이미 쓰여서 클로저에는 쓰지 않는다.
- Rust 형태 `|a: i32| -> i32 { … }`는 오류다. 고친 모양(`i32 (i32 a) -> { … }`)을 같이 보여 주고, 그대로 적용해도
  된다(rustc 의 machine-applicable 고침). 2026-12-16 에 기존 `.crs` 1,184 곳을 이 고침으로 옮겼다.
- 식 하나짜리 몸통(`(auto x) -> x + 1`)은 그 값이 결과다. 블록을 쓰면 `return`으로 돌려준다.
- 대입 하나만 몸통으로 쓸 수는 없다(2026-12-16, 파서 39단계): `(&u64 n) -> *total *= *n`은 오류이고, 고친 모양
  `(&u64 n) -> { *total *= *n; }`을 보여 준다. `->` 뒤는 값 자리인데 대입은 값을 내지 않는다. 블록으로 쓰면 "일을
  한다"는 뜻이 분명하다.
- 바깥 변수를 붙잡을 일이 없으면 클로저 대신 이름 붙인 함수를 넘긴다(`consumeWhile(bytes, cursor, isDigit)`).

---

## 8. 구조체와 impl

### 8.1 구조체 선언 [구현]

```c
pub struct Player {
    pub String name;
    pub RoomId room;
    i32 hp;
}
```

필드도 타입이 앞에 오고, C처럼 `;`로 끝낸다.

### 8.2 구조체 만들기 [구현, 2026-12-09]

```c
return Conn { reader, writer, telnet = Telnet::new(), buf = {0} };
// Conn { reader, writer, telnet: Telnet::new(), buf: [0; _] }
```

필드는 `이름 = 값`으로 쓴다. 이름만 쓰는 줄임(`reader`)도 받는다. Rust의 `이름: 값`은 받지 않는다 [2026-12-14].

- 끝의 `..` 하나는 적지 않은 필드를 기본값으로 채운다(필드 기본값).
- 끝의 `...base`(점 셋)는 적지 않은 필드를 `base`에서 가져온다. Rust의 `..base`이고 뜻도 같다: 적지 않은 필드만
  옮기거나 복사하니, `base`가 이미 필드 하나를 잃었어도 되고 복사되는 필드는 두 번 가져가도 된다
  (`Split { pred = p, ...*self }`). [2026-12-16] 점 둘로 쓰면 범위(`..end`)나 기본값의 `..`와 한눈에 갈리지 않아서
  점 셋으로 정했다(JS의 펼치기와 같은 모양). 예전에는 변환기가 "통째로 복사한 뒤 대입"으로 풀어 썼으나, 그러면
  복사가 안 되는 값이나 일부를 옮긴 값에서 Rust와 뜻이 달라졌다(rayon이 찾았다). Rust의 `..base`는 오류이고 고친
  모양 `...base`를 보여 준다.

구조체인지 블록인지는 이렇게 가린다. 이름(또는 `a::B` 같은 경로) 바로 뒤에 `{`가 있고, 그 이름 앞이
값이 올 자리(맨 앞, `=`, `,`, `;`, `=>`, `return`, `break`, 괄호 안 맨 앞, 클로저의 `->` 뒤)이면 구조체다.
그래서 `if (x) { y = 1 }`, `if done { y = 1 }`, `while (n < 3) { n += 1 }`, `loop { … }`의 블록은 그대로 블록이다.
클로저 몸통도 된다(2026-12-11): `.map((auto n) -> Pair { left = n, right = n * 10 })`, `() -> Pair { left = 7, right = 8 }`.
괄호 없는 `if`는 에러라서(10.1) `if a | b { … }`의 `b { … }`를 구조체로 잘못 볼 일은 없다.

나머지 자리도 된다(2026-12-12). 이름 바로 뒤의 `{ }` 안이 필드 목록이고 그중 하나라도 `이름 = 값` 꼴이면
앞에 뭐가 있든 구조체로 본다: `yield P { x = 1 };`, `&P { x = 0 }`, `a == P { x = 0 }`.
필드 목록이란 `이름`, `이름 = 값`, `이름: 값`, `..rest`만 쉼표로 이어진 것이고, 안에 `;`이 있으면 블록이다.
같은 문장 앞쪽에 Rust 꼴 머리(`for`, `while`, `match`, `fn`, `impl`, `enum`, `struct`, `union`, `trait`, `mod`)가
있으면 `{ }`는 몸통이라 건드리지 않는다: `for item in list { last = item }`, `enum Size { Small = 1 }`.
이름과 `{` 사이에 타입 인자가 낀 것도 읽는다: `Message::Done::<B> { cost = 0 }`.

### 8.2.1 패턴의 필드 [구현, 2026-12-12]

```c
switch (shape) {
    Shape::Line { from = Point { x = a, .. }, to = end } if a < end.x => { … }
    Shape::Dot(Point { x = px, .. }) => { … }
}
auto Point { x = a, y = b } = p;
// Shape::Line { from: Point { x: a, .. }, to: end }, let Point { x: a, y: b } = p;
```

패턴도 값을 만들 때와 같은 기호를 쓴다: `필드 = 패턴`. 값에서는 필드에 값을 넣고, 패턴에서는 필드를 그 이름으로
꺼낸다. 방향은 반대지만 "필드 = 상대"라는 꼴은 하나다(Rust도 양쪽에 같은 `:`를 쓴다).
이름만 쓰는 줄임(`from`, `ref x`, `mut y`)도 받는다. Rust의 `필드: 패턴`은 받지 않는다 [2026-12-14].
`require T x = 값 { … }` 문장 안에서는 값 뒤의 `{ }`가 블록이라, 그 문장의 패턴은 아직 `:`로 써야 한다.

### 8.3 impl [구현]

`impl Player { ... }` 안에 5장 함수 선언을 그대로 쓴다. `self`의 모양은 5.4에서 정한다.

---

### 8.3.1 trait [구현, 2026-12-12]

```c
trait Shape: Debug {
    typedef Unit;                   // 달라고 하는 타입            → type Unit;
    typedef Clone + Debug Piece;    // 조건은 이름 앞에            → type Piece: Clone + Debug;
    const u32 SIDES;                // 값은 impl에서 정한다        → const SIDES: u32;
    const u32 DIMS = 2;             // 안 정하면 쓰이는 값

    f64 area(&self);                // 선언만: 본문 자리에 ;       → fn area(&self) -> f64;
    String name(&self) {            // 안 정하면 쓰이는 본문
        return "shape".to_string();
    }
}

impl Shape for Square {
    typedef () Unit;                // → type Unit = ();
    typedef Vec<f64> Piece;
    const u32 SIDES = 4;

    f64 area(&self) { return self.side * self.side; }
}
```

- 함수는 바깥 함수와 같은 꼴이고, 본문이 없으면 C의 함수 선언처럼 `;`로 끝낸다. C++로 치면 순수 가상 함수다.
- 달라고 하는 타입(연관 타입)은 `typedef`로 쓴다. 타입에 이름을 붙이는 낱말이 이미 `typedef`라서 같은 걸 쓴다(6.6).
  trait 안에서는 `typedef 조건 이름;`이고 impl 안에서는 `typedef 타입 이름;`이다. 모양은 같고 뜻은 놓인 곳이 가른다.
  `<Clone T>`(조건 이름)와 `u32 x`(타입 이름)의 사이와 같다.
- impl 이 안 정하면 쓰일 타입은 `=` 뒤에 둔다 [구현, 2026-12-17, 파서 42단계]: `typedef Result = void;`,
  `typedef Clone Piece = Vec<u8>;` (Rust 의 `type Result = ();`, `type Piece: Clone = Vec<u8>;`, unstable
  `associated_type_defaults`). 옆의 `const u32 DIMS = 2;` 와 같은 모양이다. 전에는 변환기가 이것을 `typedef void Result;` 로
  써서 `void` 가 조건(trait)으로 읽혔다(컴파일러 통째 .crs 실험에서 `rustc_type_ir/visit`).
- 수명이나 타입 인자를 받는 것도 된다: `typedef Seen<'a> where 'a Self;`, impl에서 `typedef &'a str Seen<'a> where 'a Self;`.
  바깥의 `typedef`도 마찬가지다: `typedef Result<T, String> Res<T>;`.
- 머리의 `: Debug`(딛고 서는 trait)는 C++의 `class A : B`와 같은 순서라 그대로 둔다. 제네릭과 where는 5.6대로 쓴다.
- Rust 형태 줄(`fn area(&self) -> f64;`, `type Unit;`, `const SIDES: u32;`)은 받지 않는다 [2026-12-14].
- `trait Both = A + B;`(별명), `auto trait`는 Rust 그대로 넘긴다.
- 함수 포인터 타입은 `fn (`로 알아본다: `const fn(u8) -> u8 MAKE;`는 함수 포인터를 담은 상수,
  `fn(u8) -> u8 picked() { … }`는 함수 포인터를 돌려주는 함수다. Rust의 `fn`은 그 자리에 이름이 온다.
- where에서 조건을 받는 타입이 `<`로 시작하면(`<A as B>::C`) Rust 순서로 쓴다: `where <A as B>::C: Copy`.
  조건을 앞에 쓰면 `Copy <A as B>::C`가 되어 `<…>`가 Copy의 인자로 읽힌다.

### 8.4 enum과 variant [구현, 2026-12-10]

```rust
enum Next {             // C의 enum: 이름만
    Stay,
    Quit,
}

variant Command {       // 태그 붙은 union: 이름마다 값을 품는다
    Look,
    Go(String),
    Quit,
}

variant Event {         // 품는 값에 이름을 붙일 때는 struct의 필드처럼 쓴다 (2026-12-11)
    Moved { Who who; RoomId from; RoomId to; },
    Said { Who who; String text; },
    Tick(u64),
}
```

- 이름 붙은 값은 `타입 이름;`으로 쓴다. struct의 필드와 같은 모양이다. 만들 때는 `Event::Moved { who = w, from = a, to = b }`,
  꺼낼 때는 `Event::Moved { who, from, to } => …`. Rust식 `Moved { who: Who }`는 받지 않는다 [2026-12-14].

- Rust는 둘 다 `enum`이지만 C 눈에는 다른 물건이라 낱말을 나눈다. C로 치면 `variant`는
  `struct { enum tag; union data; }`이고, `match`로 갈래를 확인해야만 값을 꺼낼 수 있다.
- `enum`은 이름만 나열한다(`North = 1`처럼 값을 매기는 건 된다). 매크로가 `PartialEq`, `Eq`, `Clone`, `Copy`를
  붙인다. 그래서 C처럼 `==`로 비교되고(`if (me.command(…) == Next::Quit)`) int처럼 복사된다.
  직접 적은 `#[derive(…)]`에 이미 있는 건 빼고 붙인다.
- `enum`의 이름이 값을 품으면 에러: "enum은 이름만 나열합니다. 값을 품으려면 variant를 쓰세요".
- `variant`는 Rust의 enum 그대로 바뀌고 아무것도 붙지 않는다. 품은 값(소켓, 클로저)이 비교나 복사가 안 될 수 있어서다.
  필요하면 직접 `#[derive(…)]`를 적는다.
- `union`은 Rust에 이미 C식 union(태그 없음, unsafe)으로 있는 낱말이라 쓰지 않는다. `variant`는 C++17의
  `std::variant`(같은 것)에서 따왔다.

### 8.5 Rust 꼴 그대로 넘기는 항목 [구현, 2026-12-12]

Rust와 우리가 똑같이 쓰는 항목, 그리고 우리 형태가 아직 없는 항목은 손대지 않고 넘긴다.
우리 형태가 있는 항목을 Rust 형태로 쓰면 오류다(원칙 6) [2026-12-14].

```rust
struct Id(pub u32);                     // 튜플 구조체
struct Nothing;                         // 빈 구조체
use std::fmt::Debug;
macro_rules! twice { ($x:expr) => { $x * 2 }; }     // 항목 자리의 매크로 (impl 안도 된다)
thread_local! { static COUNT: Cell<u32> = Cell::new(0); }
union Bits { whole: u32, parts: [u8; 4] }           // union은 우리 형태가 아직 없다: 필드를 Rust 순서로 쓴다
```

- `use`와 `mod`는 Rust와 똑같이 쓴다. 다르게 쓸 까닭이 없어서 이게 곧 CRust 꼴이다(2026-12-12에 정함).
  `use std::fmt::Debug;`, `pub mod world;`, `mod tests { … }`.
- 항목 자리의 매크로 호출(`thread_local! { … }`, `bitflags! { … }`)은 그 매크로의 것이라 손대지 않는다
  (2026-12-12에 정함). `xenlang! { … }` 자신도 같은 꼴이다. 안의 문법은 매크로마다 제 것이다.
- 튜플 구조체(`struct Id(pub u32);`)와 빈 구조체(`struct Nothing;`)는 Rust와 똑같이 쓴다. 바꿀 게 없어서 이게 곧
  CRust 꼴이다(2026-12-12에 정함). 제네릭과 where만 우리 순서로 쓴다: `struct Kept<Clone T>(T);`,
  `struct Tagged<T>(pub T, u8) where Clone T;`.
- struct의 필드를 `이름: 타입`으로 쓰면 오류다. `타입 이름;`으로 쓴다(8.1).
- 제네릭이 붙어도 같다: `struct Wrap<T> { T value; }`(5.6).
- `impl<Clone T> Wrap<T> { … }`의 제네릭과 where는 우리 순서이고, 그 사이(`Trait for Type`)는 Rust와 똑같이 쓴다. `unsafe impl`도 된다.
- 함수는 우리 형태로만 쓴다(5.1). 제네릭 함수, `const`, `unsafe` 함수도 우리 형태가 있다(5.6, 5.7).
- rustc의 `compiler/` 폴더(86만 줄)로 재 본 결과(2026-12-12): 이 절을 넣기 전에는 줄 수로 7%가 `xenlang!` 안에 들어갈 수
  없었고(제네릭 struct, 튜플·빈 struct, 항목 매크로), 넣은 뒤에는 syn이 못 읽는 nightly 문법만 남는다. 실제로 옮겨 컴파일한
  것이 아니라 문법 조각 시험으로 세운 규칙으로 센 숫자다.

### 8.6 extern 블록 [구현, 2026-12-12]

```c
extern "C" {
    usize strlen(*const c_char text);       // fn strlen(text: *const c_char) -> usize;
    c_int abs(c_int n);
    pub static c_int errno;                 // pub static errno: c_int;
}
```

- 다른 언어에 사는 함수와 static을 적는 블록이다. C 헤더처럼 읽힌다. 함수는 trait에서처럼 본문 자리에 `;`가 온다(8.3.1).
- 함수와 static은 우리 형태로만 쓴다 [2026-12-14]. 매크로와 `type Name;`(다른 언어의 타입, 우리 형태 없음)은 그대로 넘긴다.
- `safe`도 우리 순서로 쓴다: `safe c_int toupper(c_int letter);` (unsafe 없이 불러도 되는 함수).
- 단 하나의 예외: 인자를 몇 개든 받는 함수(`fn printf(fmt: *const c_char, ...) -> c_int;`)는 Rust 꼴로 쓴다. `...`의 CRust 꼴은 아직 없다.
- 2024 에디션에서는 `unsafe extern "C" { … }`로 써야 한다. 이건 Rust의 규칙이다.

### 8.6.1 C 문자열과 raw 포인터 [구현, 2026-12-16]

```c
&CStr name = c"crust";                  // let name: &CStr = c"crust";  끝에 0 바이트가 붙는다
*const i32 seen = &raw const v;         // 참조를 거치지 않고 raw 포인터를 만든다
*mut i32 change = &raw mut w;
```

- Rust와 똑같이 쓴다. C에 넘길 문자열과 포인터라 C를 아는 사람에게 낯설 것이 없다.
- `raw`는 Rust처럼 `const`나 `mut` 바로 앞에서만 낱말이다. `&raw`만 있으면 `raw`라는 값을 빌린다.
- 전에는 매크로 인자 안에서만 읽혔다. 예제를 세 벌로 쓰다가 빠진 것이 드러나 넣었다(파서 38단계).

### 8.6.2 unsafe 블록의 값 [구현, 2026-12-16]

```c
usize n = unsafe {
    yield strlen(p);                    // let n = unsafe { strlen(p) };
};

unsafe {
    free(p);                            // yield 가 없으면 값 없는 블록이다
}
```

- `unsafe` 블록은 `choose`의 블록 갈래처럼 `yield`로 값을 낸다. 꼬리식은 여기서도 쓰지 않는다.
- Rust 의 `try` 블록(unstable `try_blocks`)도 같은 모양이다 [구현, 2026-12-17, 파서 42단계]: `Option<u32> found = try { …?; yield n * 2; };`.
  안의 `?` 는 이 블록에서 멈춘다. 다리는 rustc 의 `TryBlock` 으로 그대로 넘긴다. 변환기는 전에 try 블록의 몸통을 블록 밖으로
  끌어냈는데(그러면 `?` 가 함수에서 나가 버린다), 이제 안을 건드리지 않는다.
- 클로저 안에서 값 블록이 받지 않는 `yield` 는 Rust 의 `yield`(coroutine)다: `iter!(|| { for x in xs { yield x; } })`.
  클로저는 바깥 블록의 라벨을 물려받지 않는다.
- `yield`는 자기를 둘러싼 가장 가까운 `unsafe` 블록이나 `choose` 갈래의 것이다. 루프 안에서 `yield`해도 루프째
  빠져나간다.
- 전에는 값을 꺼낼 길이 없어 `unsafe { return(…); }`만 하는 작은 함수로 감쌌다. 변환기도 `auto n; unsafe { n = …; }`로
  썼는데, 이제 `auto n = unsafe { yield …; };`로 쓴다. `choose` 갈래에서는 `5 => unsafe { …; yield v; },`다.
- 다리는 블록 끝의 `yield 값;` 을 Rust 블록의 꼬리 값으로 넘긴다: `unsafe { …; 값 }` (2026-12-17, `choose` 의 블록 갈래와
  `=> … else` 의 블록 갈래도 같다). 끝이 아닌 곳에 `yield` 가 있을 때만 라벨 블록을 만들어 그리로 빠져나간다:
  `unsafe { 'crs_yield_0: { …; break 'crs_yield_0 값; … } }`. 전에는 늘 라벨과 `break` 였다.

## 9. 참조 [구현, 2026-12-17]

`&`는 늘 타입, `*`는 늘 역참조다. 패턴 안에서도 같다.

1. 참조 선언: `&`, `&mut`는 참조 타입을 구성한다.
2. 값 분해: `(…)`, `[…]`, 구조체 및 variant 패턴은 값을 분해하여 바인딩한다.
3. 역참조 분해: `*`를 패턴 앞에 붙여 공유 참조를 분해한다. 값을 복사하거나 바인딩할 때는 기존 소유권 규칙을 따른다.
4. 가변 참조 분해: 가변 참조 전용 분해 패턴은 지원하지 않는다. 가변 참조를 명시적으로 선언한 뒤 역참조 또는 필드
   접근을 사용한다.

| CRust | 우변 타입 | x의 타입 | 동작 | Rust |
|---|---|---|---|---|
| `auto x = expr;` | `T` | `T` | 값 바인딩 | `let x = expr;` |
| `auto x = expr;` | `&T` | `&T` | 참조 바인딩 | `let x = expr;` |
| `&auto x = expr;` | `&T` | `&T` | 참조 타입을 명시 | `let x: &_ = expr;` |
| `*auto x = expr;` | `&T` | `T` | 역참조 분해 | `let &x = expr;` |
| `auto x = *expr;` | `&T` | `T` | 명시적 역참조 | `let x = *expr;` |
| `auto x = &expr;` | `T` | `&T` | 명시적 빌림 | `let x = &expr;` |
| `auto x = &mut expr;` | `T` | `&mut T` | 명시적 가변 빌림 | `let x = &mut expr;` |
| `&mut auto x = expr;` | `&mut T` | `&mut T` | 가변 참조 타입을 명시 | `let x: &mut _ = expr;` |

```c
for(*(u32 divisor, &str word) in RULES.iter()) { … }     // for &(divisor, word) in RULES.iter()
pairs.iter().for_each((*(u32 a, u32 b)) -> …);            // .for_each(|&(a, b)| …)
with(Rvalue::CopyForDeref(Place place) = *rvalue) { … }   // if let &mut Rvalue::CopyForDeref(place) = rvalue
items.dedup_by_key((&mut (Span, u8) t) -> t.0.lo_hi());   // .dedup_by_key(|&mut (span, _)| span.lo_hi())
```

- `*` 뒤에 `mut`가 오면 에러다(4번). 원시 포인터 타입은 늘 `*const`, `*mut`이니 `*(`, `*auto`와 겹치지 않는다.
  C의 `int *p`가 "`*p`는 int"라고 말하듯, `*(u32 d, u32 p)`는 "이것을 `*` 하면 (d, p)"로 읽힌다.
- 이름에 붙는 `mut`는 괄호 안에 둔다: `*(mut u32 d, u32 p)`는 Rust의 `&(mut d, p)`.
- 예전의 `&(u32 a, u32 b)`, `&auto x`(참조를 푸는 뜻)는 `*`로 옮겼다. `&` 뒤에 모양이 오면 에러이고, 고치는 법이 `*`로 쓴다.

핵심 원칙:

- `auto`는 타입 추론만 담당한다.
- `&`는 참조를 나타낸다.
- `*`는 역참조를 나타낸다.
- 암묵적으로 참조를 생성하거나 분해하지 않는다.

마지막 원칙을 위해, 참조를 통해 매치되어 `auto` 이름이 표시 없이 참조가 되면(Rust의 기본 바인딩 방식) 늘 경고한다:
`switch(&kind) { Kind::Name(auto x) => … }`에서 x는 `&String`이 된다. 고치는 법은 `Kind::Name(&auto x)`다. 이 경고는
lint가 아니라서 `#![allow]`, `-A warnings`, `--cap-lints`로 끌 수 없다(rustc_hir_typeck의 `crs_implicit_borrow`).
타입을 적은 이름은 경고가 필요 없다: `Kind::Name(String x)`는 타입 에러로 잡히고, `Kind::Name(&String x)`는 참조라고
말하고 있다. 변환기는 타입을 모르니, 변환한 다음 빌드해서 이 경고의 고치는 법을 적는다(`crust/tests/mark-refs.mjs`).

변환기는 Rust 의 `&mut P` 패턴을 같은 뜻의 다른 Rust 로 바꾼 다음에 쓴다(`print/mut_ref_pats.crs`, 2026-12-17).
`let &mut P = e`, `if let &mut P = e`는 값 쪽에 `*`를 붙여 `P = *e`로 쓴다. 갈래가 모두 `&mut P`(또는 `_`)인 match 는
`switch(*e)`가 된다. 클로저와 for 의 `|&mut P|`는 참조를 `taken`으로 통째로 받고, 몸통 첫머리에서 `P = *taken;`으로
푼다. 패턴 깊은 곳의 `&mut`(`Some(&mut x)`)는 그대로 두어서, 파서가 규칙 4의 에러로 알린다.

---

## 10. 제어문

### 10.1 if, while, for [확정, 괄호 벗기기만 구현]

```c
if (hp < 10) {
    flee();
}
else if (hp < 30) {
    heal();
}
else {
    attack();
}

while (running) {
    tick();
}

for (line in fed.lines) {
    handle(line);
}
```

조건은 괄호로 감싸고, 블록은 한 줄이라도 중괄호로 감싼다. `loop`는 Rust 그대로 쓴다.

**헤더에 오는 것은 조건이거나 선언이다** [구현, 2026-12-12]: 10.1.6에 적었다. `let`은 CRust의 낱말이 아니다.

**Rust 습관으로 쓴 형태는 고친 코드와 함께 거절한다** [구현, 2026-12-20]: `if let`과 `while let`(→ `with (…)`,
`while (…)`: 패턴이 만드는 이름에 `auto`를 붙이고 `&&`로 이은 부분은 쉼표로 나눈다), 괄호 없는 `if`/`while`/`for`,
`name: Type`(매개변수, 필드, 선언), `Point { x: 1 }`. 에러마다 이 언어의 형태로 고친 코드가 붙는다. Rust 에서 넘어온
사람이나 AI 모델이 에러의 help 만 보고 고칠 수 있게 하려는 것이다(`crust/GUIDE.md`, `tests/errors/e47`–`e56`).
`ref`, `&`, `@`, `{ }` 필드가 든 패턴은 쓴 대로 두고, 그 표시는 다음 에러가 알려 준다.

**괄호 없는 `if`는 에러다** [구현, 2026-12-11]: `if done { … }`, `if let Some(x) = v { … }`, `x = if c { a } else { b };`
처럼 조건을 ( )로 안 싼 `if`는 "if의 조건은 ( )로 감쌉니다" 에러가 난다. Rust식으로 쓰려면 `xenlang!` 밖에 쓴다.
- 꺼내는 `if let` 자리에는 `switch`(10.3.2)나 `require`(11.1, Option과 Result)를, 값을 고르는 `if … else`
  자리에는 `조건 => a else b`(10.1.4)를 쓴다. 모양만 물을 때는 `값 is 패턴`(10.1.5)이다.
- `match` 갈래의 가드는 그대로 괄호 없이 쓴다(`Some(n) if n > 0 => …`). 가드는 논리식이라 값을 꺼내지 못한다(10.1.6).
- `match` 갈래의 가드(`Some(n) if n > 0 => …`)와 `tokio::select!` 가지의 `if`는 그대로 둔다. 조건문이 아니라서다.
- 괄호를 강제하니 `if a | b { … }`의 `b { … }`를 구조체 값으로 잘못 볼 일이 없어졌다(8.2).
- `while`, `match`는 아직 강제하지 않는다. 괄호가 있으면 벗길 뿐이다.

**괄호 없는 `for`도 에러다** [구현, 2026-12-12]: `for x in list { … }`, `for (a, b) in pairs { … }`처럼 Rust 꼴로 쓰면
변수가 표시 없이 생긴다. "for는 머리를 ( )로 싸고 변수를 선언합니다" 에러가 난다.
`for (auto x in list)`, `for (&Mob mob in mobs.iter())`, 튜플은 `for ((auto a, auto b) in pairs)`나
`for ((usize i, auto item) in list.iter().enumerate())`로 쓴다.
`impl Trait for Type`과 `for<'a>`는 다른 것이라 그대로다(그 뒤에는 `{ }` 전에 `in`이 오지 않는다).

**반복 변수의 타입** [구현, 2026-12-11]: `for`의 변수도 다른 선언처럼 타입을 앞에 적는다.

```c
for (&Mob mob in mobs.iter()) { ... }      // 타입을 적는다
for (auto mob in mobs.iter()) { ... }      // 컴파일러에 맡긴다
for (mob in mobs.iter()) { ... }           // 에러 (2026-12-12): 이름이 표시 없이 생긴다
```

- Rust의 `for`에는 타입을 적는 자리가 문법에 없다(`for x: T in list`는 에러). 그래서 매크로가 본문 맨 앞에서
  타입을 붙여 다시 받는다: `for mob in mobs.iter() { let mob: &Mob = mob; ... }`. 실행 비용은 없다.
- 적은 타입은 장식이 아니다. 틀리면 그 자리에 Rust가 "expected `String`, found `u8`"을 낸다.
- `mut`도 된다: `for (mut usize n in 0..3) { n += 10; }`. 패턴도 온다. 이름마다 표시를 단다: `for ((auto a, auto b) in pairs)`.
- 튜플을 풀 때는 6.1.1의 꼴을 그대로 쓴다: `for ((usize i, &Mob mob) in mobs.iter().enumerate()) { ... }`.

`if`, `while`, `for`, `loop`, `match` 문장의 블록 뒤에 `;`를 붙이면 에러다(2026-12-10): "블록 뒤의 ;는 필요 없습니다".
Rust는 빈 문장으로 보고 말없이 넘기는데, 한 줄을 `if`로 감쌀 때 원래 줄의 `;`가 밀려 `};`로 남기 쉽다.
값 자리(`usize n = match … { };`, `require … else { };`)의 `;`는 선언의 끝이라 그대로 된다.
`!found`와 `found == false`는 둘 다 쓸 수 있다.

### 10.1.1 `++`, `--` [구현, 2026-12-10]

```rust
count++;          // count += 1;
self.len--;       // self.len -= 1;
cells[1]++;       // cells[1] += 1;
```

- 한 줄 문장으로만 쓴다. `y = x++;`, `return x++;`는 에러: "++와 --는 한 줄 문장으로만 씁니다". 그래서 C의
  전위·후위(`x++`와 `++x`의 값 차이) 문제가 없다. `++x;`도 받지만 뜻은 같다.
- 정수에만 된다. 매크로는 타입을 모르지만 `x += 1`이 정수에만 컴파일된다. 실수(`f64 += 1` 안 됨),
  문자열, 포인터는 Rust가 그 줄에서 막는다. C에서 `*p++`처럼 온갖 곳에 쓰여 탈이 났던 길이 처음부터 없다.
- 이름 이야기(2026-12-10): C에서 Rust로 갔다가 다시 C로 돌아온다고 "cr++"(캐리지 리턴).

### 10.1.2 선언을 품은 if: `if (선언; 조건)` [구현, 2026-12-10]

C++17의 if 그대로다. 그 if에서만 쓸 이름을 그 자리에서 만들고 바로 조건을 건다.

```c
if (Duration since = self.last_input.elapsed(); since < INPUT_GAP) {
    tokio::time::sleep(INPUT_GAP - since).await;
    self.waits++;
}
else {
    self.waits = 0;
}
```

- `;` 앞은 선언(`Type name = 값`, `auto name = 값`), 뒤는 조건이다.
- 이름은 그 if와 모든 else(else if 포함) 안에서만 산다. if가 끝나면 사라진다(스코프가 끝나면 접근할 수 없다).
  밖에서 쓰면 Rust가 `cannot find value since in this scope`(E0425)를 낸다.
- `else if (auto twice = since * 2; twice > 100) {`처럼 else if에도 붙인다. 앞에서 만든 `since`도 거기서 보인다.
- Rust로는 `{ let since: Duration = …; if since < INPUT_GAP { … } else { … } }`, 블록 하나로 감싸진다.
- `;` 앞이 선언이 아니면 에러: "if (선언; 조건): ; 앞은 `Type name = 값`이나 `auto name = 값` 꼴의 선언이어야 합니다".

나눠 쓰는 기준(2026-12-10): Option, Result를 여는 건 `require`(Rust스럽게, 11.1), 아무 조건으로 가르는 건
`if (선언; 조건)`(C++스럽게). 둘 다 "선언하면서 가르기"이고, 갈림 기준이 "값이 있나"냐 "조건이 참이냐"만 다르다.
지금은 if에만 붙인다. C++에는 `switch (선언; 값)`도 있지만 필요해지면 그때 정한다.

**`with (선언) { … }`** [구현, 2026-12-11]: 스코프 한정자. SQL의 `WITH`(CTE)처럼 이름을 먼저 만들고,
그 이름은 블록 안에서만 산다. `if (선언; 조건)`의 `;`가 눈에 잘 안 띄어서 찾다가 나온 모양이다.

> 한 줄 정의: *Binds a name to an explicit lexical block; the value is dropped at block exit, unless it was moved out.*
> 쉬운 말로: with gives a name to a value for one block only. At the end of the block the value is dropped,
> so a lock is let go there.

```c
with (MutexGuard<WhoMap> who = self.who.lock().unwrap()) {
    who.insert(name, room);
}                                                       // 여기서 잠금이 풀린다 (drop을 따로 안 써도 된다)

with (usize left = open[&self.ip] - 1) {
    if (left == 0) { open.remove(&self.ip); }
    else { open.insert(self.ip, left); }
}
```

- Rust로는 `{ let 선언; 블록 안의 줄들 }`이다. 안에는 뭐든 온다(if, match, while, loop, 문장 여러 개).
- CTE의 이름이 그 쿼리가 끝나면 사라지듯, `with`의 이름도 `}`에서 사라진다. 소멸자(Drop)가 거기서 돈다.
  잠금, 파일, 접속처럼 "언제 놓는지"가 중요한 값에 쓴다. 파이썬의 `with`, C#의 `using`과 같은 쓰임이다.
- `drop(x)`를 직접 쓰면 잊어도 컴파일이 되지만, `with`는 `}`에서 꼭 풀리고 밖에서 쓰면 에러가 난다.
- 이름 여러 개는 쉼표로 잇는다(2026-12-11), SQL의 `WITH a AS (…), b AS (…)`처럼:

  ```c
  with (auto who = self.who.lock().unwrap(), auto rooms = self.rooms.lock().unwrap()) {
      ...
  }       // rooms가 먼저 풀리고, 그다음 who가 풀린다
  ```

  - 적은 순서대로 만들어지고, **뒤에서부터 정리(drop)된다.** 나중에 잡은 잠금이 먼저 풀린다(C++, Rust와 같다).
  - 뒤의 선언은 앞의 이름을 쓸 수 있다: `with (usize n = 10, usize twice = n * 2) { … }`.
  - 타입이나 값 안의 쉼표(`HashMap<K, V>`, `f::<A, B>()`)는 가르는 쉼표가 아니다. 양쪽이 다 선언일 때만 가른다.
  - 줄을 나눠 쓸 때 마지막 선언 뒤의 쉼표는 있어도 된다.
- `.with(`, `::with(`처럼 메서드나 경로로 쓴 with는 건드리지 않는다.
- `with (…) if (…)`, `with (…) match`, `with (…) while`처럼 블록 없이 붙여 쓰는 줄임 꼴은 뺐다(2026-12-11,
  잠깐 있었다). 괄호 한 겹 아끼자고 모양을 여럿 두지 않는다. 쓰면 에러: "with (선언) 뒤에는 { } 블록이 옵니다.
  if, match, while은 그 블록 안에 쓰세요".
- `if (선언; 조건)`은 과도기라 아직 받는다. `with (…) { if (…) { } }`가 같은 일을 한다.

쓰는 기준(2026-12-11): 바깥에 이미 스코프가 있으면 그냥 풀어 쓴다. 이름을 가둘 까닭(잠금을 일찍 풀기, 임시 값)이
있을 때 `with`를 쓴다. 문법은 있지만 강요하지 않는다.

**잡히지 않을 수 있는 with: `else`, `catch`** [구현, 2026-12-17, 파서 40단계]

```c
with (Some(auto preds) = table.borrow().get(&id), preds.contains(&pred)) {
    err.downgrade();                    // 다 잡혔을 때
} else {
    table.borrow_mut().insert(id, 1);   // 못 잡았을 때: 검사에 쓴 빌림은 이미 놓였다
}

with (Ok(u32 n) = text.parse::<u32>()) { … } catch(auto e) { … }   // Result 의 에러를 받는다
with (Some(auto a) = x) { … } else with (Some(auto b) = y) { … } else { … }
```

- 괄호 안의 것을 쉼표 차례대로 잡는다. 모양으로 갈린다: 선언(`타입 이름 = 값`, 늘 잡힘), 꺼내기(`패턴 = 값`, 값이
  그 모양일 때), 조건(`=` 이 없는 것, 참일 때). 앞에서 잡은 이름을 뒤에서 쓸 수 있고, 앞이 안 되면 뒤는 묻지 않는다.
- 다 잡히면 블록, 하나라도 안 되면 `else` 를 돈다. `catch(E e)` 는 꺼내기 하나만 있을 때 그 Result 의 에러를 받는다.
  꼬리는 `require` 와 같다(else 는 없음, catch 는 에러).
- 선언만 있는 with 는 전처럼 늘 도는 블록이라 `else`, `catch` 를 붙이면 에러다.
- 다리는 이것을 Rust 의 `if let … && …` 로 그대로 내린다(catch 는 `match`). 그래서 Rust 2024 의 규칙을 그대로 받는다:
  검사에 쓰인 임시값(RefCell 빌림, 잠금 가드)은 `else` 에 들어가기 전에 놓인다. rustc 안에서 `if` 는
  `IfThenRescope` 라는 스코프를 받고 `match` 는 받지 않는다(`rustc_hir_analysis/src/check/region.rs`).
- 변환기는 Rust 의 `if let` 을 (let chain 이든 아니든) 이 형태로 쓴다. 꺼내는 것 없이 묻기만 하는 `if let P = x` 는
  전처럼 `if(x is P)` 다. 전에는 `switch` 와 가드로 썼는데, `match` 라서 빌림이 else 까지 살아 rustc 를 통째로 .crs 로
  바꾼 실험에서 `RefCell already borrowed` 패닉(UI 시험 845개)을 냈다.
- 정한 과정(2026-12-17): 형님이 `with` 를 넓히자고 했다("try { … } catch(e) { … } 를 우리식으로 하면 키워드(…) { … }
  catch(e) { … }"). CRust 형태는 rustc 의 실제 구조에 1:1 로 댄다. 흉내 내지 않는다.

### 10.1.3 들어 있나: `x in 목록` [구현, 2026-12-11]

SQL의 `IN`이다. `for (x in 목록)`의 in이 "목록에서 하나씩 꺼낸다"면, for 밖의 in은 "목록 안에 있나"를 묻는다.

어디서 왔나: SQL의 `x IN (a, b)`. 왜 넣어도 되나: for에 이미 `in`이 있고 뜻이 같다("안에서 꺼낸다" / "안에 있나").
그래서 새 키워드를 만든 게 아니라 있던 낱말을 넓혔다.

```c
if (option in [BINARY, ECHO, SGA]) {        // SQL처럼 (BINARY, ECHO, SGA)도 된다
    return;
}
if (b in [0..=31, 127]) { ... }              // 목록 안에 범위를 섞어도 된다
if (code in 0xAC00..=0xD7A3) { ... }         // 범위 하나
if (name in names == false) { ... }          // NOT IN
bool known = word in words;                  // 조건 밖에서도 값이다
```

Rust로는 이렇게 바뀐다.

- **정수, 문자, 바이트와 그 범위**(`3`, `'a'`, `b'x'`, `0..=31`, `10..`)는 rustc 패턴 하나로 검사한다(2026-12-19):
  `x in [0..=31, 127]` → `match x { 0..=31 | 127 => true, _ => false }`. Rust의 `matches!`와 같다.
  - x는 한 번만 계산된다. 참조(`&char`)는 풀어서 본다. const 함수 안에서도 된다.
  - 이런 값의 검사는 `in`으로만 쓴다. `is` 뒤에 오면 에러다(10.1.5).
- 직접 적은 목록의 나머지 항목(이름, 호출, 문자열, 실수)은 비교로 펼친다: `x == A || x == B`.
  끝이 이름인 범위(`low..=high`)는 `(low..=high).contains(&x)`다.
  - 그래서 String을 `"tom"` 같은 글자 값과 바로 견줄 수 있다.
  - 목록 안의 이름은 비교된다. 상수든 지역 변수든 같다. `matches!`처럼 패턴이 되어 새 변수로 묶이는 일이 없다.
  - 비교로 펼치는 항목에서는 x가 항목마다 다시 적힌다. x 자리에 함수 호출을 두면 그 수만큼 불리니(C 매크로와
    같다), 값으로 받아 두고 쓴다.
- 그 밖(변수, 범위)은 `.contains`를 부른다: `x in words` → `words.contains(&x)`, `x in 0..=31` → `(0..=31).contains(&x)`.
  Vec, slice, 배열, 범위, HashSet처럼 `contains`가 있는 건 다 된다.
- in의 왼쪽은 `= , ; ! | && :` 나 `return` 같은 키워드에서, 오른쪽은 `, ; | && == != =>` 나 `{ }` 블록에서 끊는다.
  그래서 `a && b in xs`는 `a && (b in xs)`, `b in xs == false`는 `(b in xs) == false`다.

**이 문법이 나온 자리.** xenMud에서 글자 하나가 화면에서 몇 칸을 차지하는지 세는 함수다. 처음에는 Rust의
`.contains`로 썼다.

```c
usize width(&[u8] letter) {
    char c = String::from_utf8_lossy(letter).chars().next().unwrap_or(' ');
    u32 code = c as u32;
    mut usize cells = 1;

    bool wide = (0x1100..=0x115F).contains(&code)         // Hangul jamo (initial consonants)
        || (0x2E80..=0xA4CF).contains(&code)              // CJK, kana, Hangul jamo like ㄱ ㅏ ㅄ
        || (0xAC00..=0xD7A3).contains(&code)              // Hangul syllables 가..힣
        || (0xF900..=0xFAFF).contains(&code)              // CJK compatibility
        || (0xFF00..=0xFF60).contains(&code)              // full-width forms
        || (0xFFE0..=0xFFE6).contains(&code);

    if(wide) {
        cells = 2;
    }

    return cells;
}
```

묻고 싶은 것은 "code가 이 범위들 안에 있나"인데, 문장은 "범위가 code를 품고 있나"를 여섯 번 되풀이한다.
범위마다 괄호를 치고 `&`를 붙여야 하고, 조건을 담아 두려고 `wide`라는 이름까지 생겼다. `in`과
`if (선언; 조건)`(10.1.2)을 같이 쓰면 이렇게 된다.

```c
usize width(&[u8] letter) {
    char c = String::from_utf8_lossy(letter).chars().next().unwrap_or(' ');
    mut usize cells = 1;

    if(u32 code = c as u32; code in [
        0x1100..=0x115F,        // Hangul jamo (initial consonants)
        0x2E80..=0xA4CF,        // CJK, kana, Hangul jamo like ㄱ ㅏ ㅄ
        0xAC00..=0xD7A3,        // Hangul syllables 가..힣
        0xF900..=0xFAFF,        // CJK compatibility
        0xFF00..=0xFF60,        // full-width forms
        0xFFE0..=0xFFE6,
    ]) {
        cells = 2;
    }

    return cells;
}
```

묻는 순서대로 읽힌다. 범위는 목록으로만 남고, `wide`는 사라지고, `code`는 이 검사 안에서만 산다.
- `for (x in 목록)`의 ( ) 안 첫 in과 Rust 꼴 `for x in 목록`의 in은 반복문 그대로다.
- 뒤가 비면 에러: "in: 뒤에는 목록(xs, [A, B], (A, B))이나 범위(0..=31)가 와야 합니다".
- **문장으로 쓴 `타입 in [갈래들];`은 "그 타입의 갈래는 이게 전부다"라는 검사다** [구현, 2026-12-17]:

  ```c
  ty::IntTy in [I8, I16, I32, I64, I128, Isize];   // IntTy 에 갈래가 늘면 여기서 빌드가 멈춘다
  ```

  값을 내는 `x in [A, B]` 는 그대로다. 문장 자리의 `in` 은 전에는 결과를 버리는 쓸모없는 식이라 겹치는 뜻이 없다.
  다리는 이것을 Rust 가 같은 일에 쓰는 형태, 값 없는 `let (I8 | I16 | …): ty::IntTy;` 로 그대로 넘긴다. 빠진 갈래가 있으면
  rustc 가 그 줄에서 "패턴 `Kind::C` 가 커버되지 않음"(E0005)을 낸다. 실행 코드에는 아무것도 남지 않는다.
  Rust 의 그 `let` 은 이름도 값도 없이 패턴 검사만 빌려 쓰는 꼼수라(rustc 의 trait_def, search_graph 에 있다),
  변환기는 이 형태로 쓴다. 정한 과정(2026-12-17): 형님 "형태로 봐서는 in 을 써줘야 할거 같은데".
- 앞에 아무것도 없는 in은 건드리지 않는다. `asm!("...", in(reg) x)`의 in이 그런 것이다(2026-12-11).

### 10.1.4 둘 중 하나 고르기: `조건 => a else b` [구현, 2026-12-11]

C의 `조건 ? a : b` 자리다. 두 값 중 하나를 골라 내놓는다.

```c
&str tail = closed(word) => "이" else "가";

&str tail = is_vowel(word) => "가"          // 이어 쓰면 if / else if / else
       else is_rieul(word) => "으로"
       else "이";

return a > b => a else b;
```

- Rust로는 `if 조건 { a } else { b }`다. 이어 쓴 것은 `else if`로 내려간다.
- `=>`는 `match` 갈래에서처럼 "이면 이 값"으로 읽는다. 새 낱말도 새 기호도 없다.
- 조건은 바로 앞의 `=`(대입), `,`, `;`, `=>`, `return`, `yield`, 클로저의 `->` 뒤부터 `=>`까지 전부다.
  `a && b => x else y`의 조건은 `a && b`다. 조건을 괄호로 쌀 필요는 없다.
- 마지막 값은 다음 `,`나 `;`에서 끝난다. `else`는 꼭 있어야 한다(값을 고르는 것이니까).
- 매크로가 가르는 법: `=>` 뒤, 다음 `,`나 `;` 전에 `else`가 있으면 고르기다. `match` 갈래와 `select!` 가지의
  `=>` 뒤에는 그런 `else`가 없다.
- **값을 고를 때만 쓴다.** 문장으로 쓰면(`n > 2 => f() else g();`) 에러: "조건 => a else b 는 값을 고를 때만
  씁니다. 일을 가를 때는 if를 쓰세요". `match`의 "선언이 붙으면 값, 혼자 쓰이면 일"과 같은 구분이다.
- 비교 연산자가 조건에 있으면 화살표가 둘로 보인다(`hp <= 0 => "죽음" else "삶"`). 매크로는 잘 읽지만 사람 눈을
  위해 괄호를 친다: `(hp <= 0) => "죽음" else "삶"`. 강제는 아니다.
- `match` 갈래의 값으로 쓰면 `=>`가 둘이 된다. 괄호 없이도 되지만(`else` 바로 앞의 `=>`가 고르기 것이다)
  읽기 좋게 괄호로 싼다: `true => (n > 5 => 2 else 3),`.
- 값 안에 맨 바깥 쉼표가 있으면(`HashMap::<K, V>::new()`) 거기서 끊긴다. 그런 값은 괄호로 싼다.
- **갈래는 블록이어도 된다** [구현, 2026-12-17, 파서 41단계]. 블록은 `choose` 의 블록 갈래처럼 `yield` 로 값을 낸다:

  ```c
  Box<[u32]> chunks = n == 0 => Box::new([]) else {
      mut auto all = Vec::init(7u32, n).into_boxed_slice();
      all[0] = 1;
      yield all;
  };
  ```

  rustc 의 `if` 는 원래 갈래가 블록이라, 다리는 이것을 `If` 의 블록으로 그대로 넘긴다. 블록 끝의 `yield v;` 는 Rust 블록의
  꼬리 값 `v` 가 된다. 끝이 아닌 곳의 `yield`(안쪽 if 안 등)만 라벨 블록에서 `break` 로 빠져나간다.
- 갈래에 문장이 있는 Rust 의 값 `if` 도 변환기는 이 모양으로 쓴다(2026-12-17). 빠져나가는 갈래(`return`, `break`)도
  블록에 넣는다: `false => 1 else { return; }`. 다리가 이것을 rustc 의 `If` 로 그대로 내리니 rustc 의 규칙을 그대로 받는다. 두 갈래의 타입은 서로 맞춰지고(rustc 의 `CoerceMany`: 빈 `Box<[_; 0]>`
  와 `Box<[u32]>`), 조건에서 빌린 것은 갈래에 들어가기 전에 놓인다(`IfThenRescope`). 전에는 `auto x;` 를 먼저 두고
  갈래마다 대입했는데, 첫 대입이 타입을 굳혀 컴파일러를 통째로 .crs 로 바꾼 실험에서 `bit_set` 이 빌드되지 않았다.
  `choose(조건) { true => … false => … }` 도 쓰지 않는다. `match` 라서 조건의 빌림이 갈래 안까지 산다. 예: from-rust/13.
  잠깐 `choose(()) { _ => { …; yield v; } }` 로 썼다가 형님 말씀("흉내낼 단계는 아니잔아 그냥 네이티브로 넘겨버려")대로
  블록을 바로 받게 했다.
- 고른 과정(2026-12-11): 먼저 C의 `(조건) ? a : b`를 만들어 봤다. Rust에 이미 값 뒤의 `?`(`read()?`)가 있어서
  조건을 꼭 괄호로 싸야 했고, 앞에 연산자가 붙으면 에러, 겹치면 에러 같은 예외가 줄줄이 붙어서 뺐다.
  `if &str tail = (조건) { } else { }`(선언이 붙은 if), `a when 조건 else b`도 후보였다.

### 10.1.5 이 모양인가: `값 is 패턴` [구현, 2026-12-12]

```c
if (tree is TokenTree::Group(_)) { … }              // tree가 Group인가
if (loud && tree is Tree::Group(_)) { … }           // 보통 조건과 &&, ||로 잇는다
while (rest.peek() is Some(Tree::Leaf(_))) { … }

bool wall = thing is Thing::Wall;                   // 어디서나 bool 값이다
bool small = found is Some(0..=9);                  // 모양 안에는 범위가 올 수 있다
if (!(one is Tree::Leaf(_) | Tree::Nothing)) { … }  // !로 뒤집는다
```

- 값이 그 모양인지 **묻기만** 하고 bool을 낸다. C로 치면 태그 붙은 union의 태그를 보는 것이다: `tree.tag == GROUP`.
  어디에 쓰든 뜻이 같다(조건, 선언의 값, 인자, 가드).
- **꺼내지 않는다.** 패턴 안에 꺼낼 이름을 쓰면(`tree is Tree::Leaf(n)`) 그 이름에 에러가 난다:
  "is는 모양만 묻습니다. 여기서 이름을 꺼낼 수는 없습니다(안 쓸 자리는 `_`). 값을 꺼내려면 switch, choose, require를 쓰세요".
  대문자로 시작하는 이름(`None`, `LIMIT`)은 이미 있는 것을 가리키니 된다. Rust도 그렇게 읽는다.
- 패턴은 `switch` 갈래의 패턴과 같다. `A | B`, 상수, 구조체 꼴(`Tree::Line { from = Point { x = 0, .. }, .. }`).
- **`is`는 모양만 묻는다(2026-12-19, 형님: "범위는 in 으로만 쓰게 하고 is는 모양만 검사").** 패턴 전체가 값으로만
  되어 있으면(정수, 문자, 바이트, 그 범위, 그것들을 `|`로 이은 것) 에러이고, 고칠 방법이 `in`으로 써 준다:
  `c is 'a'..='z' | '_'` → `c in ['a'..='z', '_']`, `n is 0..=9` → `n in 0..=9`. 한 가지 검사를 두 가지로 쓸 수
  있던 자리를 없앤 것이다. 두 낱말의 일이 갈린다: `is`는 모양, `in`은 값.
  - 모양 안에 든 범위는 된다: `found is Some(0..=9)`. `in`으로 쓸 방법이 없기 때문이다.
  - 이름은 `is`에 그대로 둔다: `x is LIMIT`과 `x is Kind::Done`은 파서가 보기에 같은 글이다(값인지 variant인지는
    이름을 찾아봐야 안다). 문자열과 실수도 그대로 둔다(`in`에서는 `==`로 비교되어 뜻이 다를 수 있다).
  - `switch`, `choose`의 갈래와 `while`, `with`의 패턴 자리는 그대로다. 거기는 패턴 자리이고 `in`과 겹치지 않는다.
  - 변환기는 꺼내는 것 없는 `if let 'a'..='z' = c`를 `if(c in 'a'..='z')`로 쓴다.
- Rust로는 `matches!(값, 패턴)`이다.
- 꺼내는 일은 따로 맡은 낱말이 한다:

  | 하려는 일 | 쓰는 것 |
  |---|---|
  | 이 모양인가 (묻기) | `값 is 패턴` |
  | Option, Result에서 꺼내기 | `require T x = 값 { … }` / `else { … }` |
  | 갈래를 꺼내서 일하기 | `switch (값) { 갈래(타입 x) => { … } _ => {} }` (10.3.2) |
  | 꺼내지는 동안 돌기 | `while (Some(auto x) = 값) { … }` (10.1.6) |
  | 갈래 하나를 꺼내고, 아니면 나가기 | `T x = choose (값) { 갈래(x) => x, _ => { return …; } };` |

- 정한 과정(2026-12-12): 처음에는 `if`와 `while`의 조건 안에서 `is`가 꺼내기까지 하게 만들었다(Rust의 `if let`, C#의
  `x is T name`처럼). `if (line == 0 && tree is TokenTree::Group(group))`에서 `group`이 새 이름인지 있던 변수인지
  글만 봐서는 알 수 없었고, `is` 한 낱말이 자리에 따라 묻기도 하고 꺼내기도 했다. 그래서 묻는 일만 남겼다.
  모호함을 없애려고 여기까지 왔는데, 코드 몇 줄 줄이자고 모호함을 들여놓을 수는 없다.
  `require`를 넓히는 안(이름이 없으면 패턴), `require` 목록에 조건을 섞는 안도 같은 까닭으로 버렸다.
- `is`는 Rust의 낱말이 아니라서 변수 이름으로도 쓸 수 있다. 값 바로 뒤, 패턴 바로 앞에 있을 때만 이 뜻이다
  (`u8 is = 0;`, `f(is)`, `x.is()`는 그대로다. 이름 둘이 나란히 놓이는 건 Rust에서 달리 뜻이 없다).
- 값을 꺼내는 것은 10.1.6의 헤더 선언이 한다.

### 10.1.6 이름은 표시가 있는 자리에서만 생긴다 [구현, 2026-12-12]

**암묵적인 변수 선언은 없다.** 이름이 생기는 자리에는 늘 `타입 이름`이나 `auto 이름`이 보인다.
헤더와 논리식에 대해서는 세 줄로 정한다.

1. 제어문의 헤더에서 혼자 선 패턴 바인딩은 허용한다. (`while`에만 있다)
2. 논리 표현식 안에서는 변수 선언을 금지한다.
3. `is`는 바인딩 없는 순수 패턴 검사다.

```c
if (line == 0 && tree is TokenTree::Group(_)) { … } // if: 조건만. 참/거짓을 묻고 이름이 안 생긴다

while (Some(auto item) = stack.pop()) {             // while: 조건 대신 패턴 = 값. 맞는 동안 돈다
    process(item);
}

switch (tree) {                                     // 갈래 하나를 꺼내는 건 switch
    TokenTree::Group(&Group group) => { … }
    _ => {}
}
```

- **`if`는 묻기만 한다.** ( ) 안에는 조건이 온다. `if (auto 패턴 = 값)`은 에러다: "if의 헤더에서는 값을 꺼낼 수 없습니다.
  갈래를 꺼내려면 switch (값) { 갈래(x) => { … } _ => {} }, Option과 Result는 require를 쓰세요".
- **`while`은 조건 대신 `패턴 = 값`을 받을 수 있다.** `while (Some(auto x) = 값)`은 값이 패턴에 맞는 동안 돈다.
  Rust로는 `while let 패턴 = 값 { … }`다. 쉼표로 패턴과 조건을 여럿 이을 수 있고, 어느 자리에 와도 된다. 쓴 순서대로
  따지며, 하나라도 안 맞으면 루프가 끝난다. Rust로는 `while a && let 패턴 = 값 && b { … }`다(45단계, 2026-12-17). 2026-12-18부터는 `with`처럼 선언 항목도 받는다:
  `while (auto parent = up[at], parent != at)`(시험 83). 선언 하나만 있으면 여전히 에러다:
  `while (at != start, Some(Cell before) = came_from[at])`는 `at != start`를 먼저 보고 나서 `came_from[at]`을 읽는다.
  패턴이 만든 이름은 그 뒤의 항목과 블록에서 쓴다. 전에는 패턴이 맨 앞에 하나만 올 수 있어서, 조건을 먼저 봐야 하는
  루프는 블록 안의 `require … else { break; }`로 돌아가야 했다.
  이름만 쓴 선언(`while (auto b = alive())`)도 에러다. 언제나 맞아서 조건이 못 되고, C++의 "b가 참인 동안"과 헷갈린다.
- **논리식 안에서는 이름이 생기지 않는다.** `if (on && auto Tree::Leaf(n) = tree)`, `if (let …)`, 가드의
  `1 if let Tree::Leaf(n) = tree => …` 모두 에러다. `let`은 CRust의 낱말이 아니다. 가드에서는 `is`로 묻는다.
- `if (선언; 조건)`(10.1.2)은 그대로다. `;` 앞에서 보통 이름을 만들고, 뒤에서 묻는다.
- 정한 과정(2026-12-12): Rust의 `if let x = y`는 대입처럼 생겼는데 대입이 아니고, 이름이 표시 없이 생긴다. `is`에
  꺼내기까지 시키는 안, `require`를 넓히는 안, `if (auto 패턴 = 값)`을 차례로 넣어 봤다가 전부 거뒀다.
  갈래 하나를 꺼내는 건 원래 `switch`의 일이고, 줄 몇 개 줄이자고 꺼내는 길을 하나 더 두지 않는다.
  그러고 나니 `switch` 갈래의 `TokenTree::Group(group)`도 같은 문제였다. 그래서 10.3.2를 정했다.
- rustc로 재 본 값은 이 규칙들 뒤에 다시 재야 한다(`if` 헤더를 닫기 전에는 85.7%였다).
- `타입 _`는 자리만 있고 이름이 없다: `for(usize _ in 0..3)`, `Some((i32 _, &String name))`, `(usize _) -> 1`.
  패턴 안의 이 타입은 읽는 사람을 위한 것이고 검사하지 않는다. Rust에는 그 자리에 타입이 없다(2026-12-16, 파서 38단계.
  전에는 `_`를 값 이름으로 보아 E0425가 났다).

### 10.2 C식 `for (;;)` [넣지 않음, 2026-12-18]

`for (x in ...)`과 범위(`0..n`)로 대부분 된다. 필요해지면 정한다.

2026-12-18 닫음(형님): "for(n in 0..10) 과 중복이고 무한루프도 loop나 while을 쓰면 되니 필요 없고".

### 10.3 switch와 choose [구현, 2026-12-12]

일을 가르는 것과 값을 고르는 것을 낱말로 나눈다. 첫 낱말만 보면 어느 쪽인지 안다.

```rust
// 일을 가른다
switch (verb) {
    WILL => {
        reply.extend_from_slice(&[IAC, DONT, option]);
    }
    DO => {
        reply.extend_from_slice(&[IAC, WONT, option]);
    }
    _ => {}
}

// 값을 고른다
self.state = choose (self.state) {
    State::Data => self.data(b, &mut fed),
    State::Verb(verb) => {
        answer(verb, b, &mut fed.reply);
        yield State::Data;
    }
    _ => State::Data,
};
```

| | `switch` | `choose` |
|---|---|---|
| 하는 일 | 일을 가른다 | 값을 고른다 |
| 놓이는 자리 | 문장 | 값이 올 자리(`=`, `return`, `=>`, 인자) |
| 갈래 | `패턴 => { … }` 블록만 | `패턴 => 값,` 이거나 `yield 값;`으로 끝나는 블록 (끝까지 가지 않는 블록은 아래) |
| `yield` | 못 쓴다 | 블록 갈래의 끝 |

- 둘 다 Rust의 `match`가 된다. 갈래의 패턴, `|`, 가드(`n if n > 0 =>`), 빠뜨린 갈래를 컴파일러가 잡는 것은 그대로다.
- 가드에서 값을 풀어 볼 수 있다(2026-12-12): `1 if let Kind::Line { from, to } = kind => { … }`.
  패턴의 `{ }`는 가드의 것이지 블록이 아니다. `&&`로 이어도 된다: `if let A { .. } = a && let B { .. } = b =>`.
- **왜 나눴나**: Rust의 `match`는 한 낱말로 두 일을 하고, 갈래 끝 줄의 `;` 하나로 값인지 일인지를 가른다.
  눈에 안 띄는 글자 하나에 뜻이 실려 있어서, 겹쳐 쓰면 안쪽과 바깥쪽이 어느 쪽인지 줄마다 따져야 했다.
  C에서는 `switch`(일)와 `? :`(값)로 처음부터 나뉘어 있었다.
- `choose`는 식이다. 그래서 겹칠 때 이름을 거쳐 갈 필요가 없다: `State::Iac => choose (b) { … },`.
  선언도 보통 선언이다: `&str text = choose (lang) { Lang::Ko => self.ko, Lang::En => self.en, };`.
- `choose`가 놓이는 꼴은 셋이다(2026-12-12). 갈래 쓰는 법은 셋 다 같다.

  ```rust
  choose State next = self.state { … };        // 선언형: 값을 골라 새 이름에 담는다
  State next = choose (self.state) { … };      // 표현식형: 보통 선언의 값 자리에
  self.state = choose (self.state) { … };      // 대입형: 이미 있는 변수에
  ```

  선언형은 `require Type name = 값`과 같은 "낱말 타입 이름 = 값" 모양이고, 값에 ( )를 치지 않는다.
  `mut`, `auto`도 된다: `choose mut auto n = x { … };`. 표현식형과 대입형은 값을 ( )로 싼다.
- 값은 늘 ( )로 싼다. `switch (a, b) { (1, true) => { … } }`처럼 쉼표가 있으면 두 값을 함께 보는 튜플이다.
- 틀리게 쓰면 그 자리에서 알려 준다.
  - 값 자리에 쓴 `switch`: "switch는 일을 가르는 문장입니다. 값을 고르려면 choose (값) { … }를 쓰세요"
  - 블록이 아닌 `switch` 갈래: "switch의 갈래는 { } 블록입니다: 패턴 => { … }. 값을 고르려면 choice를 쓰세요"
  - 문장으로 쓴 `choose`: "choice는 값을 고릅니다. 일을 가르려면 switch (값) { … }를 쓰세요"
  - 끝까지 가는데 `yield`가 없는 `choose`의 블록 갈래(빈 블록, `let`으로 끝난 블록, `;` 없이 값을 남긴 블록):
    "값을 고르는 갈래의 블록은 끝까지 가면 `yield 값;`으로 값을 내야 합니다"
- **`choose`의 규칙 (2026-12-12 정함)**: `choose`는 값을 반드시 내는 문법이 아니라, **정상적으로 끝나면 값을 내야 하는**
  문법이다. 갈래마다 이렇게 된다.
  1. 한 줄 갈래(`패턴 => 값,`)는 그 값을 고른다.
  2. 블록 갈래는 `yield 값;`으로 값을 낸다.
  3. 끝까지 가지 않는 갈래는 `yield`가 필요 없다. 나가 버리거나(`return`, `continue`, `break`) 돌아오지 않는 것을
     부른다(`std::process::exit(1);`, `bug!("…");`, `noreturn` 함수).

  ```rust
  u32 n = choose (text.parse::<u32>()) {
      Ok(v) => v,
      Err(e) => {
          log.push(e.to_string());     // 뒷정리를 하고
          return 0;                    // 함수를 나간다. 이 갈래는 값을 내지 않는다
      }
  };

  auto kind = choose (format) {
      "gnu" => Kind::Gnu,
      "bsd" => Kind::Bsd,
      other => fatal(other),           // 돌아오지 않는 함수는 값 자리에 놓을 수 있다 (C의 default: abort();)
  };

  auto command = choose (word) {
      "build" => Command::Build,
      other => {
          eprintln!("unknown command {other}");
          std::process::exit(1);       // 끝까지 가지 않으니 yield가 없다
      }
  };
  ```

  C의 값 있는 함수와 같은 말이다. 끝까지 가면 `return 값;`이 있어야 하고, 중간에 `exit()`로 죽는 길에는 필요 없다.
  `return`/`continue`/`break`는 매크로가 낱말로 알아본다. 호출이 돌아오는지는 매크로가 알 수 없어서, 문장으로 끝나는
  블록은 그대로 넘기고 rustc가 판정한다. 끝까지 가는 블록에서 `yield`를 빠뜨리면 그 블록에 rustc가
  "expected `u32`, found `()`"를 낸다. 조용히 통과하는 일은 없다.
  블록이 `if`/`loop`/`switch` 같은 블록 문장으로 끝날 때도 그대로 넘긴다(안이 전부 나가 버릴 수 있다). 그래서
  `=> { if (c) { 1 } else { 2 } }`처럼 `yield` 없이 `if`가 값을 내는 꼴도 지금은 통과한다.
  처음에는 나가는 갈래를 "옮기는 동안만 두는 임시 문법"으로 받았는데(rustc에서 함수 180개), 이 규칙으로 정하면서
  예외가 아니라 규칙의 한 경우가 됐다.
  꺼내거나 나가는 둘뿐이면 `require`가 더 곧다: `require auto v = 값 else { … }`, `require auto v = 값 catch(auto e) { … }`(11.1).
  아직 없는 것: 이름 붙은 블록에서 값을 들고 나오는 Rust의 `'arm: { … break 'arm 값; }`.
- C의 `switch`와 다른 점: `case`와 `break`가 없고, 아래 갈래로 흘러내리지 않는다. 갈래 하나가 블록 하나다.
- 둘 중 하나를 고르는 것은 `조건 => a else b`(10.1.4), 값에 따라 여럿 중에 고르는 것은 `choose`다.
- 이름(2026-12-12): 값 쪽은 `select`가 먼저 나왔는데 `tokio::select!`, SQL의 `SELECT`와 겹쳐서 버렸다. 다음이 `choice`였는데
  명사라서 `switch`, `require`, `yield` 같은 동사들 옆에서 결이 달랐다. 그래서 동사 `choose`로 했다.
  (명사는 `struct`, `variant`, `enum`처럼 타입을 만드는 자리에만 쓴다.)
- `match`는 과도기라 아직 받는다(아래 10.3.0, 10.3.1). 새 코드는 `switch`와 `choose`로 쓴다.

### 10.3.2 갈래에서 꺼내는 이름은 선언한다 [구현, 2026-12-12]

```c
switch (tree) {
    TokenTree::Group(&Group group) => {         // group이 여기서 생긴다. 타입은 &Group
        …
    }
    _ => {}
}

choose State next = self.state {
    State::Verb(u8 verb) => {
        answer(verb, b, &mut fed.reply);
        yield State::Data;
    }
    _ => State::Data,
};
```

- 갈래의 패턴 안에서 꺼내는 이름은 다른 이름과 똑같이 `타입 이름`으로 쓴다. 이름이 생기는 게 글자로 보인다.
- `auto 이름`도 된다(`State::Verb(auto verb)`). **되도록 타입을 적는다.** 갈래가 무엇을 꺼내는지가 그 줄에서 읽힌다.
- 적은 타입은 검사된다. 참조를 가르면서 `Tree::Leaf(u32 n)`이라고 쓰면 그 이름에 "expected `u32`, found `&u32`"가 난다
  (참조를 가르면 꺼낸 것도 참조라서 `&u32 n`이다).
- `mut`도 된다: `Tree::Pair(u32 n, mut String name)`.
- `ref`도 된다(2026-12-12). Rust의 낱말 그대로이고 뜻도 같다. 값을 옮겨 내지 않고 그 자리의 것을 가리키는 참조로
  받는다: `Tree::Pair(_, ref auto name)`, `Tree::Pair(ref mut auto n, _)`. 순서는 `[ref] [mut] 타입 이름`이다.
  타입을 적으면 그 이름 자체의 타입이라 참조로 적는다: `Tree::Group(ref &Vec<Tree> inner)`.
- `@`도 된다(2026-12-12). Rust의 기호 그대로다. 이름이 값 전체를 받고, `@` 뒤가 그 값이 어떤 모양이어야 하는지
  말한다: `u32 small @ 1..=9 => …`, `[_, auto tail @ ..] => …`, `auto whole @ Some(&u32 first) => …`.
  `@` 뒤의 모양 안에서도 이름을 선언할 수 있다.
- 구조체 꼴의 필드도 같다. `Tree::Line { Point from, Point to }`(필드 이름 그대로 받기),
  `Tree::Line { from = Point a, to = auto b }`(다른 이름으로 받기). variant를 정의할 때의
  `Line { Point from; Point to; }`와 모양이 닮았다.
- 표시가 없는 것은 견주는 것이다. `Tree::Leaf(LIMIT)`, `Some(0..=9)`, `Tree::Nothing`, `_`.
- 배열과 슬라이스도 Rust처럼 푼다(2026-12-16): `[auto first, .., auto last] => …`, `[] => …`, `Some([auto one])`,
  `[auto a, auto b] = pair;`, 클로저 `(&[auto a, auto b]) -> …`. 이름마다 표시가 붙으니 `xs[i]` 같은 인덱스로
  읽히지 않는다. 12-15에 "C 눈에 인덱스로 읽힌다"고 빼고 변환기가 `len()`과 `xs[0]`으로 풀어 쓰게 했으나, 풀어 쓴
  것은 옮겨 꺼내기·빌리기·drop 순서를 Rust와 똑같이 맞추지 못했다(왕복 시험과 itertools가 찾았다). 다시 넣은 까닭은
  표시 규칙이 굳어 인덱스와 헷갈릴 일이 없어졌기 때문이다. 길이 검사가 패턴 안에 숨는 것은 `Some(_)`이 태그 검사를
  품는 것과 같은 것으로 본다.
- 가드는 꺼낸 이름을 쓸 수 있다: `Tree::Leaf(u32 n) if n > 100 => …`.
- Rust로는 패턴에 이름만 남기고(`State::Verb(verb)`), 몸통 맨 앞에 `let verb: u8 = verb;`를 넣는다.
  `for (u32 n in list)`가 하는 것과 같다. `패턴 => 값,`으로 쓴 `choose` 갈래는 블록으로 바뀐다.
- 표시 없이 이름만 쓴 것(`TokenTree::Group(group)`, `Tree::Line { from, to }`, `other => …`)은 에러다(2026-12-12):
  "갈래에서 꺼내는 이름은 선언합니다. `타입 이름`이나 `auto 이름`으로 쓰세요". 한 `switch` 안의 그런 이름을 전부
  한꺼번에 알려 준다. 나머지 전부를 받는 갈래도 `auto other => …`나 `u32 other => …`로 쓴다(`_`는 받는 게 없으니 그대로).
- 같은 날 같은 규칙으로 막은 자리:
  - `require … catch(e)`: `catch(ParseIntError e)`나 `catch(auto e)`로 쓴다. 타입을 적으면 블록 맨 앞에서 검사된다.
  - `for (line in lines)`: `for (auto line in lines)`나 `for (&str line in lines)`로 쓴다(10.1).
- 이름마다 제 표시를 단다(2026-12-16): `(auto reader, auto writer) = socket.into_split();`,
  `while (Some(auto item) = stack.pop())`, `for ((auto i, auto n) in list.iter().enumerate())`,
  `Point { x = auto a, y = auto b } = p;`. 12-12에는 맨 앞의 `auto` 하나가 그 선언의 이름 전부를 덮는 꼴
  (`auto (reader, writer) = …`)을 받았으나, 클로저 `(auto x) ->`와 슬라이스 `[auto a, ..]`가 이름마다 표시를 달게
  되면서 규칙을 하나로 맞췄다. 그 꼴은 이제 오류이고, 이름마다 `auto`를 붙인 고친 모양을 그대로 적용할 수 있다.
  `while`은 괄호 안 맨 바깥에 `=`가 하나 있으면 패턴으로 받는 while이다.
- 표시 없이 이름이 생기는 자리는 이제 없다. 마지막이던 클로저의 `|x|`는 2026-12-16 에 `(auto x) -> …`로 바뀌었다(7.3).

### 10.3.0 match (옛 꼴) [2026-12-12부터 에러]

**`match`는 CRust에서 쓰지 않는다.** 쓰면 그 자리에 에러가 나고, 무엇으로 쓸지 알려 준다:
"match는 CRust에서 쓰지 않습니다. 일을 가르려면 switch (값) { 갈래 => { … } }, 값을 고르려면
choose (값) { 갈래 => 값, }, Option과 Result에서 꺼내려면 require, 모양만 물으려면 `값 is 패턴`을 쓰세요".

| 쓰던 것 | 이렇게 쓴다 |
|---|---|
| `match x { A => { … } _ => {} }` (일을 가른다) | `switch (x) { A => { … } _ => {} }` |
| `T v = match x { A => { 값 } … };` (값을 고른다) | `T v = choose (x) { A => 값, … };` |
| `match T v = x { … }` (선언이 붙은 옛 꼴) | `choose T v = x { … };` |
| `match r { Ok(v) => v, Err(_) => return … }` | `require T v = r else { return …; }` |

Rust의 `match`는 한 낱말로 두 가지 일을 하고 갈래에서 이름을 표시 없이 꺼낸다. `switch`와 `choose`로 나눈 뒤에도
옛 꼴을 손대지 않고 넘겨 왔는데, 그 자리가 암묵적 선언이 남는 마지막 구멍이라 막았다.
`.match(…)`처럼 메서드 이름으로 쓴 것은 건드리지 않는다. 아래는 막기 전의 기록이다.


Rust의 `match`는 그대로 두되, **모든 갈래를 중괄호로** 강제한다. 쉼표는 쓰지 않는다.

```rust
match word {
    "n" | "north" => { ... }
    _ => { ... }
}
```

C의 `switch (x)`처럼 `match (word) {`로 써도 된다. if, while처럼 괄호를 벗긴다(2026-12-11).
`match (a, b) {`는 두 값을 함께 보는 튜플이라 괄호를 그대로 둔다(쉼표가 있거나 비어 있으면 튜플).

#### 10.3.1 값을 골라 담는 match와 yield [구현, 2026-12-10]

```rust
match u32 cost = item {              // 선언이 붙음: 값을 골라 cost에 담는다
    Item::Bow   => 80,
    Item::Sword => {
        u32 base = 100;
        yield base + level * 5;      // 블록 갈래는 yield로 값을 내놓는다
    },
};

match (verb) {                       // 선언 없음: 일만 한다
    "look" => { self.look(world, out); }
    "quit" => { return Next::Quit; }
}
```

- 한 줄로: **match에 선언이 붙으면 값, 혼자 쓰이면 일.** `require`와 같은 "키워드 타입 이름 = 값" 모양이다.
- Rust의 `match`는 값도 내고 일도 해서, 갈래 끝 줄에 `;`가 없으면 값이라는 규칙 하나로 둘이 갈렸다. 눈에 잘 안 띄는
  글자 하나에 뜻이 실려 헷갈렸다(C에서는 `switch`와 `? :`로 나뉘어 있었다). 그 헷갈림을 앞 키워드로 없앴다.
- 값 match의 갈래는 `=> 값,` 아니면 `yield 값;`으로 끝나는 블록이다. 다르게 끝나는 블록은 에러:
  "값을 담는 match의 블록 갈래는 yield 값;으로 끝나야 합니다". `;`는 어디서나 붙인다. 꼬리 값은 눈에 안 보인다.
- 낱말의 뜻이 하나씩이다: `return`은 함수를 빠져나가며 돌려주고, `yield`는 갈래가 값을 내놓고, `;`는 늘 문장 끝.
- 갈래에서 일도 하고 값도 내야 하면 블록 안에서 일을 하고 `yield`로 끝낸다. 또는 변수를 먼저 만들고 일 match 안에서 대입한다
  (`&str text; match (lang) { Lang::Ko => { log(); text = self.ko; } … }`).
- 값 갈래가 부르는 함수가 안에서 무슨 일을 하는지는 문법이 막지 않는다. 돌려주는 타입만 맞으면 된다(C의 `x = f();`와 같다).
- `auto`, `mut`도 된다: `match mut auto n = x { … };`. 값 안의 구조체 리터럴은 괄호로 묶는다(require와 같다).
- Rust의 `match`는 받지 않는다. 값을 고를 때는 `choose`를 쓴다.
- 고른 이름(2026-12-10): `case … when … then … end`(SQL, Ruby), `case (x) { A -> 값; }`(Java), `? 패턴 : 값`(3항 확장),
  `?? / ::`을 거쳤다. `::`는 경로와 붙어 버리고, `??`는 C#·JS에서 null 대체라 뜻이 겹쳐서 버렸다. 기호만 쓴 모양은 한 줄로
  쓰면 `{ ? 1 : "하나" : "여럿" }`처럼 암호가 되고, 매크로는 줄바꿈을 못 봐서 줄마다 쓰게 강제할 수 없었다. `yield`가 들어오자
  `case`를 따로 둘 이유가 없어져 `match` 하나로 갔다. 뜻으로는 `case`가 더 어울린다는 말이 있었다.

### 10.4 case [후보, 10.3.1로 대신함]

SQL의 `CASE`를 빌린다. 두 가지 모양이 있다.

**값을 맞추는 case** → `match`로 바뀐다. 갈래를 빠뜨리면 rustc가 잡아 준다.

```c
case n
    when Ok(0) | Err(_) then {
        return None;
    }
    when Ok(size) then {
        return Some(self.telnet.feed(&self.buf[..size]));
    }
end
```

**조건만 보는 case** → `if ... else if ... else`로 바뀐다.

```c
return case
    when b in (WILL, WONT, DO, DONT) then { yield State::Verb(b); }
    when b in (LF, NUL) and after_cr then { yield State::Skip; }
    else { yield State::Data; }
end;
```

- `in (A, B)`는 `matches!(b, A | B)`로 바뀐다.
- `and`, `or`는 `&&`, `||`로 바뀐다.
- `case` 바로 뒤에 값이 있으면 값 맞추기, 없으면 조건 보기다.

`match`를 남겨 둘지, `case`로 대체할지는 써 본 뒤 정한다.

---

### 10.3.3 끝이 하나뿐인 범위 패턴 [구현, 2026-12-18]

```c
Some(10..) => "big",              // 10부터
auto tiny @ ..=3 => …,            // 3까지
..0 => "low",                     // 0 아래
(auto first, ..) => …,            // 뒤에 , ) ] } | 가 오는 .. 는 그대로 "나머지"
```

- Rust 의 반쯤 열린 범위 패턴 `X..`, `..=X`, `..X` 를 그대로 받아 PatKind::Range(한쪽 None)로 내린다. 범위는 원래
  `..`, `..=` 로 쓰니 새 형태가 아니라 빠진 경우를 채운 것이다(내가 정함). 상수 이름 뒤에도 된다: `..=LIMIT`,
  `LIMIT..`. 패턴 자리의 `..` 뒤에 범위 끝(리터럴, 이름, `-`)이 오면 범위, 쉼표나 닫는 괄호가 오면 나머지다.
- 컴파일러 전체 .crs 시험에서 13개 파일이 이 형태에서 막혔다. 시험 87.

### 10.3.4 auto 자리에 타입 적기 [구현, 2026-12-18]

```c
switch(&self.kind) {
    Kind::Name(auto x) => …      // 경고: x 는 &String 이 됩니다 → 고칠 방법: Kind::Name(&String x)
}
```

- **참조 경고의 고칠 방법은 실제 타입이다.** 표시 없는 `auto x`가 참조가 될 때 뜨는 경고(끌 수 없음, 44단계)는 이제
  `&auto x`가 아니라 `&String x`를 제안한다(형님, 2026-12-18: "실제 타입으로 변환하는 걸로"). 이름이 없는 타입(클로저,
  impl), 이 언어에서 표기가 다른 타입(배열, 함수 포인터)일 때만 `&auto x`를 제안한다. `&auto x` 자체는 `&T x`의
  줄임으로 여전히 쓸 수 있다.
- **도구 `crust/tools/auto-types.mjs`**: 파일의 모든 `auto` 자리에 타입을 적는다(형님: "도구로 하고 적당한 길이만 변경하는
  걸로 너무 길어서 auto 로 쳐낸 경우도 있을 수 있잔아"). 경고가 아니라 돌릴 때만 바뀐다. `auto`는 쓰는 사람의 선택이라
  경고로 막지 않는다.

  ```
  node crust/tools/auto-types.mjs [--max 40] <rustc> <file.crs>...
  ```

  - 타입 이름이 `--max`(기본 40자)보다 길면 `auto`로 둔다. 일부러 `auto`로 쳐낸 긴 타입일 가능성이 높다.
  - 이름이 없는 타입, 표기가 다른 타입, 아직 정해지지 않은 타입도 `auto`로 둔다.
  - 적은 타입으로 다시 컴파일해 보고, 안 되면(그 파일에서 안 보이는 이름 등) 파일을 원래대로 돌려놓는다.
  - 컴파일러는 `CRUST_AUTO_TYPES=<길이>`가 있을 때만 `auto` 자리마다 타입을 알린다(rustc_hir_typeck writeback 의
    `crs_auto_type`). 평소 빌드에는 아무것도 나오지 않는다.
- 변환기는 타입을 모른다. 그래서 Rust 를 옮긴 뒤 이 도구를 돌리면 `auto`로 쓴 자리에 타입이 들어간다.

### 10.4.1 갈래 가드에서 값 꺼내기 [구현, 2026-12-18]

```c
switch (found) {
    Some(auto text) if (Ok(u32 n) = text.parse::<u32>(), n > 3) => { … }
    Some(auto text) => { … }
    None => { … }
}
```

- 갈래 가드 `if` 뒤의 `( … )` 안에 쉼표나 `패턴 = 값`이 있고 그 `)` 바로 뒤가 `=>`이면, `with`의 항목들처럼 읽는다(선언,
  패턴 = 값, 조건). Rust의 if-let 가드(1.95부터 안정) `Some(text) if let Ok(n) = text.parse() && n > 3 =>`로 그대로
  내린다. `(a, b) == (1, 2) =>` 같은 가드는 `)` 뒤가 `=>`가 아니라서 그냥 조건으로 남는다. 새 낱말 없이 `with`의 항목
  문법을 썼다(내가 정함, 형님: "규칙에 어긋나는 것만 이야기 하자").
- 전에는 변환기가 이런 갈래를 중첩 `switch`와 `&`로 흉내 냈고, 그 바람에 바인딩 타입이 바뀌어 컴파일러 파일 둘이 .crs가
  되지 못했다. 이제 변환기도 이 형태로 쓴다. 시험 84.

### 10.5 goto [구현, 2026-12-12]

```c
u8 code;

{
    require u8 a = first else {
        code = 1;
        goto done;
    }

    if (a > 100) {
        code = 2;
        goto done;
    }

    code = a;
} done:

// 여기부터 이어진다
```

- C의 `goto`와 같지만 **앞으로만, 블록 밖으로만** 뛴다. 라벨은 블록을 닫는 `}` 바로 뒤에 선다.
  `goto done;`은 뒤에 `done:`이 붙은 블록을 빠져나가 그 아래 줄로 간다.
- 뒤로 뛰거나 다른 블록 안으로 뛰어드는 `goto`는 쓸 수 없다. 막는 규칙을 둔 게 아니라, 라벨이 설 자리가 블록 끝뿐이라서다.
- 값은 C처럼 변수에 담아 들고 나간다. 변수를 나중에 채우는 것(`u8 code;`)은 Rust가 모든 길에서 채워졌는지 검사한다.
- 안쪽 블록, 루프, `switch` 갈래 속에서도 뛸 수 있다. 라벨 붙은 블록을 겹쳐도 된다(`} inner:` … `} outer:`).
- 라벨은 홀로 선 블록 뒤, 또는 `switch` 갈래의 블록 뒤에 붙는다. 갈래에 붙이면 그 갈래를 빠져나간다:

  ```c
  mut Reflectiveness r;

  switch (elem.args()) {
      ArgParser::NoArgs => {
          r = NonReflective;
      }
      ArgParser::List(list) => {
          r = NonReflective;

          require auto itm = cx.expect_single(list) else {
              goto reflect;
          }

          r = Reflective;
      } reflect:
  }
  ```

  변수를 두 번 채우는 길이 있으면 `mut`가 필요하다(위에서는 `NonReflective`를 먼저 넣고 나중에 바꾼다).
  `if (…) { … } done:`이나 `for (…) { … } done:`은 아니다. 루프를 나가는 건 `break`가 한다.
- **라벨 붙은 블록 안에서는 바깥 루프로 나가는 그냥 `break`와 `continue`를 못 쓴다.** Rust가 막는다
  (E0695: unlabeled `break` inside of a labeled block). 그 블록 안에 든 루프 자신의 `break`는 된다.
  바깥 루프를 끊어야 하면 `goto`로 블록을 먼저 나간 뒤에 끊거나, 블록을 함수로 뺀다.
- 쓰임 하나(2026-12-12): 조건과 꺼내기를 차례로 통과해야 하는 일에 `else`가 붙을 때. `else` 쪽을 한 번만 쓰고,
  통과한 쪽은 그 위를 뛰어넘는다. Rust의 `if a && let P = v && b { T } else { E }`가 이렇게 옮겨진다:

  ```c
  {
      if (a) {
          switch (v) {
              Kind::Num(auto n) => {
                  if (n > limit) {
                      T;
                      goto done;
                  }
              }
              _ => {}
          }
      }
      E;
  } done:
  ```
- Rust의 이름 붙은 블록이 된다: `{ … } done:` → `'done: { … }`, `goto done;` → `break 'done;`.
  없는 라벨로 뛰면 그 이름에 rustc가 "use of undeclared label `'done`"을 낸다.
- 왜 넣었나: Rust에도 같은 것이 `'name: { … break 'name 값; }`으로 있다(값을 실어 보내는 goto). 검사를 줄줄이 하다가
  처음 걸린 데서 빠져나오는 꼴에 쓰인다. CRust 문법에는 `이름:`이 달리 없어서 블록 뒤의 `이름:`은 비어 있던 자리다.
  길어지면 함수로 빼서 `return`으로 쓰는 쪽이 낫다.
- Rust 꼴(`'done: { … break 'done 값; }`)도 그대로 지나간다.

### 10.5.2 Rust 실험 기능의 형태 [구현, 2026-12-18]

컴파일러 자신의 코드가 쓰는 Rust 실험 기능(nightly)은 rustc 의 구조와 1:1 로 맞는 Rust 낱말을 그대로 받는다(내가 정함,
2026-12-18 시험의 97개 실패 분석 뒤). 쓰려면 Rust 처럼 `#![feature(…)]`가 있어야 하고, 기능 게이트는 bridge 가
rustc 의 파서처럼 알린다(`psess.gated_spans`).

| 형태 | Rust | 기능 |
|---|---|---|
| `default String name(&self) { … }` (impl 안) | `default fn name(&self) -> String` | min_specialization |
| `gen { … yield x; … }`, `gen move { … }` | gen 블록 | gen_blocks |
| `do yeet 값;` | `do yeet 값` | yeet_expr |
| `const impl Default for T { … }` | `impl const Default for T` | const_trait_impl |
| extern 블록 안의 `typedef Name;` | `extern { type Name; }` | extern_types |
| unsafe extern 블록 안의 `safe i32 abs(i32 n);` | `safe fn abs(n: i32) -> i32;` | (안정) |

- `gen` 블록 안의 `yield`는 Rust 의 yield(다음 항목을 내놓기)다. gen 과 async 블록은 클로저 몸통처럼 따로 노는
  곳이라, 바깥 choose 갈래의 yield 나 break 가 안으로 이어지지 않는다.
- `typedef Name;`은 C 의 불완전 타입(`typedef struct Foo Foo;`)처럼 크기를 모르는 타입이다.
- 함수 안의 `unsafe extern "C" i32 f(…) { … }`도 함수로 읽는다(전에는 unsafe 로 시작하는 문장을 식으로 읽었다).
- 시험 89.

### 10.5.3 Rust 낱말이 여기서는 다른 뜻인 세 가지 [구현, 2026-12-18]

| Rust | CRust | 왜 |
|---|---|---|
| `auto trait Send {}` | `automatic trait Send {}` | `auto` 는 "타입은 컴파일러가 정한다"는 선언 표시다. 낱말 하나에 일 하나. |
| `macro name($x:expr) { … }` (macro 2.0) | `hygienic define name($x:expr) { … }` | 매크로는 `define` 하나로 모으고, 앞에 붙는 말로 종류를 가른다. |
| gen 블록의 `yield 값` | `emit 값;` | `yield` 는 choose 갈래의 값을 내는 낱말이다. |

형님이 정했다(2026-12-18, 표로: "auto trait → automatic trait, macro_rules! → define, macro 2.0 → hygienic define",
yield 는 "좀 난감하긴 하군" 뒤에 emit 으로).

- **`automatic trait`**: `[pub] [unsafe] automatic trait Name { }`. rustc 의 `IsAuto::Yes` 로 내리고 `auto_traits` 게이트를 알린다.
- **`hygienic define`**: `[pub] hygienic define name(…) { … }` 또는 갈래 여럿 `{ (…) => { … }; … }`. `define` 과 같은 길로
  가되 `macro_rules = false`(rustc 의 macro 2.0)이고, 본문은 CRust 다. `pub` 은 hygienic define 에만 붙는다(그냥 define 은
  macro_rules! 처럼 쓴 자리 뒤에서 보인다). 갈래 사이의 `;` 는 rustc 가 원하는 쉼표로 바꿔 넘긴다. `decl_macro` 게이트.
  `hygienic` 은 `define` 앞에서만 낱말이다.
- **Rust 식 `macro` 는 쓴 그대로 받는다**: `pub macro name(…) { … }` 은 `macro_rules!` 처럼 rustc 가 읽는다(본문이 Rust).
  변환기는 매크로 정의를 옮기지 않고 그대로 두기 때문이다. CRust 로 새로 쓸 때는 `hygienic define` 이다.
- **`emit`**: gen 블록 안에서만 낱말이고(`emit 값;`), 밖에서는 여느 이름이다(`u32 emit = 4;`). rustc 의 yield 로 내린다.
  gen 블록 안에 choose 가 있어도 `yield` 는 갈래의 값, `emit` 은 항목으로 갈린다. 변환기는 gen 블록 안의 Rust
  `yield` 를 `emit` 으로 쓴다. 시험 94.

### 10.6 define: 본문이 CRust인 매크로 [구현, 2026-12-18]

```c
define square($x:expr) { $x * $x }              // 갈래 하나: 고를 게 없으니 화살표가 없다

define max_of {                                  // 갈래 여럿: 고르니까 =>
    ($x:expr) => { $x };
    ($x:expr, $( $rest:expr ),+) => { ($x).max(max_of!($( $rest ),+)) };
}

define shape($name:ident, $field:ident) {       // 항목도 된다
    struct $name {
        f64 $field;
    }
}
```

- C의 `#define`을 이었다는 뜻으로 `define`이다(형님, 2026-12-18). 부르는 자리에 본문이 펼쳐지는 단순 매크로다. 컴파일 중에
  코드를 돌리는 프로시저 매크로(`#[proc_macro]` 함수)는 새 문법이 필요 없다. 그냥 함수다.
- C와 다른 점: `$x:expr`는 한 덩어리로 들어와서 `square!(1 + 2)`는 9다(C의 `#define SQ(x) x*x`는 5). 매크로 안의 이름은
  부르는 쪽 이름과 섞이지 않는다(rustc의 위생).
- 갈래 왼쪽(받는 틀: `$x:expr`, `$( … ),*`)은 `macro_rules!`와 같다. 본문은 CRust다. `$x`는 본문 어디에 와도 되고,
  반복 `$( … ) 구분자 *`(`+`, `?`)도 된다.
- `define`은 "이름 다음에 `(`나 `{`"일 때만 낱말이다. `define`이라는 이름은 그대로 쓸 수 있다.
- 속(2026-12-18, 형님: "앞으로의 수정은 다 컴파일러 내부구현으로"): Rust 문법 레이어를 거치지 않는다.
  ```text
  llvm ─ rustc(AST → HIR → MIR) ─┬─ rust 문법 레이어  (.rs  → rustc_parse)
                                 └─ crust 문법 레이어 (.crs → 우리 파서 → 다리)
  ```
  다리(`define_item`)는 `define`을 rustc의 `macro_rules!`로 만들되 토큰은 쓴 그대로 두고 `ast::MacroDef::crs` 표시를
  단다(크레이트 메타데이터에도 `is_crs_define`으로 간다). 펼칠 때 rustc_expand(`mbe/macro_rules.rs`,
  `ParserAnyMacro::make`)가 이 표시를 보고, 펼친 토큰을 Rust 파서가 아니라 `rustc_parse::CRS_FRAGMENT`로 넘긴다. 그
  자리가 받는 종류(식, 문장, 항목, 타입, 패턴)도 함께 넘긴다. 다리의 `read_fragment`가 토큰을 한 줄 글로 써서
  (`fragment.crs`) 우리 파서로 그 종류대로 읽고 rustc 트리를 바로 만든다. 토큰마다 rustc가 준 자리를 그대로 들고 다니니
  위생이 지켜지고(define이 만든 `held`는 부른 쪽 `held`와 섞이지 않는다, 시험 82), 에러는 CRust 원문(본문이나 부른
  자리)을 가리킨다. 안쪽의 매크로 호출(`println!(…)`)은 다시 읽지 않고 rustc가 넘긴 그 토큰을 돌려받는다. `$x:expr`는
  rustc가 보이지 않는 괄호로 싸서 넘기는데, 글에서는 `( )`로 써서 한 덩어리로 남긴다.
- 처음 만든 날(같은 날 새벽)에는 본문을 Rust 글로 써냈다가 다시 읽는 바깥 길이었다. 형님이 짚어서 위처럼 바꿨다.
- 본문이 CRust가 아니면 펼치는 자리에서 우리 파서의 에러가 본문을 가리킨다: "let 선언(let statement)은 쓰지 않습니다"
  (시험 e36). 값 자리에서 펼쳐졌는데 본문이 문장들이면 "본문이 값 하나가 아니라 문장들입니다". Rust 본문은 지금처럼
  `macro_rules!`로 쓴다.
- 꼬리식은 CRust 규칙대로 안 된다. 블록을 받아 돌리는 매크로는 `for(usize _ in 0..$n) { $body; }`처럼 `;`를 붙인다.
- 남은 것: 타입·패턴 자리에서 펼치는 `define`은 길은 있지만(rustc가 종류를 알려 준다) 아직 시험하지 않았다. trait·impl
  항목 자리는 아직 rustc 파서로 간다. `$crate`는 `crate`로 읽는다(다른 크레이트로 내보낸 define 안의 `$crate`는 아직
  부른 쪽 크레이트를 가리킨다). Rust로 되돌려 쓰는 bootstrap 묶음은 공식 Rust가 CRust 본문을 못 읽으니, 컴파일러 소스가
  `define`을 쓰게 되면 그쪽 길을 따로 낸다.
- 예제: `examples/{procedural,object_oriented,functional}/basics/macros.crs`가 `define`으로 바뀌었다. 시험 81, 82, e36.

### 10.5.1 값을 든 goto [구현, 2026-12-18]

```c
String said = choose (v) {
    Some(auto n) => {
        String size = choose (()) { _ => {
            if (n == 0) { goto arm(String::from("zero")); }
            yield (n > 9 => String::from("big") else String::from("small"));
        } };
        yield format!("{size} {n}");
    } arm:
    None => String::from("none"),
};
```

- `goto 라벨(값);`은 라벨 블록에서 값을 들고 나간다. `return(값)`이 함수에서 나가듯이. Rust의 `break 'arm 값`이다. 안쪽에
  다른 값 블록이 있어도 바로 그 라벨 블록을 나간다. 새 낱말 없이 `goto`와 `{ } 라벨:`을 넓혔다(내가 정함).
- `choose` 갈래의 블록에 라벨이 붙으면 그 블록이 갈래 자신의 블록이라, 갈래의 `yield`와 `goto arm(값)`이 같은 블록을 나간다.
- 전에는 변환기가 `break 'arm 값`을 가장 가까운 `yield`로 바꿨다. 중간에 값 블록이 끼면 엉뚱한 블록을 나가서, 컴파일러
  파일 하나가 실패했고 작은 예에서는 **틀린 답**을 조용히 냈다(`zero`가 아니라 `zero 0`). 이제 `goto arm(값)`으로 쓴다.
  시험 85.

## 11. Option, Result, async

### 11.1 꺼내면서 검사하기

#### 11.1.1 require [구현, 2026-12-09]

```rust
require RoomId to = world::exit(self.room, dir) else {
    xline!(out, "You can't go that way.");
    return;
}
// 여기부터 to는 RoomId
```

- 뜻: "`RoomId to`가 꼭 있어야 한다, 없으면 else". 값은 Option이나 Result다. 들어 있으면(`Some`, `Ok`) 알맹이를
  `to`에 담고, 없으면 else 블록을 실행한다. else 블록은 빠져나가야 한다(`return`, `break`, `continue`).
- 왼쪽 타입은 꺼낸 알맹이의 타입이다(`Option<RoomId>`가 아니라 `RoomId`).
- Option인지 Result인지는 쓰는 사람도 매크로도 적지 않는다. 매크로는 둘 다 같은 모양으로 여는 코드를 내놓고,
  어느 쪽인지는 컴파일러가 고른다(Rust의 `?`와 같은 방식).
- 블록 뒤의 `;`는 써도 되고 안 써도 된다. 줄이 `require`로 시작해서 `if`처럼 문장 블록으로 읽힌다.
- `mut`, 배열도 된다: `require mut usize n = ... else { ... }`.
- 타입을 컴파일러에 맡기려면 `auto`: `require auto fed = r else { break; }`. 다른 선언과 같다. `catch(auto e)`와도 된다.
- 값 뒤에 `else`도, `catch`도, 블록도 없으면 그 자리에 에러: "require 값 뒤에는 `else { ... }`, `catch(auto e) { ... }`, 또는
  있을 때 실행할 `{ ... }`가 와야 합니다".
- else 안에서는 Result의 에러 내용을 볼 수 없다. 에러가 필요하면 `else` 대신 `catch(auto e)`를 쓴다:

  ```rust
  require usize len = read_len() catch(auto e) {
      xline!(out, "read failed: {e}");
      return None;
  }
  ```

  `catch(auto e)`는 Result에만 쓴다(Option에는 에러가 없다). Option에 쓰면 그 줄에 "expected `Option`, found
  `Result`". 속은 `match`라서, 블록이 빠져나가지 않으면 "expected `usize`, found `()`"가 블록에 뜬다.
  `else(e)`는 else가 함수처럼 보여서 버리고, 다들 아는 `catch`로 정했다(2026-12-09).
  받는 이름은 선언한다(2026-12-12): `catch(ParseIntError e)`, `catch(auto e)`. 그냥 `catch(e)`는 에러다(10.3.2).
- 값은 `if` 조건처럼 읽는다(2026-12-10). 그래서 값 안의 구조체 리터럴(`Point { x = 1 }`)은 괄호로 묶는다.
  값 바로 뒤의 `{`는 아래 블록 모양의 시작이다.
- 참조도 된다: `require &Text guide = &room.guide …`는 `&Option<Text>`에서 `&Text`를 꺼낸다.
- 속(2026-12-17 바꿈): 다리는 `require T x = v else`를 Rust의 let-else `let <_>::crs_require(x) = v else`로, 블록 형태를
  `if let`으로 내린다. 타입 검사가 값의 타입을 보고 이 패턴을 Option이면 `Some(x)`, Result면 `Ok(x)`로 정한다(4.6).
  그래서 const 함수 안에서도 된다. 값이 열 수 없는 타입이면 "`require` opens an `Option` or a `Result`, not `i32`"가 뜬다.
  `catch` 형태는 Result만 받으니 처음부터 `Ok`와 `Err`를 적은 match다. Rust로 되돌릴 때(`-Zunpretty=normal`)는 공식 Rust에
  이 패턴이 없으니 `Some(x)`와 그 자리에 쓴 `CrsRequire` 트레이트로 쓴다. core에 넣었던 `Require` 트레이트는
  뺐다(2026-12-17). core에서 우리가 바꾼 곳이 하나 줄었다.
- 튜플을 풀어 받는다(2026-12-13): `require (usize at, &str text) = found else { return; }`. 보통 선언
  `(usize at, &str text) = pair;`(4장)와 같은 형태이고, `else`, `catch`, 블록, 묶음 어디에나 쓴다.
  괄호 안의 칸에 `= 값`이 있으면 묶음이고, 괄호 뒤에 `=`가 오면 튜플 풀기다.
- 이름 고르기(2026-12-09): `guard`(Swift), `need`, `ensure`를 거쳐 `require`. Option용·Result용 낱말을 따로 두는
  안은 컴파일러가 고르게 하면 필요 없어서 버렸다. `else` 없이 `{ }`만 쓰는 안은 성공했을 때 실행되는 블록처럼
  읽혀서 빠져나가는 블록으로는 버렸고, 그 읽힘 그대로 "있으면 실행" 블록이 됐다(11.1.1.1). `if (String x = read())`처럼 if 안의 선언을 바깥에서 쓰는 안은 C의 범위 규칙을 깨서 버렸다
  (블록 안에서만 쓸 거면 `if let`).

#### 11.1.1.1 있으면 실행하기 [구현, 2026-12-10]

```rust
require &Text guide = &room.guide {        // 있으면 실행. 없으면 그냥 지나간다
    xline!(out, "{guide.ko}");
}

require usize n = maybe {
    total += n;
} else {                                    // 없을 때의 블록도 붙일 수 있다
    total += 100;
}
```

- `if let Some(guide) = &room.guide { … } else { … }`가 된다. `guide`는 블록 안에서만 쓴다(C의 범위 규칙 그대로).
- else 블록은 빠져나가지 않아도 된다. `else`가 바로 붙는 11.1.1과 달리 값 뒤에 `{ }`가 먼저 온다.
- Result면 `else` 대신 `catch(auto e) { … }`로 에러를 받는다: `require usize n = text.parse() { … } catch(auto e) { … }`.
  속은 `match`의 `Ok`/`Err` 두 갈래다. 꺼낸 값은 매크로만의 이름으로 잡아서 블록 안의 같은 이름(`value` 등)을 가리지 않는다.
- 2026-12-10: `if (auto Some(x) = …)`를 새로 만드는 대신 require를 넓혔다. 꺼내는 낱말이 하나로 남는다.

**여럿을 한꺼번에** [구현, 2026-12-11]: 괄호로 묶고 쉼표로 잇는다. `with`와 같은 모양이다.

```rust
require (RoomId room = world.roomOf(self.id),
         Words words = text::tell(event, self.id, room)) {
    showWords(out, &words, self.lang);      // 둘 다 있을 때만 온다
}
```

- 적은 순서대로 꺼낸다. 뒤의 것이 앞의 이름을 쓸 수 있다(위의 `room`). 하나가 없으면 거기서 멈추고 뒤의 값은 계산하지 않는다.
- 전부 있으면 블록을 실행한다. `else { … }`를 붙이면 하나라도 없을 때 그쪽으로 간다.
- 이름은 블록 안에서만 산다. 괄호가 스코프를 만드는 게 아니다. 하나짜리 `require T x = v { … }`도 이미 블록 안에서
  끝난다. 괄호는 여럿을 묶는 테두리일 뿐이고, 하나에 쳐도 된다(`require (T x = v) { … }`).
- Option과 Result를 섞어도 된다.
- `catch`도 붙인다(2026-12-13), 두 꼴 모두 `else` 자리에: `require (A a = x, B b = y) catch(E e) { return …; }`,
  `require ( … ) { … } catch(E e) { … }`. 처음 실패한 것의 에러를 받는다. 이때는 값이 모두 Result여야 한다
  (Option에는 넘겨줄 에러가 없어서 rustc가 막는다). 처음에는 "어느 값의 에러인지 알 수 없다"며 막았는데,
  catch를 쓰는 사람은 에러를 보려고 쓰는 것이라 어떤 타입이 오는지 안다. 타입을 적으면(`catch(io::Error e)`)
  전부 그 타입이어야 하고, `auto e`면 블록이 에러 하나하나에 맞아야 한다.
- 빠져나가는 꼴도 묶는다(2026-12-13): `require (A a = x, B b = y) else { return; }`. 하나라도 없으면 블록으로
  빠져나가고, 이름은 그 줄 아래로 산다. 하나짜리 `require … else { }`와 같다. 처음에는 "나란히 쓰면 되니 묶을 까닭이
  없다"며 막았는데, 모호하지 않은 것을 막으면 외울 예외만 늘어서 열었다.
- Rust로는 `let … else`를 하나씩 늘어놓고 같은 블록을 붙인 것이다.
- Rust로는 `if let`을 겹친 것이다: `if let Some(room) = … { if let Some(words) = … { … } }`.

#### 11.1.1.2 꺼낸 이름을 쓸 수 있는 곳 [구현, 2026-12-10]

한 줄로: **스코프가 끝나면 접근할 수 없다.**

블록을 붙였으면 이름은 그 블록 안에서 끝나고, 블록 없이 빠져나가는 모양이면 그 줄 아래로 계속 쓴다.
기준은 하나다: 그 줄을 지나온 뒤에 값이 있다고 보장되는가.

```rust
void show(&Room room, RoomId here, &str dir, &mut Vec<u8> out) {
    require &Text guide = &room.guide {
        xline!(out, "{guide.ko}");      // 됨: 블록 안
    }
    xline!(out, "{guide.en}");          // 안 됨: 블록이 끝나서 guide는 사라졌다

    require RoomId to = world::exit(here, dir) else {
        return;
    }
    xline!(out, "{to}");                // 됨: 없으면 위에서 빠져나갔으니 여기서는 늘 있다
}
```

블록 밖에서 쓰면 Rust가 그 줄에 "cannot find value `guide` in this scope"를 낸다. 값이 없을 수도 있는 자리에서
쓰려고 한 것이니, 컴파일러가 막아 주는 게 맞다. 블록 밖에서도 써야 하면 빠져나가는 모양(`else { return; }`)으로
바꾸거나, 블록 앞에 변수를 만들어 두고 블록 안에서 채운다.

| 모양 | 이름을 쓰는 곳 | 이유 |
|---|---|---|
| `require T x = v else { … }` | 그 줄 아래, 감싼 블록 끝까지 | 없으면 빠져나갔으니 다음 줄에 왔다면 값이 있다 |
| `require T x = v catch(auto e) { … }` | 그 줄 아래, 감싼 블록 끝까지 | 같다. `e`는 catch 블록 안에서만 |
| `require T x = v { … }` | 그 블록 안에서만 | 없어도 다음 줄로 넘어오니 다음 줄에서는 보장이 없다 |
| `require T x = v { … } else { … }` | 첫 블록 안에서만 | 같다 |
| `require T x = v { … } catch(auto e) { … }` | `x`는 첫 블록, `e`는 둘째 블록 안에서만 | 같다 |

C로 치면 위 두 줄은 `if (!(x = find())) return;` 뒤에 `x`를 계속 쓰는 것, 아래 세 줄은 `if ((x = find())) { … }` 안에서만
쓰는 것이다. 값을 계속 써야 하면 빠져나가는 모양을, 잠깐 쓰고 말 값이면 블록 모양을 쓴다.

#### 11.1.2 if 안에서 꺼내기 [후보, 11.1.1.1로 대신할 수 있음]

```c
if (result.is_some(let name)) { ... }    // if let Some(name) = result { ... }
if (n.is_ok(let size)) { ... }           // if let Ok(size) = n { ... }
if (n.is_ok(0)) { ... }                  // if let Ok(0) = n { ... }
```

`let`이 붙으면 새 변수를 만든다는 뜻이다. 매크로가 처리하는 문법이라 Rust 메서드와는 관계없다.

**[제외] `n.value`로 바로 꺼내기**: 앞에서 `is_ok`로 확인했는지를 매크로가 알 방법이 없다.
꺼내는 일은 늘 `let`으로 한다.

### 11.2 select [후보]

```c
select {
    when conn.read() as r { ... }
    when rx.recv() as msg { ... }
}
```

`tokio::select!`로 바뀐다. `.await`는 Rust 그대로 뒤에 붙인다.

`as`는 Rust에서 형 변환이라, 식을 그대로 읽으면 "`r` 타입으로 변환"으로 읽힌다.
"변환 모양이 나오면 이름 붙이기로 본다"고 처리할 수는 있지만, 헷갈리면 다른 낱말(`into r`, `-> r`)을 고른다.

---

## 12. 문자열 [구현]

### 12.1 xformat!

```rust
xformat!("{self.name} says: {text}")      // format!("{0} says: {1}", self.name, text)
```

`{ }` 안에 쓸 수 있는 것:

| 쓸 수 있는 것 | 예 |
|---|---|
| 이름 | `{text}` |
| 필드, 중첩 필드 | `{self.stats.hp}` |
| 경로 | `{i32::MAX}`, `{world::START}` |
| 인덱스 | `{ROOMS[room].name}` |
| 메서드 호출 | `{self.name.len()}` (값만 읽는 가벼운 것만 쓰기로 한다) |
| 서식 | `{hp:04}`, `{n:02X}`, `{v:?}`, `{x:>5}` |
| 중괄호 글자 | `{{`, `}}` |

받지 않는 것: 계산식(`{a + b}`), 함수 호출(`{get()}`), `if` 같은 식, 뒤에 붙는 인자, `{:1$}` 같은 동적 서식.

### 12.2 xwrite!, xwriteln!, xline!, xprompt!

```rust
xline!(out, "{self.name} says: {text}");      // write!(out, "\r...\r\n", ...).unwrap()
xprompt!(out, "> ");                          // write!(out, "\r> ").unwrap(): 줄 맨 앞에서 프롬프트
```

- 역할: `xwrite!`는 `write!`의 확장, `xline!`과 `xprompt!`는 텔넷 전용이다.
- `xline!`은 앞에 `\r`, 끝에 텔넷 줄바꿈 `\r\n`을 붙인다. 클라이언트로 가는 보통 출력은 이쪽.
  프롬프트에서 기다리는 중에 다른 사람의 말이 와도 `> ` 뒤에 붙지 않고 줄 맨 앞부터 덮어쓴다(2026-12-09).
- `xprompt!`는 앞에 `\r`을 넣는다. 커서가 줄 중간에 있어도 프롬프트가 맨 앞에서 시작한다(2026-12-09).
- `xwrite!`는 아무것도 붙이지 않는다.
- `xwriteln!`은 표준 `writeln!`처럼 `\n`만 붙인다. 로그나 파일처럼 텔넷이 아닌 곳에 쓴다.

- `out`은 `Vec<u8>`, `&mut Vec<u8>`, `String` 모두 된다.
- `b"..."`가 필요 없다. 글은 UTF-8 바이트로 들어간다.
- 텔넷 협상 바이트(`0xFF` 등)는 글이 아니므로 `extend_from_slice`로 넣는다.

---

### 12.2.1 xprint!, xprintln!, xeprint!, xeprintln! [구현, 2026-12-13]

```rust
xprintln!("{token.line}:{token.column}\t{token.kind:?}\t{text}");
// println!("{0}:{1}\t{2:?}\t{3}", token.line, token.column, token.kind, text);
```

- 표준 `print!`, `println!`, `eprint!`, `eprintln!`에 `xformat!`의 자리 표시(12.1)를 붙인 것이다.
- 표준 쪽은 `{ }` 안에 이름 하나만 받아서, 필드는 `{}`로 비우고 뒤에 따로 늘어놓아야 한다. 그 번거로움을 없앤다.
- 줄바꿈은 표준과 같다(`\n`). 텔넷으로 보내는 글은 `xline!`을 쓴다.

### 12.3 xbraced!, xparenthesized!, xbracketed! [구현, 2026-12-12]

syn의 `braced!(content in input)`은 `xenlang!` 안에서 쓰면 안 된다. `in`이 "목록에 들어 있나"(10.1.3)로 읽혀서
에러 없이 `braced!(input.contains(&content))`로 바뀐다. 그래서 `in` 대신 쉼표로 쓰는 식구를 둔다.

```c
ParseBuffer content;
xbraced!(content, input);          // syn::braced!(content in input)
xparenthesized!(content, input);   // syn::parenthesized!(content in input)
xbracketed!(content, input);       // syn::bracketed!(content in input)
```

- 파서나 매크로를 짤 때만 쓴다. 쓰는 크레이트에 `syn`이 있어야 한다.
- CRust 코드 안에서는 번역기가 직접 `::syn::braced!(content in input)`로 바꾼다(2026-12-12). 그래서 이 매크로들을
  `use`로 들여올 필요가 없고, xen-macros 자신의 소스나 xenc가 만든 파일처럼 이 매크로를 부를 수 없는 코드에서도 된다.
- 이건 두 매크로를 피해 가는 길이다. 고유 문법을 가진 다른 매크로(`asm!`, `quote!` 등) 안에서도 CRust 규칙이
  그 문법을 잘못 바꿀 수 있다. 그런 함수는 Rust `fn`으로 쓴다(본문을 안 건드린다). 뿌리는 "아는 매크로 안만 바꾼다"로
  뽑을 수 있고, 아직 안 했다.

## 13. 한계

- **파일 단위로 문법을 바꿀 수 없다.** `#![syntax(xen)]` 같은 속성 매크로는 받는 글이 먼저 Rust로 읽혀야 한다.
  그래서 `xenlang! { }`로 감싸는 수밖에 없다.
- **에디터 지원이 줄어든다.** rust-analyzer의 자동 완성, 이동, 고치기가 `xenlang!` 안에서는 약해진다.
  문법 강조는 Neovim 쪽에 따로 만들어야 한다.
- **문자열 안의 위치는 못 짚는다.** `xformat!`에서 오타가 나면 문자열 전체에 밑줄이 그어진다.
  문자열 일부를 짚는 기능은 아직 nightly에만 있다. rustc의 "고치기 제안"도 엉뚱하게 나온다.
- **다른 Rust 매크로와 섞을 때.** `xenlang!` 안의 `println!`, `tokio::select!` 같은 매크로는 Rust 토큰을 기대한다.
  그 안에 CRust 문법을 쓰려면 먼저 바꿔서 넘겨야 한다.

---

## 14. 지금 상태 (2026-12-09)

**된 것**
- `xenlang!` 항목: 함수(`pub`, `async`, `void`, `noreturn`, `mut` 매개변수, `&self`/`&mut self`는 Rust 그대로),
  구조체와 필드, 상수, 배열(`u8 buf[1024]`, `u8 grid[3][4]`), `impl`, 속성과 `///`.
  `use`, `fn`, `enum` 같은 Rust 항목은 그대로 넘긴다.
- `xenlang!` 본문: 선언(`i32 x = 1;`, `mut auto x = …;`, `auto (a, b) = …;`, `u8 row[3] = …;`)을 `let`으로,
  `if (…) {` / `while (…) {`의 괄호를 벗긴다. 함수 끝의 꼬리식은 에러(7.1). 모르는 문장은 Rust로 넘긴다.
  `require 타입 이름 = 값 else { … }`(11.1.1)로 Option이나 Result를 꺼낸다. 에러가 필요하면 `catch(auto e) { … }`.
- 이름은 쓰는 사람 스타일(camelCase)이어도 경고가 없다(4.5). Rust `async fn`도 impl 안에서 그대로 넘긴다.
- xenMud의 `conn.rs`를 CRust로 바꿔 빌드하고 접속까지 해 봤다(2026-12-09).
- `xformat!`: 12.1 표 전부.
- `xwrite!`, `xwriteln!`, `xline!`, `xprompt!`: 12.2 전부.
- 테스트: `test_xenlang`, `test_xformat`, `test_xformat_more`, `test_xwrite`, `test_xwriteln`, `test_xline`, `test_xprompt`,
  `test_xenlang_items`, `test_xenlang_noreturn` 통과.

**확인 안 된 것**
- `async` 함수를 실제로 실행하는 테스트 (테스트는 컴파일만 확인; `conn.rs`의 `read`/`send`는 실제 서버에서 돌았다).
- 아직 안 한 것: `match` 갈래 중괄호 강제(10.3), `if`/`while` 괄호 강제(지금은 있으면 벗기기만 한다),
  블록 값(7.2), `case`(10.4). 괄호를 벗긴 조건 안에 구조체 리터럴이 있으면 Rust 규칙대로 에러가 난다.
- 잘못된 입력이 정확한 에러를 내는지 보는 테스트 (계산식, 닫히지 않은 `{`, 틀린 CRust 문법).
  이런 테스트는 `trybuild` 크레이트가 필요하다(의존성 추가).

---

## 15. 순서

xenMud에 바로 써 볼 수 있는 순서로 잡는다.

1. **본문 파서 뼈대**(4.1) + 변수, 상수(6.1, 6.2) + `void`, `noreturn`(5.2) + `mut` 매개변수(5.3)
2. **속성**(5.5) + 구조체(8.1) + impl + `self`(5.4) → xenMud의 `world.rs`를 옮겨 본다
3. **제어문**: `if`/`while` 괄호(10.1), `match` 중괄호 강제(10.3), `return` 검사(7.1)
4. **case**(10.4) + `yield`(7.2) + `is_ok(let x)`(11.1) → `telnet.rs`를 옮겨 본다
5. **select**(11.2), 배열(6.3), 참조(9), 제네릭(5.6)
6. **도구**: Neovim 문법 강조, 에러 테스트, 포매터

## 16. 정해야 할 것

두 화살표의 뜻(2026-12-18, 형님): **`=>`(돼지 화살표)는 둘 이상 가운데 한쪽을 고르는 표시**이고(`switch`/`choose` 갈래,
`c => a else b`, `define`의 갈래), **`->`(멸치 화살표)는 이쪽으로 흘러간다는 표시**다(클로저 `(i32 a) -> a + 1`).
새 형태를 만들 때 화살표는 이 뜻으로 고른다. `define`은 갈래가 하나면 고를 것이 없으니 화살표 없이 C의 `#define`처럼
`define square($x:expr) { $x * $x }`로 쓰고, 갈래가 여럿이면 `define max { (…) => { … }; (…) => { … }; }`로 쓴다(이름 뒤가
`(`면 하나, `{`면 여럿). 형님: "골라서 가는거면 돼지되야지 별 수 있나".

| 항목 | 장 | 후보 |
|---|---|---|
| ~~`self` 모양~~ | 5.4 | 2026-12-18 닫음: 지금 쓰는 대로 `&self`, `&mut self`, `mut self` |
| ~~참조 표기~~ | 9 | 2026-12-17 닫음: `&T`, 패턴의 `&auto x`(참조 타입)와 `*`(공유 참조 풀기) |
| 블록 값 | 7.2 | 마지막 문장이 값 (`{ 1; }`) / `yield` 필수 / 값 하나면 생략 허용 |
| ~~클로저 반환~~ | 7.3 | 2026-12-16 닫음: `(…) -> 몸통`, 돌려주는 타입은 앞에(`i32 (i32 a) -> { … }`) |
| ~~`match`와 `case`~~ | 10.4 | 2026-12-10 닫음: `match` + `yield`(10.3.1) |
| `match (x)` 괄호 | 10.3 | 괄호 안 맨 바깥에 쉼표가 없을 때만 벗김, 튜플은 `match ((a, b))` / `case`와 같이 정함 (2026-12-10 보류) |
| select 이름 붙이기 | 11.2 | `as r` / `into r` / `-> r` |
| ~~C식 `for`~~ | 10.2 | 2026-12-18 닫음: 넣지 않음(`for (n in 0..10)`, `loop`, `while`) |
| ~~경로 구분자 `::`~~ | - | 2026-12-18 닫음: Rust 그대로 `::` |
| ~~`macro_rules!` 본문~~ | 10.6 | 2026-12-18 닫음, 구현: CRust 본문을 쓰는 매크로는 `define name { (…) => { … }; }`(C를 이었다는 뜻, 형님: "c를 계승했다는 의미론만으로도 define 으로 가는 거지"). 본문은 수식 평가기 때처럼 우리 파서와 Rust 출력기를 거쳐 Rust 본문의 `macro_rules!`로 바뀌고, 펼치기는 rustc가 한다. `macro_rules!`는 Rust 본문 그대로 남는다. 구현은 아직 |
