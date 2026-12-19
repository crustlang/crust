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
| `strings.crs`: UTF-8 text: bytes against chars, char boundaries, upper case that grows (ß → SS) · 문자열 | loops over `chars()` and `char_indices()`; slicing only on a boundary | a `Text` whose methods think in chars (`first(n)`, `reversed()`), the byte view under its own names | every answer an iterator over the chars: `count`, `rev`, `take`, `find` |
| `echo/` | a tokio echo server, a cargo crate: `cargo +crust run`, then `nc 127.0.0.1 7000` | tokio 에코 서버 |
| `itertools_rayon/` | itertools and rayon from crust, a cargo crate: `cargo +crust run --release`; rayon spreads a prime count over every core, itertools adds chunk_by, tuple_windows, cartesian_product, minmax, unique, counts. It runs the same with itertools built from .crs (`crust/crates/crs.sh`) | itertools 와 rayon 을 crust 에서 |
| `android/hello/` | an Android app with a screen and no Java: `NativeActivity` loads the library, the app paints the window pixel by pixel with a font of its own and counts taps. `bash build.sh` packs the .apk | 화면이 있는 안드로이드 앱. Java 없이 창의 픽셀을 직접 칠하고, 누른 횟수를 센다 |

## Learning the language, from the first program on · 첫 프로그램부터 차례로

