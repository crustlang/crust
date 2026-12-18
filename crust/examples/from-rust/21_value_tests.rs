// A test with `if let` that takes nothing out. When the pattern is plain values (numbers, characters, ranges),
// CRust asks with `in`; when it is a shape, with `is`.

fn kind(c: char) -> &'static str {
    if let 'a'..='z' | 'A'..='Z' | '_' = c {
        return "letter";
    }
    if let '0'..='9' = c {
        return "digit";
    }
    "other"
}

fn main() {
    let n: i32 = -2;
    let found: Option<u32> = Some(4);

    println!("{} {} {}", kind('k'), kind('7'), kind('+'));
    if let -3 | -2 | -1 = n {
        println!("just under zero");
    }
    if let 7 = n {
        println!("seven");
    }
    if let Some(1..=9) = found {
        println!("a small one inside");
    }
}
