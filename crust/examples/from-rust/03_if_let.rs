// if let 과 let else → require · if let and let else become require
// Option 이나 Result 에서 값을 꺼내는 if let 과 let ... else 는 require 하나로 씁니다.
// require auto x = v { ... } 는 꺼냈을 때만 블록을 돌고, require ... else { ... } 는 못 꺼내면 else 로 갑니다.
// if let and let ... else, which take a value out of an Option or a Result, are both written with require.
// require auto x = v { ... } runs the block only when the value is there; require ... else { ... } goes to else when it is not.

fn first_word(text: &str) -> Option<&str> {
    let word = text.split_whitespace().next()?;
    Some(word)
}

fn parse_age(text: &str) -> u32 {
    let Ok(age) = text.trim().parse::<u32>() else {
        return 0;
    };
    age
}

fn main() {
    if let Some(word) = first_word("hello crust") {
        println!("first: {word}");
    }
    println!("{} {}", parse_age(" 42 "), parse_age("forty"));
}
