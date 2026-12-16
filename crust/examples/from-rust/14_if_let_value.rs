// 값을 내는 if let · An if let that gives a value
// 값을 내는 if let 은 값 블록 안의 with 체인이 됩니다. 갈래마다 yield 로 값을 내고, rustc 에는 원래의 if let 그대로 넘어갑니다. 그래서 두 갈래의 타입이 서로 맞춰집니다(&PathBuf 와 &Path).
// An if let that gives a value becomes a with chain in a value block, each branch giving its value with yield. rustc gets the very if let back, so the two branches are fitted together (&PathBuf and &Path).

use std::path::{Path, PathBuf};

fn folder(given: &Option<PathBuf>) -> &Path {
    let found = if let Some(dir) = given {
        dir
    } else {
        Path::new(".")
    };
    found
}

fn size(text: &str) -> usize {
    let n = if let Ok(n) = text.parse::<usize>() {
        n * 2
    } else if let Some(first) = text.chars().next() {
        first as usize
    } else {
        return 0;
    };
    n
}

fn main() {
    println!("{} {}", folder(&Some(PathBuf::from("/tmp"))).display(), folder(&None).display());
    println!("{} {} {}", size("21"), size("A"), size(""));
}
