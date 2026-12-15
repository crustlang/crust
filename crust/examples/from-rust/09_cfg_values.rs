// #[cfg] 로 고르는 값 · Values picked by #[cfg]
// 함수 끝에서 #[cfg] 로 고르는 블록은 저마다 return 을 받습니다. 구조체 값의 필드에 붙은 #[cfg] 는 그대로 남습니다.
// Blocks at the end of a function that #[cfg] picks from each get their own return; a #[cfg] on a field of a struct value stays.

struct Cursor {
    at: usize,
    #[cfg(debug_assertions)]
    last: char,
}

impl Cursor {
    fn new() -> Cursor {
        Cursor {
            at: 0,
            #[cfg(debug_assertions)]
            last: '\0',
        }
    }

    fn bump(&mut self, c: char) {
        self.at += 1;
        #[cfg(debug_assertions)]
        {
            self.last = c;
        }
    }

    fn last(&self) -> char {
        #[cfg(debug_assertions)]
        {
            self.last
        }
        #[cfg(not(debug_assertions))]
        {
            '?'
        }
    }
}

fn main() {
    let mut cursor = Cursor::new();
    for c in "crust".chars() {
        cursor.bump(c);
    }
    println!("{} {}", cursor.at, cursor.last());
}
