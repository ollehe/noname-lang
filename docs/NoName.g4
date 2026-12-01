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
	: LET IDENTIFIER ':' generic_type variable_initialization? ';'
	;

variable_initialization
	: assignment_operator expression
	;

struct_declaration
	: STRUCT IDENTIFIER '{' field_list? '}' ';'
	;


function_declaration
	: DEF IDENTIFIER '(' field_list? ')' '->' generic_type block
	;

field_list
	: field_declaration (',' field_declaration)*
	;

field_declaration
	: IDENTIFIER ':' generic_type
	;

structfield_declaration_list
	: structfield_declaration (',' structfield_declaration)*
	;

structfield_declaration
	: IDENTIFIER ':' expression
	;

generic_type
	: base_type pointer*
	;

base_type
	: primitive_type
	| STRUCT IDENTIFIER
	;

primitive_type
	: 'double'
	| 'int'
	| 'char'
	| 'bool'
	| 'string'
	;

variable_assignment
	: expression assignment_operator expression ';'
	;


statement
	: variable_assignment
	| variable_declaration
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
	: logic_and ( OR logic_and)*
	;

logic_and
	: bit_or ( AND bit_or)*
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
	: ('!' | '-' | '~' | '@' | REF ) unary
	| postfix
	;

postfix
	: primary postfix_part*
	;

postfix_part
	: '(' arguments? ')'
	| '::' IDENTIFIER
	| '->' IDENTIFIER
	;

arguments
	: expression (',' expression)*
	;

primary
	: literal
	| IDENTIFIER
	| '(' expression ')'
	| '{' structfield_declaration_list? '}'
	;

if_statement
	: IF '(' expression ')' block (ELSE (block | if_statement))?
	;

while_statement
	: WHILE '(' expression ')' block
	;

for_statement
	: FOR
	  '('
	  (var_decl_no_semi | var_assign_no_semi | expression)? ';'
	  expression? ';'
	  (var_assign_no_semi | expression)?
	  ')'
	  block
	;

var_decl_no_semi
	: LET IDENTIFIER ':' generic_type variable_initialization?
	;

var_assign_no_semi
	: expression assignment_operator expression
	;


return_statement
	: RETURN expression? ';'
	;

block
	: '{' statement* '}'
	;


assignment_operator
	: '='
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
	| NULL
	;

// ==================== Lexer Rules ====================



LET
	: 'let'
	;

DEF
	: 'def'
	;

STRUCT
	: 'struct'
	;

REF
	: 'ref'
	;

IF
	: 'if'
	;

ELSE
	: 'else'
	;

WHILE
	: 'while'
	;

FOR
	: 'for'
	;

AND
	: 'and'
	;

OR
	: 'or'
	;

RETURN
	: 'return'
	;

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

NULL
	: 'null'
	;

// Comments and whitespace

COMMENT
	: '//' ~[\r\n]* -> skip
	;

WS
	: [ \t\r\n]+ -> skip
	;
