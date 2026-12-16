// 값을 내는 if · An if that gives a value
// 갈래에 문장이 있어도 if 는 c => a else b 로 남고, 문장이 있는 갈래는 값 블록이 됩니다. 그래서 rustc 가 두 갈래의 타입을 서로 맞춰 주고(빈 Box 와 Box<[u32]>), 조건에서 빌린 것은 갈래에 들어가기 전에 놓입니다.
// Even with statements in a branch, the if stays c => a else b, and that branch becomes a value block. So rustc still fits the two branches together (an empty Box and a Box<[u32]>), and what the condition borrows is let go before a branch starts.

use std::cell::RefCell;

fn chunks(n: usize) -> Box<[u32]> {
    let chunks = if n == 0 {
        Box::new([])
    } else {
        let mut all = vec![7u32; n].into_boxed_slice();
        all[0] = 1;
        all
    };
    chunks
}

fn main() {
    println!("{:?} {:?}", chunks(0), chunks(3));
    let seen = RefCell::new(Vec::from([1]));
    let added = if seen.borrow().contains(&2) {
        0
    } else {
        seen.borrow_mut().push(2);
        seen.borrow().len()
    };
    println!("{added} {:?}", seen.borrow());
}
