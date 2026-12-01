//! Abstract Syntax Tree for noname-lang.
//!
//! Mirrors the grammar in `docs/NoName.g4`. The grammar's expression
//! precedence cascade is flattened here into a single `Expression` enum —
//! precedence is enforced at parse time, not in the tree shape.

/// A top-level construct in a program.
#[derive(Debug, PartialEq)]
pub enum Declaration {
    Variable(VariableDeclaration),
    Struct(StructDeclaration),
    Function(FunctionDeclaration),
}

/// `let name: type [ = value ];`
#[derive(Debug, PartialEq)]
pub struct VariableDeclaration {
    pub name: String,
    pub variable_type: GenericType,
    pub value: Option<Expression>,
}

/// `struct Name { field: type, ... };`
#[derive(Debug, PartialEq)]
pub struct StructDeclaration {
    pub identifier: String,
    pub fields: Vec<(String, GenericType)>,
}

/// `def name(args) -> return_type { body }`
#[derive(Debug, PartialEq)]
pub struct FunctionDeclaration {
    pub name: String,
    pub arguments: Vec<(String, GenericType)>,
    pub return_type: GenericType,
    pub body: Block,
}

/// A type with optional pointer wrapping. `int@@` has `pointer_depth = 2`.
#[derive(Debug, PartialEq)]
pub struct GenericType {
    pub base: BaseType,
    pub pointer_depth: usize,
}

/// The underlying type before any pointer wrapping.
#[derive(Debug, PartialEq)]
pub enum BaseType {
    Primitive(PrimitiveType),
    StructType(String),
}

/// Built-in primitive types.
#[derive(Debug, PartialEq)]
pub enum PrimitiveType {
    Double,
    Integer,
    Char,
    String,
    Bool,
}

/// Anything that appears inside a function body or block.
#[derive(Debug, PartialEq)]
pub enum Statement {
    VariableAssignment(VariableAssignment),
    VariableDeclaration(VariableDeclaration),
    Expression(Expression),
    ForStatement(ForStatement),
    IfStatement(IfStatement),
    ReturnStatement(ReturnStatement),
    WhileStatement(WhileStatement),
    Block(Block),
}

/// `{ statement* }` — also opens a new lexical scope.
#[derive(Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
}

/// `lhs = rhs;` — both sides are expressions.
#[derive(Debug, PartialEq)]
pub struct VariableAssignment {
    pub left_hand: Expression,
    pub right_hand: Expression,
}

/// Anything that evaluates to a value.
///
/// The grammar splits expressions across many precedence levels
/// (`logic_or`, `logic_and`, ..., `factor`, `unary`, `postfix`, `primary`);
/// they're all collapsed into this single enum. Precedence and
/// associativity live in the parser, not here.
#[derive(Debug, PartialEq)]
pub enum Expression {
    // Primary and literals
    Integer(i64),
    Double(f64),
    Char(char),
    StringLiteral(String),
    Boolean(bool),
    Null,
    Identifier(String),
    StructLiteral(Vec<(String, Expression)>),

    // Binary
    BinaryOperation(BinaryOperation, Box<Expression>, Box<Expression>),
    // Unary
    UnaryOperation(UnaryOperation, Box<Expression>),
    // Postfix
    Postfix(Box<Expression>, PostfixOperation),
}

/// Infix operators. The grammar separates these by precedence level; the AST
/// keeps them in one flat list since the tree already encodes precedence
/// structurally via nesting.
#[derive(Debug, PartialEq)]
pub enum BinaryOperation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    LogicAnd,
    LogicOr,
    BitwiseOr,
    BitwiseXor,
    BitwiseAnd,
    BitwiseShiftLeft,
    BitwiseShiftRight,
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
}

/// Prefix operators applied to a single operand. See `docs/DESIGN.md` for
/// the rationale behind `@` (dereference) and `ref` (address-of).
#[derive(Debug, PartialEq)]
pub enum UnaryOperation {
    LogicalNot,
    Negate,
    BitwiseNot,
    Dereference,
    Reference,
}

/// What follows a primary in a postfix chain: function-call arguments, or
/// a field name accessed directly (`::`) or through a pointer (`->`).
#[derive(Debug, PartialEq)]
pub enum PostfixOperation {
    Arguments(Vec<Expression>),
    Field(String),
    PointerField(String),
}

/// `return [ value ];` — `None` for a bare `return;`.
#[derive(Debug, PartialEq)]
pub struct ReturnStatement {
    pub return_statement: Option<Expression>,
}

/// `while (condition) { ... }`
#[derive(Debug, PartialEq)]
pub struct WhileStatement {
    pub condition: Expression,
    pub body: Block,
}

/// `if (condition) { ... } [ else { ... } | else if ... ]`
#[derive(Debug, PartialEq)]
pub struct IfStatement {
    pub condition: Expression,
    pub body: Block,
    pub else_branch: Option<ElseBranch>,
}

/// What follows `else`: a plain block, or another `if` for `else if` chains.
/// `If` is boxed because `IfStatement` contains itself directly here.
#[derive(Debug, PartialEq)]
pub enum ElseBranch {
    Block(Block),
    If(Box<IfStatement>),
}

/// `for ([init]; [condition]; [update]) { ... }` — every header slot is optional.
#[derive(Debug, PartialEq)]
pub struct ForStatement {
    pub init: Option<ForInit>,
    pub condition: Option<Expression>,
    pub update: Option<ForUpdate>,
    pub body: Block,
}

/// The first slot of a `for` header. Same AST types as the standalone
/// statements — the grammar's `*_no_semi` variants differ only in syntax.
#[derive(Debug, PartialEq)]
pub enum ForInit {
    Declaration(VariableDeclaration),
    Assignment(VariableAssignment),
    Expression(Expression),
}

/// The last slot of a `for` header. Unlike `ForInit`, no declarations.
#[derive(Debug, PartialEq)]
pub enum ForUpdate {
    Assignment(VariableAssignment),
    Expression(Expression),
}
