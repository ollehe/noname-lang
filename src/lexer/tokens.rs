use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Punctuation and separators
    LeftBrace,        // {
    RightBrace,       // }
    LeftParenthesis,  // (
    RightParenthesis, // )
    Colon,            // :
    SemiColon,        // ;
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
    Pipe,           // |
    Caret,          // ^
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
impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            // Tokens that carry data
            TokenType::Identifier(name) => return write!(f, "identifier '{name}'"),
            TokenType::IntLiteral(n) => return write!(f, "integer literal '{n}'"),
            TokenType::DoubleLiteral(n) => return write!(f, "double literal '{n}'"),
            TokenType::CharLiteral(c) => return write!(f, "char literal '{c}'"),
            TokenType::StringLiteral(s) => return write!(f, "string literal \"{s}\""),
            TokenType::Eof => return write!(f, "end of file"),
            // Punctuation and separators
            TokenType::LeftBrace => "{",
            TokenType::RightBrace => "}",
            TokenType::LeftParenthesis => "(",
            TokenType::RightParenthesis => ")",
            TokenType::Colon => ":",
            TokenType::SemiColon => ";",
            TokenType::Comma => ",",
            TokenType::DoubleColon => "::",
            // Operators
            TokenType::Arrow => "->",
            TokenType::Or => "or",
            TokenType::And => "and",
            TokenType::EqualEqual => "==",
            TokenType::BangEqual => "!=",
            TokenType::LessThan => "<",
            TokenType::GreaterThan => ">",
            TokenType::LessOrEqual => "<=",
            TokenType::GreaterOrEqual => ">=",
            TokenType::Assign => "=",
            TokenType::Star => "*",
            TokenType::Plus => "+",
            TokenType::Minus => "-",
            TokenType::Divide => "/",
            TokenType::Modulo => "%",
            TokenType::Bang => "!",
            TokenType::Ampersand => "&",
            TokenType::Pipe => "|",
            TokenType::Caret => "^",
            TokenType::AtSign => "@",
            TokenType::Tilde => "~",
            TokenType::ShiftLeft => "<<",
            TokenType::ShiftRight => ">>",
            // Keywords
            TokenType::Int => "int",
            TokenType::DoubleType => "double",
            TokenType::Char => "char",
            TokenType::Bool => "bool",
            TokenType::String => "string",
            TokenType::Null => "null",
            TokenType::Let => "let",
            TokenType::Def => "def",
            TokenType::Struct => "struct",
            TokenType::Ref => "ref",
            TokenType::If => "if",
            TokenType::Else => "else",
            TokenType::For => "for",
            TokenType::While => "while",
            TokenType::Return => "return",
            TokenType::True => "true",
            TokenType::False => "false",
        };
        write!(f, "'{symbol}'")
    }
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
