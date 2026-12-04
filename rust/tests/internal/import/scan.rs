use super::*;

#[test]
fn the_cursor_counts_lines() {
    let mut scan = Scanner::new("\u{feff}ab\n  cd -- x\nPrefix é");
    assert_eq!(scan.peek(), Some('a'));
    assert_eq!(scan.peek_second(), Some('b'));
    assert!(scan.eat("ab\n"));
    assert!(!scan.eat("zz"));
    assert_eq!(scan.line(), 2);
    scan.skip_whitespace();
    assert_eq!(scan.take_while(char::is_alphabetic), "cd");
    assert_eq!(scan.excerpt(), "` -- x`");
    assert_eq!(scan.take_until("\n"), Some(" -- x"));
    assert_eq!(scan.line(), 3);
    assert!(scan.eat_ignoring_case("PREFIX"));
    assert_eq!(scan.take_until("missing"), None);
    scan.skip_whitespace();
    let from = scan.offset();
    assert_eq!(scan.bump(), Some('é'));
    assert_eq!(scan.slice(from, scan.offset()), "é");
    assert!(scan.at_end());
    assert_eq!(scan.bump(), None);
    assert_eq!(scan.excerpt(), "the end of the text");
    assert_eq!(scan.error("no").to_string(), "line 3: no");
}

#[test]
fn hexadecimal_escapes_are_characters() {
    let mut scan = Scanner::new("00e9D800zz");
    assert_eq!(hex_char(&mut scan, 4), Ok('é'));
    assert!(hex_char(&mut scan, 4).is_err());
    assert!(hex_char(&mut scan, 2).is_err());
}
