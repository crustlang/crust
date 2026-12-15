// 계산 순서와 갈래 빠져나가기 · The order of work, and leaving an arm
// 배열 안의 블록처럼 먼저 꺼내 계산해야 하는 값이 있으면, 그 앞의 값들도 순서대로 먼저 계산합니다. 그래서 10, 11 이 12 보다 먼저 만들어집니다. 본문이 빈 갈래도 match 를 빠져나갑니다.
// When a value in an array has to be worked out first, the ones before it are worked out first too, in order, so 10 and 11 are still made before 12. An arm with an empty body still leaves the match.

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    loop {
        let _all = [Loud(10), Loud(11), { Loud(12); break; }];
    }

    let report = |list: &[u32]| match list {
        [first, ..] if *first > 10 => {}
        _ => println!("small or empty"),
    };
    report(&[20, 1]);
    report(&[]);
}
