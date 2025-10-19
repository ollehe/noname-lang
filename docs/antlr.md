// ---------- Grammar Declaration ----------
grammar MyGrammar;

// ---------- Parser Rules ----------
ruleName
  : alternative1
  | alternative2
  | ...
  ;

// Example
expr
  : expr ('*' | '/') expr
  | expr ('+' | '-') expr
  | INT
  | ID
  ;

// ---------- Lexer Rules ----------
TOKEN_NAME : pattern ;
WS          : [ \t\r\n]+ -> skip ;

// ---------- Literals ----------
'a'         // character literal
"keyword"   // string literal (rare; usually single quotes)

// ---------- Operators ----------
A B         // sequence
A | B       // alternation (choice)
A?          // optional
A*          // zero or more
A+          // one or more
(A B)       // grouping
~A          // not (negation)
-> skip     // skip token
-> more     // continue matching (lexer)

// ---------- Tokens ----------
ID   : [a-zA-Z_][a-zA-Z_0-9]* ;
INT  : [0-9]+ ;
FLOAT: [0-9]+ '.' [0-9]+ ;
WS   : [ \t\r\n]+ -> skip ;

// ---------- Fragments ----------
fragment DIGIT : [0-9] ;
fragment LETTER: [a-zA-Z] ;

// ---------- Lexer Modes ----------
mode STRING_MODE;

STRING_TEXT : ~["\r\n]+ -> more ;
STRING_END  : '"' -> popMode ;

// ---------- Comments ----------
'//' ~[\r\n]* -> skip ;        // single-line
'/*' .*? '*/' -> skip ;        // multi-line

// ---------- Semantic Actions ----------
rule : TOKEN {actionCode;} ;

// ---------- Predicates ----------
rule : {condition}? TOKEN ;

// ---------- Channels ----------
TOKEN : ... -> channel(HIDDEN) ;

// ---------- Imports ----------
import OtherGrammar;

// ---------- Rule Labeling ----------
expr
  : left=expr op=('+' | '-') right=expr
  ;

// ---------- Lexer Actions ----------
TOKEN : [a-z]+ {setText(getText().toUpperCase());} ;

// ---------- Parser Entry Point ----------
start : ruleName+ EOF ;
