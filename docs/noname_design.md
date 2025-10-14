# 🧠 *noname*: A Statically Typed Systems Programming Language  
### Design and Implementation Guide  

**Author:** You  
**Implementation Language:** Rust  
**Backend:** LLVM (via [`inkwell`](https://github.com/TheDan64/inkwell))  
**Version:** Draft 0.1  

---

## 1. 🎯 Purpose and Philosophy

**noname** is a low-level, statically typed programming language designed to explore the full architecture of a compiled systems language. It emphasizes:

- **Explicitness** – no hidden allocations or runtime behavior.  
- **Static types** – compile-time guarantees for data and function signatures.  
- **Manual control** – direct memory management via pointers.  
- **C-like simplicity** – straightforward syntax and semantics, minimal abstraction.  

The goal is to understand how a real compiler—from lexer to code generation—works, not to design a new language for production.  

---

## 2. 🧱 Core Design Principles

| Principle | Description |
|------------|--------------|
| **Transparency** | Every construct maps clearly to machine semantics. |
| **Safety through explicitness** | No implicit casts, no automatic heap allocation. |
| **Orthogonality** | Small set of primitives that compose cleanly. |
| **Incremental expansion** | Language designed to grow: first functions → structs → pointers → modules. |

---

## 3. 🔤 Syntax Overview

```none
// Example
struct Point {
    x: int64;
    y: int64;
}

fn add(a: int64, b: int64) -> int64 {
    return a + b;
}

fn main() {
    let mut p: Point;
    p.x = 10;
    p.y = 20;

    let sum: int64 = add(p.x, p.y);
    print(sum);
}
```

---

## 4. 🧩 Language Features (v0.1)

### 4.1 Primitives

| Type | Description | LLVM Equivalent |
|------|--------------|----------------|
| `int64` | 64-bit signed integer | `i64` |
| `bool` | Boolean value (true/false) | `i1` |
| `char` | 8-bit character | `i8` |
| `string` | Pointer to null-terminated bytes | `i8*` |
| `*T` | Pointer to type `T` | `T*` |

---

### 4.2 Aggregates

**Structs**

- User-defined composite types with named fields.  
- Stack or heap allocated depending on context.  
- Field access via `.` operator.  

Example:
```none
struct Pair {
    left: int64;
    right: int64;
}
```

---

### 4.3 Variables

- Declared using `let`, everything is mutable
- Must include type annotation.

```none
let x: int64 = 42;
```

---

### 4.4 Control Flow

- `if`, `else`, and `while` are standard constructs.
- Conditions must evaluate to `bool`.

```none
if (x > 10) {
    print("big");
} else {
    print("small");
}
```

---

### 4.5 Functions

- Declared with `fn` keyword.
- Support parameters, return types, and recursion.
- No overloading or default arguments (for simplicity).

```none
fn mul(a: int64, b: int64) -> int64 {
    return a * b;
}
```

---

### 4.6 Pointers

- `&expr` yields an address.  
- `*ptr` dereferences a pointer.  
- No automatic deref or smart pointers.  

```none
let mut x: int64 = 10;
let px: *int64 = &x;
*px = 20;
```

---

### 4.7 Strings

- Represented as UTF-8 null-terminated byte pointers (`i8*`).  
- Literal strings allocated statically.  
- Print and concatenate via runtime support.

---

## 5. Grammar (EBNF)

```ebnf
program         = { top_level_decl } ;

top_level_decl  = func_decl | struct_decl ;

struct_decl     = "struct" , identifier , "{" , { field_decl } , "}" , ";" ;
field_decl      = identifier , ":" , type , ";" ;

func_decl       = "fn" , identifier , "(" , [ param_list ] , ")" ,
                  [ "->" , type ] , block ;

param_list      = param , { "," , param } ;
param           = identifier , ":" , type ;

block           = "{" , { statement } , "}" ;

statement       = var_decl | assignment | expr_stmt | if_stmt | while_stmt | return_stmt ;

var_decl        = "let" , [ "mut" ] , identifier , ":" , type , [ "=" , expression ] , ";" ;
assignment      = lvalue , "=" , expression , ";" ;
expr_stmt       = expression , ";" ;
if_stmt         = "if" , "(" , expression , ")" , block , [ "else" , block ] ;
while_stmt      = "while" , "(" , expression , ")" , block ;
return_stmt     = "return" , [ expression ] , ";" ;

expression      = logic_or ;
logic_or        = logic_and , { "||" , logic_and } ;
logic_and       = equality , { "&&" , equality } ;
equality        = comparison , { ("==" | "!=") , comparison } ;
comparison      = addition , { ("<" | ">" | "<=" | ">=") , addition } ;
addition        = multiplication , { ("+" | "-") , multiplication } ;
multiplication  = unary , { ("*" | "/") , unary } ;
unary           = [ ("!" | "-" | "&" | "*") ] , primary ;
primary         = number | string | char | "true" | "false" | identifier | "(" , expression , ")" ;

type            = primitive_type | pointer_type | struct_type ;
primitive_type  = "int64" | "bool" | "char" | "string" ;
pointer_type    = "*" , type ;
struct_type     = identifier ;

number          = digit , { digit } ;
string          = '"' , { any_char } , '"' ;
char            = "'" , printable_char , "'" ;
```

---

## 6. 🧠 Compiler Architecture

### 6.1 Overview

```
Source → Lexer → Parser → AST → Semantic Analyzer → LLVM IR → Machine Code
```

| Phase | Input | Output | Purpose |
|-------|--------|---------|----------|
| **Lexer** | Source code | Tokens | Convert text into lexical symbols |
| **Parser** | Tokens | AST | Build hierarchical program structure |
| **Semantic Analyzer** | AST | Annotated AST | Type checking and scope validation |
| **Code Generator** | AST | LLVM IR | Emit intermediate representation |
| **Backend** | LLVM IR | Executable | Use LLVM to compile and link |

---

## 7. 🧩 Type System

noname’s type system is static and nominal.

### 7.1 Type Categories
- **Primitive:** Built-in types (`int64`, `bool`, `char`, `string`)
- **Composite:** `struct` types
- **Derived:** Pointer types (`*T`)
- **Function types:** Signatures (used for type checking)

### 7.2 Rules
- No implicit casting.
- Pointer arithmetic disallowed (initially).
- Struct field access must match declared type.
- Assignment types must match exactly.
- Functions must return declared types.

---

## 8. 🔧 LLVM Type Mapping

| noname Type | LLVM Type |
|--------------|------------|
| `int64` | `i64` |
| `bool` | `i1` |
| `char` | `i8` |
| `string` | `i8*` |
| `*T` | `T*` |
| `struct Foo` | `%Foo = type { ... }` |

---

## 9. 🚀 Compilation Pipeline

1. **Lexical Analysis:** Tokenize source input.  
2. **Parsing:** Build AST from grammar.  
3. **Semantic Analysis:** Type checking and symbol resolution.  
4. **Code Generation:** Emit LLVM IR.  
5. **Optimization:** Run LLVM passes.  
6. **Emission:** Generate `.o` and final binary.  

Example:
```bash
$ noname build main.nn
$ llc main.ll -filetype=obj
$ clang main.o runtime.o -o main
$ ./main
```

---

## 10. 🧭 Implementation Roadmap

| Phase | Milestone | Description |
|--------|------------|--------------|
| **1** | Lexer + Token Definitions | Tokenize identifiers, literals, operators |
| **2** | Parser + AST | Implement recursive descent parser |
| **3** | Type System + Semantic Checks | Add static typing and scope analysis |
| **4** | LLVM Backend | Emit IR for arithmetic, control flow, functions |
| **5** | Structs + Pointers | Implement memory model and layout |
| **6** | Strings + Runtime | Integrate I/O and heap management |
| **7+** | Optimizations | Constant folding, dead code elimination, inlining |

---

## 11. 🧠 Future Extensions

Once the base language is complete:
- Add **modules** and imports.
- Implement **arrays** and **slices**.
- Add **heap allocation syntax** (`new`, `delete`).
- Support **function pointers**.
- Integrate **debug info** and **profiling hooks**.

---

## 12. 🧾 Summary

Building **noname** from the ground up provides:
- A deep understanding of **compiler front-end and backend design**.  
- Mastery of **LLVM IR** and code generation.  
- A foundation to explore **optimizations**, **language evolution**, and **runtime design**.  

> “To build a language is to understand computation itself.” — Anonymous compiler engineer
