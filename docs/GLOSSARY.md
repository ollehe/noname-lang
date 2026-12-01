# noname-lang Glossary & Concept Cheat Sheet

A reference for the vocabulary of grammars, parsers, and ASTs as it applies to this project.

---

## The Big Picture: Compiler Front-End Stages

```
source code  →  [lexer]  →  tokens  →  [parser]  →  AST  →  [later stages]
```

| Stage | Input | Output | Job |
|---|---|---|---|
| **Lexer** (tokenizer) | raw text | flat list of tokens | recognize words/symbols |
| **Parser** | tokens | tree (AST) | recognize structure |

---

## Grammar Vocabulary

| Term | What it means | Example from `NoName.g4` |
|---|---|---|
| **Grammar** | The formal spec of valid syntax | `NoName.g4` |
| **Production rule** | One rule defining a syntactic construct | `expression : logic_or ;` |
| **Terminal** | A leaf token — comes from the lexer, can't be broken down further | `INTEGER`, `IDENTIFIER`, `'+'`, `STRUCT` |
| **Non-terminal** | A rule that's defined in terms of other rules | `expression`, `statement`, `block` |
| **Alternative** | A choice (`\|` between options) | `primitive_type : 'int' \| 'bool' \| ...` |
| **Sequence** | Concatenated parts in order | `if_statement : IF '(' expression ')' block` |
| **Lexer rule** | UPPERCASE — defines a terminal | `IDENTIFIER : [a-zA-Z_]...` |
| **Parser rule** | lowercase — defines structure | `expression : logic_or ;` |

---

## EBNF Operators (the suffixes inside rules)

| Symbol | Meaning | Example |
|---|---|---|
| `?` | optional (zero or one) | `(ELSE block)?` |
| `*` | zero or more | `declaration*` |
| `+` | one or more | `[0-9]+` |
| `\|` | alternative | `'!=' \| '=='` |
| `( ... )` | grouping | `('+' \| '-')` |

---

## Expression vs Statement

| | Expression | Statement |
|---|---|---|
| **Produces** | a value | an effect (side-effect on state) |
| **Has a type** | yes | no |
| **Composable** | yes (nests in other expressions) | usually no |
| **Example** | `1 + 2`, `f(x)`, `p->field` | `let x = 5;`, `if (...) {...}`, `return x;` |
| **Bridge** | `expression ';'` is a valid statement (compute & discard) | — |

**Language style:** statement-oriented (C, Go, Java, **noname-lang**) keeps them separate. Expression-oriented (Rust, OCaml, Lisp) makes nearly everything an expression.

---

## Operator Position Vocabulary

| Term | Position | Examples |
|---|---|---|
| **Prefix** (a.k.a. **unary**) | before operand | `!x`, `-5`, `@p`, `ref x` |
| **Infix** (a.k.a. **binary**) | between operands | `a + b`, `x == y` |
| **Postfix** | after operand | `f(args)`, `p->field`, `x::y` |

In `NoName.g4` these correspond to the rules `unary`, the binary cascade (`logic_or` ↓ `factor`), and `postfix_part`.

---

## Unary Operators in noname-lang

| Op | Name | Operand | Result |
|---|---|---|---|
| `!` | logical NOT | bool | bool (`!true → false`) |
| `~` | bitwise NOT | int | int (`~5 → -6`, flips bits) |
| `-` | arithmetic negation | number | number |
| `@` | dereference | pointer | pointed-to value |
| `ref` | take reference | value | pointer |

**`!` vs `~`:** `!` cares about *truth*, `~` cares about *bits*.

`@` is overloaded: it's both the pointer-type marker (`int@`) and the dereference prefix operator (`@x`). This is parser-clean because the contexts are syntactically distinct (after `:` you're in a type position).

---

## Precedence & Associativity

