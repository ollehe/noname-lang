Lexer role: convert characters → tokens that the parser consumes.

Inputs: source text (string)
Outputs: token stream: `(type, lexeme, position)`

Token types come from your grammar keywords and operators:
`LET STRUCT DEF IF ELSE RETURN WHILE FOR`
`IDENTIFIER`
`INTEGER DOUBLE CHAR BOOLEAN`
symbols: `+ - * / % & | ^ << >> == != <= >= < > = <-`
`@ :: ->`
punctuation: `{ } ( ) ; ,`

Whitespace and comments skipped.

---

Design:

1. current index `i`
2. peek current char
3. classify and dispatch:

   * whitespace → skip
   * digits → number literal scan
   * letters/underscore → identifier/keyword scan
   * quotes → char literal scan
   * operators → longest match rule
   * else: error

Longest match:

```
if next two chars form '<<' or '>>' then emit SHIFT
else if next two form '->' or '::' etc
else check single symbols
```

Identifier or keyword:

```
read [A-Za-z_][A-Za-z0-9_]*
if matches keyword table then token=keyword
else token=IDENTIFIER
```

Number literal:

```
read digits
if next is '.' then read decimal part
emit INTEGER or DOUBLE based on presence of dot
```

Char literal:

```
expect '\''
read one non-quote char
expect '\''
emit CHAR
```

Comments:

```
if '//' then skip until end of line
```

Emit token struct:

```
type
lexeme
line, column   // track for errors
```

End:

```
emit EOF
```

This spec is enough to implement your lexer in any language.
