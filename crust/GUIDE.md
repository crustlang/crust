# CRust for an AI

This page is all an AI model needs to write CRust. Paste it into a conversation, or print it with `Crust guide`.
Every program below is built and run by the language tests, so what it shows is what the compiler takes.
The first line of each program, `// expect: a|b|c`, is what it prints, line by line.

CRust is Rust written the way C is written. It is a front end of rustc itself: a `.crs` file is parsed into rustc's own
tree, and from there on everything is Rust: the type check, the borrow check, the standard library, cargo, crates.
So the meaning of a program is Rust's. Only the way it is written changes.

- Files end in `.crs`. Build one with `rustc hello.crs`, or run it at once with `Crust hello.crs`.
- In a cargo crate, point the target at a `.crs` file (`path = "src/main.crs"`) and use cargo as always.
- `Crust convert file.rs` writes `file.crs`, and the other way round.

## The rules that never bend

1. **The type stands in front of the name**, everywhere a name is made: variables, parameters, fields, constants,
   names in patterns. `u32 count = 3;`, never `let count: u32 = 3;`.
2. **Every new name carries a mark**: its type, or `auto` when the compiler should work the type out. This holds
   in patterns too: `Some(u32 n)`, `Some(auto n)`, never a bare `Some(n)`.
3. **`mut` comes first**: `mut u32 total = 0;`, `mut auto list = Vec::new();`.
4. **A function gives its value with `return(value);`**. The last line of a block is never a value by itself.
   A function that gives nothing is `void`.
5. **Conditions stand in parentheses**: `if(a > b)`, `while(n < 10)`, `for(u32 n in 0..3)`, `switch(v)`.
6. **`=>` picks one of several, `->` flows on** (a closure's body, a function type's result).
7. **Nothing about references is hidden**: a name that holds a reference says so with `&` in its mark.

These Rust forms are errors in a `.crs` file: `let`, `fn`, `match`, `if let`, `while let`, a condition with no
parentheses (`if x > 0 {`, `for i in 0..3 {`), `|x| …`, `name: Type` (a parameter, a field, a declaration),
`Point { x: 1 }`, `[T; N]`, a value on the last line of a block, `Some(n)` with no mark, `&x` in a pattern.
The compiler's fix shows the CRust form for each of them, so read the `help:` lines of an error before trying again.

What is not listed on this page is written as in Rust: `use`, `mod`, `pub`, attributes, lifetimes, operators, `?`,
`as`, method calls, `impl` blocks, `unsafe`, `async`/`.await`, and every macro of the standard library.

## Declarations and functions

```crust
// expect: 3 items|total 5|6|hello, crust|13
const u32 LIMIT = 10;
typedef u32 Count;

void main() {
    // Type name = value;  auto when the compiler should work the type out;  mut when it changes.
    Count count = 3;
    &str label = "items";
    auto doubled = count * 2;
    mut u32 total = 0;

    total += count;
    total += 2;
    println!("{count} {label}");
    println!("total {total}");
    println!("{doubled}");
    greet("crust");
    println!("{add(larger(1, 3), LIMIT)}");
}

// The type a function gives stands in front of its name. Functions may come in any order.
u32 add(u32 a, u32 b) {
    return(a + b);
}

u32 larger(u32 a, u32 b) {
    if(a > b) { return(a); }

    return(b);
}

void greet(&str name) {
    println!("hello, {name}");
}
```

A format string takes whole expressions in its places: fields, indexes, method calls, arithmetic, and a
`:spec` after them (`{at.x}`, `{list.len()}`, `{a + b}`, `{area(&shape):.2}`). Write a call one way only: every
value in its place, or, when one of them cannot stand in a place (text in quotes, `is`, `in`, a one-line choice,
a closure, a `{value, count}` fill), all of them behind the string, or the value in a name of its own first.

## Structs, variants, traits, generics

