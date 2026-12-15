use xen_macros::{xeprint, xeprintln, xprint, xprintln};

#[derive(Debug)]
enum Kind {
    Name,
}

struct Token {
    kind: Kind,
    line: u32,
    column: u32,
}

// The print macros take the same placeholders as xformat!: fields, formats, and plain names.
// 출력 매크로들은 xformat!과 같은 자리 표시를 받는다: 필드, 서식, 그냥 이름.
#[test]
fn test_xprint() {
    let token = Token { kind: Kind::Name, line: 1, column: 17 };
    let text = "hp";

    xprintln!("{token.line}:{token.column}\t{token.kind:?}\t{text}");
    xprint!("{token.line:03} ");
    xprintln!("");
    xeprint!("{token.kind:?} ");
    xeprintln!("{text} {{braces}}");
}
