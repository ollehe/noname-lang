use crate::lexer::{TokenType};

pub enum ParserErrorKind {
    ExpectedToken {expected:TokenType, found: TokenType},
}

pub struct ParserError {
    pub kind: ParserErrorKind,
    pub line: usize,
    pub column: usize,
}
