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

    /// Method for scanning numerics.
    fn scan_and_validate_numeric(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        let mut seen_dot = false;
        // Closure for capturing the . of Double or Int type tokens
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
        //Validation of lexeme
        if seen_dot {
            self.add_token(Token::new(
                TokenType::DoubleLiteral(lexeme.parse::<f64>().unwrap()),
                lexeme.clone(),
                line,
                column,
            ));
        } else {
            self.add_token(Token::new(
                TokenType::IntLiteral(lexeme.parse::<i64>().unwrap()),
                lexeme.clone(),
                line,
                column,
            ));
        }
    }

    /// Method for scanning characters
    fn scan_and_validate_char(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        let mut seen_char = false;
        // Closure for capturing the character.
        self.scan_lexeme(chars, lexeme, |c| {
            if seen_char || c == '\'' {
                false
            } else {
                seen_char = true;
                true
            }
        });
        // Validation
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
    /// Method for scanning strings.
    fn scan_and_validate_string(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        // Scan
        self.scan_lexeme(chars, lexeme, |c| c != '"');
        // Validate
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

    fn scan_and_validate_identifier(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        self.scan_lexeme(chars, lexeme, |c| {
            identifier_classifier(c) || c.is_ascii_digit() || c == '_'
        });
        let token_type = match lexeme.as_str() {
            "int" => TokenType::Int,
            "double" => TokenType::DoubleType,
            "char" => TokenType::Char,
            "bool" => TokenType::Bool,
            "string" => TokenType::String,
            "null" => TokenType::Null,
            "let" => TokenType::Let,
            "def" => TokenType::Def,
            "struct" => TokenType::Struct,
            "ref" => TokenType::Ref,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "for" => TokenType::For,
            "while" => TokenType::While,
            "return" => TokenType::Return,
            "true" => TokenType::True,
            "false" => TokenType::False,
            "or" => TokenType::Or,
            "and" => TokenType::And,
            _ => TokenType::Identifier(lexeme.clone()),
        };
        self.add_token(Token::new(token_type, lexeme.clone(), line, column));
    }

    fn scan_and_validate_symbol(
        &mut self,
        chars: &mut Peekable<Chars<'_>>,
        lexeme: &mut String,
        line: usize,
        column: usize,
    ) {
        let first = lexeme.chars().next().unwrap();

        let token_type = match first {
            '=' => match chars.peek() {
                Some('=') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::EqualEqual
                }
                _ => TokenType::Assign,
            },
            '!' => match chars.peek() {
                Some('=') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::BangEqual
                }
                _ => TokenType::Bang,
            },
            '<' => match chars.peek() {
                Some('=') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::LessOrEqual
                }
                Some('<') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::ShiftLeft
                }
                _ => TokenType::LessThan,
            },
            '>' => match chars.peek() {
                Some('=') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::GreaterOrEqual
                }
                Some('>') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::ShiftRight
                }
                _ => TokenType::GreaterThan,
            },
            '-' => match chars.peek() {
                Some('>') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::Arrow
                }
                _ => TokenType::Minus,
            },
            ':' => match chars.peek() {
                Some(':') => {
                    lexeme.push(chars.next().unwrap());
                    TokenType::DoubleColon
                }
                _ => TokenType::Colon,
            },
            '+' => TokenType::Plus,
            '*' => TokenType::Star,
            '/' => TokenType::Divide,
            '%' => TokenType::Modulo,
            ',' => TokenType::Comma,
            ';' => TokenType::SemiColon,
            '(' => TokenType::LeftParenthesis,
            ')' => TokenType::RightParenthesis,
            '{' => TokenType::LeftBrace,
            '}' => TokenType::RightBrace,
            '&' => TokenType::Ampersand,
            '|' => TokenType::Pipe,
            '^' => TokenType::Caret,
            '~' => TokenType::Tilde,
            '@' => TokenType::AtSign,
            _ => {
                self.add_error(LexerErrorKind::UnrecognizedCharacter(first), line, column);
                return;
            }
        };

        self.add_token(Token::new(token_type, lexeme.clone(), line, column));
    }

    /// Primary tokenization method. Iterates over the program text, keeps
    /// track of line/column positions, skips whitespace.
    fn lex(&mut self, program: String) {
        let mut chars: Peekable<Chars<'_>> = program.chars().peekable();
        let mut line: usize = 0;
        let mut column: usize = 0;
        // Iterate over the program text
        while let Some(c) = chars.next() {
            let mut lexeme = String::from(c);
            column += 1;
            // Identify and dispatch to correct submethod.
            if whitespace_classifier(c) {
                if c == '\n' {
                    line += 1;
                    column = 0;
                }
                continue;
            } else if c == '/' && chars.peek() == Some(&'/') {
                while chars.peek().map_or(false, |&c| c != '\n') {
                    chars.next();
                }
            } else if numbers_classifier(c) {
                self.scan_and_validate_numeric(&mut chars, &mut lexeme, line, column);
            } else if identifier_classifier(c) {
                self.scan_and_validate_identifier(&mut chars, &mut lexeme, line, column);
            } else if chars_classifier(c) {
                self.scan_and_validate_char(&mut chars, &mut lexeme, line, column);
            } else if string_classifier(c) {
                self.scan_and_validate_string(&mut chars, &mut lexeme, line, column);
            } else if symbol_classifier(c) {
                self.scan_and_validate_symbol(&mut chars, &mut lexeme, line, column);
            } else {
                self.add_error(LexerErrorKind::UnrecognizedCharacter(c), line, column);
            }
        }
        self.add_token(Token::new(TokenType::Eof, String::new(), line, column));
    }
}

