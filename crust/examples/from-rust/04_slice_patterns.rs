// 슬라이스 패턴 → 이름마다 auto · Slice patterns keep their shape, every name marked
// [first, .., last] 같은 슬라이스 패턴은 Rust 처럼 씁니다. 다른 패턴처럼 새 이름마다 auto 가 붙어서 [auto first, .., auto last] 가 됩니다. 이름에 표시가 있으니 인덱스로 읽히지 않습니다.
// Slice patterns such as [first, .., last] are written as Rust writes them. As in any pattern, every new name carries auto: [auto first, .., auto last]. With the names marked it never reads as an index.

fn ends(list: &[u32]) -> String {
    match list {
        [] => String::from("empty"),
        [one] => format!("only {one}"),
        [first, .., last] => format!("{first} .. {last}"),
    }
}

fn main() {
    println!("{}", ends(&[]));
    println!("{}", ends(&[7]));
    println!("{}", ends(&[1, 2, 3]));
}
