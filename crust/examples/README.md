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

crust asks for no style. Each task is written three times, once in each of `procedural/`,
`object_oriented/` and `functional/`, under the same theme folder and the same file name, and the versions print the
same, line for line (the tests check it). A style folder can be taken away on its own: every file in it builds by
itself, and `interop/json/` and `interop/regex/` are whole cargo crates. New examples go in the same way.
crust 는 스타일을 강요하지 않습니다. 일 하나를 `procedural/`, `object_oriented/`, `functional/` 안의 같은 테마 폴더에
같은 파일 이름으로 짜고, 출력은 똑같습니다(시험이 확인합니다). 스타일 폴더 하나만 떼어 가도 됩니다. 파일마다 따로
빌드되고, `interop/json/` 과 `interop/regex/` 는 그대로 cargo 크레이트입니다. 새 예제도 이렇게 넣습니다.

```
procedural/   object_oriented/   functional/
    basics/        기본기: 계산기, 정렬, 에러, 트레이트와 제네릭, 모듈, 매크로, 단위 테스트
    data/          자료: 재고, 맵, 슬라이스 패턴, Rc 트리, 상태 기계
    text/          글 다루기: 렉서, 낱말 세기, 빌려 읽는 파서, 표 만들기
    io/            입출력: 파일, 명령줄 인자, 표준 입력
    concurrency/   동시성: 스레드와 채널, 공유 카운터, 스레드 풀
    interop/       바깥과 잇기: C 함수(ffi), json/ 과 regex/ 크레이트
```

### `basics/` · 기본기

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `calculator.crs`: `2 * (3 + 4) * 5 = 70` · 계산기 | two stacks, numbers and operators, as old C books do | a `Parser` object builds a tree, the tree works itself out (`eval`) | no `mut`, no loop; precedence climbing joins every level from one table, and an operator turns into the function that does it |
| `sorting.crs`: numbers and words, one function for both · 정렬 | insertion sort in place, as in a C book | a `SortedList` puts each item where it belongs; built with `collect()`, shown with `Display` | quicksort with a slice pattern, `[auto pivot, auto rest @ ..]`; nothing changes in place |
| `errors.crs`: a settings file read with `Result` and `?` · 에러 처리 | each line gives back a `Result`; `require … else` and `catch`; `?` passes the first error up | a `ConfigError` shows itself (`Display`) and is a `std::error::Error`; a `Config` answers for its settings | `Result` as a value: `map_err`, `and_then`, a fold that carries the first error |
| `traits_generics.crs`: shapes, the largest area, a total, the largest number · 트레이트와 제네릭 | shapes as a variant; one generic `largest_at<PartialOrd T>` serves areas and numbers | a trait `Shape` and a `Box<dyn Shape>` list; a generic `Shelf<T>` holds anything that `Measure`s | a trait `Measure`; generic functions fold to the largest and the sum, shapes and numbers alike |
| `modules.crs`: a cart in three `mod` blocks, money, tax and cart · 모듈 | `mod` blocks of `pub` functions; `use` brings names in; a private const | each `mod` hides a type's insides (`Won`, `Cart`); `use super::…` links them | `mod`s of pure functions; `use … as`; commas put in by recursion |
| `macros.crs`: `macro_rules!` of your own (their bodies are Rust) · 매크로 | statement macros: a recursive `max_of!`, `swap!`, `repeat!` taking a crust block, `square!` | one `shape!` line writes a struct and its `Shape` impl; a `Drawing` reports | value macros: a recursive `sum!`, `compose!` of functions, `prices!` building a sorted map |
| `unit_tests.crs`: Roman numbers both ways, with `#[test]`s beside the code (`rustc --test`) · 단위 테스트 | value and symbol tables, while loops; tests cover known pairs, all of 1–3999 and bad input | a `Roman` type with `Display` and `FromStr`; tests go through `parse::<Roman>()` | writing is recursion down the table, reading a fold from the right; pure functions tested |

