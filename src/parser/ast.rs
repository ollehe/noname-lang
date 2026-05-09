pub enum Declaration {
    Variable(VariableDeclaration),
    Struct(StructDeclaration),
    Function(FunctionDeclaration),
}
pub struct VariableDeclaration {
    pub name: String,
    pub variable_type: GenericType,
    pub value: Option<Expression>,
}

pub struct StructDeclaration {
    pub identifier: String,
    pub fields: Vec<(String, GenericType)>,
}

pub struct FunctionDeclaration {
    pub name: String,
    pub arguments: Vec<(String, GenericType)>,
    pub return_type: GenericType,
    pub body: Vec<Statement>,
}
pub struct GenericType {
    pub base: BaseType,
    pub pointer_depth: usize,
}
pub enum BaseType {
    Primitive(PrimitiveType),
    StructType(String),
}
pub enum PrimitiveType {
    Double,
    Integer,
    Char,
    String,
    Bool,
}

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
pub struct VariableAssignment {
    pub left_hand: Expression,
    pub right_hand: Expression,
}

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

    // TODO: postfix variants — see `call` / `postfix_part` in NoName.g4
}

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

pub enum UnaryOperation {
    LogicalNot,
    Negate,
    BitwiseNot,
    Dereference,
    Reference,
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
// 1. Finish the Expression postfix variants — see `call` / `postfix_part`
//    in NoName.g4.
//
// 2. Fill in the statement struct fields above. Watch out for grammar
//    rules where a slot accepts multiple forms — those need their own
//    enum, not a single field.
//
// 3. Once the AST is complete: start the parser. See
//    src/parser/README.md for the strategy.
// =====================================================================
