// 같은 값으로 채운 배열 · An array filled with one value
// Rust 의 [값; 개수] 는 {값, 개수} 가 됩니다. 선언처럼 타입이 길이를 주는 자리에서는 {값} 만 씁니다.
// Rust [value; count] becomes {value, count}. Where a type gives the length, as in a declaration, {value} alone is enough.

fn total(bytes: &[u8]) -> u32 {
    bytes.iter().map(|b| *b as u32).sum()
}

fn slots(open: bool) -> [Option<u8>; 3] {
    match open {
        true => [Some(0); 3],
        false => [None; 3],
    }
}

fn main() {
    let buf: [u8; 4] = [0; 4];
    let sum = total(&[2; 5]);
    println!("{} {}", buf.len(), sum);
    println!("{:?} {:?}", slots(true), slots(false));
    let rows = (0..3).map(|n| [n; 2]).collect::<Vec<_>>();
    println!("{:?}", rows);
    let mut text = [b'-'; 6];
    text[0] = b'>';
    println!("{}", String::from_utf8_lossy(&text));
    let grid = [[1u8; 2]; 2];
    println!("{:?}", grid);
}
