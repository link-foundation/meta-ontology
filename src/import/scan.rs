//! A cursor over text that knows which line it is on.

use super::ImportError;

/// A position in a document being read.
#[derive(Debug, Clone)]
pub struct Scanner<'a> {
    text: &'a str,
    pos: usize,
    line: usize,
}

impl<'a> Scanner<'a> {
    /// A cursor at the start of `text`. A leading byte order mark is skipped.
    #[must_use]
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            pos: if text.starts_with('\u{feff}') { 3 } else { 0 },
            line: 1,
        }
    }

    /// The line the cursor is on, counted from 1.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// The byte offset of the cursor.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.pos
    }

    /// The text between two offsets.
    #[must_use]
    pub fn slice(&self, from: usize, to: usize) -> &'a str {
        &self.text[from..to]
    }

    /// What is left to read.
    #[must_use]
    pub fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    /// True at the end of the text.
    #[must_use]
    pub const fn at_end(&self) -> bool {
        self.pos >= self.text.len()
    }

    /// The next character, not consumed.
    #[must_use]
    pub fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// The character after the next one, not consumed.
    #[must_use]
    pub fn peek_second(&self) -> Option<char> {
        self.rest().chars().nth(1)
    }

    /// Consume the next character.
    pub fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    /// True when the rest starts with `prefix`.
    #[must_use]
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.rest().starts_with(prefix)
    }

    /// Consume `prefix` when the rest starts with it.
    pub fn eat(&mut self, prefix: &str) -> bool {
        if self.starts_with(prefix) {
            self.line += prefix.matches('\n').count();
            self.pos += prefix.len();
            true
        } else {
            false
        }
    }

    /// Consume `prefix` whatever its letter case (ASCII).
    pub fn eat_ignoring_case(&mut self, prefix: &str) -> bool {
        let rest = self.rest();
        if rest.len() >= prefix.len()
            && rest.is_char_boundary(prefix.len())
            && rest[..prefix.len()].eq_ignore_ascii_case(prefix)
        {
            self.pos += prefix.len();
            true
        } else {
            false
        }
    }

    /// Consume characters while `keep` holds and return them.
    pub fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if !keep(c) {
                break;
            }
            self.bump();
        }
        &self.text[start..self.pos]
    }

    /// Consume up to and including `end`; the text before it is returned,
    /// or `None` (nothing consumed) when `end` does not occur.
    pub fn take_until(&mut self, end: &str) -> Option<&'a str> {
        let at = self.rest().find(end)?;
        let taken = &self.text[self.pos..self.pos + at];
        self.line += taken.matches('\n').count() + end.matches('\n').count();
        self.pos += at + end.len();
        Some(taken)
    }

    /// Skip whitespace.
    pub fn skip_whitespace(&mut self) {
        self.take_while(char::is_whitespace);
    }

    /// An error at the current line.
    #[must_use]
    pub fn error(&self, message: impl Into<String>) -> ImportError {
        ImportError::at(self.line, message)
    }

    /// A short excerpt of what comes next, for error messages.
    #[must_use]
    pub fn excerpt(&self) -> String {
        let line = self.rest().lines().next().unwrap_or("");
        let short: String = line.chars().take(24).collect();
        if short.is_empty() {
            "the end of the text".to_owned()
        } else {
            format!("`{short}`")
        }
    }
}

/// Read `digits` hexadecimal digits as one character.
pub fn hex_char(scan: &mut Scanner<'_>, digits: usize) -> Result<char, ImportError> {
    let mut value: u32 = 0;
    for _ in 0..digits {
        let digit = scan
            .peek()
            .and_then(|c| c.to_digit(16))
            .ok_or_else(|| scan.error(format!("expected {digits} hexadecimal digits")))?;
        scan.bump();
        value = value * 16 + digit;
    }
    char::from_u32(value).ok_or_else(|| scan.error(format!("U+{value:X} is not a character")))
}

#[cfg(test)]
mod tests {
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
}
