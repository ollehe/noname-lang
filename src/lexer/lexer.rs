use super::tokens::{Token, TokenType};

pub struct Lexer {
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn lex(program: String) {}

    fn peek(pos: usize, program: &str) -> Option<char> {
        return program.chars().nth(pos);
    }
}
