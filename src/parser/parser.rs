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
