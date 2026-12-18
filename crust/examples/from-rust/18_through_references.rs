// 참조를 거치는 패턴 · Patterns that go through a reference
// Rust 의 Some(&mut (ref mut a, ref mut b)) 는 CRust 에 그 형태가 없어서, &mut 를 떼고 이름이 참조를 거쳐 들어오게 씁니다. 값을 쓰지 않는 loop 의 break 값은 문장으로 풉니다.
// Rust Some(&mut (ref mut a, ref mut b)) has no CRust form: the &mut goes and the names come through the reference. A break value of a loop nobody reads becomes a statement.

fn merge(runs: &mut Vec<(u32, u32)>, start: u32, end: u32) {
    match runs.last_mut() {
        Some(&mut (ref mut _from, ref mut to)) if *to == start => {
            *to = end;
        }
        _ => runs.push((start, end)),
    }
}

fn drain(jobs: &mut Vec<u32>, log: &mut Vec<String>) {
    loop {
        match jobs.pop() {
            Some(job) => break log.push(format!("ran {job}")),
            None => {
                log.push(String::from("empty"));
                return;
            }
        }
    }
}

fn main() {
    let mut runs = Vec::new();
    merge(&mut runs, 0, 3);
    merge(&mut runs, 3, 7);
    merge(&mut runs, 9, 10);
    println!("{:?}", runs);
    let mut log = Vec::new();
    drain(&mut vec![4, 5], &mut log);
    drain(&mut Vec::new(), &mut log);
    println!("{}", log.join(", "));
}
