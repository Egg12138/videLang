# Module System Design for SimpleLang

## Overview
The module system will allow organizing code into reusable modules with clear boundaries and controlled visibility.

## Syntax
```simplelang
// File: math.sl
module math {
    // Private function (only visible within the module)
    fn private_helper(x: int) -> int {
        x * 2
    }
    
    // Public function (exported)
    pub fn add(a: int, b: int) -> int {
        a + b
    }
    
    pub fn multiply(a: int, b: int) -> int {
        private_helper(a) * b
    }
}

// File: main.sl
import math;

fn main() -> unit {
    let result = math::add(5, 3);
    println(result); // prints 8
    
    // This would cause an error: private_helper is not accessible
    // let error = math::private_helper(5);
}
```

## Key Features
1. **Module Declaration**: `module name { ... }`
2. **Export Control**: `pub` keyword for public items
3. **Import Statement**: `import module_name;`
4. **Qualified Access**: `module::function()`
5. **Privacy by Default**: Items are private unless marked `pub`

## Implementation Plan
1. Add `module` and `pub` keywords to lexer
2. Update AST to support module declarations
3. Add module parsing logic
4. Implement import statement parsing
5. Create module resolution system
6. Update type checker for module visibility
7. Update code generator for module structure

## File Structure
Modules will correspond 1:1 with files. The module name is derived from the filename.

## Module Resolution
- Look for `.sl` files in the current directory
- Module `math` searches for `math.sl`
- Support for nested modules (e.g., `utils::string` searches for `utils/string.sl`)