| Term | Meaning |
|---|---|
| **Precedence** | Which operator binds tighter. `*` has higher precedence than `+`, so `1 + 2 * 3 = 1 + (2 * 3)`. |
| **Associativity** | When two operators have the same precedence, which side groups first. Left-assoc: `1-2-3 = (1-2)-3`. Right-assoc: `a=b=c = a=(b=c)`. |
| **Precedence cascade** | The grammar style where each precedence level has its own rule, calling the next-tighter level (what `NoName.g4` uses). |

In a precedence cascade, **precedence is encoded by which rule calls which**. `factor` binds tighter than `term` because `term` is built from `factor`s. Associativity is encoded by the loop structure (`*` makes it left-associative; recursion makes it right-associative).

---

## Grammar → AST Methodology

**Two shapes from grammar rules:**

| Grammar shape | Rust type |
|---|---|
| `A : B C D ;` (sequence) | `struct` |
| `A : B \| C \| D ;` (alternatives) | `enum` |

**Translating expression precedence ladders:**

1. Don't mirror the precedence levels in the AST — collapse them into one flat enum.
2. **Start at the leaves** (`primary`, `literal`) — they carry the data.
3. Walk up: each level either introduces a new operator (→ variant) or is pure pass-through (→ skip).
4. Precedence lives in the **parser's call chain**, not in AST shape.

**Pass-through rule:** if a grammar rule just delegates with no operator possible (like `expression : logic_or`), it produces no variant.

---

## Recursive Enums: When You Need `Box<T>`

Recursive types must have **fixed size**, so direct recursion needs indirection.

| Container | Box needed? | Why |
|---|---|---|
| `Variant(Expression)` | yes | inline, infinite size without box |
| `Box<Expression>` | no | already a box |
| `Vec<Expression>` | no | Vec stores items on heap |
| `Vec<(String, Expression)>` | no | same — Vec is heap-indirect |
| `Option<Expression>` | yes | Option stores T inline |
| `Box<Option<Expression>>` | no | Box wraps the Option |

**Rule of thumb:** "Is the inner `Expression` stored *directly inline*?" If yes, box it.

---

## Parser Strategies (just so you've heard the names)

| Strategy | Idea |
|---|---|
| **Recursive descent** | One function per non-terminal; the call structure mirrors the grammar. (What this project will use.) |
| **Pratt parsing** | Specialized for expressions; uses operator precedence tables instead of cascade rules. |
| **LL(k)** | Top-down, k tokens of lookahead. Recursive descent is hand-written LL. |
| **LR(k)** | Bottom-up, builds up from leaves. What `yacc` / `bison` generate. |
| **PEG** | Parsing Expression Grammar — like CFG but `\|` is *ordered* (first match wins). |

---

## AST Vocabulary

| Term | Meaning |
|---|---|
| **AST** (Abstract Syntax Tree) | The tree the parser produces. "Abstract" because it drops syntactic noise (parens, semicolons, keywords) and keeps only meaning. |
| **CST** (Concrete Syntax Tree) / parse tree | A tree that mirrors the grammar literally, including every token. Rare to materialize; usually you skip straight to AST. |
| **Node** | One element in the AST — a struct or enum variant. |
| **Leaf** | A node with no children — typically literals and identifiers. |
| **Visitor** | A pattern for walking an AST and doing something at each node (used in type-checking, codegen). |

---

## Grammar Property Vocabulary

| Term | Meaning |
|---|---|
| **Ambiguous** | A grammar where one input has multiple valid parse trees. Usually fixed via precedence rules. |
| **Left-recursive** | A rule that calls itself first: `A : A x \| y`. Causes infinite recursion in recursive-descent parsers; ANTLR4 handles it for you, hand-written parsers can't. |
| **Context-free** (CFG) | Rules don't depend on surrounding context. Most programming languages are *almost* context-free (C is famously not, due to the `*` ambiguity). |
| **Lookahead** | How many tokens ahead the parser peeks to decide which rule to apply. |
