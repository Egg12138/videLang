# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

SimpleLang is an educational compiler project for a statically-typed, functional programming language. The compiler follows a traditional multi-pass architecture but is currently incomplete - only the frontend (lexer, parser, AST) is implemented, while the backend (type checker, LLVM code generation, execution) is missing.

## Common Commands

### Building and Testing
```bash
# Build the compiler
cargo build

# Run all tests
cargo test

# Run specific test modules
cargo test lexer::tests
cargo test parser::tests

# Run with verbose output to see test details
cargo test -- --nocapture
```

### Running the Compiler
```bash
# Compile and show tokens
cargo run -- test.sl --tokens

# Compile and show AST
cargo run -- test.sl --ast

# Start REPL mode
cargo run -- --repl

# Compile with debug output
cargo run -- debug.sl --tokens --ast
```

### Development Commands
```bash
# Format code
cargo fmt

# Check for warnings
cargo check

# Run clippy lints
cargo clippy
```

## Architecture and Implementation Status

### Completed Components (Frontend)
- **Lexer** (`src/lexer.rs`): Complete tokenizer with position tracking and comprehensive error handling
- **Parser** (`src/parser.rs`): Recursive descent parser with operator precedence (mostly complete, 2 failing tests)
- **AST** (`src/ast.rs`): Complete Abstract Syntax Tree definitions matching the architecture
- **CLI** (`src/main.rs`): Full command-line interface with REPL support

### Missing Components (Backend)
- **Type Checker**: Not implemented - needs type inference, function type checking, scope validation
- **Code Generation**: Not implemented - needs LLVM IR generation using inkwell crate
- **Execution**: Not implemented - needs LLVM JIT compilation and runtime

## Current Issues

1. **Parser Test Failures**:
   - If-expression parsing fails on brace handling
   - Variable declaration with unit type fails to parse

2. **Missing Dependencies**:
   - `inkwell` crate for LLVM integration (commented out in Cargo.toml)

3. **Unimplemented Language Features**:
   - While and For loop parsing
   - Return statement parsing
   - Assignment statements
   - Full type system enforcement

## Key Files

- `SimpleLang.md`: Complete language specification with syntax and examples
- `compiler_architecture.md`: Detailed architecture plan and data structures
- `test.sl`/`debug.sl`: Sample programs for testing
- `src/`: Source code with modular organization

## Development Notes

- The project uses Rust 2021 edition
- Error handling uses `thiserror` for custom error types
- Colored output via `colored` crate
- REPL functionality with `rustyline` for history
- Test files use `.sl` extension for SimpleLang source files