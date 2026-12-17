// 가변 참조를 푸는 패턴 · Patterns that take a mutable reference apart
// CRust 에는 가변 참조를 푸는 패턴이 없습니다. let, if let, match 의 &mut P 는 값 쪽에 * 를 붙여 P = *값 으로 씁니다. 클로저와 for 의 &mut P 는 참조를 taken 으로 통째로 받고, 몸통 첫머리에서 P = *taken 으로 풉니다.
// CRust has no pattern that takes a mutable reference apart. The &mut P of a let, an if let or a match is written P = *value, with the * on the value. The &mut P of a closure or a for takes the reference whole as taken, and the body begins with P = *taken.

#[derive(Clone, Copy, Debug)]
enum Op { Imm(u32), Ind(u32) }

struct S { a: u32, b: Vec<u32> }

fn main() {
    let mut pair = (1u32, 2u32);
    let r = &mut pair;
    let &mut (x, y) = r;
    println!("{x} {y}");

    let mut op = if pair.0 > 5 { Op::Ind(1) } else { Op::Imm(3) };
    let o = &mut op;
    if let &mut Op::Imm(v) = o {
        println!("imm {v}");
    }
    let n = match o {
        &mut Op::Imm(v) => v,
        &mut Op::Ind(v) => v + 1,
    };
    println!("{n}");

    let mut items = vec![(1u32, 'a'), (2, 'b')];
    items.retain_mut(|&mut (k, _)| k > 1);
    let mut nums = vec![3u32, 4];
    for &mut n in nums.iter_mut() {
        println!("{n}");
    }
    nums.iter_mut().for_each(|&mut n| println!("{n}"));

    let mut s = S { a: 1, b: vec![2] };
    let &mut S { a, ref mut b } = &mut s;
    b.push(a);
    println!("{:?} {items:?}", s.b);
}
