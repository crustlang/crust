// 안쪽의 슬라이스 패턴과 let 체인 while · Slice patterns inside, and a while with a let chain
// 튜플이나 Some(…) 안에 든 슬라이스 패턴도, let 과 클로저 매개변수의 슬라이스 패턴도 Rust 처럼 그대로 쓰고 이름마다 auto 가 붙습니다. 조건에 let 이 섞인 while 은 매번 조건을 시험하는 loop 가 됩니다.
// A slice pattern inside a tuple or a Some(…), and the slice patterns of a let and of a closure parameter, are written as Rust writes them, every name marked with auto. A while whose test mixes in a let becomes a loop that tries the test each round.

fn describe(first: bool, names: &[&str]) -> String {
    match (first, names) {
        (true, [name, ..]) => format!("first {name}"),
        (false, [.., name]) => format!("last {name}"),
        _ => "none".to_string(),
    }
}

fn only(found: Option<&[u32]>) -> u32 {
    match found {
        Some([one]) => *one,
        _ => 0,
    }
}

fn main() {
    println!("{} / {}", describe(true, &["a", "b"]), describe(false, &["a", "b"]));
    println!("{} {}", only(Some(&[7])), only(Some(&[1, 2])));

    let [low, .., high] = [3, 5, 9];
    let sums: Vec<u32> = [1, 2, 3].array_windows::<2>().map(|&[a, b]| a + b).collect();
    println!("{low} {high} {sums:?}");

    let mut stack = vec![1, 2, 3];
    while stack.len() > 1 && let Some(top) = stack.pop() {
        println!("took {top}");
    }
}
