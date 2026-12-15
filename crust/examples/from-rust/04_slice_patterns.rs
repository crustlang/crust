// 슬라이스 패턴 → 길이 검사와 인덱스 · Slice patterns become length checks and indexing
// [first, .., last] 같은 슬라이스 패턴은 crust 에 없습니다. C 눈에는 [ ] 가 인덱스로 읽히고, 길이 검사가 숨어 있기 때문입니다.
// 변환기는 len() 검사와 list[0], list[list.len() - 1] 로 풀어 씁니다.
// Slice patterns such as [first, .., last] are not in crust: to a C eye [ ] reads as an index, and the length check hides.
// The converter writes them out as len() checks and list[0], list[list.len() - 1].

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