```crust
// expect: 3 -4|moved to 4, -4|2.5|0.00|3.14|6.00|9|k|4.0 3.1|1 2 7
use std::fmt::Display;

// Fields are declarations: Type name;
struct Point {
    i32 x;
    i32 y;
}

// A tuple struct.
struct Meters(f64);

// enum has plain cases. variant is an enum whose cases carry values.
variant Shape {
    Dot,
    Circle(f64),
    Rect { f64 w; f64 h; },
}

impl Point {
    Point origin() {
        return(Point { x = 0, y = 0 });
    }

    void move_by(&mut self, i32 dx, i32 dy) {
        self.x += dx;
        self.y += dy;
    }

    String told(&self) {
        return(format!("{self.x}, {self.y}"));
    }
}

trait Area {
    f64 area(&self);

    String told(&self) {
        return(format!("{self.area():.1}"));
    }
}

struct Square(f64);
struct Circle(f64);

impl Area for Square {
    f64 area(&self) {
        return(self.0 * self.0);
    }
}

impl Area for Circle {
    f64 area(&self) {
        return(3.14 * self.0 * self.0);
    }
}

struct Pair<T> {
    T left;
    T right;
}

// What a type must have comes first, then its name: <PartialOrd + Copy T>, not <T: PartialOrd + Copy>.
impl<PartialOrd + Copy T> Pair<T> {
    T larger(&self) {
        return((self.left > self.right) => self.left else self.right);
    }
}

void main() {
    // A struct value: field = value.
    Point at = Point { x = 3, y = -4 };
    mut Point walker = Point::origin();

    println!("{at.x} {at.y}");
    walker.move_by(4, -4);
    println!("moved to {walker.told()}");

    Meters far = Meters(2.5);

    println!("{far.0}");

    for(Shape shape in [Shape::Dot, Shape::Circle(1.0), Shape::Rect { w = 2.0, h = 3.0 }]) {
        println!("{area(&shape):.2}");
    }

    Pair<char> letters = Pair { left = 'a', right = 'k' };

    println!("{largest(&[3, 9, 4])}");
    println!("{letters.larger()}");
    println!("{Square(2.0).told()} {Circle(1.0).told()}");
    println!("{joined(&[1, 2], 7)}");
}

f64 area(&Shape shape) {
    // shape is a reference, so what is taken out of it is a reference too, and says so: &f64 r.
    return(choose(shape) {
        Shape::Dot => 0.0,
        Shape::Circle(&f64 r) => 3.14 * r * r,
        Shape::Rect { &f64 w, &f64 h } => w * h,
    });
}

T largest<PartialOrd + Copy T>(&[T] items) {
    mut T best = items[0];

    for(&T item in items.iter()) {
        if(*item > best) { best = *item; }
    }

    return(best);
}

// where reads the same way: what it must have, then the name.
String joined<T, U>(&[T] items, U end) where Display T, Display U {
    mut String text = String::new();

    for(&T item in items.iter()) { text.push_str(&format!("{item} ")); }

    return(format!("{text}{end}"));
}
```

A copy of a struct with some fields changed takes three dots: `Server { debug = true, ...live }`.

## Choosing: if, the one-line choice, switch, choose, is, in

```crust
// expect: cold|-7: odd minus|12: even plus|says hi|stops at 3|0: none|4: few|15: round|200: many|3 steps ahead|true false|k: true false|7: false true
variant Command {
    Go(i32),
    Say { String text; },
    Stop,
}

void main() {
    i32 degrees = 3;

    if(degrees > 25) {
        println!("hot");
    } else if(degrees > 10) {
        println!("mild");
    } else {
        println!("cold");
    }

    // A choice in one line: condition => this else that. It is a value. Chains read left to right.
    for(i32 n in [-7, 12]) {
        &str parity = (n % 2 == 0) => "even" else "odd";
        &str sign = (n < 0) => "minus" else (n == 0) => "zero" else "plus";

        println!("{n}: {parity} {sign}");
    }

    // switch does work: every arm is a block. Names taken out of a case carry their mark.
    mut i32 at = 0;

    for(Command command in [Command::Go(3), Command::Say { text = String::from("hi") }, Command::Stop]) {
        switch(command) {
            Command::Go(i32 steps) => { at += steps; }
            Command::Say { String text } => { println!("says {text}"); }
            Command::Stop => { println!("stops at {at}"); }
        }
    }

    // choose picks a value: every arm is a value. It must cover every case, as Rust's match.
    for(u32 n in [0, 4, 15, 200]) {
        &str size = choose(n) {
            0 => "none",
            1..=9 => "few",
            10 | 15 | 20 => "round",
            auto big if big > 100 => "many",
            _ => "some",
        };

        println!("{n}: {size}");
    }

    // An arm that needs several lines is a block, and gives its value with yield.
    String told = choose(at) {
        0 => String::from("at the start"),
        auto place => {
            &str side = (place > 0) => "ahead" else "behind";

            yield format!("{place.abs()} steps {side}");
        }
    };

    println!("{told}");

    // is asks about a shape (and makes no name). in asks whether a value is one of a list or in a range.
    // ~in is "not in". Numbers, characters and ranges alone go with in, never with is.
    Command last = Command::Go(40);

    println!("{} {}", last is Command::Go(_), last is Command::Stop);

    for(char c in ['k', '7']) {
        bool letter = c in ['a'..='z', 'A'..='Z', '_'];
        bool digit = c in '0'..='9';

        println!("{c}: {letter} {digit}");
    }
}
```

