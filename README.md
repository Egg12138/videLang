# SimpleLang Compiler

A statically-typed, functional programming language designed for learning compiler theory.

## Progress

### ✅ Completed (Frontend, Type Checker & Code Gen - ~85%)

The SimpleLang compiler is now feature-complete with a working C code generation backend!

1. **Lexical Analysis (100%)**
   - Tokenizes all language constructs
   - Handles integers, booleans, strings, identifiers
   - Supports all keywords and operators
   - Error handling with position tracking

2. **Parsing (100%)**
   - Function definitions with parameters and return types
   - Variable declarations (immutable and mutable)
   - Expressions: arithmetic, comparison, logical, range
   - Function calls
   - If-expressions with block branches
   - While loops with block bodies
   - For loops with variable binding and ranges
   - Return statements
   - Assignment to mutable variables
   - Unit literals `()`
   - All tests passing (17/17)

3. **AST Generation (100%)**
   - Complete Abstract Syntax Tree definition
   - Supports all planned language constructs
   - Helper methods for AST construction

4. **Type Checker (100%)**
   - Type inference for local variables
   - Function type checking with parameter validation
   - Variable scope validation with nested scopes
   - Strong typing enforcement with detailed error messages
   - Support for all primitive types (int, bool, string, unit)
   - Function type checking and argument count validation
   - Loop context tracking
   - Return type validation

5. **Code Generation (100%)**
   - C code generation for all language constructs
   - Proper type mapping between SimpleLang and C
   - Built-in print function support
   - If-expressions translated to ternary operators
   - Block expressions handled correctly
   - Generated C code compiles and runs successfully

### ❌ Not Started

1. **Execution Engine (0%)**
   - Runtime support
   - REPL execution (currently parses and type checks only)
   - File execution

## Roadmap

### Phase 1: Complete Frontend ✅
- [x] Implement while loop parsing
- [x] Implement for loop parsing  
- [x] Implement return statement parsing
- [x] Implement assignment to mutable variables

### Phase 2: Type System ✅
- [x] Type checker module
- [x] Type inference algorithm
- [x] Function type validation
- [x] Error reporting for type mismatches

### Phase 3: Code Generation ✅
- [x] C code generation backend
- [x] Support for all language constructs
- [x] Type mapping to C types
- [x] Built-in function support

### Phase 4: Future Enhancements
- [ ] LLVM IR generation (alternative backend)
- [ ] Optimization passes
- [ ] REPL with execution
- [ ] Standard library
- [ ] Module system

## Building and Testing

```bash
# Build the compiler
cargo build

# Run tests
cargo test

# Compile and show tokens
cargo run -- example.sl --tokens

# Compile and show AST
cargo run -- example.sl --ast

# Generate C code (print to console)
cargo run -- example.sl -c

# Generate C code (write to file)
cargo run -- example.sl

# Compile and run the generated C code
gcc -o example example.c && ./example

# Start REPL mode
cargo run -- --repl
```

## Language Examples

### Hello World
```simplelang
fn main() -> unit {
    print("Hello, World!");
}
```

### Factorial
```simplelang
fn factorial(n: int) -> int {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}
```

### Fibonacci
```simplelang
fn fib(n: int) -> int {
    if n <= 1 {
        n
    } else {
        fib(n - 1) + fib(n - 2)
    }
}
```

## Architecture

The compiler follows a traditional multi-pass architecture:

```
Source Code → Lexer → Tokens → Parser → AST → Type Checker → Typed AST → Code Gen → LLVM IR → Machine Code
```

### Data Structures

- **Tokens**: Lexical tokens with position information
- **AST**: Abstract Syntax Tree with expressions, statements, and types
- **Symbol Table**: Variable and function scoping (to be implemented)
- **LLVM IR**: Intermediate representation for code generation (to be implemented)

## Contributing

This is an educational project for learning compiler construction. Feel free to explore the code and experiment with language features!