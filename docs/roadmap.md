# noname Compiler Roadmap

ANTLR is used only to verify grammar correctness.
All compiler components are implemented by hand.

---

## Phase 1: Syntax and Grammar ✅
- [x] Define language grammar (ANTLR4)
- [x] Validate syntax using ANTLR parser
- [x] CI grammar checks
- [ ] Write a set of canonical example programs

**Output:** Grammar locked. Syntax errors detected clearly.

---

## Phase 2: Hand-Written Frontend (Parser)
- [x] Implement custom lexer
- [ ] Implement custom recursive-descent parser
- [ ] Build your own AST types
- [ ] Track source positions for error reporting
- [ ] AST dumper/pretty-printer

**Output:** Full AST from source code.

---

## Phase 3: Semantic Analysis (Static Checks)
- [ ] Symbol table with lexical scoping
- [ ] Variable declarations and shadowing rules
- [ ] Type checking (int, bool, double, char, struct, pointer)
- [ ] Lvalue vs rvalue validation
- [ ] Function signatures + return type checking
- [ ] Struct field validation

**Output:** Typed AST or precise semantic errors.

---

## Phase 4: LLVM IR Code Generation
- [ ] Integrate LLVM API (builder)
- [ ] Lower all expressions + statements to IR
- [ ] Control flow: if/else, for, while
- [ ] Function calls + returns
- [ ] Struct layout + GEP for field access
- [ ] Pointer load/store and dereference rules

**Output:** Valid `.ll` or in-memory IR for execution.

---

## Phase 5: Runtime & Linking
- [ ] Minimal runtime (I/O, allocation)
- [ ] Link runtime into final binary
- [ ] Document ABI decisions (calling conventions)

**Output:** Executable that runs noname programs.

---

## Phase 6: Tooling & Tests
- [ ] Compiler CLI: `nonamec input.nn -o output`
- [ ] `--ast` and `--ir` debug output modes
- [ ] Unit tests for lexer/parser/semantics
- [ ] Integration tests: full compile + run
- [ ] Example programs as part of CI

**Output:** Stable development workflow and tooling.

---

## Phase 7: Stretch Goals (Optional)
- [ ] LLVM optimization passes
- [ ] Enhanced diagnostics (error underlines, hints)
- [ ] Modules/imports
- [ ] Standard library expansion
- [ ] Editor support via LSP

**Output:** Production-grade language features.

---

### Current Status Summary

| Component | Status |
|----------|--------|
| Grammar | ✅ done |
| Syntax verification via ANTLR | ✅ done |
| Custom frontend | 🚧 next |
| LLVM backend | ⏳ planned |
| Tooling & runtime | ⏳ planned |

---

Progress begins at **Phase 2**.
