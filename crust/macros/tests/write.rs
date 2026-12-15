use xen_macros::{xline, xprompt, xwrite, xwriteln};

struct Player {
    name: String,
    room: usize,
}

// Writes through a &mut Vec<u8>, the way xenMud hands its out buffer around.
fn say(player: &Player, text: &str, out: &mut Vec<u8>) {
    xwrite!(out, "{player.name} says: {text}\r\n");
}

#[test]
fn test_xwrite() {
    let player = Player {
        name: String::from("xen"),
        room: 3,
    };

    // Test writing into a Vec<u8> owned here.
    let mut out: Vec<u8> = Vec::new();
    xwrite!(out, "You can't go that way.\r\n");
    xwrite!(out, "Room {player.room:02}\r\n");
    assert_eq!(out, b"You can't go that way.\r\nRoom 03\r\n");

    // Test writing through a &mut Vec<u8> inside a function.
    let mut out: Vec<u8> = Vec::new();
    say(&player, "hi", &mut out);
    assert_eq!(out, b"xen says: hi\r\n");

    // Test Korean text, which goes in as UTF-8 bytes.
    let mut out: Vec<u8> = Vec::new();
    xwrite!(out, "{player.name}님 안녕\r\n");
    assert_eq!(out, "xen님 안녕\r\n".as_bytes());

    // Test raw bytes and text side by side: telnet bytes still go in with extend_from_slice.
    let mut out: Vec<u8> = vec![0xFF, 0xFB, 0x00];
    xwrite!(out, "> ");
    assert_eq!(out, [0xFF, 0xFB, 0x00, b'>', b' ']);

    // Test writing into a String.
    let mut text = String::new();
    xwrite!(text, "{player.name}:{player.room}");
    assert_eq!(text, "xen:3");
}

#[test]
fn test_xwriteln() {
    let name = "xen";

    // Test the plain "\n" line end, the same as the standard writeln!.
    let mut text = String::new();
    xwriteln!(text, "{name} logs in");
    assert_eq!(text, "xen logs in\n");
}

#[test]
fn test_xline() {
    let name = "xen";
    let hp = 7;

    // Test the "\r" in front and the telnet line end after the text, with and without placeholders.
    let mut out: Vec<u8> = Vec::new();
    xline!(out, "That name is taken.");
    xline!(out, "{name} has {hp:02} hp");
    xwrite!(out, "> ");
    assert_eq!(out, b"\rThat name is taken.\r\n\rxen has 07 hp\r\n> ");

    // Test escaped braces right before the line end.
    let mut text = String::new();
    xline!(text, "{{{name}}}");
    assert_eq!(text, "\r{xen}\r\n");
}

#[test]
fn test_xprompt() {
    let name = "xen";

    // Test the "\r" going in front, so the prompt starts at the left edge.
    let mut out: Vec<u8> = Vec::new();
    xline!(out, "Here: {name}");
    xprompt!(out, "> ");
    assert_eq!(out, b"\rHere: xen\r\n\r> ");

    // Test a placeholder in the prompt itself.
    let mut text = String::new();
    xprompt!(text, "{name}> ");
    assert_eq!(text, "\rxen> ");
}
