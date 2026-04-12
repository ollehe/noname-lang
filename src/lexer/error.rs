use std::fmt;

pub enum LexerErrorKind {
    UnrecognizedCharacter(char),
    UnterminatedCharLiteral,
    MultiCharLiteral,
    UnterminatedStringLiteral,
    MalformedNumber(String),
}

impl fmt::Display for LexerErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LexerErrorKind::UnrecognizedCharacter(c) => write!(f, "unrecognized character '{c}'"),
            LexerErrorKind::UnterminatedCharLiteral => write!(f, "unterminated character literal"),
            LexerErrorKind::MultiCharLiteral => {
                write!(f, "character literal contains more than one character")
            }
            LexerErrorKind::UnterminatedStringLiteral => write!(f, "unterminated string literal"),
            LexerErrorKind::MalformedNumber(s) => write!(f, "malformed number literal '{s}'"),
        }
    }
}

pub struct LexerError {
    pub kind: LexerErrorKind,
    pub line: usize,
    pub column: usize,
}
