use crate::lexer::TokenType;
use std::fmt;

pub enum ParserErrorKind {
    ExpectedToken {
        expected: TokenType,
        found: TokenType,
    },
    ExpectedExpression(TokenType),
    ExpectedIdentifier(TokenType),
}

impl fmt::Display for ParserErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParserErrorKind::ExpectedToken { expected, found } => {
                write!(f, "expected {expected}, found {found}")
            }
            ParserErrorKind::ExpectedExpression(found) => {
                write!(f, "expected expression, found {found}")
            }
            ParserErrorKind::ExpectedIdentifier(found) => {
                write!(f, "expected identifier, found {found}")
            }
        }
    }
}

pub struct ParserError {
    pub kind: ParserErrorKind,
    pub line: usize,
    pub column: usize,
}
