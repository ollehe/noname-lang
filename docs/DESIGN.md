# noname-lang Design Decisions

Rationale for non-obvious language design choices. Captures *why* something
is the way it is, so future-self (and readers familiar with C / Rust)
don't have to guess.

---

## `@` for pointer type and dereference

- Pointer type marker: `let p: int@`
- Dereference: `@p`

**Mnemonic:** `@x` reads as "the value **at** `x`."

**Why not `*` like C?** C overloads `*` three ways: pointer type, dereference,
multiplication. The third use creates real parser ambiguity (`a * b;` is
either multiplication or a pointer declaration, depending on whether `a` is
a typedef). Using `@` keeps `*` exclusively for multiplication, so the
grammar stays cleanly context-free with no symbol-table lookups needed.

---

## `ref` keyword for address-of (instead of `&`)

`ref x` takes the address of `x`, producing a pointer.

**Why not `&`?** C overloads `&` as both bitwise-AND and address-of, which
can confuse readers and complicate parsing. Using a keyword avoids the
collision and makes the operation self-documenting.

---

## `::` for instance field access (not scope resolution)

`point::x` accesses field `x` of struct value `point`. `ptr->x` accesses
field `x` of a pointer to a struct.

**Why not `.` like everyone else?** A `.` token conflicts with float
literals — the lexer has to decide on every `.` whether it's a decimal
point or a field separator (`1.5` vs `obj.5`). The two-character `::` token
has no such conflict; once the lexer sees `:` followed by `:`, the meaning
is unambiguous.

**Heads-up for C++ / Rust readers:** In those languages `::` means scope
resolution (`Module::function`). In noname-lang it does *not* — it's
purely instance field access. This is a deliberate convention break for
parser simplicity.

---

## Explicit `struct` keyword in type position

To use a struct as a type, you write `let p: struct Point;`, not
`let p: Point;`.

**Why?** Without the keyword, the parser would need to consult the symbol
table to decide whether `Point` is a type name or a variable identifier
(the classic C "typedef problem"). Requiring `struct` makes the
distinction syntactic, keeping the grammar context-free.

---

## Statement-oriented (not expression-oriented)

`if`, `while`, `for`, `return` are statements, not expressions. They don't
produce values. You can't write `let x = if (cond) { 1 } else { 2 };`.

**Why?** Simpler grammar, simpler type-checking, simpler parser. A
ternary operator can be added later if value-returning conditionals are
wanted.

---

## `*` reserved exclusively for multiplication

`*` is *only* the multiplication operator. It's not a pointer-type marker
(that's `@`), not a dereference (that's `@`), not anything else.

**Why?** Consequence of the `@` choice above. Keeping `*` single-purpose
eliminates the most famous parsing ambiguity in the C family.
