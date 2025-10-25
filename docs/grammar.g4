// https://github.com/antlr/grammars-v4/blob/master/c/C.g4

program
	: declaration*
	  EOF
	;
declaration
	: comment
	| variableDeclaration
	| structDeclaration
	| functionDeclaration
	;

comment
	: '//' ~[\r\n]* -> skip
	;

variableDeclaration
	: 'let'
	  identifier
	  ':'
	  genericType
	  variableInitialization?
	  ';'
	;

variableInitialization
	: assignmentOperator
	  expression
	;

structDeclaration
	: 'struct'
	  identifier
	  '{'
	  fieldList+
	  '}'
	  ';'
	;

structAssignment
	: identifier
	  '='
	  '{'
	  structAssignmentList
	  '}'
	  ';'
	;

structInit
	: '{' structAssignmentList? '}'
	;

functionDeclaration
	: 'def'
	  identifier
	  '('
	  fieldList?
	  ')'
	  '->'
	  genericType
	  '{'
	  statement*
	  '}'
	;

fieldList
	: fieldDeclaration
	  (',' fieldDeclaration)*
	  ','?
	;

fieldDeclaration
	: identifier
	  ':'
	  genericType
	;

structAssignmentList
	: structFieldDeclaration
	  (',' structFieldDeclaration)*
	  ','?
	;

structFieldDeclaration
	: identifier
	  '='
	  expression
	;

genericType
	: baseType pointer*
	;

baseType
	: primitiveType
	| 'struct' identifier
	;

primitiveType
	: 'double'
	| 'int'
	| 'char'
	| 'bool'
	;

variableAssignment
	: variable
	  assignmentOperator
	  expression
	  ';'
	;

variable
	: pointer*
	  primary
	  memberAccess*
	;

statement
	: variableAssignment
	| variableDeclaration
	| structAssignment
	| expression ';'
	| forStatement
	| ifStatement
	| returnStatement
	| whileStatement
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
	: primary ( '(' arguments? ')' | '::' identifier | '->' identifier )*
	;

arguments
	: expression (',' expression)* ','?
	;

primary
	: literal
	| identifier
	| '(' expression ')'
	| structInit
	;


ifStatement
	: 'if'
	  '('
	  expression
	  ')'
	  block
	  ( 'else' block)?
	;

whileStatement
	: 'while'
	  '(' expression ')'
	  block
	;

forStatement
	: 'for'
	  '('
	  (variableDeclaration | variableAssignment | expression)?
	  ';'
	  expression?
	  ';'
	  (variableAssignment | expression)?
	  ')'
	  block
	;


returnStatement
	: 'return' expression? ';'
	;

block
	:
	'{' statement* '}'
	;


memberAccess
	: ('->' | '::') identifier
	;

assignmentOperator
	: '='
	| '<-'
	;

pointer
	: '@'
	;


identifier
	: [a-zA-Z_][a-zA-Z_0-9]*
	;

integer
	: [0-9]+
	;

double
	: [0-9]+ '.' [0-9]+
	;

char
	: '\'' ~['\r\n] '\''
	;

literal
	: integer
	| double
	| char
	| boolean
	;

boolean
	: 'true'
	| 'false'
	;


whiteSpace
	: [ \t\r\n]+ -> skip ;
