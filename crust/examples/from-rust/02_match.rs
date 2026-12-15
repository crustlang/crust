// match → choose 와 switch · match becomes choose and switch
// Rust 의 match 는 값을 내기도 하고 일만 하기도 합니다. crust 는 둘을 나눕니다: 값을 내면 choose, 일만 하면 switch.
// 패턴에서 새로 생기는 이름에는 auto 가 붙습니다. 데이터를 품은 enum 은 variant 입니다.
// Rust's match both gives values and only does work. crust splits the two: choose gives a value, switch does work.
// A name made in a pattern carries auto. An enum that holds data is a variant.

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Empty,
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.0 * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Empty => 0.0,
    }
}

fn describe(shape: &Shape) {
    match shape {
        Shape::Circle(r) => println!("circle {r}"),
        Shape::Rect { w, h } => {
            println!("rect {w} x {h}");
        }
        Shape::Empty => {}
    }
}

fn main() {
    let shapes = [Shape::Circle(2.0), Shape::Rect { w: 3.0, h: 4.0 }, Shape::Empty];
    for shape in &shapes {
        describe(shape);
        println!("{}", area(shape));
    }
}
