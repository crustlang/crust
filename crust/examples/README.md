# Examples · 예제

Each `.crs` file here runs on its own: `Crust tour.crs`, or `rustc tour.crs && ./tour`.
The language tests (`crust/tests/run.sh`) build and run them too, so they always work.
여기의 `.crs` 파일은 하나씩 따로 돕니다. 언어 시험이 이것들도 빌드하고 돌려서, 늘 돌아가는 상태로 남습니다.

| file | what it shows | 보여 주는 것 |
|---|---|---|
| `hello.crs` | the shortest program | 가장 짧은 프로그램 |
| `tour.crs` | every form, one after another | 모든 형태를 차례로 |
| `chosung.crs` | initial-consonant search: ㅎㄱ finds 한국, 학교, 한글 | 초성 검색 |
| `defaults.crs` | field defaults and `..` (Rust keeps them behind a feature gate) | 필드 기본값과 `..` |
| `echo/` | a tokio echo server, a cargo crate: `cargo +crust run`, then `nc 127.0.0.1 7000` | tokio 에코 서버 |
| `itertools_rayon/` | itertools and rayon from crust, a cargo crate: `cargo +crust run --release`; rayon spreads a prime count over every core, itertools adds chunk_by, tuple_windows, cartesian_product, minmax, unique, counts. It runs the same with itertools built from .crs (`crust/crates/crs.sh`) | itertools 와 rayon 을 crust 에서 |

## One task, three styles · 일 하나, 스타일 셋

crust asks for no style. Each task is written up to three times, under the same file name in each of
`procedural/`, `object_oriented/` and `functional/`, and the versions print the same, line for line (the tests
check it). New examples go in the same way.
crust 는 스타일을 강요하지 않습니다. 일 하나를 `procedural/`, `object_oriented/`, `functional/` 에 같은 파일 이름으로
짜고, 출력은 똑같습니다(시험이 확인합니다). 새 예제도 이렇게 넣습니다.

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `lexer.crs`: `x = 1 + 22 * (y - 3)` into tokens · 렉서 | a struct handed to functions, a while over an index | methods, the lexer is an `Iterator`, a token shows itself (`Display`) | no `mut`, no loop; recursion, functions handed to functions |
| `calculator.crs`: `2 * (3 + 4) * 5 = 70` · 계산기 | two stacks, numbers and operators, as old C books do | a `Parser` object builds a tree, the tree works itself out (`eval`) | no `mut`, no loop; precedence climbing joins every level from one table, and an operator turns into the function that does it |
| `word_count.crs`: the most common words of a text (give it a file, or it counts its own) · 낱말 세기 | a `HashMap` filled in a for loop, then sorted | a `WordCount` object takes text in (`add`) and knows its top words (`top`) | no loop; the words are folded into counts, and a `BTreeSet` keeps them in order as they go in |
| `sorting.crs`: numbers and words, one function for both · 정렬 | insertion sort in place, as in a C book | a `SortedList` puts each item where it belongs; built with `collect()`, shown with `Display` | quicksort with a slice pattern, `[auto pivot, auto rest @ ..]`; nothing changes in place |
| `inventory.crs`: a shop's stock, four sales and buys, then what it is worth and what runs low · 재고 | a struct in a `Vec`, and functions handed the `Vec` | an `Item` knows its worth and shows itself; an `Inventory` handles each event and reports | the stock is never changed: each event is folded into a new stock and one more line of the log |

The compiler holds the first two for real: the crust parser (`compiler/rustc_crs`) is procedural, and rustc's own
lexer (`compiler/rustc_lexer`, written over into crust) is object oriented.
컴파일러 안에도 앞의 둘이 실제로 있습니다. crust 파서는 절차형, rustc 의 렉서는 객체지향입니다.

## The parser, step by step · 파서, 단계별로

CRust's own parser, kept as it stood at the end of each step. Every step is a crate that builds with today's
compiler and prints what it read from its `sample.txt`: `cd parser/step04 && cargo +crust run`. Step 37 is the
parser inside the compiler (`compiler/rustc_crs`), less its bridge to rustc.
CRust 의 파서를 단계마다 끝난 모습 그대로 남겼습니다. 단계마다 지금 컴파일러로 빌드되는 크레이트이고, 제
`sample.txt`를 읽은 결과를 찍습니다. 37단계가 컴파일러 안(`compiler/rustc_crs`)에 들어 있는 파서입니다.

