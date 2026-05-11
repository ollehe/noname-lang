//! Abstract Syntax Tree for noname-lang.
//!
//! Mirrors the grammar in `docs/NoName.g4`. The grammar's expression
//! precedence cascade is flattened here into a single `Expression` enum —
//! precedence is enforced at parse time, not in the tree shape.

/// A top-level construct in a program.
pub enum Declaration {
    Variable(VariableDeclaration),
    Struct(StructDeclaration),
    Function(FunctionDeclaration),
}

/// `let name: type [ = value ];`
pub struct VariableDeclaration {
    pub name: String,
    pub variable_type: GenericType,
    pub value: Option<Expression>,
}

/// `struct Name { field: type, ... };`
pub struct StructDeclaration {
    pub identifier: String,
    pub fields: Vec<(String, GenericType)>,
}

/// `def name(args) -> return_type { body }`
pub struct FunctionDeclaration {
    pub name: String,
    pub arguments: Vec<(String, GenericType)>,
    pub return_type: GenericType,
    pub body: Vec<Statement>,
}

/// A type with optional pointer wrapping. `int@@` has `pointer_depth = 2`.
pub struct GenericType {
    pub base: BaseType,
    pub pointer_depth: usize,
}

/// The underlying type before any pointer wrapping.
pub enum BaseType {
    Primitive(PrimitiveType),
    StructType(String),
}

/// Built-in primitive types.
pub enum PrimitiveType {
    Double,
    Integer,
    Char,
    String,
    Bool,
}

/// Anything that appears inside a function body or block.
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

/// `lhs = rhs;` — both sides are expressions.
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
pub enum UnaryOperation {
    LogicalNot,
    Negate,
    BitwiseNot,
    Dereference,
    Reference,
}

/// What follows a primary in a postfix chain: function-call arguments, or
/// a field name accessed directly (`::`) or through a pointer (`->`).
pub enum PostfixOperation {
    Arguments(Vec<Expression>),
    Field(String),
    PointerField(String),
}

// TODO: fill in fields. Grammar rules in NoName.g4.
pub struct ForStatement {}
pub struct IfStatement {}
pub struct WhileStatement {}
pub struct ReturnStatement {}
pub struct Block {}

// =====================================================================
// NEXT STEPS (where you left off):
//
// 1. Fill in the statement struct fields above. Watch out for grammar
//    rules where a slot accepts multiple forms — those need their own
//    enum, not a single field.
//
// 2. Once the AST is complete: start the parser. See
//    src/parser/README.md for the strategy.
// =====================================================================
