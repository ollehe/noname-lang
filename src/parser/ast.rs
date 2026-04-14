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

pub enum Expression {}
