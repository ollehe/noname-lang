use super::tokens::{Token, TokenType};
// struct that contains all Tokens created from the program.
pub struct Lexer {
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn peek(&self, pos: usize, program: &String) -> Option<char> {
        return program.chars().nth(pos);
    }
    fn is_whitespace(&self, c: char) -> bool {
        return matches!(c, ' ' | '\t' | '\n' | '\r');
    }
    fn is_numeric(&self, c: char) -> bool {
        return c.is_ascii_digit();
    }
    fn is_letter_or_underscore(&self, c: char) -> bool {
        return c.is_ascii_alphabetic() || c == '_';
    }
    fn match_character(&self, c: char) {
        if self.is_whitespace(c) {
        } else if self.is_numeric(c) {
        } else if self.is_letter_or_underscore(c) {
        }
    }

    fn lex(&self, program: String, buffer: String, current_position: usize) -> Option<Lexer> {
        let lexer = Lexer { tokens: Vec::new() };
        let current_char: char = self.peek(current_position, &program)?;
        self.match_character(current_char);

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

    #[test]
    fn is_whitespace_whitespaces_classified() {
        let test_lex = Lexer { tokens: Vec::new() };
        let white_char_string = String::from(" \t\n\r");
        assert!(white_char_string.chars().all(|c| test_lex.is_whitespace(c)))
    }

    #[test]
    fn is_whitespace_no_whitespace_chars() {
        let test_lex = Lexer { tokens: Vec::new() };
        let white_char_string = String::from("as0dj3456öälksadf");
        assert!(!white_char_string.chars().all(|c| test_lex.is_whitespace(c)))
    }

    #[test]
    fn is_numeric_valid_arguments() {
        let test_lex = Lexer { tokens: Vec::new() };
        let numeric_string = String::from("1234567890");
        assert!(numeric_string.chars().all(|c| test_lex.is_numeric(c)))
    }

    #[test]
    fn is_numeric_invalid_arguments() {
        let test_lex = Lexer { tokens: Vec::new() };
        let numeric_string = String::from("agp¨kalrmkw±");
        assert!(!numeric_string.chars().all(|c| test_lex.is_numeric(c)))
    }
}
