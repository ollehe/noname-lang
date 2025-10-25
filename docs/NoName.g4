grammar NoName;

// ==================== Parser Rules ====================

program
	: declaration* EOF
	;

declaration
	: variable_declaration
	| struct_declaration
	| function_declaration
	;

variable_declaration
	: 'let' IDENTIFIER ':' generic_type variable_initialization? ';'
	;

variable_initialization
	: assignment_operator expression
	;

struct_declaration
	: 'struct' IDENTIFIER '{' field_list? '}' ';'
	;

struct_assignment
	: variable '=' struct_init ';'
	;

struct_init
	: '{' struct_assignment_list? '}'
	;

function_declaration
	: 'def' IDENTIFIER '(' field_list? ')' '->' generic_type block
	;

field_list
	: field_declaration (',' field_declaration)* ','?
	;

field_declaration
	: IDENTIFIER ':' generic_type
	;

struct_assignment_list
	: structfield_declaration (',' structfield_declaration)* ','?
	;

structfield_declaration
	: IDENTIFIER '=' expression
	;

generic_type
	: base_type pointer*
	;

base_type
	: primitive_type
	| 'struct' IDENTIFIER
	;

primitive_type
	: 'double'
	| 'int'
	| 'char'
	| 'bool'
	| 'string'
	;

variable_assignment
	: variable assignment_operator expression ';'
	;

variable
	: pointer* primary member_access*
	;

statement
	: variable_assignment
	| variable_declaration
	| struct_assignment
	| expression ';'
	| for_statement
	| if_statement
	| return_statement
	| while_statement
	| block
	;

expression
	: logic_or
	;

logic_or
	: logic_and ('or' logic_and)*
	;

logic_and
	: bit_or ('and' bit_or)*
	;

bit_or
	: bit_xor ('|' bit_xor)*
	;

bit_xor
	: bit_and ('^' bit_and)*
	;

bit_and
	: bit_shift ('&' bit_shift)*
	;

bit_shift
	: equality (('<<' | '>>') equality)*
	;

equality
	: comparison (('!=' | '==') comparison)*
	;

comparison
	: term (('>' | '>=' | '<' | '<=') term)*
	;

term
	: factor (('+' | '-') factor)*
	;

factor
	: unary (('*' | '/' | '%') unary)*
	;

unary
	: ('!' | '-' | '~' | '@') unary
	| call
	;

call
	: primary ( '(' arguments? ')' | '::' IDENTIFIER | '->' IDENTIFIER )*
	;

arguments
	: expression (',' expression)* ','?
	;

primary
	: literal
	| IDENTIFIER
	| '(' expression ')'
	| struct_init
	;

if_statement
	: 'if' '(' expression ')' block ('else' block)?
	;

while_statement
	: 'while' '(' expression ')' block
	;

for_statement
	: 'for'
	  '('
	  (var_decl_no_semi | var_assign_no_semi | expression)? ';'
	  expression? ';'
	  (var_assign_no_semi | expression)?
	  ')'
	  block
	;

var_decl_no_semi
	: 'let' IDENTIFIER ':' generic_type variable_initialization?
	;

var_assign_no_semi
	: variable assignment_operator expression
	;


return_statement
	: 'return' expression? ';'
	;

block
	: '{' statement* '}'
	;

member_access
	: ('->' | '::') IDENTIFIER
	;

assignment_operator
	: '='
	| '<-'
	;

pointer
	: '@'
	;

literal
	: INTEGER
	| DOUBLE
	| CHAR
	| BOOLEAN
	| STRING
	;

// ==================== Lexer Rules ====================

IDENTIFIER
	: [a-zA-Z_][a-zA-Z_0-9]*
	;

INTEGER
	: [0-9]+
	;

DOUBLE
	: [0-9]+ '.' [0-9]+
	;

CHAR
	: '\'' ~['\r\n] '\''
	;

STRING
	: '"' (~["\r\n\\] | '\\' .)* '"'
	;

BOOLEAN
	: 'true'
	| 'false'
	;

// Comments and whitespace

COMMENT
	: '//' ~[\r\n]* -> skip
	;

WS
	: [ \t\r\n]+ -> skip
	;
