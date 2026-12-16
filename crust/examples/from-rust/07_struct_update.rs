// 구조체 업데이트 → 점 셋 ...base · Struct update, written with three dots
// Options { width: 120, ..base } 의 ..base 는 crust 에서 점 셋 ...base 로 씁니다. 점 둘(..)은 범위(0..n)와 기본값에 쓰기 때문입니다.
// 뜻은 Rust 와 같습니다. 적지 않은 필드만 base 에서 옮기거나 복사합니다.
// ..base in Options { width: 120, ..base } is written ...base in crust: two dots already mean a range (0..n) or the
// defaults. The meaning is Rust's: only the fields left out are moved or copied from base.

#[derive(Clone, Debug)]
struct Options {
    width: u32,
    height: u32,
    title: String,
}

fn main() {
    let base = Options { width: 80, height: 24, title: String::from("main") };
    let wide = Options { width: 120, ..base.clone() };
    println!("{:?}", wide);
    println!("{:?}", base);
}
