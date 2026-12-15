// 키워드와 같은 이름 → r# · Names spelled like keywords take r#
// switch, choose, with 처럼 crust 의 키워드와 같은 글자인 Rust 이름은 r#switch 처럼 씁니다. Rust 의 r#type 과 같은 방식입니다.
// Rust names spelled like crust keywords (switch, choose, with) are written r#switch, the same way Rust writes r#type.

struct Query {
    switch: bool,
    choose: u32,
}

fn with(a: u32, b: u32) -> u32 {
    a * 10 + b
}

fn main() {
    let query = Query { switch: true, choose: 3 };
    println!("{} {} {}", query.switch, query.choose, with(4, 2));
}