pub fn scan(program: String) -> (Vec<Token>, Vec<LexerError>) {
    let mut lexer = Lexer::default();
    lexer.lex(program);
    (lexer.tokens, lexer.errors)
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
        lexer.scan_and_validate_numeric(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::IntLiteral(123)
        ));
        assert_eq!(lexer.tokens[0].lexeme, "123");
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn numeric_literal_double() {
        let mut lexer = Lexer::default();
        let mut chars = ".14".chars().peekable();
        let mut lexeme = String::from('3');
        lexer.scan_and_validate_numeric(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::DoubleLiteral(_)
        ));
        assert_eq!(lexer.tokens[0].lexeme, "3.14");
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn numeric_literal_stops_at_second_dot() {
        let mut lexer = Lexer::default();
        let mut chars = ".2.3".chars().peekable();
        let mut lexeme = String::from('1');
        lexer.scan_and_validate_numeric(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::DoubleLiteral(_)
        ));
        assert_eq!(lexer.tokens[0].lexeme, "1.2");
    }

    // ── scan_char_literal ────────────────────────────────────────────────────

    #[test]
    fn char_literal_valid() {
        let mut lexer = Lexer::default();
        let mut chars = "a'".chars().peekable();
        let mut lexeme = String::from('\'');
        lexer.scan_and_validate_char(&mut chars, &mut lexeme, 0, 0);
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
        lexer.scan_and_validate_char(&mut chars, &mut lexeme, 0, 0);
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
        lexer.scan_and_validate_char(&mut chars, &mut lexeme, 0, 0);
        assert!(lexer.tokens.is_empty());
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::UnterminatedCharLiteral
        ));
    }

    #[test]
    #[ignore = "known bug: 'ab' reports UnterminatedCharLiteral"]
    fn char_literal_multi_char() {
        let mut lexer = Lexer::default();
        let mut chars = "ab'".chars().peekable();
        let mut lexeme = String::from('\'');
        lexer.scan_and_validate_char(&mut chars, &mut lexeme, 0, 0);
        assert!(lexer.tokens.is_empty());
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::MultiCharLiteral
        ));
    }

    // ── scan_string_literal ──────────────────────────────────────────────────

    #[test]
    fn string_literal_valid() {
        let mut lexer = Lexer::default();
        let mut chars = r#"hello""#.chars().peekable();
        let mut lexeme = String::from('"');
        lexer.scan_and_validate_string(&mut chars, &mut lexeme, 0, 0);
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
        lexer.scan_and_validate_string(&mut chars, &mut lexeme, 0, 0);
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(&lexer.tokens[0].token_type, TokenType::StringLiteral(s) if s == "\"\""));
        assert!(lexer.errors.is_empty());
    }

    #[test]
    fn string_literal_unterminated() {
        let mut lexer = Lexer::default();
        let mut chars = "hello".chars().peekable();
        let mut lexeme = String::from('"');
        lexer.scan_and_validate_string(&mut chars, &mut lexeme, 0, 0);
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

    // ── scan_and_validate_identifier ─────────────────────────────────────────

    #[test]
    fn identifier_keyword_let() {
        let mut lexer = Lexer::default();
        let mut chars = "et".chars().peekable();
        let mut lexeme = String::from('l');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Let));
        assert_eq!(lexer.tokens[0].lexeme, "let");
    }

    #[test]
    fn identifier_keyword_def() {
        let mut lexer = Lexer::default();
        let mut chars = "ef".chars().peekable();
        let mut lexeme = String::from('d');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Def));
    }

    #[test]
    fn identifier_keyword_struct() {
        let mut lexer = Lexer::default();
        let mut chars = "truct".chars().peekable();
        let mut lexeme = String::from('s');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Struct));
    }

    #[test]
    fn identifier_keyword_ref() {
        let mut lexer = Lexer::default();
        let mut chars = "ef".chars().peekable();
        let mut lexeme = String::from('r');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Ref));
    }

    #[test]
    fn identifier_keyword_if() {
        let mut lexer = Lexer::default();
        let mut chars = "f".chars().peekable();
        let mut lexeme = String::from('i');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::If));
    }

    #[test]
    fn identifier_keyword_else() {
        let mut lexer = Lexer::default();
        let mut chars = "lse".chars().peekable();
        let mut lexeme = String::from('e');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Else));
    }

    #[test]
    fn identifier_keyword_for() {
        let mut lexer = Lexer::default();
        let mut chars = "or".chars().peekable();
        let mut lexeme = String::from('f');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::For));
    }

    #[test]
    fn identifier_keyword_while() {
        let mut lexer = Lexer::default();
        let mut chars = "hile".chars().peekable();
        let mut lexeme = String::from('w');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::While));
    }

    #[test]
    fn identifier_keyword_return() {
        let mut lexer = Lexer::default();
        let mut chars = "eturn".chars().peekable();
        let mut lexeme = String::from('r');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Return));
    }

    #[test]
    fn identifier_keyword_true() {
        let mut lexer = Lexer::default();
        let mut chars = "rue".chars().peekable();
        let mut lexeme = String::from('t');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::True));
    }

    #[test]
    fn identifier_keyword_false() {
        let mut lexer = Lexer::default();
        let mut chars = "alse".chars().peekable();
        let mut lexeme = String::from('f');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::False));
    }

    #[test]
    fn identifier_keyword_or() {
        let mut lexer = Lexer::default();
        let mut chars = "r".chars().peekable();
        let mut lexeme = String::from('o');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Or));
    }

    #[test]
    fn identifier_keyword_and() {
        let mut lexer = Lexer::default();
        let mut chars = "nd".chars().peekable();
        let mut lexeme = String::from('a');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::And));
    }

    #[test]
    fn identifier_keyword_null() {
        let mut lexer = Lexer::default();
        let mut chars = "ull".chars().peekable();
        let mut lexeme = String::from('n');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Null));
    }

    #[test]
    fn identifier_user_defined() {
        let mut lexer = Lexer::default();
        let mut chars = "oo".chars().peekable();
        let mut lexeme = String::from('f');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(
            &lexer.tokens[0].token_type,
            TokenType::Identifier(s) if s == "foo"
        ));
        assert_eq!(lexer.tokens[0].lexeme, "foo");
    }

    #[test]
    fn identifier_with_digits_and_underscore() {
        let mut lexer = Lexer::default();
        let mut chars = "_val_1".chars().peekable();
        let mut lexeme = String::from('x');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(
            &lexer.tokens[0].token_type,
            TokenType::Identifier(s) if s == "x_val_1"
        ));
    }

    #[test]
    fn identifier_stops_before_symbol() {
        let mut lexer = Lexer::default();
        let mut chars = "oo+".chars().peekable();
        let mut lexeme = String::from('f');
        lexer.scan_and_validate_identifier(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(
            &lexer.tokens[0].token_type,
            TokenType::Identifier(s) if s == "foo"
        ));
        assert_eq!(chars.next(), Some('+'));
    }

    // ── scan_and_validate_symbol: two-char tokens ─────────────────────────────

    #[test]
    fn symbol_equal_equal() {
        let mut lexer = Lexer::default();
        let mut chars = "=".chars().peekable();
        let mut lexeme = String::from('=');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::EqualEqual));
        assert_eq!(lexer.tokens[0].lexeme, "==");
    }

    #[test]
    fn symbol_bang_equal() {
        let mut lexer = Lexer::default();
        let mut chars = "=".chars().peekable();
        let mut lexeme = String::from('!');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::BangEqual));
        assert_eq!(lexer.tokens[0].lexeme, "!=");
    }

    #[test]
    fn symbol_less_or_equal() {
        let mut lexer = Lexer::default();
        let mut chars = "=".chars().peekable();
        let mut lexeme = String::from('<');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::LessOrEqual));
        assert_eq!(lexer.tokens[0].lexeme, "<=");
    }

    #[test]
    fn symbol_shift_left() {
        let mut lexer = Lexer::default();
        let mut chars = "<".chars().peekable();
        let mut lexeme = String::from('<');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::ShiftLeft));
        assert_eq!(lexer.tokens[0].lexeme, "<<");
    }

    #[test]
    fn symbol_greater_or_equal() {
        let mut lexer = Lexer::default();
        let mut chars = "=".chars().peekable();
        let mut lexeme = String::from('>');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::GreaterOrEqual
        ));
        assert_eq!(lexer.tokens[0].lexeme, ">=");
    }

    #[test]
    fn symbol_shift_right() {
        let mut lexer = Lexer::default();
        let mut chars = ">".chars().peekable();
        let mut lexeme = String::from('>');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::ShiftRight));
        assert_eq!(lexer.tokens[0].lexeme, ">>");
    }

    #[test]
    fn symbol_arrow() {
        let mut lexer = Lexer::default();
        let mut chars = ">".chars().peekable();
        let mut lexeme = String::from('-');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Arrow));
        assert_eq!(lexer.tokens[0].lexeme, "->");
    }

    #[test]
    fn symbol_double_colon() {
        let mut lexer = Lexer::default();
        let mut chars = ":".chars().peekable();
        let mut lexeme = String::from(':');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::DoubleColon));
        assert_eq!(lexer.tokens[0].lexeme, "::");
    }

    // ── scan_and_validate_symbol: single-char fallback from two-char starters ─

    #[test]
    fn symbol_assign() {
        let mut lexer = Lexer::default();
        let mut chars = " ".chars().peekable();
        let mut lexeme = String::from('=');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Assign));
        assert_eq!(lexer.tokens[0].lexeme, "=");
    }

    #[test]
    fn symbol_bang() {
        let mut lexer = Lexer::default();
        let mut chars = " ".chars().peekable();
        let mut lexeme = String::from('!');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Bang));
    }

    #[test]
    fn symbol_less_than() {
        let mut lexer = Lexer::default();
        let mut chars = " ".chars().peekable();
        let mut lexeme = String::from('<');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::LessThan));
    }

    #[test]
    fn symbol_greater_than() {
        let mut lexer = Lexer::default();
        let mut chars = " ".chars().peekable();
        let mut lexeme = String::from('>');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::GreaterThan));
    }

    #[test]
    fn symbol_minus() {
        let mut lexer = Lexer::default();
        let mut chars = " ".chars().peekable();
        let mut lexeme = String::from('-');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Minus));
    }

    #[test]
    fn symbol_colon() {
        let mut lexer = Lexer::default();
        let mut chars = " ".chars().peekable();
        let mut lexeme = String::from(':');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Colon));
    }

    // ── scan_and_validate_symbol: pure single-char ───────────────────────────

    #[test]
    fn symbol_plus() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('+');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Plus));
    }

    #[test]
    fn symbol_star() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('*');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Star));
    }

    #[test]
    fn symbol_divide() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('/');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Divide));
    }

    #[test]
    fn symbol_modulo() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('%');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Modulo));
    }

    #[test]
    fn symbol_comma() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from(',');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Comma));
    }

    #[test]
    fn symbol_semicolon() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from(';');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::SemiColon));
    }

    #[test]
    fn symbol_left_paren() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('(');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::LeftParenthesis
        ));
    }

    #[test]
    fn symbol_right_paren() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from(')');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::RightParenthesis
        ));
    }

    #[test]
    fn symbol_left_brace() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('{');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::LeftBrace));
    }

    #[test]
    fn symbol_right_brace() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('}');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::RightBrace));
    }

    #[test]
    fn symbol_ampersand() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('&');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Ampersand));
    }

    #[test]
    fn symbol_pipe() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('|');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Pipe));
    }

    #[test]
    fn symbol_caret() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('^');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Caret));
    }

    #[test]
    fn symbol_tilde() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('~');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Tilde));
    }

    #[test]
    fn symbol_at_sign() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('@');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::AtSign));
    }

    #[test]
    fn symbol_unrecognized_produces_error() {
        let mut lexer = Lexer::default();
        let mut chars = "".chars().peekable();
        let mut lexeme = String::from('§');
        lexer.scan_and_validate_symbol(&mut chars, &mut lexeme, 0, 0);
        assert!(lexer.tokens.is_empty());
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::UnrecognizedCharacter('§')
        ));
    }

    // ── lex (integration) ────────────────────────────────────────────────────

    #[test]
    fn lex_empty_program_produces_eof() {
        let mut lexer = Lexer::default();
        lexer.lex(String::new());
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Eof));
    }

    #[test]
    fn lex_whitespace_only_produces_eof() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("   \t\n  "));
        assert_eq!(lexer.tokens.len(), 1);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Eof));
    }

    #[test]
    fn lex_integer_literal() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("42"));
        assert_eq!(lexer.tokens.len(), 2);
        assert!(matches!(
            lexer.tokens[0].token_type,
            TokenType::IntLiteral(42)
        ));
        assert_eq!(lexer.tokens[0].lexeme, "42");
        assert!(matches!(lexer.tokens[1].token_type, TokenType::Eof));
    }

    #[test]
    fn lex_keyword_and_identifier() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("let foo"));
        assert_eq!(lexer.tokens.len(), 3);
        assert!(matches!(lexer.tokens[0].token_type, TokenType::Let));
        assert!(matches!(
            &lexer.tokens[1].token_type,
            TokenType::Identifier(s) if s == "foo"
        ));
        assert!(matches!(lexer.tokens[2].token_type, TokenType::Eof));
    }

    #[test]
    fn lex_two_char_symbol_in_context() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("a==b"));
        assert!(matches!(
            &lexer.tokens[0].token_type,
            TokenType::Identifier(s) if s == "a"
        ));
        assert!(matches!(lexer.tokens[1].token_type, TokenType::EqualEqual));
        assert!(matches!(
            &lexer.tokens[2].token_type,
            TokenType::Identifier(s) if s == "b"
        ));
    }

    #[test]
    fn lex_newline_increments_line() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("a\nb"));
        let eof = lexer.tokens.last().unwrap();
        assert_eq!(eof.line, 1);
    }

    #[test]
    fn lex_unrecognized_character_produces_error() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("§"));
        assert!(lexer
            .tokens
            .iter()
            .any(|t| matches!(t.token_type, TokenType::Eof)));
        assert_eq!(lexer.errors.len(), 1);
        assert!(matches!(
            lexer.errors[0].kind,
            LexerErrorKind::UnrecognizedCharacter('§')
        ));
    }

    #[test]
    fn lex_continues_after_error() {
        let mut lexer = Lexer::default();
        lexer.lex(String::from("§42"));
        assert_eq!(lexer.errors.len(), 1);
        assert!(lexer
            .tokens
            .iter()
            .any(|t| matches!(t.token_type, TokenType::IntLiteral(_))));
    }
}
