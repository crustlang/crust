// 속성이 붙은 문장 · A statement with an attribute
// #[allow(…)] 같은 속성이 붙은 if 는 문장입니다. 뒤의 코드도 그대로 실행됩니다. #[cfg(…)] 로 고르는 마지막 값과는 다릅니다.
// An if under #[allow(…)] is a statement, and what follows it still runs. It is not a last value picked by #[cfg(…)].

fn tally(words: &[&str], loud: bool) -> Vec<String> {
    let mut out = Vec::new();
    #[allow(clippy::collapsible_else_if)]
    if loud {
        out.push(String::from("LOUD"));
    } else {
        for word in words {
            out.push(word.to_string());
        }
    }
    if out.len() > 1 {
        out.push(String::from("many"));
    }
    out
}

fn width() -> usize {
    #[cfg(target_pointer_width = "64")]
    {
        8
    }
    #[cfg(not(target_pointer_width = "64"))]
    {
        4
    }
}

fn main() {
    println!("{:?}", tally(&["a", "b"], false));
    println!("{:?}", tally(&["a"], true));
    println!("{}", width());
}
