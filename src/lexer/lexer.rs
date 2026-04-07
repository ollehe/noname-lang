use std::{iter::Peekable, str::Chars, usize};

use super::tokens::{LexerError, Token, TokenType};

/// Returns true for ASCII whitespace, enabling the scanner to skip spacing
/// while keeping line/column tracking accurate.
fn whitespace_classifier(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}
/// Matches ASCII digits and a decimal dot, making it suitable for scanning
/// numeric literals that may contain a single '.' character.
fn numbers_classifier(c: char) -> bool {
    c.is_ascii_digit() || c == '.'
}
/// Classifies ASCII alphabetic characters and underscore, covering the
/// valid set for identifiers and keywords.
fn identifier_classifier(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Detects single-quote characters that delimit character or string
/// literals.
fn chars_classifier(c: char) -> bool {
    c == '\''
}

fn string_classifier(c: char) -> bool {
    c == '"'
}

fn symbol_classifier(c: char) -> bool {
    matches!(
        c,
        '+' | '-'
            | '*'
            | '/'
            | '%'
            | '='
            | '<'
            | '>'
            | '!'
            | '&'
            | '|'
            | ','
            | ';'
            | '('
            | ')'
            | '{'
            | '}'
            | ':'
            | '^'
            | '~'
            | '@'
    )
}

// struct that contains all Tokens created from the program.
pub struct Lexer {
    tokens: Vec<Token>,
    errors: Vec<LexerError>,
}

impl Lexer {
    /// Constructs a lexer seeded with a pre-built token buffer. Useful when
    /// tests or later compilation stages want to inject known tokens before
    /// scanning.
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            errors: Vec::new(),
        }
    }
    /// Returns a lexer with an empty token list. Mirrors `Default::default`
    /// without requiring the derive.
    pub fn default() -> Self {
        Self {
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }
    /// Appends a token to the internal buffer, centralizing where produced
    /// tokens are stored.
    fn add_token(&mut self, tok: Token) {
        self.tokens.push(tok);
    }
    /// Records a lexer error without halting the scan, allowing all errors
    /// in a program to be reported in a single pass.
    fn add_error(&mut self, message: &str, line: usize, column: usize) {
        self.errors.push(LexerError {
            message: message.to_string(),
            line,
            column,
        });
    }

    /// Consumes characters from the iterator while the classifier predicate
    /// returns true, appending all accepted characters to the current lexeme.
    fn scan_lexeme<F>(&self, chars: &mut Peekable<Chars<'_>>, lexeme: &mut String, mut scanner: F)
    where
        F: FnMut(char) -> bool,
    {
        while let Some(&next_char) = chars.peek() {
            if !scanner(next_char) {
                break;
            }
            lexeme.push(next_char);
            chars.next();
        }
    }

    /// Primary tokenization routine. Iterates over the program text, keeps
    /// track of line/column positions, skips whitespace, and grows numeric
    /// lexemes by delegating to `scan_lexeme`. Identifier and quote handling
    /// stubs are left for future work.
    fn lex(&mut self, program: String) {
        let mut chars: Peekable<Chars<'_>> = program.chars().peekable();
        let mut line: usize = 0;
        let mut column: usize = 0;
        // Iterate over the program text
        while let Some(c) = chars.next() {
            let mut lexeme = String::from(c);
            column += 1;
            // Skip whitespace
            if whitespace_classifier(c) {
                // If new-line, skip and increment line number.
                // Else, increment column number.
                if c == '\n' {
                    line += 1;
                    column = 0;
                } else {
                    column += 1;
                }
                continue;
            } else if numbers_classifier(c) {
                // Modify numeric classification to handle floating-point numbers
                let mut seen_dot = false;
                fn numeric_scanner(c: char, seen_dot: &mut bool) -> bool {
                    if c == '.' {
                        if *seen_dot {
                            return false;
                        }
                        *seen_dot = true;
                        return true;
                    }
                    c.is_ascii_digit()
                }
                self.scan_lexeme(&mut chars, &mut lexeme, |c| {
                    numeric_scanner(c, &mut seen_dot)
                });
                // TODO: emit IntLiteral or DoubleLiteral token based on whether seen_dot is set
            } else if identifier_classifier(c) {
                fn identifier_scanner(c: char) -> bool {
                    identifier_classifier(c) || c.is_ascii_digit() || c == '_'
                }
                self.scan_lexeme(&mut chars, &mut lexeme, |c| identifier_scanner(c));
                // TODO: check lexeme against keyword list; emit keyword token or Identifier
            } else if chars_classifier(c) {
                let mut seen_char = false;
                fn character_scanner(c: char, seen_char: &mut bool) -> bool {
                    if *seen_char || chars_classifier(c) {
                        false
                    } else {
                        *seen_char = true;
                        true
                    }
                }
                self.scan_lexeme(&mut chars, &mut lexeme, |c| {
                    character_scanner(c, &mut seen_char)
                });
                // TODO: consume closing ', validate lexeme is 'x' (len 3), emit CharLiteral or add_error
            } else if string_classifier(c) {
                self.scan_lexeme(&mut chars, &mut lexeme, |c| !string_classifier(c));
                // TODO: consume closing ", validate closing quote present, emit StringLiteral or add_error
            } else if symbol_classifier(c) {
                // TODO: peek at next char to form two-char tokens (==, !=, <=, >=, ->, ::, <<, >>)
                // then emit the appropriate symbol token; add_error for unrecognized chars
            } else {
                // TODO: add_error for unrecognized character
            }
        }
        self.add_token(Token::new(TokenType::Eof, String::new(), line, column));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_whitespace_whitespaces_classified() {
        let test_lex = Lexer::default();
        let white_char_string = String::from(" \t\n\r");
        assert!(white_char_string.chars().all(|c| whitespace_classifier(c)))
    }

    #[test]
    fn is_whitespace_no_whitespace_chars() {
        let test_lex = Lexer::default();
        let white_char_string = String::from("as0dj3456öälksadf");
        assert!(!white_char_string.chars().all(|c| whitespace_classifier(c)))
    }

    #[test]
    fn is_numeric_valid_arguments() {
        let test_lex = Lexer::default();
        let numeric_string = String::from("1234567890");
        assert!(numeric_string.chars().all(|c| numbers_classifier(c)))
    }

    #[test]
    fn is_numeric_invalid_arguments() {
        let test_lex = Lexer::default();
        let numeric_string = String::from("agp¨kalrmkw±");
        assert!(!numeric_string.chars().all(|c| numbers_classifier(c)))
    }
}