## Loops

```crust
// expect: total 10|ana is 7|bo is 12|popped 4|odd 1|odd 3|odd 5|found at 1, 2|after the search
void main() {
    mut u32 total = 0;

    // for(Type name in something to walk through)
    for(u32 n in 1..=4) { total += n; }

    println!("total {total}");

    // Walking through references: each name says it holds one.
    Vec<(&str, u32)> ages = Vec::from([("ana", 7), ("bo", 12)]);

    for((&auto name, &auto age) in ages.iter()) { println!("{name} is {age}"); }

    // while can take a value out each time round, and test it; it stops when either fails.
    mut Vec<u32> stack = Vec::from([1, 2, 30, 4]);

    while(Some(u32 top) = stack.pop(), top < 10) { println!("popped {top}"); }

    // loop, break, continue as in Rust. n++ and n-- are statements.
    mut u32 n = 0;

    loop {
        n++;

        if(n % 2 == 0) { continue; }
        if(n > 5) { break; }

        println!("odd {n}");
    }

    // goto leaves a block, forward only. The label stands right after the block it leaves.
    {
        for(u32 row in 0..3) {
            for(u32 column in 0..3) {
                if(row * column == 2) {
                    println!("found at {row}, {column}");
                    goto found;
                }
            }
        }

        println!("not found");
    } found:

    println!("after the search");
}
```

## Values that may be missing: require, with, ?

```crust
// expect: bo is at 1|nobody: not here|8080|0|bad port eighty: invalid digit found in string|1|Ok(5)|true|name: crust|done|done|width is 40|skipped height=x|skipped depth|30|no number: invalid digit found in string
void main() {
    Vec<&str> names = Vec::from(["ana", "bo", "cy"]);

    for(&str who in ["bo", "nobody"]) {
        switch(position_of(&names, who)) {
            Some(usize at) => { println!("{who} is at {at}"); }
            None => { println!("{who}: not here"); }
        }
    }

    for(&str line in ["port=8080", "host=local", "port=eighty"]) { println!("{port_of(line)}"); }

    println!("{:?}", sum("2", "3"));
    println!("{}", sum("2", "x").is_err());
    show(Some(String::from("crust")));
    show(None);

    // with takes values out and tests them, in order; the block runs when every item holds, else the else block.
    for(&str line in ["width=40", "height=x", "depth"]) {
        with (Some((&str key, &str text)) = line.split_once('='), key == "width", Ok(u32 size) = text.parse::<u32>()) {
            println!("width is {size}");
        } else {
            println!("skipped {line}");
        }
    }

    // with also keeps plain names inside one block.
    with (u32 a = 10, u32 b = a * 2) {
        println!("{a + b}");
    }

    // catch gets the error of an Ok that did not hold.
    with (Ok(u32 n) = "12a".parse::<u32>()) {
        println!("number {n}");
    } catch(auto error) {
        println!("no number: {error}");
    }
}

Option<usize> position_of(&[&str] names, &str wanted) {
    for((usize at, &auto name) in names.iter().enumerate()) {
        if(*name == wanted) { return(Some(at)); }
    }

    return(None);
}

u16 port_of(&str line) {
    // require takes the value out of an Option or a Result and goes on with it; the else block must leave.
    require &str text = line.strip_prefix("port=") else {
        return(0);
    }

    // catch is the else of a Result: it gets the error.
    require u16 port = text.parse::<u16>() catch(auto error) {
        println!("bad port {text}: {error}");

        return(1);
    }

    return(port);
}

// ? hands an error back to the caller, as in Rust.
Result<u32, std::num::ParseIntError> sum(&str a, &str b) {
    return(Ok(a.parse::<u32>()? + b.parse::<u32>()?));
}

void show(Option<String> name) {
    // With a block and no else, the block runs only when the value is there.
    require String found = name {
        println!("name: {found}");
    }

    println!("done");
}
```

