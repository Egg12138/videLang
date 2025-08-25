# SimpleLang Language Specification

## Overview
SimpleLang is a statically-typed, functional programming language designed for learning compiler theory. It is Turing complete with a simple but strong type system.

## Lexical Structure

### Identifiers
- Start with letter or underscore
- Followed by letters, digits, or underscores
- Case-sensitive

### Literals
- Integers: `123`, `-456`
- Booleans: `true`, `false`
- Strings: `"hello world"`
- Unit: `()`

### Keywords
- `fn` - function definition
- `let` - variable binding
- `mut` - mutable variable
- `if`/`else` - conditional
- `while` - loop
- `for` - iteration
- `in` - range iteration
- `return` - function return
- `true`, `false` - boolean literals

## Syntax

### Function Definition
```
fn name(param1: Type1, param2: Type2) -> ReturnType {
    // function body
    return expression;
}
```

### Variable Binding
```
let x: int = 42;          // immutable
let mut y: int = 10;      // mutable
```

### Types
- Primitive: `int`, `bool`, `string`, `unit`
- Function: `(Type1, Type2) -> ReturnType`

### Expressions
- Arithmetic: `+`, `-`, `*`, `/`, `%`
- Comparison: `==`, `!=`, `<`, `>`, `<=`, `>=`
- Logical: `&&`, `||`, `!`
- Function call: `func(arg1, arg2)`

### Control Flow
```
if condition {
    // then branch
} else {
    // else branch
}

while condition {
    // loop body
}

for i in 0..10 {
    // loop body
}
```

## Type System
- Strong static typing
- Type inference for local variables
- No implicit type conversions
- Function types are first-class

## Examples

### Hello World
```
fn main() -> unit {
    print("Hello, World!");
}
```

### Factorial
```
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1;
    } else {
        return n * factorial(n - 1);
    }
}
```

### Fibonacci
```
fn fib(n: int) -> int {
    if n <= 1 {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}
```