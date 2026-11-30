use crate::{
    lexer::{Token, TokenType},
    parser::{ParserError, ParserErrorKind},
};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    pub fn peek(&self) -> &Token {
        &self.tokens[self.position]
    }

    pub fn advance(&mut self) -> &Token {
        let current_position = self.position;
        if self.peek().token_type != TokenType::Eof {
            self.position += 1;
        }
        &self.tokens[current_position]
    }

    pub fn expect(&mut self, expected_token_type: TokenType) -> Result<&Token, ParserError> {
        if self.peek().token_type == expected_token_type {
            Ok(self.advance())
        } else {
            Err(ParserError {
                kind: ParserErrorKind::ExpectedToken {
                    expected: expected_token_type,
                    found: self.peek().token_type.clone(),
                },
                line: self.peek().line,
                column: self.peek().column,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::scan;

    fn parser(source: &str) -> Parser {
        let (tokens, errors) = scan(source.to_string());
        assert!(errors.is_empty());
        Parser::new(tokens)
    }

    // ── peek ─────────────────────────────────────────────────────────────────

    #[test]
    fn peek_does_not_consume() {
        let p = parser("let x");
        assert_eq!(p.peek().token_type, TokenType::Let);
        assert_eq!(p.peek().token_type, TokenType::Let);
    }

    // ── advance ──────────────────────────────────────────────────────────────

    #[test]
    fn advance_returns_consumed_token() {
        let mut p = parser("let x");
        assert_eq!(p.advance().token_type, TokenType::Let);
        assert_eq!(
            p.peek().token_type,
            TokenType::Identifier("x".to_string())
        );
    }

    #[test]
    fn advance_stops_at_eof() {
        let mut p = parser("let");
        for _ in 0..5 {
            p.advance();
        }
        assert_eq!(p.advance().token_type, TokenType::Eof);
        assert_eq!(p.peek().token_type, TokenType::Eof);
    }

    #[test]
    fn empty_input_is_eof() {
        let mut p = parser("");
        assert_eq!(p.peek().token_type, TokenType::Eof);
        assert_eq!(p.advance().token_type, TokenType::Eof);
    }

    // ── expect ───────────────────────────────────────────────────────────────

    #[test]
    fn expect_matching_consumes() {
        let mut p = parser("let x");
        let tok = p.expect(TokenType::Let).ok().unwrap();
        assert_eq!(tok.token_type, TokenType::Let);
        assert_eq!(
            p.peek().token_type,
            TokenType::Identifier("x".to_string())
        );
    }

    #[test]
    fn expect_mismatch_errors() {
        let mut p = parser("let x");
        let (line, column) = (p.peek().line, p.peek().column);
        let err = p.expect(TokenType::SemiColon).err().unwrap();
        match err.kind {
            ParserErrorKind::ExpectedToken { expected, found } => {
                assert_eq!(expected, TokenType::SemiColon);
                assert_eq!(found, TokenType::Let);
            }
        }
        assert_eq!((err.line, err.column), (line, column));
    }

    #[test]
    fn expect_mismatch_does_not_consume() {
        let mut p = parser("let x");
        assert!(p.expect(TokenType::SemiColon).is_err());
        assert_eq!(p.peek().token_type, TokenType::Let);
    }

    #[test]
    fn expect_error_message() {
        let mut p = parser("let x");
        let err = p.expect(TokenType::SemiColon).err().unwrap();
        assert_eq!(err.kind.to_string(), "expected ';', found 'let'");
    }
}
