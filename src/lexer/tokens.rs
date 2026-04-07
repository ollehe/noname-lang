// This file contains the enum and struct used for the lexer
pub struct LexerError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}
pub enum TokenType {
    // Punctuation and separators
    LeftBrace,        // {
    RightBrace,       // }
    LeftParenthesis,  // (
    RightParenthesis, // )
    Colon,            // :
    SemiColon,        // ;
    Dot,              // .
    Comma,            // ,
    DoubleColon,      // ::
    // Operators
    Arrow,          // ->
    Or,             // 'or'
    And,            // 'and'
    EqualEqual,     // ==
    BangEqual,      // !=
    LessThan,       // <
    GreaterThan,    // >
    LessOrEqual,    // <=
    GreaterOrEqual, // >=
    Assign,         //=
    Star,           // *
    Plus,           // +
    Minus,          // -
    Divide,         // /
    Modulo,         // %
    Bang,           // !
    Ampersand,      // &
    AtSign,         // @
    Tilde,          // ~
    ShiftLeft,      // <<
    ShiftRight,     // >>
    // Keywords
    Int,        // int
    DoubleType, // double
    Char,       // char
    Bool,       // bool
    String,     // string
    Null,       // null
    Let,        // let
    Def,        // def
    Struct,     // struct
    Ref,        // ref
    If,         // if
    Else,       // else
    For,        // for
    While,      // while
    Return,     // return
    True,       // true
    False,      // false
    // Literals
    Identifier(String),
    IntLiteral(i64),
    DoubleLiteral(f64),
    CharLiteral(char),
    StringLiteral(String),
    // Special
    Eof,
}
// Struct that contains the token type, the literal string and positional data
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(token_type: TokenType, lexeme: String, line: usize, column: usize) -> Token {
        Token {
            token_type: token_type,
            lexeme: lexeme,
            line: line,
            column: column,
        }
    }
}