## References: taking and borrowing

```crust
// expect: crust has 5 letters|hello!|4|apple|borrowed crust|still here: crust!|taken crust!|ana 7|bo 12|10|ana 7
void main() {
    String name = String::from("crust");
    mut String text = String::from("hello");

    // A reference type is written in front of the name like any type: &String, &mut String, &str, &[T].
    println!("{name} has {length_of(&name)} letters");
    shout(&mut text);
    println!("{text}");

    mut Vec<u32> list = Vec::from([1, 2, 3]);
    &mut Vec<u32> writer = &mut list;

    writer.push(4);
    println!("{list.len()}");

    &str fruit = longer("apple", "fig");

    println!("{fruit}");

    mut Option<String> found = Some(String::from("crust"));

    // Looking at a value through a reference: the names inside are references, and their mark says so.
    switch(&found) {
        Some(&auto inner) => { println!("borrowed {inner}"); }
        None => {}
    }

    switch(&mut found) {
        Some(&mut auto inner) => { inner.push('!'); }
        None => {}
    }

    with (Some(&String inner) = &found) { println!("still here: {inner}"); }

    // Looking at the value itself takes what is inside: no & in the mark.
    switch(found) {
        Some(auto inner) => { println!("taken {inner}"); }
        None => {}
    }

    Vec<(String, u32)> scores = Vec::from([(String::from("ana"), 7), (String::from("bo"), 12)]);

    for((&String who, &u32 score) in scores.iter()) { println!("{who} {score}"); }

    // * in front of a pattern takes a shared reference apart: the names hold the values (they must be Copy).
    Vec<(u32, u32)> points = Vec::from([(1, 2), (3, 4)]);
    u32 total = points.iter().map((*(u32 x, u32 y)) -> x + y).sum();

    println!("{total}");

    // A declaration can take a value apart too.
    (&auto first, &auto points_of_first) = &scores[0];

    println!("{first} {points_of_first}");
}

usize length_of(&String text) {
    return(text.len());
}

void shout(&mut String text) {
    text.push('!');
}

// Lifetimes are Rust's: the list comes after the function's name.
&'a str longer<'a>(&'a str a, &'a str b) {
    return((a.len() >= b.len()) => a else b);
}
```

## Arrays and text

```crust
// expect: 4 5 6|2 3|after push 4|sum 15|[9, 9, 9, 9]|[255, 255, 255]|sum 17|first 1|hello, crust|C:\new\table "as it is"|select '$$' from t
// A size stands after the name, as in C. In a type alone it stands after the type: u8[4], Vec<u8[2]>.
const u32 PRIMES[4] = [2, 3, 5, 7];

void main() {
    u8 buf[4] = {0};                            // every item 0: the length comes from the declaration
    u32 odd[3] = [1, 3, 5];                     // the items one by one
    u8 grid[2][3] = [[1, 2, 3], [4, 5, 6]];     // two rows of three

    println!("{buf.len()} {odd[2]} {grid[1][2]}");

    Vec<u8[2]> pairs = Vec::from([[1, 2], [3, 4]]);
    mut Vec<u32> numbers = Vec::from([1, 2, 3]);

    println!("{pairs.len()} {pairs[1][0]}");
    numbers.push(9);
    println!("after push {numbers.len()}");

    // Where no declaration gives the length: {value, count}, or the type in parentheses as C99 writes it.
    u32 fives = sum(&{5, 3});

    println!("sum {fives}");
    println!("{blank():?}");

    auto full = (u8[3]){255};

    println!("{full:?}");
    println!("sum {sum(&PRIMES)}");
    println!("first {first_of(odd)}");

    // Text is Rust's: String owns its letters, &str borrows them.
    mut String greeting = String::from("hello");

    greeting.push_str(", crust");
    println!("{greeting}");

    // Text taken as it stands, with no escapes, between $$ … $$ or $tag$ … $tag$.
    &str path = $$C:\new\table "as it is"$$;
    &str query = $sql$select '$$' from t$sql$;

    println!("{path}");
    println!("{query}");
}

u32 sum(&[u32] items) {
    mut u32 total = 0;

    for(&u32 item in items.iter()) { total += *item; }

    return(total);
}

u32 first_of(u32 row[3]) {
    return(row[0]);
}

u8[4] blank() {
    return({9, 4});
}
```

