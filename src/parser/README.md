# Parser

Role: consume token stream from the lexer and build an AST.

Inputs: `Vec<Token>`
Outputs: AST root node

---

## Algorithm: recursive descent

Each grammar rule maps directly to a function. Calling order encodes precedence — lowest precedence at the top, highest at the bottom.

```
expression
  └─ logic_or
       └─ logic_and
            └─ bit_or
                 └─ bit_xor
                      └─ bit_and
                           └─ bit_shift
                                └─ equality
                                     └─ comparison
                                          └─ term
                                               └─ factor
                                                    └─ unary
                                                         └─ postfix
                                                              └─ primary
```

---

## Primitives

```
peek()       // return current token without consuming
advance()    // consume and return current token
expect(T)    // consume if current token is T, else emit error
```

---

## Expression parsing

### Binary expressions (left-associative)

All levels from `logic_or` down to `term`/`factor` follow the same pattern:

```
fn logic_or():
    left = logic_and()
    while peek() == OR:
        op = advance()
        right = logic_and()
        left = BinaryNode(op, left, right)
    return left
```

### Unary (right-associative)

```
fn unary():
    if peek() is '!' | '-' | '~' | '@' | ref:
        op = advance()
        operand = unary()       // recurse
        return UnaryNode(op, operand)
    return postfix()
```

### Postfix (calls, field access)

```
fn postfix():
    expr = primary()
    loop:
        if peek() == '('  → parse argument list, wrap in CallNode
        if peek() == '->' → advance, expect IDENTIFIER, wrap in FieldAccessNode
        if peek() == '::' → advance, expect IDENTIFIER, wrap in ScopeNode
        else break
    return expr
```

### Primary (atoms)

```
fn primary():
    INT_LITERAL    → LiteralNode
    DOUBLE_LITERAL → LiteralNode
    CHAR_LITERAL   → LiteralNode
    STRING_LITERAL → LiteralNode
    BOOLEAN        → LiteralNode
    NULL           → LiteralNode
    IDENTIFIER     → IdentifierNode
    '('            → advance, parse expression(), expect ')', return expr
    '{'            → parse struct literal field list
    else           → error
```

---

## Statement parsing

```
fn statement():
    LET        → variable_declaration
    IF         → if_statement
    WHILE      → while_statement
    FOR        → for_statement
    RETURN     → return_statement
    '{'        → block
    else       → expression statement (expression followed by ';')
```

---

## Declaration parsing

```
fn declaration():
    LET    → variable_declaration
    DEF    → function_declaration
    STRUCT → struct_declaration
```

---

## End

Parser halts when it reaches `EOF`. Any unconsumed tokens before `EOF` are an error.
