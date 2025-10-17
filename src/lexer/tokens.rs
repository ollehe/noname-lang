// This file contains the enums used for the parser
pub enum TokenType {
    // Punctuation and separators
    LeftBrace,        // {
    RightBrace,       // }
    LeftParenthesis,  // (
    RightParenthesis, // )
    Colon,            // :
    SemiColon,        // ;
    Dot,              // .
    // Operators
    Arrow,          // ->
    LogicOr,        // ||
    LogicAnd,       // &&
    Equality,       // ==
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
    // Keywords
    Int64,  // int64
    Double, // double
    Bool,   // bool
    Char,   // char
    Def,    // def
    Let,    // let
    If,     // if
    For,    // for
    While,  // while
    Return, // return
    Null,   // null
    True,
    False,
    // Literals
    Identifier(String),
    Number(i64),
    Float(f64),
    CharLiteral(char),
}

pub struct Token {
    pub token_word: TokenType,
}
