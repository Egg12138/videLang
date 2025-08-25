# SimpleLang Compiler Architecture

## Overview
The SimpleLang compiler follows a traditional multi-pass architecture with the following phases:

1. **Lexical Analysis** (Lexer)
2. **Parsing** (Parser)
3. **Semantic Analysis** (Type Checker)
4. **Code Generation** (LLVM IR)
5. **Optimization** (LLVM)
6. **Execution** (LLVM JIT)

## Compiler Pipeline

```
Source Code (.sl) → Lexer → Tokens → Parser → AST → Type Checker → Typed AST → Code Generator → LLVM IR → LLVM → Machine Code
```

## Data Structures

### Tokens
```rust
enum Token {
    // Literals
    Int(i64),
    Bool(bool),
    String(String),
    Unit,
    
    // Identifiers
    Ident(String),
    
    // Keywords
    Fn, Let, Mut, If, Else, While, For, In, Return,
    
    // Operators
    Plus, Minus, Multiply, Divide, Modulo,
    Equals, NotEquals, Less, Greater, LessEq, GreaterEq,
    And, Or, Not,
    
    // Punctuation
    LParen, RParen, LBrace, RBrace, LBracket, RBracket,
    Comma, Semicolon, Colon, Arrow,
    
    // Special
    EOF,
}
```

### Abstract Syntax Tree (AST)
```rust
enum Expr {
    Int(i64),
    Bool(bool),
    String(String),
    Unit,
    Ident(String),
    
    BinaryOp(Box<Expr>, BinaryOp, Box<Expr>),
    UnaryOp(UnaryOp, Box<Expr>),
    
    Call(Box<Expr>, Vec<Expr>),
    
    If(Box<Expr>, Box<Expr>, Option<Box<Expr>>),
    While(Box<Expr>, Box<Expr>),
    For(String, Box<Expr>, Box<Expr>),
    
    Block(Vec<Stmt>),
    Return(Option<Box<Expr>>),
}

enum Stmt {
    Let(String, Option<Type>, Expr),
    LetMut(String, Option<Type>, Expr),
    Assign(String, Expr),
    Expr(Expr),
    Return(Expr),
}

enum Type {
    Int,
    Bool,
    String,
    Unit,
    Function(Vec<Type>, Box<Type>),
}

struct Function {
    name: String,
    params: Vec<(String, Type)>,
    return_type: Type,
    body: Vec<Stmt>,
}
```

## Modules

### 1. Lexer (`lexer.rs`)
- **Purpose**: Convert source code into tokens
- **Input**: Source code string
- **Output**: Vec<Token>
- **Features**: 
  - Error handling for invalid characters
  - Position tracking (line, column)
  - String literal parsing

### 2. Parser (`parser.rs`)
- **Purpose**: Build AST from tokens
- **Input**: Vec<Token>
- **Output**: AST (Program)
- **Features**:
  - Recursive descent parsing
  - Operator precedence
  - Error recovery
  - Position tracking

### 3. Type Checker (`type_checker.rs`)
- **Purpose**: Ensure type safety
- **Input**: AST
- **Output**: Typed AST or TypeError
- **Features**:
  - Type inference
  - Function type checking
  - Variable scope checking
  - Strong typing enforcement

### 4. Code Generator (`code_gen.rs`)
- **Purpose**: Generate LLVM IR
- **Input**: Typed AST
- **Output**: LLVM IR
- **Features**:
  - LLVM IR generation
  - Basic optimization
  - JIT compilation support

### 5. Main (`main.rs`)
- **Purpose**: CLI interface and orchestration
- **Features**:
  - File I/O
  - Error reporting
  - REPL mode
  - JIT execution

## Error Handling

### Error Types
- `LexicalError`: Invalid characters, unterminated strings
- `ParseError`: Syntax errors, unexpected tokens
- `TypeError`: Type mismatches, undefined variables
- `CodegenError`: Code generation failures

### Error Reporting
- Line and column numbers
- Contextual information
- Suggested fixes
- Color-coded output

## Testing Strategy

### Unit Tests
- Lexer: Test tokenization of all token types
- Parser: Test parsing of all AST nodes
- Type Checker: Test type inference and checking
- Code Generator: Test LLVM IR generation

### Integration Tests
- End-to-end compilation of sample programs
- REPL functionality testing
- Error handling verification

### Examples
- Fibonacci sequence
- Factorial calculation
- String manipulation
- Higher-order functions

## Build System

### Cargo.toml
```toml
[package]
name = "simplelang"
version = "0.1.0"
edition = "2021"

[dependencies]
inkwell = { version = "0.2", features = ["llvm15-0"] }
thiserror = "1.0"
clap = { version = "4.0", features = ["derive"] }
colored = "2.0"
```

### Build Process
1. `cargo build` - Build the compiler
2. `cargo test` - Run all tests
3. `cargo run -- file.sl` - Compile and run a file
4. `cargo run -- --repl` - Start REPL