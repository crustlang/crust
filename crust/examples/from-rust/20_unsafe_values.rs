// An unsafe block that gives a value stays where it stands: in a condition, among the arguments of a call, on
// either side of an operator. Only the one a statement begins with gets parentheses around it.
// 값을 내는 unsafe 블록은 제자리에 남는다. 조건, 호출의 인자, 연산자의 양쪽 어디든. 문장 맨 앞의 것만 괄호를 친다.
use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn abs(value: i32) -> i32;
    fn strlen(text: *const c_char) -> usize;
}

fn add(left: i32, right: i32) -> i32 {
    left + right
}

fn far(value: i32) -> bool {
    if unsafe { abs(value) } > 10 {
        return true;
    }
    false
}

fn steps(start: i32) -> i32 {
    let mut value = start;
    let mut count = 0;
    while unsafe { abs(value) } != 0 {
        value -= value.signum();
        count += 1;
    }
    count
}

fn kind(value: i32) -> &'static str {
    match unsafe { abs(value) } {
        0 => "zero",
        1 => "one",
        _ => "many",
    }
}

fn longer(left: &CStr, right: &CStr) -> bool {
    !left.is_empty() && unsafe { strlen(left.as_ptr()) } > unsafe { strlen(right.as_ptr()) }
}

fn main() {
    let mut number = -4;
    let place: *mut i32 = &mut number;
    let total = add(unsafe { abs(-2) }, 3) + unsafe { abs(-5) };

    unsafe { &mut *place }.clone_from(&-7);
    println!("{} {} {} {}", far(-12), far(3), steps(-3), kind(-1));
    println!("{} {} {}", total, number, longer(c"crust", c"rust"));
}
