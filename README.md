# LQL — Lazy Query Language

ECS 240 Final Project, Fall 2026
Group: David Rambo, Joseph Luna, Sudarsan Srivathsun

A statically-typed query language with cost-limited lazy search, written in Rust.

## Build

Requires Rust (edition 2021 or later).

```
cargo build --release
```

## Run

Three modes:

```
# Open an interactive REPL
./target/release/lql

# Parse, type-check, and run a script
./target/release/lql examples/demo.lql

# Parse and type-check only (no execution)
./target/release/lql --checker examples/demo.lql
```

## Example

```
Create Photo (id Int Primary Key, tag Text, score Float,);
Insert Photo Values ((1, "cat", 0.9), (2, "dog", 0.4), (3, "cat", 0.7));
Index Photo tag;
Search Photo Filter (tag, == "cat") Limit 10;
```

See `examples/` for more.

## Tests

```
cargo test
```

80 tests across lexer, parser, type checker, interpreter, and database.

## Repository layout

- `src/lexer.rs` — tokenizer with miette error messages
- `src/parser.rs` — recursive descent + Pratt precedence
- `src/ast.rs`, `src/types.rs` — shared AST and type definitions
- `src/checker.rs` — static type checker (single-pass, dual environments)
- `src/interpreter.rs` — tree-walking evaluator
- `src/db.rs` — in-memory database with sorted-position indexes
- `src/main.rs` — CLI with REPL, script run, check-only modes
- `examples/` — sample .lql programs

## Report

See `ECS240_LQL_Final_Report.pdf` for the full write-up.