### `data/` · 자료

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `inventory.crs`: a shop's stock, four sales and buys, then what it is worth and what runs low · 재고 | a struct in a `Vec`, and functions handed the `Vec` | an `Item` knows its worth and shows itself; an `Inventory` handles each event and reports | the stock is never changed: each event is folded into a new stock and one more line of the log |
| `maps.crs`: a day's sales counted, then grouped by count · 맵으로 세기 | a `HashMap` filled in a loop, copied into `BTreeMap`s for order | a `Tally` takes words in (`add`), hands out `in_order` and `by_count`, shows itself | words folded into a `HashMap`, collected into a `BTreeMap`, folded into groups |
| `slice_patterns.crs`: lists taken apart by their shape · 슬라이스 패턴 | `while([auto head, auto tail @ ..] = rest)` takes the head off each round | a `Shape` made from a slice pattern; `Numbers` knows its shape, sum and fall | recursion on `[auto head, auto tail @ ..]` |
| `rc_tree.crs`: a folder tree with sizes and a way up · Rc 트리 | children in `Rc`, the parent in `Weak`; totals with a stack, a walk up the parents | a `Node` grows children (`under`), knows its `total` and `path_up`, shows itself | folders built whole; totals by recursion; `successors` walks up the `Weak` parents |
| `state_machine.crs`: a door, locked, closed or open, through six events · 상태 기계 | one `next` function holds the table of moves; a loop keeps the state | the state pattern: each state is an object (`Box<dyn DoorState>`) that decides its own moves | a pure `step` function; the story is told by recursion over a slice pattern |

### `text/` · 글 다루기

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `lexer.crs`: `x = 1 + 22 * (y - 3)` into tokens · 렉서 | a struct handed to functions, a while over an index | methods, the lexer is an `Iterator`, a token shows itself (`Display`) | no `mut`, no loop; recursion, functions handed to functions |
| `word_count.crs`: the most common words of a text (give it a file, or it counts its own) · 낱말 세기 | a `HashMap` filled in a for loop, then sorted | a `WordCount` object takes text in (`add`) and knows its top words (`top`) | no loop; the words are folded into counts, and a `BTreeSet` keeps them in order as they go in |
| `borrowed_parser.crs`: `key=value` settings read without copying · 빌려 읽는 파서 | `Pair<'a>` slices pushed into a `Config<'a>` line by line | a `Line<'a>` reads itself; `Settings<'a>` looks keys up and shows itself | one chain: `filter`, `split_once`, `partition` into pairs and broken lines, `find_map` |
| `text_table.crs`: CSV text summed and lined up as a table · 표 만들기 | a `Row` struct filled in a loop; widths found column by column | a `Row` reads itself (`FromStr`), a `Table` lays itself out (`Display`) | `filter_map` into rows; one `fold` finds the widths; each row maps to its line |

### `io/` · 입출력

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `files.crs`: a list written to a temporary file and read back · 파일 읽고 쓰기 | writes, reads back, one loop finds the most and the total | a `TempFile` cleans itself up on `Drop`; a `ShoppingList` knows its biggest entry and total | lines read into pairs, the report built as a list of lines |
| `args.crs`: command-line options with defaults (`--name Ana --times 3 --shout`) · 명령줄 인자 | defaults, then a `while` over the arguments and a `switch` on each option | `Options` starts from `Default`, takes arguments itself (`parse`, `apply`), shows itself | recursion over slice patterns (`["--name", auto value, auto rest @ ..]`); each step makes new `Options` with `...options` |
| `stdin_lines.crs`: numbers line by line (`-` reads stdin, otherwise a built-in text) · 표준 입력 한 줄씩 | a `Tally` filled line by line, then a loop works out the sum and the max | a `Source` trait (stdin or the sample) picked at start; a `Stats` object takes lines in | `filter_map` splits the numbers from the rest; `sum` and `max` give the report |

