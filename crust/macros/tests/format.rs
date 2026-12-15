use xen_macros::xformat;

struct Stats {
    hp: u32,
    mp: u32,
}

struct Player {
    name: String,
    stats: Stats,
}

impl Player {
    fn status(&self) -> String {
        return xformat!(
            "{self.name}: HP={self.stats.hp}, MP={self.stats.mp}"
        );
    }
}

#[test]
fn test_xformat() {
    let player = Player {
        name: String::from("chaosXen"),
        stats: Stats {
            hp: 100,
            mp: 50,
        },
    };

    let text = "Hello World!";
    let number = 255;

    // Test field access.
    let result = xformat!("{player.name} says: {text}");
    println!("[Field Access] {result}");
    assert_eq!(result, "chaosXen says: Hello World!");

    // Test nested field access through self.
    let result = player.status();
    println!("[Nested Field] {result}");
    assert_eq!(result, "chaosXen: HP=100, MP=50");

    // Test numeric padding.
    let result = xformat!("{player.stats.mp:04}");
    println!("[Zero Padding] {result}");
    assert_eq!(result, "0050");

    // Test hexadecimal formatting.
    let result = xformat!("{number:02X}");
    println!("[Hexadecimal] 0x{result}");
    assert_eq!(result, "FF");

    // Test escaped braces.
    let result = xformat!("{{{player.name}}}");
    println!("[Escaped Braces] {result}");
    assert_eq!(result, "{chaosXen}");

    // Test plain text.
    let result = xformat!("Hello World");
    println!("[Plain Text] {result}");
    assert_eq!(result, "Hello World");
}

#[test]
fn test_xformat_more() {
    let player = Player {
        name: String::from("chaosXen"),
        stats: Stats {
            hp: 100,
            mp: 50,
        },
    };

    let v = vec![10, 20];
    let names = ["xen", "bob"];

    // Test a path with ::, which must not be taken for a format spec.
    let result = xformat!("{i32::MAX}");
    assert_eq!(result, "2147483647");

    // Test a path with a spec after it.
    let result = xformat!("{u8::MAX:04}");
    assert_eq!(result, "0255");

    // Test indexing, also with a field after it.
    let result = xformat!("{v[1]} {names[0]}");
    assert_eq!(result, "20 xen");

    // Test method calls, with and without arguments.
    let result = xformat!("{player.name.len()} {player.name.to_uppercase()}");
    assert_eq!(result, "8 CHAOSXEN");

    // Test a method argument holding a colon and a closing brace.
    let result = xformat!(r#"{names.join(": }")}"#);
    assert_eq!(result, "xen: }bob");

    // Test the debug format.
    let result = xformat!("{v:?}");
    assert_eq!(result, "[10, 20]");

    // Test a spec after a method call.
    let result = xformat!("[{player.stats.hp.to_string():>5}]");
    assert_eq!(result, "[  100]");

    // Test Korean text around a placeholder.
    let result = xformat!("{player.name}님 안녕하세요");
    assert_eq!(result, "chaosXen님 안녕하세요");
}
