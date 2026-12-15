// 구조체 업데이트 → 복사와 대입 · Struct update becomes a copy and assignments
// Options { width: 120, ..base } 의 ..base 는 crust 에 없습니다. .. 은 이미 범위(0..n)를 뜻하기 때문입니다.
// 변환기는 복사본을 만들고 바뀌는 필드만 대입합니다.
// ..base in Options { width: 120, ..base } is not in crust: .. already means a range (0..n).
// The converter makes a copy and assigns only the fields that change.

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