### `concurrency/` · 동시성

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `threads_channels.crs`: prime counts worked out on threads, sent back over a channel · 스레드와 채널 | four threads send over `mpsc`; main fills an array by worker number | a `Crew` splits the work into `Job`s, runs each on a thread, gathers `Done` results | workers mapped out of their numbers; results collected straight into a `BTreeMap` |
| `shared_counter.crs`: threads adding up into one total · 공유 카운터 | eight threads add into an `Arc<Mutex<…>>` total | a `Counter` of atomics adds through `&self`; scoped threads borrow it, no `Arc` | threads mapped and collected; `inspect` adds to the shared total, the joined counts are summed |
| `thread_pool.crs`: a pool of workers taking jobs from one queue · 스레드 풀 | four workers pull jobs from a locked `VecDeque`; results come back by channel, in order | a `ThreadPool` runs boxed tasks and waits for its workers on `Drop` | a locked iterator is the queue, `thread::scope` workers, a `BTreeMap` puts the order back |

### `interop/` · 바깥과 잇기 (C, 크레이트)

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `ffi.crs`: C functions from libc through an `extern "C"` block · C 함수 부르기 | `strlen`, `abs`, `atoi`, `toupper`, `qsort` with a callback; C strings written `b"…\0"` | a `CText` wraps a `CString`, `CNumbers` sorts itself with `qsort`; `unsafe` stays inside methods | C calls wrapped once, then mapped; `bsearch`'s pointer becomes an `Option` |
| `json/`: serde and serde_json, a crate in each style (`cargo +crust run` in its folder) · JSON | loops over a `Value`, a `Map` filled field by field | `#[derive(Deserialize)]` structs that know their worth | one `json!` value built with no `mut` |
| `regex/`: the regex crate, a crate in each style · 정규식 | captures added up in a for loop | an `Entry` parses itself, a `LazyLock` pattern built once | `replace_all` and `captures_iter` folded |

The compiler holds the first two for real: the crust parser (`compiler/rustc_crs`) is procedural, and rustc's own
lexer (`compiler/rustc_lexer`, written over into crust) is object oriented.
컴파일러 안에도 앞의 둘이 실제로 있습니다. crust 파서는 절차형, rustc 의 렉서는 객체지향입니다.

## The parser, step by step · 파서, 단계별로

CRust's own parser, kept as it stood at the end of each step. Every step is a crate that builds with today's
compiler and prints what it read from its `sample.txt`: `cd parser/step04 && cargo +crust run`. Step 37 is the
parser inside the compiler (`compiler/rustc_crs`), less its bridge to rustc.
CRust 의 파서를 단계마다 끝난 모습 그대로 남겼습니다. 단계마다 지금 컴파일러로 빌드되는 크레이트이고, 제
`sample.txt`를 읽은 결과를 찍습니다. 42단계가 컴파일러 안(`compiler/rustc_crs`)에 들어 있는 파서입니다.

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
| 38 | Rust forms for C work: c"text", &raw const v, &raw mut v; Type _ in a pattern names nothing, for(usize _ in 0..3) | C 와 일할 때의 Rust 형태(c"text", &raw const v); 패턴 안의 Type _ 는 이름을 만들지 않는다 |
| 39 | an assignment alone as a closure body is an error whose fix wraps it in a block, (&u64 n) -> { *total *= *n; } (the bridge lets unsafe { yield v; } give a value) | 클로저 몸통에 대입만 쓰면 오류, 블록으로 감싸게 한다(unsafe 블록은 yield 로 값을 낸다) |
| 40 | with that may not be there: with (Some(auto x) = v, x > 0) { … } else { … }, catch(E e) for a Result; Rust's if let, so what the test made is let go before else | 잡히지 않을 수 있는 with: else 와 catch. Rust 의 if let 이라 검사의 임시값은 else 전에 놓인다 |
| 41 | a branch of cond => a else b may be a block that gives its value with yield: n == 0 => Box::new([]) else { …; yield all; }; it is rustc's If with block branches | => … else 의 갈래는 yield 로 값을 내는 블록이어도 된다. rustc 의 If 와 블록 갈래 그대로 |
| 42 | Rust corners the compiler's own code uses: typedef Result = void; (a type in a trait used when an impl names none), try { …; yield v; }, use<> on an impl type, for<'a> keeps its place | 컴파일러 코드가 쓰는 Rust 의 구석: trait 의 기본 타입, try 블록, use<>, for<'a> 의 자리 |
