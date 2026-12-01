use crate::{
    lexer::{Token, TokenType},
    parser::{
        ParserError, ParserErrorKind,
        ast::{Expression, UnaryOperation},
    },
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

    /// Consumes an identifier and returns its name.
    fn expect_identifier(&mut self) -> Result<String, ParserError> {
        match self.peek().token_type.clone() {
            TokenType::Identifier(name) => {
                self.advance();
                Ok(name)
            }
            found => Err(self.error(ParserErrorKind::ExpectedIdentifier(found))),
        }
    }

    /// Builds an error positioned at the current token.
    fn error(&self, kind: ParserErrorKind) -> ParserError {
        ParserError {
            kind,
            line: self.peek().line,
            column: self.peek().column,
        }
    }

    // ── Expressions ──────────────────────────────────────────────────────────

    /// Entry point for expressions.
    // TODO: call logic_or() once the precedence levels exist.
    fn expression(&mut self) -> Result<Expression, ParserError> {
        self.primary()
    }

    /// literal | IDENTIFIER | '(' expression ')' | '{' struct fields '}'
    fn primary(&mut self) -> Result<Expression, ParserError> {
        let expression = match self.peek().token_type.clone() {
            TokenType::IntLiteral(n) => Expression::Integer(n),
            TokenType::DoubleLiteral(n) => Expression::Double(n),
            TokenType::CharLiteral(c) => Expression::Char(c),
            TokenType::StringLiteral(s) => Expression::StringLiteral(s),
            TokenType::True => Expression::Boolean(true),
            TokenType::False => Expression::Boolean(false),
            TokenType::Null => Expression::Null,
            TokenType::Identifier(name) => Expression::Identifier(name),
            TokenType::LeftParenthesis => {
                self.advance();
                let inner = self.expression()?;
                self.expect(TokenType::RightParenthesis)?;
                return Ok(inner);
            }
            TokenType::LeftBrace => return self.struct_literal(),
            found => return Err(self.error(ParserErrorKind::ExpectedExpression(found))),
        };
        self.advance();
        Ok(expression)
    }

    /// '{' (IDENTIFIER ':' expression (',' IDENTIFIER ':' expression)*)? '}'
    fn struct_literal(&mut self) -> Result<Expression, ParserError> {
        self.expect(TokenType::LeftBrace)?;
        let mut fields = Vec::new();
        if self.peek().token_type != TokenType::RightBrace {
            loop {
                let name = self.expect_identifier()?;
                self.expect(TokenType::Colon)?;
                let value = self.expression()?;
                fields.push((name, value));
                if self.peek().token_type != TokenType::Comma {
                    break;
                }
                self.advance();
            }
        }
        self.expect(TokenType::RightBrace)?;
        Ok(Expression::StructLiteral(fields))
    }

    fn unary(&mut self) -> Result<Expression, ParserError> {
        let prefix = match self.peek().token_type {
            TokenType::Bang => UnaryOperation::LogicalNot,
            TokenType::Minus => UnaryOperation::Negate,
            TokenType::Tilde => UnaryOperation::BitwiseNot,
            TokenType::AtSign => UnaryOperation::Dereference,
            TokenType::Ref => UnaryOperation::Reference,
            _ => return self.postfix(),
        };
        self.advance();
        Ok(Expression::UnaryOperation(prefix, Box::new(self.unary()?)))
    }

    fn postfix(&mut self) -> Result<Expression, ParserError> {
        todo!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::scan;

    fn parser(source: &str) -> Parser {
        let (tokens, errors) = scan(source.to_string());
        assert!(errors.is_empty());
        Parser::new(tokens)
    }

    // ── peek ─────────────────────────────────────────────────────────────────

    #[test]
    fn peek_does_not_consume() {
        let p = parser("let x");
        assert_eq!(p.peek().token_type, TokenType::Let);
        assert_eq!(p.peek().token_type, TokenType::Let);
    }

    // ── advance ──────────────────────────────────────────────────────────────

    #[test]
    fn advance_returns_consumed_token() {
        let mut p = parser("let x");
        assert_eq!(p.advance().token_type, TokenType::Let);
        assert_eq!(p.peek().token_type, TokenType::Identifier("x".to_string()));
    }

    #[test]
    fn advance_stops_at_eof() {
        let mut p = parser("let");
        for _ in 0..5 {
            p.advance();
        }
        assert_eq!(p.advance().token_type, TokenType::Eof);
        assert_eq!(p.peek().token_type, TokenType::Eof);
    }

    #[test]
    fn empty_input_is_eof() {
        let mut p = parser("");
        assert_eq!(p.peek().token_type, TokenType::Eof);
        assert_eq!(p.advance().token_type, TokenType::Eof);
    }

    // ── expect ───────────────────────────────────────────────────────────────

    #[test]
    fn expect_matching_consumes() {
        let mut p = parser("let x");
        let tok = p.expect(TokenType::Let).ok().unwrap();
        assert_eq!(tok.token_type, TokenType::Let);
        assert_eq!(p.peek().token_type, TokenType::Identifier("x".to_string()));
    }

    #[test]
    fn expect_mismatch_errors() {
        let mut p = parser("let x");
        let (line, column) = (p.peek().line, p.peek().column);
        let err = p.expect(TokenType::SemiColon).err().unwrap();
        match err.kind {
            ParserErrorKind::ExpectedToken { expected, found } => {
                assert_eq!(expected, TokenType::SemiColon);
                assert_eq!(found, TokenType::Let);
            }
            _ => panic!("expected ExpectedToken"),
        }
        assert_eq!((err.line, err.column), (line, column));
    }

    #[test]
    fn expect_mismatch_does_not_consume() {
        let mut p = parser("let x");
        assert!(p.expect(TokenType::SemiColon).is_err());
        assert_eq!(p.peek().token_type, TokenType::Let);
    }

    #[test]
    fn expect_error_message() {
        let mut p = parser("let x");
        let err = p.expect(TokenType::SemiColon).err().unwrap();
        assert_eq!(err.kind.to_string(), "expected ';', found 'let'");
    }

    // ── primary ──────────────────────────────────────────────────────────────

    fn parse_primary(source: &str) -> Result<Expression, ParserError> {
        parser(source).primary()
    }

    #[test]
    fn primary_literals() {
        assert_eq!(parse_primary("42").ok(), Some(Expression::Integer(42)));
        assert_eq!(parse_primary("1.5").ok(), Some(Expression::Double(1.5)));
        assert_eq!(parse_primary("'a'").ok(), Some(Expression::Char('a')));
        assert_eq!(
            parse_primary("\"hi\"").ok(),
            // The lexer currently keeps the quotes in the value.
            Some(Expression::StringLiteral("\"hi\"".to_string()))
        );
        assert_eq!(parse_primary("true").ok(), Some(Expression::Boolean(true)));
        assert_eq!(
            parse_primary("false").ok(),
            Some(Expression::Boolean(false))
        );
        assert_eq!(parse_primary("null").ok(), Some(Expression::Null));
    }

    #[test]
    fn primary_identifier() {
        assert_eq!(
            parse_primary("foo").ok(),
            Some(Expression::Identifier("foo".to_string()))
        );
    }

    #[test]
    fn primary_consumes_one_token() {
        let mut p = parser("42 x");
        assert!(p.primary().is_ok());
        assert_eq!(p.peek().token_type, TokenType::Identifier("x".to_string()));
    }

    #[test]
    fn primary_parenthesized_returns_inner() {
        assert_eq!(parse_primary("(42)").ok(), Some(Expression::Integer(42)));
        assert_eq!(parse_primary("((42))").ok(), Some(Expression::Integer(42)));
    }

    #[test]
    fn primary_unclosed_paren_errors() {
        let err = parse_primary("(42").err().unwrap();
        assert_eq!(err.kind.to_string(), "expected ')', found end of file");
    }

    #[test]
    fn primary_struct_literal() {
        assert_eq!(
            parse_primary("{ x: 1, y: 2 }").ok(),
            Some(Expression::StructLiteral(vec![
                ("x".to_string(), Expression::Integer(1)),
                ("y".to_string(), Expression::Integer(2)),
            ]))
        );
        assert_eq!(
            parse_primary("{}").ok(),
            Some(Expression::StructLiteral(vec![]))
        );
    }

    #[test]
    fn primary_struct_literal_bad_field_name_errors() {
        let err = parse_primary("{ 1: 2 }").err().unwrap();
        assert_eq!(
            err.kind.to_string(),
            "expected identifier, found integer literal '1'"
        );
    }

    #[test]
    fn primary_non_expression_errors() {
        let mut p = parser(";");
        let err = p.primary().err().unwrap();
        assert_eq!(err.kind.to_string(), "expected expression, found ';'");
        assert_eq!(p.peek().token_type, TokenType::SemiColon);
    }
}