## Closures, macros, blocks that give a value

```crust
// expect: 42 [2, 4, 6]|0 5 9|2|15|7|9|2 1|10|ababab|8|4|few
// define is a macro whose body is CRust. One arm needs no arrow; several arms pick with =>.
define square($x:expr) { $x * $x }

define swap($a:ident, $b:ident) {
    auto held = $a;

    $a = $b;
    $b = held;
}

define sum {
    ($x:expr) => { $x };
    ($x:expr, $( $rest:expr ),+) => { $x + sum!($( $rest ),+) };
}

define repeat($n:expr, $body:block) {
    for(usize _ in 0..$n) { $body; }
}

void main() {
    // A closure: (parameters) -> body. Every parameter carries its mark.
    auto double = (u32 n) -> n * 2;
    Vec<u32> evens = (1..=6).filter((&auto n) -> n % 2 == 0).collect();

    println!("{double(21)} {evens:?}");

    // With a block as its body it returns as a function does; the type it gives may stand in front.
    auto clamp = i32 (i32 n) -> {
        if(n < 0) { return(0); }
        if(n > 9) { return(9); }

        return(n);
    };

    println!("{clamp(-3)} {clamp(5)} {clamp(40)}");

    mut u32 calls = 0;
    mut auto count = () -> { calls += 1; };

    count();
    count();
    println!("{calls}");

    auto add_ten = adder(10);

    u32 stepped = twice((u32 n) -> n + 3, 1);

    println!("{add_ten(5)}");
    println!("{stepped}");

    println!("{}", square!(1 + 2));

    mut u32 a = 1;
    mut u32 b = 2;

    swap!(a, b);
    println!("{a} {b}");
    println!("{}", sum!(1, 2, 3, 4));

    mut String line = String::new();

    repeat!(3, { line.push_str("ab"); });
    println!("{line}");

    // A block gives a value only with yield, in an unsafe block or in an arm of choose.
    Vec<u32> list = Vec::from([4, 8, 15, 16]);
    *const u32 first = list.as_ptr();
    u32 second = unsafe { yield *first.add(1); };

    println!("{second}");

    // A one-line choice may end in a block that yields.
    u32 half = list.is_empty() => 0 else {
        usize length = list.len();

        yield (length / 2) as u32 * 2;
    };

    println!("{half}");
    println!("{size_of(7)}");
}

// A function that gives a closure, and one that takes one.
impl Fn(u32) -> u32 adder(u32 by) {
    return(move (u32 n) -> n + by);
}

u32 twice<Fn(u32) -> u32 F>(F step, u32 start) {
    return(step(step(start)));
}

// goto label(value) leaves an arm's block with that value; the label stands after the block.
&'static str size_of(u32 n) {
    return(choose(n) {
        auto found => {
            if(found == 0) { goto arm("none"); }
            if(found < 10) { goto arm("few"); }

            yield "many";
        } arm:
    });
}
```

## Before you hand code over

- No `let`, `fn`, `match`, `if let`, `|x|`, `name: Type`, `[T; N]` anywhere outside a macro call's arguments.
- Every function body ends in `return(value);` unless it is `void`. No value on a last line.
- Every name in a pattern has a mark: `Some(u32 n)`, `Ok(auto v)`, `(&auto a, &auto b)`.
- When the value looked at is a reference (`switch(&v)`, `.iter()`), the names inside are marked `&auto x` or
  `&Type x`. The compiler warns "becomes a reference" where a mark is missing its `&`.
- `switch` arms are blocks `{ … }`; `choose` arms are values, or blocks that `yield`.
- `is` with a shape (`v is Some(_)`), `in` with numbers, characters and ranges (`n in 0..=9`).
- Struct values use `=`: `Point { x = 1, y = 2 }`. Struct fields are `Type name;`.
- Generic bounds come first: `<Clone T>`, `where Display T`.
- A format call is written one way: all values in the places, or all behind the string.
- Comments, `use` lines, attributes, the standard library and crates are exactly Rust's.

When unsure how a Rust form is written in CRust, write it in Rust and run `Crust convert file.rs`.
