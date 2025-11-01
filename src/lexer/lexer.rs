use super::tokens::{Token, TokenType};
// struct that contains all Tokens created from the program.
pub struct Lexer {
    tokens: Vec<Token>,
}

impl Lexer {
    fn peek(&self, pos: usize, program: &String) -> Option<char> {
        return program.chars().nth(pos);
    }

    pub fn lex(&self, program: String, buffer: String, current_position: usize) -> Option<Lexer> {
        let lexer = Lexer { tokens: Vec::new() };
        let current_char: char = self.peek(current_position, &program)?;

        return Some(lexer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peek_reads_successfully() {
        let test_lex = Lexer { tokens: Vec::new() };
        let test_string: String = String::from("Test");
        let test_position: usize = 2;
        let output = test_lex.peek(test_position, &test_string);
        let expected_output: char = 's';
        assert_eq!(output, Some(expected_output));
    }

    #[test]
    fn peek_reads_empty_string() {
        let test_lex = Lexer { tokens: Vec::new() };
        let test_string: String = String::new();
        let test_position: usize = 0;
        let output = test_lex.peek(test_position, &test_string);
        assert!(output.is_none());
    }

    #[test]
    fn peek_out_of_bounds() {
        let test_lex = Lexer { tokens: Vec::new() };
        let test_string: String = String::from("Test");
        let test_position: usize = 10;
        let output = test_lex.peek(test_position, &test_string);
        assert!(output.is_none());
    }

    #[test]
    fn peek_unicode() {
        let test_lex = Lexer { tokens: Vec::new() };
        let test_string: String = String::from("åäö");
        let test_position: usize = 1;
        let output = test_lex.peek(test_position, &test_string);
        let expected_output: char = 'ä';
        assert_eq!(output, Some(expected_output));
    }

    #[test]
    fn peek_boundary_cases() {
        let test_lex = Lexer { tokens: Vec::new() };
        let test_string: String = String::from("tests");
        let test_leftmost_pos: usize = 0;
        let mut output = test_lex.peek(test_leftmost_pos, &test_string);
        assert_eq!(output, Some('t'));
        let test_rightmost_pos: usize = test_string.len() - 1;
        output = test_lex.peek(test_rightmost_pos, &test_string);
        assert_eq!(output, Some('s'));
    }

    #[test]
    fn peek_call_twice() {
        let test_lex = Lexer { tokens: Vec::new() };
        let test_string: String = String::from("tests");
        let pos: usize = 0;
        assert_eq!(
            test_lex.peek(pos, &test_string),
            test_lex.peek(pos, &test_string)
        );
    }
}
