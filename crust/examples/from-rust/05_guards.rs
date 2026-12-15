// 가드 · Guards
// 갈래 뒤의 if 조건(가드)은 그대로 씁니다. 조건이 틀리면 다음 갈래로 넘어갑니다.
// Ok(auto n) if n >= 90 처럼 이름을 만든 뒤에 조건을 봅니다.
// A guard after an arm stays as it is; when it fails, the next arm is tried.
// The name is made first, Ok(auto n), and then the condition looks at it.

fn grade(score: Result<u32, String>) -> String {
    match score {
        Ok(n) if n >= 90 => String::from("A"),
        Ok(n) if n >= 70 => format!("B ({n})"),
        Ok(_) => String::from("C"),
        Err(message) => message,
    }
}

fn main() {
    println!("{}", grade(Ok(95)));
    println!("{}", grade(Ok(75)));
    println!("{}", grade(Ok(10)));
    println!("{}", grade(Err(String::from("absent"))));
}
