// 값이 없는 갈래 · Arms that give no value
// 대입과 for 는 값을 내지 않습니다. Rust 의 match 갈래나 if 갈래에 그것들이 오면 CRust 는 switch 와 문장으로 씁니다.
// An assignment or a for gives no value. When a Rust match arm or if branch is one, CRust writes a switch and statements.
use std::fmt::Write;

fn first_even(list: &[u32]) -> Option<u32> {
    let mut found = None;
    list.iter().for_each(|n| match n % 2 {
        0 if found.is_none() => found = Some(*n),
        _ => {}
    });
    found
}

fn tally(words: &[&str], loud: bool) -> String {
    let mut out = String::new();
    if loud {
        out += "LOUD";
    } else {
        for word in words {
            out += word;
        }
    }
    out
}

fn label(n: u32) -> String {
    let mut text = String::new();
    match n {
        0 => write!(text, "zero"),
        _ => write!(text, "{n}"),
    }
    .unwrap();
    text
}

fn main() {
    println!("{:?}", first_even(&[3, 8, 6]));
    println!("{} {}", tally(&["a", "b"], false), tally(&["a"], true));
    let mut count = 0;
    for n in [1, 2, 3] {
        match n {
            2 => {
                count += 10;
            }
            _ => count += 1,
        }
    }
    println!("{count} {} {}", label(0), label(7));
}