| step | added | 더한 것 |
|---|---|---|
| 01 | a lexer: names, numbers, one-byte operators | 렉서: 이름, 숫자, 한 바이트 연산자 |
| 02 | strings, characters, lifetimes, comments | 문자열, 문자, 라이프타임, 주석 |
| 03, 03a, 03b | number literals (0x1F, 3.14, 1e9, suffixes), longer operators | 숫자 리터럴, 긴 연산자 |
| 04 | expressions and a syntax tree, by precedence | 식과 구문 트리(우선순위) |
| 05 | declarations and types | 선언과 타입 |
| 06 | statements: blocks, if, while, for | 문장: 블록, if, while, for |
| 07 | the top of a file: functions, use, mod | 파일 맨 위: 함수, use, mod |
| 08 | struct, enum, variant, typedef, const, static, attributes | 구조체, 열거형, 속성 |
| 09 | switch, choose, yield, is, patterns | switch, choose, yield, is, 패턴 |
| 10 | with, if with a declaration, while that takes values out | with, 선언 붙은 if, 꺼내는 while |
| 11 | the arguments of value macros (println! and friends) | 값 매크로의 인자 |
| 12 | require and goto | require 와 goto |
| 13 | closures | 클로저 |
| 14 | const functions | const 함수 |
| 15 | generics and where | 제네릭과 where |
| 16 | traits, extern blocks, impl | 트레이트, extern 블록, impl |
| 17 | plain errors for the forms CRust does not have (match, let, fn) | 없는 형태(match, let, fn)의 에러 |
| 18 | loop, async, .await | loop, async, .await |
| 19 | array items in brackets, braces for one value | 배열은 대괄호, 중괄호는 한 값 |
| 20 | the statements of a block alone (for blocks inside macros) | 블록 안의 문장만(매크로 안의 블록용) |
| 21 | unsafe and extern "C" functions, impl and dyn types, inline modules | unsafe, extern "C", impl/dyn 타입, 안쪽 모듈 |
| 22 | C-style sizes with auto, macros called as items | auto 의 C식 크기, 항목 자리 매크로 |
| 23 | items inside functions, pub(crate), attributes, qualified types, for<'a> | 함수 안 항목, pub(crate), 한정 타입 |
| 24 | errors that name the form and write the fix, in Korean and English | 형태 이름과 고친 모양을 내는 한영 에러 |
| 25 | (shape) groups in a pattern; a name with mut takes its own mark (mut auto n) | 패턴의 (모양) 묶기, mut 붙은 이름의 제 표시 |
| 26 | field defaults (Token token = Token::dummy();) and .. for the rest | 필드 기본값과 나머지를 채우는 .. |
| 27 | r#name, Type _ in closures, && as two &; enough to carry all of rustc_parse over | r#이름, 클로저의 타입 _, 패턴의 && ; rustc_parse 전체가 넘어온다 |
| 28 | ~in, the operator not in: x ~in [a, b] | ~in, "안에 없다" 연산자 |
| 29 | attributes on the fields of a struct value (#[cfg(…)] prev = EOF_CHAR); enough for rustc_lexer | 구조체 값 필드의 속성; rustc_lexer 가 넘어온다 |
| 30 | a negative impl (impl !Clone for T {}); enough for the printer inside the compiler | 부정 impl; 컴파일러 안의 프린터가 넘어온다 |
| 31 | forms that follow Rust: typedef with generic parameters, ?Sized, Item: Bound, <T as Trait>::name as a value, named and qualified function pointer types, trait aliases, macro_rules! in a function; most of rustc reads back | Rust 를 따르는 형태들: 제네릭 typedef, ?Sized, Item: Bound, 값 자리의 <T as Trait>::name, 이름·한정자 붙은 함수 포인터 타입, 트레이트 별칭, 함수 안 macro_rules!; rustc 대부분이 다시 읽힌다 |
| 32 | closures as (params) -> body, every parameter marked ((auto x) -> x + 1), the type it gives back in front (i32 (i32 a) -> { … }); Rust's \|x\| is an error with a fix that can be applied as it is | 클로저는 (매개변수) -> 몸통, 매개변수마다 표시, 돌려주는 타입은 앞에; Rust 의 \|x\| 는 그대로 적용할 수 있는 고침과 함께 오류 |
| 33 | corners of Rust that crates use, found by bringing itertools and rayon over: ::std::… type paths, functions giving back impl Fn(…) -> T, a variant with a where, attributes on arms, const { value } | 크레이트들이 쓰는 Rust 의 구석들: ::std::… 타입 경로, impl Fn(…) -> T 를 돌려주는 함수, where 붙은 variant, 갈래 앞 속성, const { 값 } |
| 34 | slice patterns as Rust writes them, every new name marked ([auto first, .., auto last]); the converter keeps them instead of opening them into length tests and indexes | 슬라이스 패턴을 Rust 처럼, 새 이름마다 표시를 붙여서; 변환기는 길이 검사와 인덱스로 풀지 않고 그대로 옮긴다 |
| 35 | every name carries its own mark: one auto over a whole pattern is an error, (auto a, auto b) = pair;, while(Some(auto item) = …); a statement may start with a pattern | 이름마다 제 표시: 앞의 auto 하나로 패턴을 덮는 꼴은 오류, 문장이 패턴으로 시작할 수 있다 |
| 36 | struct update with three dots, Split { pred = p, ...*self }, as Rust's ..base means it; a type with no name, Vec<i32> _ = v.collect(); with these rayon comes over whole | 점 셋의 구조체 업데이트, 이름 없이 타입만 주는 선언; rayon 이 통째로 넘어온다 |
| 37 | () in front of a function is an error, void main() { } (() stays fine elsewhere, Result<(), E>) | 함수 앞의 () 는 오류, void 로 쓴다 |
