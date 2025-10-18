# noname Language Roadmap (AI generated)

## Phase 1: Foundations
- [ ] Define language syntax and grammar (EBNF)
- [ ] Implement lexer (tokenization)
- [ ] Implement parser (AST construction)
- [ ] Write example programs for testing
- [ ] Validate grammar with ANTLR

## Phase 2: Semantic Analysis
- [ ] Implement type checking and symbol table
- [ ] Add struct and pointer semantics
- [ ] Handle scope and variable lifetimes
- [ ] Basic error reporting

## Phase 3: Code Generation
- [ ] Integrate LLVM backend
- [ ] Generate IR for expressions, control flow, and functions
- [ ] Support structs and pointer deref in IR
- [ ] Implement function calls and returns

## Phase 4: Runtime & Builtins
- [ ] Implement minimal runtime (I/O, memory allocation)
- [ ] Add `allocate` and `print` builtins
- [ ] Define calling conventions

## Phase 5: Tooling & Testing
- [ ] Add CLI interface for compilation
- [ ] Write unit tests for lexer, parser, and IR
- [ ] Benchmark simple programs
- [ ] Document core language features

## Phase 6: Stretch Goals
- [ ] Add optimization passes
- [ ] Improve error diagnostics
- [ ] Add modules or imports
- [ ] Write standard library
