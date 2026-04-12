# Lexer

Role: convert source text → token stream consumed by the parser.

Inputs: `String`
Outputs: `(Vec<Token>, Vec<LexerError>)`

---

## Token types

Keywords: `let struct def if else return while for`
Identifiers: `[A-Za-z_][A-Za-z0-9_]*`
Literals: `INTEGER DOUBLE CHAR BOOLEAN STRING`
Operators: `+ - * / % & | ^ << >> == != <= >= < > = ! ~`
Symbols: `@ :: ->`
Punctuation: `{ } ( ) ; , :`

Whitespace and comments skipped.

---

## Design

Classify the current character and dispatch:

```
whitespace      → skip (track newlines for line counter)
'//'            → skip until end of line
digit           → scan number literal
letter/_        → scan identifier or keyword
'\''            → scan char literal
'"'             → scan string literal
operator/punct  → longest match
else            → emit error, continue
```

### Longest match (symbols)

```
peek next char
if current + next form a two-char token (==, !=, <=, >=, <<, >>, ->, ::)
    consume both, emit two-char token
else
    emit single-char token
```

### Identifier / keyword

```
read [A-Za-z_][A-Za-z0-9_]*
if lexeme in keyword table → emit keyword token
else                       → emit IDENTIFIER
```

### Number literal

```
read digits
if next char is '.' → read decimal part, emit DOUBLE
else                → emit INTEGER
```

### Char literal

```
expect '\''
read one non-quote char
expect '\''
emit CHAR
```

### String literal

```
expect '"'
read until '"'
expect '"'
emit STRING
```

---

## Token struct

```
type    // TokenType variant
lexeme  // raw source text
line    // 1-based line number
column  // 1-based column number
```

Ends with an `EOF` token.
