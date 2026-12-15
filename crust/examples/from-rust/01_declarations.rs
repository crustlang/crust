// 선언 · Declarations
// Rust 의 let x: T 는 C 처럼 타입을 앞에 써서 T x 가 됩니다. 타입을 적지 않던 let 은 auto, let mut 은 mut auto 입니다.
// 함수도 반환 타입이 앞에 오고, 끝에 남은 값은 return( ) 으로 돌려줍니다.
// let x: T becomes T x, the type in front as in C. A let with no type is auto, let mut is mut auto.
// A function's return type comes first too, and the value left at the end goes back with return( ).

struct Point {
    x: i32,
    y: i32,
}

fn distance(a: &Point, b: &Point) -> i32 {
    let dx = (a.x - b.x).abs();
    let dy = (a.y - b.y).abs();
    dx + dy
}

fn main() {
    let start = Point { x: 1, y: 2 };
    let mut end = Point { x: 4, y: 6 };
    end.x += 1;
    let total: i32 = distance(&start, &end);
    println!("{total}");
}