`syntax/` teaches CRust to someone who is new to it, one document a file, to be read in the order of the
numbers. A document is a program that runs: a comment says what comes next, then the code, then the next comment.
It starts from what a program is, and it explains the ideas this language has of its own before it uses them:
one owner for every value, borrowing, values that may be missing. [wordpedia.net/crust](https://wordpedia.net/crust)
shows the same files as pages, in Korean.
`syntax/` 는 CRust 를 처음 보는 사람에게 가르치는 문서입니다. 파일 하나가 문서 하나이고, 번호 순서로 읽습니다.
문서는 돌아가는 프로그램입니다. 주석이 다음에 올 것을 말하고, 코드가 나오고, 다시 주석이 이어집니다. 프로그램이
무엇인지부터 시작하고, 이 언어의 고유한 개념(값의 주인은 하나, 빌려 쓰기, 없을 수 있는 값)은 쓰기 전에 먼저
설명합니다. [wordpedia.net/crust](https://wordpedia.net/crust) 가 같은 파일을 한국어 페이지로 보여 줍니다.

| file | what it teaches | 가르치는 것 |
|---|---|---|
| `01_first_program.crs` | a program, `main`, `println!`, comments | 첫 프로그램 |
| `02_declarations.crs` | names and types: `Type name = value;`, `auto`, `mut`, `const` | 이름과 타입 |
| `03_functions.crs` | functions: what they take, what they give back, `void`, `return` | 함수 |
| `04_choice.crs` | `if`, and `condition => this else that` for a value | 조건으로 고르기 |
| `05_switch_choose.crs` | `switch` does work, `choose` picks a value, patterns | 값에 따라 가르기 |
| `06_is_in.crs` | `is` asks about a shape, `in` about values | is 와 in |
| `07_loops.crs` | `for`, `while` that takes values out, `loop`, a label and `goto` | 반복 |
| `08_arrays.crs` | arrays (`u8 buf[4]` or `u8[4]`), `Vec`, filling | 배열과 목록 |
| `09_structs_variants.crs` | `struct`, field defaults, `variant`, `enum`, `impl` | 구조체와 variant |
| `10_ownership.crs` | one owner for every value; giving it away moves it | 주인은 하나: 값의 이동 |
| `11_borrowing.crs` | `&` lends to look, `&mut` to change; the two rules; `'a` | 빌려 쓰기 |
| `12_text.crs` | text: `String` owns, `&str` borrows; characters and bytes; `$$ … $$` and `$tag$ … $tag$` | 글: String 과 &str, `$$ … $$` |
| `13_missing_values.crs` | `Option` and `Result`, `require`, `?` | 없을 수 있는 값 |
| `14_take_borrow.crs` | in a pattern: `auto x` takes, `&auto x` borrows, `&mut auto x` | 꺼내기와 빌리기 |
| `15_with.crs` | `with`: a block that runs when everything is there | with |
| `16_closures.crs` | closures: `(Type x) -> body`, `move` | 클로저 |
| `17_generics.crs` | traits, `<Clone T>`, `where` | 트레이트와 제네릭 |
| `18_define.crs` | `define`: macros whose bodies are CRust | define |
| `19_value_blocks.crs` | blocks that give a value with `yield`, `unsafe`, `goto label(value)` | 값을 내는 블록 |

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
    basics/        기본기: 계산기, 정렬, 에러, 트레이트와 제네릭, 모듈, 매크로, 단위 테스트, 비트 플래그, 괄호 짝,
                   클로저, 반복자, 넘침, 수명, 없는 값, 여러 키로 정렬, 스코프, 주문 줄 검사, 재귀,
                   컴파일 시간 테이블, FizzBuzz, 기본값, 문자열
    data/          자료: 재고, 맵, 슬라이스 패턴, Rc 트리, 상태 기계, 돈 계산, 단위, 미로, LRU 캐시, 행렬, 은행,
                   스케줄러, 생명 게임, 연결 리스트, 히스토그램, 빌드 순서, 구간, 트라이, 최단 경로, 친구 무리,
                   링 버퍼, 해시 테이블, 되돌리기, 다항식, 이진 탐색 트리, 달력, 은행 줄, 분수, 소수, 거스름돈,
                   스도쿠, 섬, 비트 집합, 틱택토, 날짜 셈, 힙, 배낭 문제, 스택 둘로 큐
    algorithms/    알고리즘: 병합 정렬, 계수·기수 정렬, 이진 탐색, 두 포인터와 미끄러지는 창, KMP, 최장 증가 부분
                   수열, 최대 부분 배열, 외판원 문제, N 퀸, 다음 순열, 최소 신장 트리, 플로이드-워셜, 벨만-포드,
                   강하게 연결된 요소, 최대공약수와 빠른 거듭제곱, 볼록 껍질
    text/          글 다루기: 렉서, 낱말 세기, 빌려 읽는 파서, 표 만들기, 런 길이, 줄 맞춤, 애너그램, 카이사르 암호,
                   틀 채우기, 회문, 숫자를 단어로, 줄 비교, Base64, 한글 자모, 목차, 맞춤법 제안, URL 조각, JSON 쓰기,
                   CSV 필드, 와일드카드, 모스 부호, 기간, JSON 읽기, 사운덱스, KWIC 색인, 마크다운을 HTML 로, 수 글자,
                   스택 기계, 탭을 빈칸으로, 제목 대소문자
    io/            입출력: 파일, 명령줄 인자, 표준 입력, CSV 보고서, INI 설정, 기록 요약, 이진 레코드, 헥스 덤프,
                   폴더 돌기, 버퍼 입출력, 자식 프로세스, TCP 메아리, 검사값, 마음대로 읽고 쓰기, 줄 끝, 안전한 저장
    concurrency/   동시성: 스레드와 채널, 공유 카운터, 스레드 풀, 파이프라인, 나눠 더하기, 읽기와 쓰기 잠금,
                   크기 제한 큐, 장벽, 한 번만, 잠금 순서, 맵과 리듀스, 핑퐁, 병렬 정렬, 일 번호 세기, 시간 한도,
                   식사하는 철학자, 액터, 세마포어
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
| `macros.crs`: macros of your own with `define`, their bodies crust · 매크로 | statement macros: a recursive `max_of!`, `swap!`, `repeat!` taking a crust block, `square!` | one `shape!` line writes a struct and its `Shape` impl; a `Drawing` reports | value macros: a recursive `sum!`, `compose!` of functions, `prices!` building a sorted map |
| `unit_tests.crs`: Roman numbers both ways, with `#[test]`s beside the code (`rustc --test`) · 단위 테스트 | value and symbol tables, while loops; tests cover known pairs, all of 1–3999 and bad input | a `Roman` type with `Display` and `FromStr`; tests go through `parse::<Roman>()` | writing is recursion down the table, reading a fold from the right; pure functions tested |
| `bit_flags.crs`: permissions as bits, rwx for owner, group and others · 비트 플래그 | consts and shifts; set with `\|`, clear with `&` and `!`, ask with `&` | a `Mode` hides the bits; `Who` and `Right` enums make each call read as meant | every chmod is a function from a mode to a new mode |
| `brackets.crs`: are the brackets balanced, and where does it go wrong · 괄호 짝 | a `Vec` as the stack; the first mistake with its place | a generic `Stack<T>` and a `Checker` that answers `Result<void, Mistake>` | the stack carried through `try_fold` |
| `closures.crs`: functions that keep values: an adder, a counter, compose · 클로저 | `impl Fn` handed out and taken in; an `FnMut` counter | the same as objects: a `Step` trait, `Adder`, `Then`, a `Counter` | functions made, joined and folded; the count is an iterator |
| `iterators.crs`: Fibonacci and Collatz as iterators of your own · 반복자 | a struct and its `next()`; the standard adapters come for free | sequences behind constructors; a `Walk` sums a sequence up; a `Show` trait for every iterator of `u64` | no `next()` by hand: `std::iter::successors`, then `count`, `max`, `find` |
| `overflow.crs`: a `u8` past 255, checked, wrapping or saturating · 넘침 | three loops, one per way; `require … else` stops the checked one | each way a type behind a `Meter` trait, run through one loop as `Box<dyn Meter>` | the ways are functions in a list; `successors` runs each until it gives up |
| `lifetimes.crs`: answers that are slices of one text, never copies · 수명 | `&'t str longest_word<'t>(&'t str text)`: what comes back lives as long as what went in | a `Text<'t>` that borrows its body; a `Sentences<'t>` iterator | chains of slices; `split_inclusive`, `min_by_key`, `max_by_key` |
| `missing_values.crs`: a user, an address, a city, a postcode, any of which may be missing · 없는 값 | one `require … else` per step, top down | a `Missing` error variant that shows itself; each object answers with a `Result`, joined by `?` | one chain of `ok_or` and `and_then`, folded with `map_or_else` |
| `sort_keys.crs`: students by class, then score high to low, then name · 여러 키로 정렬 | one compare function, key by key, used by an insertion sort (as `qsort` in C) | `Student` implements `Ord`; a `Roll` keeps itself sorted with `partition_point` | the key is a tuple `(class, Reverse(score), name)`; a `BTreeSet`, then `chunk_by` |
| `scopes.crs`: when a value is let go: drop order, a lock held for one block, a file closed before it is read · 스코프 | `with (declarations) { … }` blocks; the last value made is let go first | a `Counter` and `Notes` that keep their own scopes; `with` around an object that cleans up on `Drop` | a scope is a call: `scoped` and `locked` helpers take the work as a function |
| `order_lines.crs`: "count item price" lines checked, each fault said in words · 주문 줄 검사 | `with (Ok(u32 count) = …) { … } catch(auto e)`, `item in [ … ] == false`, `with (…, price > 0) … else` | an `OrderLine` read with `TryFrom<&str>`; a `LineError` variant; an `Order` keeps the good lines | one chain of `Result`s; `in` is a bool like any other, turned into a step with `then_some` |
| `recursion.crs`: towers of Hanoi, permutations, subsets · 재귀 | functions that solve a smaller copy first, pushing into a `Vec` handed down | three `Peg`s hold real disks and a `Puzzle` moves them, refusing a bigger disk on a smaller one | each answer built from smaller answers: `chain`, `flat_map`, no list handed down |
| `const_tables.crs`: a table of squares, a CRC table and fib(50) worked out while compiling · 컴파일할 때 만드는 테이블 | `const` functions with `while` loops, given to `const`s; `typedef u32 CrcTable[256];` | each table an associated `const` of the type that uses it | `const` recursion over copied arrays, filled half by half to stay shallow |
| `fizzbuzz.crs`: the classic, then the same rule as a table (7 says Bazz) · FizzBuzz | an `if … else if` chain, then a loop over a rule table | a `Rule` that speaks for a number; a `Game` built with `with_rule()` | one `choose` over the pair of remainders; rules filtered and joined |
| `defaults.crs`: settings with defaults; only the differences written; a bad one refused · 기본값 | a `defaults()` function and the struct update form `{ port = 3000, ...defaults() }` | the builder pattern: `Default`, one call per field, `build()` answers a `Result` | a change is a function from old settings to new; a configuration is a list of changes folded over the defaults |

### `data/` · 자료

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `inventory.crs`: a shop's stock, four sales and buys, then what it is worth and what runs low · 재고 | a struct in a `Vec`, and functions handed the `Vec` | an `Item` knows its worth and shows itself; an `Inventory` handles each event and reports | the stock is never changed: each event is folded into a new stock and one more line of the log |
| `maps.crs`: a day's sales counted, then grouped by count · 맵으로 세기 | a `HashMap` filled in a loop, copied into `BTreeMap`s for order | a `Tally` takes words in (`add`), hands out `in_order` and `by_count`, shows itself | words folded into a `HashMap`, collected into a `BTreeMap`, folded into groups |
| `slice_patterns.crs`: lists taken apart by their shape · 슬라이스 패턴 | `while([auto head, auto tail @ ..] = rest)` takes the head off each round | a `Shape` made from a slice pattern; `Numbers` knows its shape, sum and fall | recursion on `[auto head, auto tail @ ..]` |
| `rc_tree.crs`: a folder tree with sizes and a way up · Rc 트리 | children in `Rc`, the parent in `Weak`; totals with a stack, a walk up the parents | a `Node` grows children (`under`), knows its `total` and `path_up`, shows itself | folders built whole; totals by recursion; `successors` walks up the `Weak` parents |
| `state_machine.crs`: a door, locked, closed or open, through six events · 상태 기계 | one `next` function holds the table of moves; a loop keeps the state | the state pattern: each state is an object (`Box<dyn DoorState>`) that decides its own moves | a pure `step` function; the story is told by recursion over a slice pattern |
| `money.crs`: a bill in whole cents (`i128`), tax rounded, split three ways · 돈 계산 | a loop over the lines; cents, never a float | a `Money` type with `Add`, `Mul` and `Display`; an `Order` answers its totals | sums and maps; the split is a range mapped to shares |
| `units.crs`: lengths in any unit through millimetres; `Unit in [ … ];` keeps the list whole · 단위 | one table function; the list checked against the enum | a `Length` that converts itself; `Unit::all()` checked | the units as data, a find that cannot miss |
| `maze.crs`: the shortest way through a maze, breadth first · 미로 | a `VecDeque` queue and a came-from grid | a `Maze`, a `Search` and a `Path` that draws itself | layers spread by a fold, the way read back by recursion |
| `lru_cache.crs`: a cache of two that drops the least lately used · LRU 캐시 | a `Vec` of keys beside a `HashMap` of values | a generic `Lru<K, V>` whose `get` answers a `Lookup` | the cache as a value, folded through the keys |
| `matrix.crs`: transpose, product, a quarter turn four times · 행렬 | rows in a `Vec`, loops as on paper | a `Matrix` in one flat `Vec`; `*` through `Mul` | zips and sums; the fourth power is a fold |
| `bank.crs`: transfers that move money or say why not · 은행 | every check first, then the balances; a `Refused` enum | a `Bank` that changes only through `transfer`; `Refused` shows itself | a chain of `Result`s; a refused transfer hands the old accounts on |
| `scheduler.crs`: the most urgent task first, the earlier first among equals · 스케줄러 | a `BinaryHeap` of `(priority, Reverse(arrival), name)` | a `Task` with its own `Ord`, inside a `Scheduler` | the order is a sort by a key |
| `life.crs`: Conway's life; a glider moves one cell in four steps · 생명 게임 | two grids, the new one built from the old | a `World` that steps and draws itself | a world is the set of its living cells |
| `linked_list.crs`: push, pop and reverse with boxes · 연결 리스트 | `Option<Box<Node>>` links, turned round with `take()` | a `List<T>` with its own `Iter` and `Display` | Lisp's `Cons` and `Nil` shared with `Rc`; a fold for everything |
| `histogram.crs`: scores in ten bins, drawn as bars · 히스토그램 | one pass fills the bins, another draws them | a `Histogram` that takes scores and draws itself | each bin is a filter and a count |
| `build_order.crs`: each module after what it needs; a loop is named · 빌드 순서 | counts of what each waits on; the ready ones by name | a `Graph` that answers `Result` of an order or a `Cycle` | recursion on what is left |
| `intervals.crs`: meetings merged, the free times and the longest one · 구간 | sorted, one pass to merge, one for the gaps | a `Span` and a `Calendar` | merging is a fold; the gaps are the edges zipped |
| `trie.crs`: words by their first letters, completed from a prefix · 트라이 | nodes in one `Vec`, pointing at each other by index, as in C | each `Node` inserts, finds and gathers by itself, recursively | a trie as a value; adding a word gives back a new one |
| `shortest_path.crs`: the shortest roads from one town, Dijkstra · 최단 경로 | a table of road lengths and three arrays, as in a C book | a `Map` built road by road; a `BinaryHeap`; `Routes` shows itself | the search state is a value; one step settles a town, recursion repeats it |
| `friend_groups.crs`: eight people joined into groups by friendships, union-find · 친구 무리 | a parent array; a head is who points at itself | `DisjointSets` with path halving and union by size; `People` puts names on it | the groups as a list of sets; each friendship folded in, merging two sets |
| `ring_buffer.crs`: the last four readings and their average · 링 버퍼 | a fixed array, the place of the oldest and a count; `%` wraps round | a generic `RingBuffer<T, N>` (a const generic) that shows itself; a `Window` adds the average | `scan` carries the window from reading to reading |
| `hash_table.crs`: a hash table of your own; put, get, remove · 해시 테이블 | eight buckets of pairs; an FNV-1a hash in a few lines | a generic `HashTable<K, V>` over the standard `Hash`, growing as it fills | a table as a value: `put` and `remove` rebuild one bucket and give back a new table |
| `undo_redo.crs`: typing and deleting with undo and redo · 되돌리기와 다시하기 | two stacks of `Edit`s that remember what they changed | the command pattern: `Command` objects that do and undo themselves; an `Editor` | the history is every text there has been; undo and redo only move a place in it |
| `polynomial.crs`: add, multiply, evaluate, differentiate, and write as on paper · 다항식 | coefficient lists and plain loops; Horner's rule | a `Poly` with `Add`, `Mul` and `Display`, so `&p * &q` works | each operation one expression: `zip`, sums over `k - i`, a `fold` |
| `search_tree.crs`: a binary search tree; in order, height, lookups · 이진 탐색 트리 | nodes in a `Vec` with child indexes; an in-order walk with a stack | a generic `Tree<T>` of boxed `Node`s that do the work themselves | a `Tree` variant, `Empty` or `Node`; adding gives back a new tree; every question a recursion |
| `calendar.crs`: December 2026 as a grid, the weekday of a date, leap years · 달력 | Zeller's congruence; a line built day by day | a `Date`, a `Month` that shows itself as the grid, a `Weekday` enum | the month as a list of cells cut by `chunks(7)`; the month length a `choose` |
| `bank_queue.crs`: six customers, two tellers, who waits how long · 은행 줄 | an array of free times; each customer to the teller who can start first | `Teller`s in a `Branch` that serves customers into `Visit`s that show themselves | `scan` carries the free times and hands out each `Visit` |
| `fractions.crs`: fractions kept reduced; the four operations, a sum, a comparison · 분수 | a struct and functions; Euclid's gcd in a loop | a `Fraction` made only by `new`; `+ - * /`, `Neg`, `Ord`, `Sum`, `Display` | pairs and small pure functions; the operations in a list with their signs |
| `primes.crs`: primes below 50, factoring, twin primes · 소수 | the sieve of Eratosthenes over an array of flags; trial division | a `Sieve` that answers `is_prime`, `primes()`, `twins()`; a `Factors` that shows itself | primes found by a `fold`; factoring by recursion and `chunk_by`; twins from `windows(2)` |
| `coin_change.crs`: the fewest coins, the number of ways, and where taking the largest coin first goes wrong · 동전 거슬러 주기 | two tables filled from small amounts up; the coins read back | a `Purse` whose `fewest()` and `greedy()` give a `Change` that shows itself | the best change for each amount built by a `fold`; greedy by recursion |
| `sudoku.crs`: a 4 x 4 sudoku solved by backtracking, then checked · 스도쿠 | `typedef u8 Grid[SIZE][SIZE];`, recursion that fills and clears cells | a `Sudoku` and `Region`s (row, column, box) that know their cells; a `Problem` | a grid is a value copied when changed, so nothing is undone; `find_map` |
| `islands.crs`: islands on a map of land and water, named with letters and measured · 섬 | a flood fill with a stack of cells to visit | a `Chart` that knows its neighbours and fills an island by recursion | land as a set of cells; each island a recursive fill that grows a set |
| `bitset.crs`: a set of small numbers as bits in `u64` words; union, intersection, difference · 비트 집합 | `typedef u64 Bits[WORDS];`, shifts and masks, a loop over the words | a `BitSet` built with `collect()`, joining `\|`, `&` and `-` through the ops traits | a set is an array; every operation is `word_wise` with a function on words |
| `tictactoe.crs`: who won, a draw or not over; the best move by minimax · 틱택토 | a table of the eight lines (`typedef usize Line[3];`); minimax on one board, undone after each try | a `Board` value with `state()`, `after(square)`, `outcome()`, `best_move()`; a `State` that shows itself | boards as Strings never changed; minimax a recursion over maps; the best move a `fold` |
| `date_math.crs`: days between two dates, a date n days later, leap days handled without a special case · 날짜 셈 | every date to a day number and back (years counted from March) | a `Date` with `FromStr`, `Display`, `date + days` (`Add<i64>`) and `date - date` (`Sub`) | dates as triples; two pure functions to and from day numbers, the rest built on them |
| `binary_heap.crs`: a min-heap made by hand; pops in order; heap sort · 힙 | a `Vec` with sift up and sift down, children at 2i+1 and 2i+2, as in C | a generic `MinHeap<T>` that is also an `Iterator` and a `FromIterator` | a leftist heap of shared nodes (`Rc`); every operation is `merge` and leaves the old heap as it was |
| `knapsack.crs`: the most value that fits in a bag; taking the best value per weight first misses it · 배낭 문제 | a table of best values filled item by item, read back from the end | two strategies behind one `Packer` trait (`Exact`, `Greedy`), each answering a `Packing` | `best(items, room)` a recursion that hands back the value and the names together |
| `two_stack_queue.crs`: a queue made of two stacks; each item moved at most once · 스택 둘로 큐 | an inbox and an outbox `Vec`; the inbox poured over when the outbox is empty | a generic `Queue<T>` built from two `Stack<T>`s that it knows only by their methods | the classic persistent queue: every operation gives back a new queue |

### `algorithms/` · 알고리즘

Classic algorithms, each in the three styles. Some that sit closer to a kind of data live in `data/` and `text/`:
breadth-first search (`maze`), Dijkstra (`shortest_path`), topological order (`build_order`), union-find
(`friend_groups`), the sieve (`primes`), knapsack and coin change, LCS (`diff`), edit distance (`spelling`).
고전 알고리즘을 세 스타일로 썼습니다. 자료에 더 가까운 것은 `data/` 와 `text/` 에 있습니다: 너비 우선 탐색(`maze`),
다익스트라(`shortest_path`), 위상 정렬(`build_order`), 유니온-파인드(`friend_groups`), 체(`primes`), 배낭과 거스름돈,
LCS(`diff`), 편집 거리(`spelling`).

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `merge_sort.crs`: stable merge sort that counts inversions while it merges (38 27 43 3 9 82 10 -> 3 9 10 27 38 43 82, 11 pairs out of order; people sorted by age keep their order on ties) · 병합 정렬과 역순 쌍 세기 | in-place recursive sort on a slice with a key closure; the merge copies the halves into two Vecs, the left one wins a tie, and `left.len() - i` is added each time a right item goes first | trait `Keyed` (on u32 and `Person`); `Run<T>` is a sorted list that remembers its inversion count; `Run::of()` splits a list and `merge()` joins two Runs | `sorted()` hands back `(Vec<T>, usize)` without changing its input; `merged()` recurses on the slice patterns `([&auto a, ..], [&auto b, ..])` and picks a side with `=> else`; no mut |
| `counting_sort.crs`: counting sort for keys 0–9, then LSD radix sort with each pass shown (170 45 75 90 802 24 2 66 -> ones 170 90 802 2 …, tens 802 2 24 …, hundreds 2 24 45 66 75 90 170 802) · 계수 정렬과 기수 정렬 | fixed count array `usize count[10] = {0}` and keys written back out; a stable version by digit adds the counts up into end places and puts items down from the back | trait `SortKey` (`range`, `key_of`) with `sort()` as a shared default method; `SmallNumber` and `Digit` implement it; `Radix` owns one `Digit` per place and returns every pass | counts built by a map over the keys, then `flat_map` + `repeat_n`; sorting by a digit gathers items with a `filter` for each digit (stable); the passes are a recursion over the places; nothing changed in place |
| `binary_search.crs`: lower and upper bound with copies counted, the place a missing value would go, and search in a rotated array (3 at 1..4 = 3 copies; 4 would go in at 4; in 15 18 22 3 6 9 12: 6 at 4, 18 at 1, 7 not found) · 이진 탐색(하한·상한, 회전 배열) | `lo`/`hi` while loops for `lower_bound`, `upper_bound` and `smallest_at`; the classic one-pass rotated search checks which half is in order | trait `Search`; a `Sorted` view owns `first_not()`, and the bounds and `copies()` (a `Range`) are built on it; a `Rotated` view finds its turn, splits into two `Sorted` views and hands the target to the half that can hold it | one recursive `first_not(lo, hi, question)` with chained `=> else`; the bounds and the turn point are questions passed to it; `find` uses `Option::filter`; no mut, no loop |
| `sliding_window.crs`: two pointers find every pair with a given sum in a sorted array, and a sliding window finds the longest piece with no repeated letter (16: 1+15, 7+9; 30: none; abcabcbb -> abc, pwwkew -> wke, dvdf -> vdf) · 두 포인터와 미끄러지는 창 | left/right index loop; a `usize after_last[256] = {0}` table moves the window start forward | `SortedNumbers.pairs_making()` returns a `Pairs` that shows itself (or "none"); `Window` is an `Iterator` that hands out the current window on each `next()`, and `widest()` folds over the windows | `pairs()` recurses on `[&auto low, &auto middle @ .., &auto high]` with a nested `choose` on `Ordering`; the longest piece is a fold whose tuple state is taken apart in the closure parameter |
| `kmp.crs`: the prefix table, then every place a pattern occurs (abcab in abcabcabxabcab: table 0 0 0 1 2, found at 0 3 9) · KMP 문자열 찾기 | `prefix_table` and `find_all` loop over byte arrays; a mismatch falls back through the table with a `while` | a `Matcher` sets up its table in `new()`; one `advance()` step serves both building the table and `find_in(text)` | a pure `step()` falls back by recursion; the table is a `fold` of `step()` over the pattern; matching is a `scan` over the text plus a `filter` |
| `lis.crs`: longest increasing subsequence in O(n log n) with patience piles (10 22 9 33 21 50 41 60 80 3: pile tops 3 21 33 41 60 80, longest 6 numbers 10 22 33 41 60 80) · 최장 증가 부분 수열 | a hand-written binary search over the pile tops, a `before[]` array of links, and a `while` that reads the answer back | `Piles` built with `collect()` (FromIterator); `add()` finds the pile with `partition_point`; `tops()` and `longest()` answer | a `fold` whose state is a value (pile tops, links); the answer is read back with `std::iter::successors` |
| `kadane.crs`: maximum subarray sum and where the best run starts and ends (-2 1 -3 4 -1 2 1 -5 4: best sum 6 from 3 to 6) · 최대 부분 배열(카데인) | one loop with plain variables `sum`, `start`, `best`, `best_start`, `best_end` | a `Run` that knows `grown()` and `beats()`; a `Series` that owns the numbers and gives `best_run()` and `show()` | one `fold` over pairs of runs (the run ending here, the best so far) kept as tuple values |
| `tsp.crs`: travelling salesman on 5 cities with Held-Karp bitmask DP (best tour A-E-D-B-C-A, length 32; nearest neighbour A-E-B-C-D-A, length 38) · 외판원 문제(홀드-카프) | `u32 best[SETS][CITIES]` and `came[][]` arrays filled by loops over bit sets; the tour is read back from the end; nearest neighbour uses a `visited[]` array | a `Map` (names, distances, `length()`, `show()`); two planners `HeldKarp` and `NearestNeighbour` behind `trait Planner`, each returning a `Tour` | a `fold` over the sets builds the table row by row, each cell holding the length and the path; nearest neighbour is a recursion over the cities left |
| `n_queens.crs`: backtracking that counts the boards for n = 1..8 (1 0 0 2 10 4 40 92) and draws the first board for n = 6 · N 퀸 | a fixed array (typedef `Queens`) holds the column for each row; recursive `place()` counts, or stops at the first board | a `Board` owns its columns; its recursive methods `count()` and `fill()` push a queen, recurse, then pop it; `Display` draws it | `completions()` returns every full board grown from a partial one with `filter` + `flat_map`; the count is `len()`, the board is `first()` |
| `next_permutation.crs`: the next arrangement in dictionary order (1 3 5 4 2 -> 1 4 2 3 5), every permutation of 1 2 3, and permutation 16 of 1 2 3 4 picked out directly (3 4 1 2) · 다음 순열 | in place with `while` loops (find the pivot, swap, reverse the tail); k-th by `Vec::remove` and factorials | an `Arrangement` moves itself on with `advance()`, `kth()` builds one directly, and `all()` returns a `Permutations` iterator | `next()` returns a new `Option<Vec>` built with `?` and `chain`; all permutations are `std::iter::successors`; k-th is a recursion |
| `mst.crs`: nine roads between six towns, Kruskal; tree B-C 1, B-D 2, D-E 2, A-C 3, D-F 5, total 13 · 최소 신장 트리 | the roads as an array of index triples sorted by length; a union-find on a parent array | a `Network` built road by road; `DisjointSets` says whether a road joins two groups; `SpanningTree` and `Road` show themselves | an insertion sort as a fold; one fold carries group labels, roads taken and roads left out |
| `floyd_warshall.crs`: all-pairs shortest paths between four towns on one-way roads; B to A is B-C-D-A, 5 · 플로이드-워셜 | a road table, a distance table and a `next` table in three nested loops | a `Graph` builds `Distances`, which relaxes itself through each town, reads back a path and shows its table; a missing way is `None` | the table is a value; a fold over the towns builds a whole new table each turn; the path is read back by recursion |
| `bellman_ford.crs`: shortest paths with negative roads (to Z: -2 via S-Y-X-T-Z) and a second graph with a negative cycle A-B-C-A, weight -1 · 벨만-포드 | rounds over a road array with `distance`/`previous` arrays; a fifth round that still changes a place means a loop, walked back along `previous` | `Graph::shortest_from` answers `Result<Paths, NegativeCycle>`; both show themselves | a round is a fold over the roads giving a new list; the rounds are a fold; one more round that differs leads to the loop, read off by recursion |
| `scc.crs`: strongly connected components of eight places; 4 groups: A B C, D E, F G, H · 강하게 연결된 요소 | Kosaraju on a bool link table: a recursive walk notes the finish order, a second walk over reversed links marks the groups | Tarjan: a `Tarjan` object owns the first-seen numbers, the low links and the stack, and pops a group when a place heads one | Kosaraju with recursion and new sets only: a fold gives the finish order, a second fold over it gathers each group backward |
| `gcd_power.crs`: Euclid's gcd and lcm (gcd(1071, 462) = 21), Bézout (240 · -9 + 46 · 47 = 2), the inverse of 17 mod 3120 (2753), and fast modular power as a tiny RSA (65^17 mod 3233 = 2790) · 최대공약수와 빠른 거듭제곱 | `while` loops; extended Euclid carries three pairs with tuple assignment; square-and-multiply loop | a trait `Euclid` gives i64 `gcd()`/`lcm()`; a `Bezout` value displays itself as the sum; a `Modulus` has `inverse()` (an Option) and `power()` | everything is recursion with no loops and no `mut`: gcd, extended Euclid, and power by halving the exponent |
| `convex_hull.crs`: Andrew's monotone chain over 9 integer points; the hull counterclockwise is (0, 0) (4, 0) (5, 2) (4, 4) (0, 4), twice its area 36 · 볼록 껍질 | sort a Vec of tuples, a lower and an upper pass with `while`/`pop`, a shoelace loop | `Point` (derive Ord, `cross()`, Display) and a `Polygon` with `hull_of()`, `add()`, `twice_area()` | a `BTreeSet` sorts the points; each edge is a `fold` over recursive `pushed()` (slice pattern `[.., &Point a, &Point b] if …`); `zip` with `cycle().skip(1)` for the area |

### `text/` · 글 다루기

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `lexer.crs`: `x = 1 + 22 * (y - 3)` into tokens · 렉서 | a struct handed to functions, a while over an index | methods, the lexer is an `Iterator`, a token shows itself (`Display`) | no `mut`, no loop; recursion, functions handed to functions |
| `word_count.crs`: the most common words of a text (give it a file, or it counts its own) · 낱말 세기 | a `HashMap` filled in a for loop, then sorted | a `WordCount` object takes text in (`add`) and knows its top words (`top`) | no loop; the words are folded into counts, and a `BTreeSet` keeps them in order as they go in |
| `borrowed_parser.crs`: `key=value` settings read without copying · 빌려 읽는 파서 | `Pair<'a>` slices pushed into a `Config<'a>` line by line | a `Line<'a>` reads itself; `Settings<'a>` looks keys up and shows itself | one chain: `filter`, `split_once`, `partition` into pairs and broken lines, `find_map` |
| `text_table.crs`: CSV text summed and lined up as a table · 표 만들기 | a `Row` struct filled in a loop; widths found column by column | a `Row` reads itself (`FromStr`), a `Table` lays itself out (`Display`) | `filter_map` into rows; one `fold` finds the widths; each row maps to its line |
| `run_length.crs`: `aaab` as `3a1b` and back · 런 길이 | runs counted in a loop | a `Run` and `Runs`; the packed form through `Display` | recursion both ways |
| `word_wrap.crs`: lines no wider than 19 letters, justified · 줄 맞춤 | greedy lines; the spaces shared out | a `Line` and a `Page` | a fold lays the words, a map justifies |
| `anagrams.crs`: words grouped by their sorted letters · 애너그램 | a `BTreeMap` from key to words | a `Word` knows its key, an `Index` groups | sorted, `chunk_by`, `partition` |
| `caesar.crs`: a shift cipher, and its key guessed from common letters · 카이사르 암호 | every shift tried, the best score kept | a `Cipher` and a `Breaker` | `max_by_key` over the 26 shifts |
| `template.crs`: `{name}` places filled, `{{` for a brace · 틀 채우기 | a walk with an index | a `Template` parsed once, rendered from `Values` | recursion on the rest of the text |
| `palindromes.crs`: sentences that read the same both ways, the longest inside a word · 회문 | two indexes walking in; growing out from each centre | a `Letters` value, cleaned once | every slice compared with its reverse |
| `number_words.crs`: 2026001 as "two million twenty-six thousand one" · 숫자를 단어로 | groups of three digits from the right | an `English` speller behind a `Number`'s `Display` | `successors` and `zip`; saying a group is a `choose` on its shape |
| `diff.crs`: two lists of lines compared, kept, removed and added · 줄 비교 | the common-lines table filled from the end, then walked from the top | `Diff::between` gives `Edit`s that show themselves | the table row by row with `fold` and `scan`; the walk is recursion over two slices |
| `base64.crs`: bytes to letters and back; a bad letter is an error · Base64 | shifts and masks over three-byte groups | an `Alphabet` with a reverse table, an `Encoder`, a `Decoder` with a `NotBase64` error | chunks mapped to letters; decoding collects into a `Result` |
| `hangul.crs`: Korean syllables taken apart into letters, put together, searched by first consonants · 한글 자모 | division and multiplication from U+AC00 over three letter tables | a `Syllable` with `TryFrom<char>`, `From<Syllable> for char` and `Display`; a `Word` | one function from a char to an optional triple; `flat_map`, `filter_map`, `?` |
| `toc.crs`: a table of contents from Markdown headings, code blocks skipped · 목차 | a line loop with an `in_code` flag; a slug made char by char | a `Heading` that parses and shows itself; `Contents` takes lines and keeps track of code | `scan` carries the code flag; `partition` splits inside from outside |
| `spelling.crs`: the nearest known word for a typo, by edit distance · 맞춤법 제안 | the whole distance table, filled cell by cell | a `Speller` that answers `Option<Suggestion>`; the distance with two rows | each row a `scan` of the row above; a `fold` keeps only the latest |
| `url_parts.crs`: a URL cut into scheme, user, host, port, path, query and fragment · URL 조각 | `find` and two slices per cut, from the outside in | `Url` implements `FromStr`; a `UrlError` variant shows itself | a straight line of `split_once` cuts, each naming two new values |
| `json_writer.crs`: JSON written by hand, escaped, on one line or indented · JSON 쓰기 | a `Json` variant and one recursive function pushing into a `String` | a `ToJson` trait for `str`, `bool`, `i64`, `Option<T>`, `[T]`, `&T` and a `Project`; a `JsonWriter` | a function from a value to a `String`; parts mapped and joined |
| `json_reader.crs`: JSON read by recursive descent; lookups by key and place; errors with their place · JSON 읽기 | a `Reader` handed to one function per kind of value; `with (Json::Text(&String t) = …)` to look inside | a `Parser` with a method per kind, a `ParseError`; `Json` answers `get`, `at`, `as_text` | every function takes a place and gives back what it read and the place after it |
| `csv_fields.crs`: CSV lines with commas and `""` inside quotes; an unclosed quote is an error · CSV 필드 | a char loop with an "inside quotes" flag | a `FieldReader` state machine (`Plain`, `Quoted`, `QuoteSeen`) fed one char at a time | a `fold` over the chars carrying a `Scan`; `step` makes the next one |
| `glob_match.crs`: file names against `*` and `?` patterns · 와일드카드 | two indexes and a remembered `*`, the usual C shell loop | a `Glob` compiled into `Piece`s; one table row per piece, no backtracking | recursion with one `choose` arm per shape of the two slices |
| `morse.crs`: text to Morse code and back; an unknown code is `?` · 모스 부호 | one table read by place one way and searched the other | a `Morse` object with two `HashMap`s, so both ways are one lookup | encoding and decoding as two chains of split, map and join |
| `durations.crs`: seconds written as `1h 02m 03s`, and `1h30m` read back; bad text said in words · 기간 | one unit table for both ways; one pass over the text | a `Span` around `std::time::Duration` with `Display` and `FromStr`; a `Unit` enum | a `scan` with `skip_while` to write, a `try_fold` to read |
| `soundex.crs`: names that sound alike get the same code (Robert, Rupert: R163) · 사운덱스 | one loop with the last digit kept across h and w | a `SoundCode` value type (`From<&str>`, `Eq`, `Hash`, `Display`); a `Register` | a `scan` carrying the last digit, `filter`, `take(3)`; grouping by `chunk_by` |
| `kwic.crs`: a key-word-in-context index of titles, the problem Parnas used in 1972 · KWIC 색인 | one main loop and a sort | cut the way Parnas suggested: `Lines`, `CircularShifter`, `Alphabetizer`, each hiding one decision | one pipeline: `flat_map` to turns, `filter`, a `BTreeSet` to sort |
| `markdown_html.crs`: a heading, a paragraph with bold and italic, a list, written as HTML · 마크다운을 HTML 로 | one pass with an "inside a list" flag | lines read into `Block`s, a `Document` groups items into a `List` (`with (Block::Item(…) = …, Some(Block::List(…)) = …)`) | `chunk_by` cuts the lines into runs, so a list is just a run of items |
| `number_literals.crs`: `0x1F`, `0b1010_1010`, `0o755`, `1_000_000`, `-17` read as a lexer reads them; each mistake named · 수 글자 | sign, prefix, then `value = value * base + digit` by hand | a `Literal` read with `FromStr`; a `Base` enum knows its prefix and radix; a `LiteralError` | `strip_prefix` for the sign, a `find_map` over prefixes, a `try_fold` over the digits |
| `stack_machine.crs`: a tiny stack machine (`2 3 add 4 mul`); the first fault names its word · 스택 기계 | one loop over the words and one `switch` on each | words read into `Instruction`s; each `Op` knows its name, its needs and what it does; a `Machine` runs them | a `try_fold` with the stack carried along; each word a `choose` over a slice pattern of the stack |
| `tabs.crs`: tabs turned into spaces up to the next stop; spaces shown as dots · 탭을 빈칸으로 | one loop that keeps the column | a `TabStops` value and an `Expander` that uses it; a `Line` that shows itself | a `fold` over the chars; the column is the length so far |
| `title_case.crs`: titles capitalized, small words kept small in the middle · 제목 대소문자 | a loop over the words with a table of small words (`words[i] in SMALL`) | a `Style` value holds the small words; a `Title` shows itself; a `Word` capitalizes itself | one `map` over the words with their places; capitalizing is a `chain` |

### `io/` · 입출력

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `files.crs`: a list written to a temporary file and read back · 파일 읽고 쓰기 | writes, reads back, one loop finds the most and the total | a `TempFile` cleans itself up on `Drop`; a `ShoppingList` knows its biggest entry and total | lines read into pairs, the report built as a list of lines |
| `args.crs`: command-line options with defaults (`--name Ana --times 3 --shout`) · 명령줄 인자 | defaults, then a `while` over the arguments and a `switch` on each option | `Options` starts from `Default`, takes arguments itself (`parse`, `apply`), shows itself | recursion over slice patterns (`["--name", auto value, auto rest @ ..]`); each step makes new `Options` with `...options` |
| `stdin_lines.crs`: numbers line by line (`-` reads stdin, otherwise a built-in text) · 표준 입력 한 줄씩 | a `Tally` filled line by line, then a loop works out the sum and the max | a `Source` trait (stdin or the sample) picked at start; a `Stats` object takes lines in | `filter_map` splits the numbers from the rest; `sum` and `max` give the report |
| `csv_report.crs`: sales summed per region, broken lines reported · CSV 보고서 | split on commas into a `BTreeMap` of totals | `Sale::parse` gives a `Result`; a `Report` tallies | `partition` and folds |
| `config_ini.crs`: sections, settings and comments; problems by line number · INI 설정 | one loop keeping the open section | each line told apart into a `Line`; a `Config` answers typed questions | `scan` carries the open section |
| `log_summary.crs`: requests per status, the slowest, the average per path · 기록 요약 | three tallies in one pass | a `Request` and a `Summary` | each question its own pipeline |
| `binary_records.crs`: records packed into bytes, little-endian, with a checksum · 이진 레코드 | a buffer and an offset; `to_le_bytes`, `from_le_bytes` | a `Writer` and a `Reader`; a `Record` writes and reads itself | `concat` to pack, recursion to read |
| `hexdump.crs`: bytes eight to a line, in hex and as text · 헥스 덤프 | a while over the offset; a dot for what cannot be printed | a `Dump` hands out `Row`s that show themselves; a `Byte` knows if it prints | `chunks` mapped to lines by two small functions |
| `folder_walk.crs`: a small tree made in the temp folder, walked, listed and removed · 폴더 돌기 | a stack of folders still to open, as with `opendir` | a `Scratch` that removes its tree on `Drop`; a `Listing` of `FileInfo`s | recursion through `flat_map`; a list of `Result`s collected into one |
| `buffered.crs`: a thousand lines out through `BufWriter`, back through `BufReader` · 버퍼 입출력 | one loop out, one loop back that counts and keeps the last line | a `LineLog` that writes, scans into a `Tally` trait, and removes its file on `Drop` | `try_fold` to write, lines collected into one `Result` |
| `child_process.crs`: `sort` and `wc -l` fed through pipes; a missing program is an error, not a crash · 자식 프로세스 | spawn, write stdin, `wait_with_output` | a `Program` built with `arg()`, fed input, answering a `Reply` | one chain of `Result`s; the questions are a list of functions |
| `tcp_echo.crs`: a TCP server and its client in one program, on a port the system picks · TCP 메아리 | a server thread answers each line in capitals; main is the client | an `EchoServer` that starts into a `Running` handle; a `Client` with `ask()` | the server a `try_fold` over lines; the client maps words to exchanges collected into one `Result` |
| `checksums.crs`: CRC-32 and Adler-32 of a few byte strings; one changed bit · 검사값 | a 256-entry table (`typedef u32 CrcTable[256];`), one lookup per byte | `Crc32` and `Adler32` implement the standard `Hasher`; the table in a `static LazyLock` | the table a `map` of `fold`s; both checksums folds over the bytes |
| `random_access.crs`: fixed-size records; `seek` to read record 3 and rewrite record 1 in place · 마음대로 읽고 쓰기 | `typedef u8 Record[16];`, `seek` then `read_exact` or `write_all`, as `fseek` in C | a `Score` that packs itself; a `ScoreFile` like an array on disk with `get` and `set` | pure pack and unpack; every record read as a map collected into one `Result` |
| `line_endings.crs`: a byte order mark, CRLF and LF mixed, a last line with no end; written back clean · 줄 끝 | one pass over the bytes, counting and cutting | a `TextFile` read once that keeps an `Ending` enum per line and writes itself back | `strip_prefix`, `split`, `strip_suffix`; counts as filters |
| `safe_save.crs`: a file replaced safely: write a temp file, flush it, rename it over the old one · 안전한 저장 | the three steps in order, the temp file in a `with` block | a `SafeFile` whose `save(text)` hides the steps; a `Folder` that removes itself on `Drop` | one chain of `Result`s; a failure stops it before the rename |

### `concurrency/` · 동시성

| task | `procedural/` | `object_oriented/` | `functional/` |
|---|---|---|---|
| `threads_channels.crs`: prime counts worked out on threads, sent back over a channel · 스레드와 채널 | four threads send over `mpsc`; main fills an array by worker number | a `Crew` splits the work into `Job`s, runs each on a thread, gathers `Done` results | workers mapped out of their numbers; results collected straight into a `BTreeMap` |
| `shared_counter.crs`: threads adding up into one total · 공유 카운터 | eight threads add into an `Arc<Mutex<…>>` total | a `Counter` of atomics adds through `&self`; scoped threads borrow it, no `Arc` | threads mapped and collected; `inspect` adds to the shared total, the joined counts are summed |
| `thread_pool.crs`: a pool of workers taking jobs from one queue · 스레드 풀 | four workers pull jobs from a locked `VecDeque`; results come back by channel, in order | a `ThreadPool` runs boxed tasks and waits for its workers on `Drop` | a locked iterator is the queue, `thread::scope` workers, a `BTreeMap` puts the order back |
| `pipeline.crs`: three threads joined by two channels · 파이프라인 | each thread ends when its channel closes | a `Pipeline` that grows with `then()` | stages in a `thread::scope`, functions from receiver to receiver |
| `parallel_sum.crs`: the squares up to a million added in four parts · 나눠 더하기 | four threads, joined in order | a `Job` of `Part`s that start and finish | ranges mapped to scoped threads, and to sums |
| `rw_cache.crs`: four readers and one writer sharing settings through a `RwLock` · 읽기와 쓰기 잠금 | an `Arc<RwLock<…>>`; each round joins its readers before the writer | a `Store` hides the lock; atomics count reads and writes through `&self` | each round a function; the writer's change a function from old settings to new |
| `bounded_queue.crs`: one producer, two consumers, a queue of at most three · 크기 제한 큐 | a `Mutex` and a `Condvar`; `while` loops around `wait` | a generic `BoundedQueue<T>` with `push` and `pop`; `Consumer` objects | `wait_while` says the waiting as a condition; a consumer is `from_fn` folded |
| `barrier.crs`: four workers fill a table, meet, then read each other's parts · 장벽 | `Arc<Barrier>` and a locked table; the leader says when all have met | a `Crew` with `fill`, `meet`, `read`; a table of atomics needs no lock | a worker folds over a list of step functions, meeting after each |
| `once.crs`: eight threads ask at once, the settings are made one time · 한 번만 | a `static OnceLock` and `get_or_init`; an atomic counts the runs | `Settings::get()` in front of a `static LazyLock`; a `Maker` counts itself | a `OnceLock` made in `main` and lent out; answers collected into a `BTreeSet` |
| `lock_order.crs`: four threads moving money between four locked accounts, with no deadlock · 잠금 순서 | always lock the lower-numbered account first | a `Bank` that alone locks its accounts, so the rule lives in one method; `Teller`s | each thread's plan is a pure function; the lock order is a sort of two numbers |
| `map_reduce.crs`: four parts of a text counted on four threads, then added up · 맵과 리듀스 | a `HashMap` per thread; main adds each into the total | a `WordCount` that threads make and that can `absorb` another | parts mapped to threads, maps folded together; ranking is a `BTreeSet` |
| `ping_pong.crs`: two threads taking turns, never mixing their lines · 핑퐁 | a ball sent back and forth over two channels | a `Table` with whose turn it is behind a `Mutex` and `Condvar`; `Player`s | each player a `take_while` over what it hears; turns counted as lengths |
| `parallel_sort.crs`: twenty numbers sorted in four parts on four threads, then merged · 병렬 정렬 | `chunks_mut` hands each scoped thread its own slice; main merges two at a time | a generic `ParallelSorter` for any `Ord + Copy + Send` type; a `Report` | merge sort whose halves run side by side; the merge a recursion over slice patterns |
| `job_counter.crs`: four threads take job numbers from one atomic counter, no queue, no lock · 일 번호 세기 | `fetch_add(1)` in a loop; a done-mark per job catches repeats | a `JobBoard` whose `take()` is one `fetch_add`, shared as `&JobBoard`; `Worker`s | each thread's jobs an iterator: `from_fn`, `take_while`, `map` |
| `timeouts.crs`: waiting with a limit: not yet, the answer, the worker gone · 시간 한도 | `recv_timeout` and one arm per outcome (`Timeout`, `Disconnected`) | a generic `Pending<T>` whose `check(limit)` answers a `Status` that shows itself | each wait a function from a limit to a line; `once_with` keeps the last one lazy |
| `philosophers.crs`: five dining philosophers, three meals each, no deadlock · 식사하는 철학자 | the lower-numbered fork first; both held in one `with` block | a `Table` whose `pick_up(seat)` gives a `Pair` of held forks, put back on drop | the fork order a pure function of the seat; meals counted by `map` and `sum` |
| `actor.crs`: one thread owns an account; others send it requests with reply channels; no lock anywhere · 액터 | a `Request` variant carrying its own reply `Sender`; one loop over the requests | an `AccountHandle` that looks like a plain object (`deposit`, `withdraw`, `balance`) and can be cloned | the actor is a `fold` over the stream of requests; each step a pure function |
| `semaphore.crs`: six jobs, at most two running at once · 세마포어 | a count of free permits behind a `Mutex`, a `Condvar` to sleep on | a `Semaphore` hands out a `Permit` that gives itself back on `Drop`; a `Gauge` | the permits are tokens in a `sync_channel(2)`: `recv` to take, `send` to give back |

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
compiler and prints what it read from its `sample.txt`: `cd parser/step04 && cargo +crust run`. Step 50 is the
parser inside the compiler (`compiler/rustc_crs`), less its bridge to rustc. The language tests build every step
and take a warning in one as a failure.
CRust 의 파서를 단계마다 끝난 모습 그대로 남겼습니다. 단계마다 지금 컴파일러로 빌드되는 크레이트이고, 제
`sample.txt`를 읽은 결과를 찍습니다. 50단계가 컴파일러 안(`compiler/rustc_crs`)에 들어 있는 파서입니다. 언어 시험이
단계마다 빌드하고, 경고가 하나라도 나면 실패로 칩니다.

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
| 43 | array types where a type stands, T[N] with the size after the type as C writes it (& and * bind first, &(u8[4]) is a reference to an array); [T; N] is an error with a fix; void as the empty pattern | 타입 자리의 배열 타입 T[N], 크기는 C 처럼 타입 뒤; [T; N] 은 오류; 빈 패턴 void |
| 44 | references in patterns, one rule each: &auto x holds a reference, * takes a shared one apart (*(u32 a, u32 b)), no pattern takes a mutable one apart; the old &(…) pattern is an error whose fix writes * | 패턴의 참조 규칙: &auto x 는 참조를 담고, * 는 공유 참조를 풀고, 가변 참조를 푸는 패턴은 없다 |
| 45 | while with patterns and conditions in any place, tried in the order written: while(at != start, Some(Cell before) = came_from[at]) | while 의 패턴과 조건은 어느 자리에나, 쓴 순서대로 |
| 46 | define, a macro whose bodies are CRust: define square($x:expr) { $x * $x }, several arms with => | define: 본문이 CRust 인 매크로, 갈래가 여럿이면 => |
| 47 | while with declarations beside its other items, arm guards that take values out (if (Ok(u32 n) = v.parse(), n > 3)), goto label(value) | while 의 선언 항목, 값을 꺼내는 갈래 가드, goto 라벨(값) |
| 48 | an array filled with one value where no type gives the length: {value, count}, and (T[N]){value} as C99's compound literal | 길이를 줄 타입이 없는 자리의 채운 배열: {값, 개수}, (T[N]){값} |
| 49 | automatic trait, hygienic define, emit in gen blocks; range patterns with one end (10.., ..=3); a macro call where a type or a pattern goes; with these every file of the compiler reads back | automatic trait, hygienic define, gen 블록의 emit, 한쪽 끝만 있는 범위 패턴; 컴파일러의 모든 파일이 다시 읽힌다 |
| 50 | is asks about a shape, in about values: numbers, characters and ranges alone after is are an error whose fix writes in (c in ['a'..='z', '_']) | is 는 모양, in 은 값: 숫자·문자·범위만 is 뒤에 오면 오류, 고친 모양은 in |
