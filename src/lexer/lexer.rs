use std::{iter::Peekable, str::Chars, usize};

use super::error::{LexerError, LexerErrorKind};
use super::tokens::{Token, TokenType};

/// Returns true for ASCII whitespace, enabling the scanner to skip spacing
/// while keeping line/column tracking accurate.
fn whitespace_classifier(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}
/// Matches ASCII digits, used to identify the start of a numeric literal.
/// The decimal dot is handled mid-scan by numeric_scanner, not here.
fn numbers_classifier(c: char) -> bool {
    c.is_ascii_digit()
}
/// Classifies ASCII alphabetic characters and underscore, covering the
/// valid set for identifiers and keywords.
fn identifier_classifier(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Detects single-quote characters that delimit character
fn chars_classifier(c: char) -> bool {
    c == '\''
}
/// Detects double-quote characters that delimits strings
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
    fn add_error(&mut self, kind: LexerErrorKind, line: usize, column: usize) {
        self.errors.push(LexerError { kind, line, column });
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

    fn scan_numeric_literal(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        let mut seen_dot = false;
        self.scan_lexeme(chars, lexeme, |c| {
            if c == '.' {
                if seen_dot {
                    return false;
                }
                seen_dot = true;
                return true;
            }
            c.is_ascii_digit()
        });
        if seen_dot {
            self.add_token(Token::new(TokenType::DoubleType, lexeme.clone(), line, column));
        } else {
            self.add_token(Token::new(TokenType::Int, lexeme.clone(), line, column));
        }
    }

    fn scan_char_literal(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        let mut seen_char = false;
        self.scan_lexeme(chars, lexeme, |c| {
            if seen_char || c == '\'' {
                false
            } else {
                seen_char = true;
                true
            }
        });
        if !seen_char {
            self.add_error(LexerErrorKind::UnterminatedCharLiteral, line, column);
        } else if chars.next() != Some('\'') {
            self.add_error(LexerErrorKind::UnterminatedCharLiteral, line, column);
        } else {
            let ch = lexeme.chars().nth(1).unwrap();
            lexeme.push('\'');
            self.add_token(Token::new(
                TokenType::CharLiteral(ch),
                lexeme.clone(),
                line,
                column,
            ));
        }
    }

    fn scan_string_literal(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        self.scan_lexeme(chars, lexeme, |c| c != '"');
        if chars.next() != Some('"') {
            self.add_error(LexerErrorKind::UnterminatedStringLiteral, line, column);
        } else {
            lexeme.push('"');
            self.add_token(Token::new(
                TokenType::StringLiteral(lexeme.clone()),
                lexeme.clone(),
                line,
                column,
            ));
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
                if c == '\n' {
                    line += 1;
                    column = 0;
                }
                continue;
            } else if numbers_classifier(c) {
                self.scan_numeric_literal(&mut chars, &mut lexeme, line, column);
            } else if identifier_classifier(c) {
                fn identifier_scanner(c: char) -> bool {
                    identifier_classifier(c) || c.is_ascii_digit() || c == '_'
                }
                self.scan_lexeme(&mut chars, &mut lexeme, |c| identifier_scanner(c));
                // TODO: check lexeme against keyword list; emit keyword token or Identifier
            } else if chars_classifier(c) {
                self.scan_char_literal(&mut chars, &mut lexeme, line, column);
            } else if string_classifier(c) {
                self.scan_string_literal(&mut chars, &mut lexeme, line, column);
            } else if symbol_classifier(c) {
                // TODO: peek at next char to form two-char tokens (==, !=, <=, >=, ->, ::, <<, >>)
                // then emit the appropriate symbol token; add_error for unrecognized chars
            } else {
                self.add_error(LexerErrorKind::UnrecognizedCharacter(c), line, column);
            }
        }
        self.add_token(Token::new(TokenType::Eof, String::new(), line, column));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── scan_numeric_literal ─────────────────────────────────────────────────

    #[test]
    fn numeric_literal_integer() {
        let mut lexer = Lexer::default();
        let mut chars = "23".chars().peekable();
        let mut lexeme = String::from('1');
        lexer.scan_numeric_literal(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Int));
        assert_eq!(lexer.tokens[0].lexeme, "123");
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn numeric_literal_double() {
        let mut lexer = Lexer::default();
        let mut chars = ".14".chars().peekable();
        let mut lexeme = String::from('3');
        lexer.scan_numeric_literal(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::DoubleType));
        assert_eq!(lexer.tokens[0].lexeme, "3.14");
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn numeric_literal_stops_at_second_dot() {
        let mut lexer = Lexer::default();
        let mut chars = ".2.3".chars().peekable();
        let mut lexeme = String::from('1');
        lexer.scan_numeric_literal(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::DoubleType));
        assert_eq!(lexer.tokens[0].lexeme, "1.2");
    }

    // ── scan_char_literal ────────────────────────────────────────────────────

    #[test]
    fn char_literal_valid() {
        let mut lexer = Lexer::default();
        let mut chars = "a'".chars().peekable();
        let mut lexeme = String::from('\'');
        lexer.scan_char_literal(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::CharLiteral('a')
        ));
        assert_eq!(lexer.tokens[0].lexeme, "'a'");
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn char_literal_empty() {
        let mut lexer = Lexer::default();
        let mut chars = "'".chars().peekable();
        let mut lexeme = String::from('\'');
        lexer.scan_char_literal(&mut chars, &mut lexeme, 0, 0);
        assert!(lexer.tokens.is_empty());
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::UnterminatedCharLiteral
        ));
    }

    #[test]
    fn char_literal_unterminated() {
        let mut lexer = Lexer::default();
        let mut chars = "a".chars().peekable();
        let mut lexeme = String::from('\'');
        lexer.scan_char_literal(&mut chars, &mut lexeme, 0, 0);
        assert!(lexer.tokens.is_empty());
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::UnterminatedCharLiteral
        ));
    }

    // ── scan_string_literal ──────────────────────────────────────────────────

    #[test]
    fn string_literal_valid() {
        let mut lexer = Lexer::default();
        let mut chars = r#"hello""#.chars().peekable();
        let mut lexeme = String::from('"');
        lexer.scan_string_literal(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(
            matches!(&lexer.tokens[0].token_type, TokenType::StringLiteral(s) if s == "\"hello\"")
        );
        assert_eq!(lexer.tokens[0].lexeme, "\"hello\"");
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn string_literal_empty() {
        let mut lexer = Lexer::default();
        let mut chars = r#"""#.chars().peekable();
        let mut lexeme = String::from('"');
        lexer.scan_string_literal(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(&lexer.tokens[0].token_type, TokenType::StringLiteral(s) if s == "\"\""));
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn string_literal_unterminated() {
        let mut lexer = Lexer::default();
        let mut chars = "hello".chars().peekable();
        let mut lexeme = String::from('"');
        lexer.scan_string_literal(&mut chars, &mut lexeme, 0, 0);
        assert!(lexer.tokens.is_empty());
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::UnterminatedStringLiteral
        ));
    }

    // ── classifiers ─────────────────────────────────────────────────────────

    #[test]
    fn is_whitespace_whitespaces_classified() {
        let white_char_string = String::from(" \t\n\r");
        assert!(white_char_string.chars().all(|c| whitespace_classifier(c)))
    }

    #[test]
    fn is_whitespace_no_whitespace_chars() {
        let white_char_string = String::from("as0dj3456öälksadf");
        assert!(!white_char_string.chars().all(|c| whitespace_classifier(c)))
    }

    #[test]
    fn is_numeric_valid_arguments() {
        let numeric_string = String::from("1234567890");
        assert!(numeric_string.chars().all(|c| numbers_classifier(c)))
    }

    #[test]
    fn is_numeric_invalid_arguments() {
        let numeric_string = String::from("agp¨kalrmkw±");
        assert!(!numeric_string.chars().all(|c| numbers_classifier(c)))
    }

    #[test]
    fn is_numeric_dot_not_classified() {
        assert!(!numbers_classifier('.'))
    }
}
