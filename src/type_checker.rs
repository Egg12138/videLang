use std::collections::HashMap;
use std::path::Path;
use thiserror::Error;
use crate::ast::*;
use crate::module_resolver::ModuleResolver;

#[derive(Debug, Error)]
pub enum TypeError {
    #[error("Type mismatch: expected {expected}, found {found}")]
    TypeMismatch { expected: String, found: String },
    
    #[error("Undefined variable '{0}'")]
    UndefinedVariable(String),
    
    #[error("Undefined function '{0}'")]
    UndefinedFunction(String),
    
    #[error("Wrong number of arguments: expected {expected}, found {found}")]
    ArgumentCountMismatch { expected: usize, found: usize },
    
    #[error("Cannot assign to immutable variable '{0}'")]
    AssignToImmutable(String),
    
    #[error("Return type mismatch: expected {expected}, found {found}")]
    ReturnMismatch { expected: String, found: String },
    
    #[error("Cannot return from top level")]
    ReturnAtTopLevel,
    
    #[error("Break or continue outside of loop")]
    BreakContinueOutsideLoop,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub type_: Type,
    pub mutable: bool,
}

#[derive(Debug)]
pub struct Scope {
    symbols: HashMap<String, Symbol>,
    parent: Option<usize>,
}

#[derive(Debug)]
pub struct TypeChecker {
    scopes: Vec<Scope>,
    current_function: Option<(String, Type)>,
    in_loop: bool,
    module_resolver: Option<ModuleResolver>,
    current_file: String,
}

impl TypeChecker {
    pub fn new() -> Self {
        TypeChecker {
            scopes: vec![Scope::new(None)], // Global scope
            current_function: None,
            in_loop: false,
            module_resolver: None,
            current_file: String::new(),
        }
    }
    
    pub fn with_module_resolver(module_resolver: ModuleResolver, current_file: String) -> Self {
        TypeChecker {
            scopes: vec![Scope::new(None)], // Global scope
            current_function: None,
            in_loop: false,
            module_resolver: Some(module_resolver),
            current_file,
        }
    }
    
    pub fn check_program(&mut self, program: &Program) -> Result<(), TypeError> {
        // Declare built-in functions
        self.declare_builtin_functions()?;
        
        // First pass: collect all function declarations
        for function in &program.functions {
            self.declare_function(function)?;
        }
        
        // Check top-level statements
        for stmt in &program.statements {
            self.check_statement(stmt)?;
        }
        
        // Second pass: check all function bodies
        for function in &program.functions {
            self.check_function(function)?;
        }
        
        Ok(())
    }
    
    fn declare_builtin_functions(&mut self) -> Result<(), TypeError> {
        // Declare print function: print(any) -> unit
        let print_type = Type::Function(
            vec![Type::Int], // We'll check this more flexibly in the call checking
            Box::new(Type::Unit),
        );
        
        let print_symbol = Symbol {
            name: "print".to_string(),
            type_: print_type,
            mutable: false,
        };
        
        self.scopes[0].symbols.insert("print".to_string(), print_symbol);
        
        // Declare println function: println(any) -> unit
        let println_type = Type::Function(
            vec![Type::Int],
            Box::new(Type::Unit),
        );
        
        let println_symbol = Symbol {
            name: "println".to_string(),
            type_: println_type,
            mutable: false,
        };
        
        self.scopes[0].symbols.insert("println".to_string(), println_symbol);
        
        // Declare input function: input() -> string
        let input_type = Type::Function(
            vec![],
            Box::new(Type::String),
        );
        
        let input_symbol = Symbol {
            name: "input".to_string(),
            type_: input_type,
            mutable: false,
        };
        
        self.scopes[0].symbols.insert("input".to_string(), input_symbol);
        
        // Declare len function: len(string) -> int
        let len_type = Type::Function(
            vec![Type::String],
            Box::new(Type::Int),
        );
        
        let len_symbol = Symbol {
            name: "len".to_string(),
            type_: len_type,
            mutable: false,
        };
        
        self.scopes[0].symbols.insert("len".to_string(), len_symbol);
        
        Ok(())
    }
    
    fn declare_function(&mut self, function: &Function) -> Result<(), TypeError> {
        let function_type = Type::Function(
            function.params.iter().map(|(_, t)| t.clone()).collect(),
            Box::new(function.return_type.clone()),
        );
        
        let symbol = Symbol {
            name: function.name.clone(),
            type_: function_type,
            mutable: false,
        };
        
        self.scopes[0].symbols.insert(function.name.clone(), symbol);
        Ok(())
    }
    
    fn check_function(&mut self, function: &Function) -> Result<(), TypeError> {
        // Set current function context
        self.current_function = Some((function.name.clone(), function.return_type.clone()));
        
        // Create new scope for function parameters
        self.enter_scope();
        
        // Declare parameters
        for (name, type_) in &function.params {
            let symbol = Symbol {
                name: name.clone(),
                type_: type_.clone(),
                mutable: false,
            };
            self.declare_symbol(symbol)?;
        }
        
        // Check function body
        for stmt in &function.body {
            self.check_statement(stmt)?;
        }
        
        // Check that function returns correct type if non-unit
        if function.return_type != Type::Unit {
            // For now, we'll do a simple check - in a real implementation
            // we'd need to track all possible return paths
        }
        
        // Exit function scope
        self.exit_scope();
        self.current_function = None;
        
        Ok(())
    }
    
    fn check_statement(&mut self, stmt: &Stmt) -> Result<(), TypeError> {
        match stmt {
            Stmt::Let { name, type_, value } => {
                let value_type = self.check_expression(value)?;
                
                // If type is explicitly specified, check it matches
                if let Some(expected_type) = type_ {
                    if expected_type != &value_type {
                        return Err(TypeError::TypeMismatch {
                            expected: expected_type.to_string(),
                            found: value_type.to_string(),
                        });
                    }
                }
                
                let symbol = Symbol {
                    name: name.clone(),
                    type_: value_type,
                    mutable: false,
                };
                self.declare_symbol(symbol)?;
            }
            
            Stmt::LetMut { name, type_, value } => {
                let value_type = self.check_expression(value)?;
                
                // If type is explicitly specified, check it matches
                if let Some(expected_type) = type_ {
                    if expected_type != &value_type {
                        return Err(TypeError::TypeMismatch {
                            expected: expected_type.to_string(),
                            found: value_type.to_string(),
                        });
                    }
                }
                
                let symbol = Symbol {
                    name: name.clone(),
                    type_: value_type,
                    mutable: true,
                };
                self.declare_symbol(symbol)?;
            }
            
            Stmt::Assign { name, value } => {
                let value_type = self.check_expression(value)?;
                
                // Look up the variable
                if let Some(symbol) = self.lookup_symbol(name) {
                    if !symbol.mutable {
                        return Err(TypeError::AssignToImmutable(name.clone()));
                    }
                    if symbol.type_ != value_type {
                        return Err(TypeError::TypeMismatch {
                            expected: symbol.type_.to_string(),
                            found: value_type.to_string(),
                        });
                    }
                } else {
                    return Err(TypeError::UndefinedVariable(name.clone()));
                }
            }
            
            Stmt::Expr(expr) => {
                self.check_expression(expr)?;
            }
            
            Stmt::Return(value) => {
                let return_type = if let Some((_, return_type)) = &self.current_function {
                    return_type.clone()
                } else {
                    return Err(TypeError::ReturnAtTopLevel);
                };
                
                let value_type = match value {
                    Some(expr) => self.check_expression(expr)?,
                    None => Type::Unit,
                };
                if return_type != value_type {
                    return Err(TypeError::ReturnMismatch {
                        expected: return_type.to_string(),
                        found: value_type.to_string(),
                    });
                }
            }
            
            Stmt::Module { name, items } => {
                // Add module functions to symbol table with qualified names
                for item in items {
                    match item {
                        ModuleItem::Function(func) => {
                            // Check the function first
                            self.check_function(func)?;
                            
                            // Add qualified name to symbol table
                            let qualified_name = format!("{}::{}", name, func.name);
                            // Create a function type for the symbol
                            let param_types: Vec<Type> = func.params.iter().map(|(_, t)| t.clone()).collect();
                            let func_type = Type::Function(param_types, Box::new(func.return_type.clone()));
                            let symbol = Symbol {
                                name: qualified_name.clone(),
                                type_: func_type,
                                mutable: false,
                            };
                            
                            // Add to current scope
                            if let Some(scope) = self.scopes.last_mut() {
                                scope.symbols.insert(qualified_name, symbol);
                            }
                        }
                        ModuleItem::Statement(_) => {
                            // Statements in modules are not supported
                        }
                    }
                }
            }
            
            Stmt::Import { module_name } => {
                if let Some(ref mut resolver) = self.module_resolver {
                    // Resolve the import
                    match resolver.resolve_import(module_name, Path::new(&self.current_file)) {
                        Ok(module) => {
                            // Add exported functions to the current scope
                            for item in &module.items {
                                if let ModuleItem::Function(func) = item {
                                    if matches!(func.visibility, Visibility::Public) {
                                        let qualified_name = format!("{}::{}", module_name, func.name);
                                        // Create a function type for the symbol
                                        let param_types: Vec<Type> = func.params.iter().map(|(_, t)| t.clone()).collect();
                                        let func_type = Type::Function(param_types, Box::new(func.return_type.clone()));
                                        let symbol = Symbol {
                                            name: qualified_name.clone(),
                                            type_: func_type,
                                            mutable: false,
                                        };
                                        self.scopes.last_mut().unwrap().symbols.insert(qualified_name, symbol);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            return Err(TypeError::UndefinedFunction(format!("Failed to import module '{}': {}", module_name, e)));
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    fn check_expression(&mut self, expr: &Expr) -> Result<Type, TypeError> {
        match expr {
            Expr::Int(_) => Ok(Type::Int),
            Expr::Bool(_) => Ok(Type::Bool),
            Expr::String(_) => Ok(Type::String),
            Expr::Unit => Ok(Type::Unit),
            Expr::Ident(name) => {
                if let Some(symbol) = self.lookup_symbol(name) {
                    Ok(symbol.type_)
                } else {
                    Err(TypeError::UndefinedVariable(name.clone()))
                }
            }
            
            Expr::QualifiedIdent { module, name } => {
                // Look up in imported modules
                let qualified_name = format!("{}::{}", module, name);
                
                // Check all scopes for the qualified name
                for scope in self.scopes.iter().rev() {
                    if let Some(symbol) = scope.symbols.get(&qualified_name) {
                        return Ok(symbol.type_.clone());
                    }
                }
                
                // If not found, try to resolve through module resolver
                if let Some(ref mut resolver) = self.module_resolver {
                    if let Ok(module_data) = resolver.resolve_import(module, Path::new(&self.current_file)) {
                        if let Some(func) = module_data.items.iter().find_map(|item| {
                            if let ModuleItem::Function(f) = item {
                                if f.name == *name && matches!(f.visibility, Visibility::Public) {
                                    Some(f)
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }) {
                            // Return a function type
                            let param_types: Vec<Type> = func.params.iter().map(|(_, t)| t.clone()).collect();
                            return Ok(Type::Function(param_types, Box::new(func.return_type.clone())));
                        }
                    }
                }
                
                Err(TypeError::UndefinedVariable(qualified_name))
            }
            
            Expr::BinaryOp { left, op, right } => {
                let left_type = self.check_expression(left)?;
                let right_type = self.check_expression(right)?;
                
                match op {
                    BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => {
                        if left_type == Type::Int && right_type == Type::Int {
                            Ok(Type::Int)
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: "int".to_string(),
                                found: format!("{} and {}", left_type, right_type),
                            })
                        }
                    }
                    
                    BinaryOp::Equal | BinaryOp::NotEqual | BinaryOp::Less | BinaryOp::Greater | BinaryOp::LessEq | BinaryOp::GreaterEq => {
                        if left_type == right_type {
                            Ok(Type::Bool)
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: left_type.to_string(),
                                found: right_type.to_string(),
                            })
                        }
                    }
                    
                    BinaryOp::And | BinaryOp::Or => {
                        if left_type == Type::Bool && right_type == Type::Bool {
                            Ok(Type::Bool)
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: "bool".to_string(),
                                found: format!("{} and {}", left_type, right_type),
                            })
                        }
                    }
                    
                    BinaryOp::Range => {
                        if left_type == Type::Int && right_type == Type::Int {
                            // For now, we'll treat ranges as a special type
                            // In a real implementation, we might have a Range type
                            Ok(Type::Int)
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: "int".to_string(),
                                found: format!("{} and {}", left_type, right_type),
                            })
                        }
                    }
                }
            }
            
            Expr::UnaryOp { op, expr } => {
                let expr_type = self.check_expression(expr)?;
                
                match op {
                    UnaryOp::Neg => {
                        if expr_type == Type::Int {
                            Ok(Type::Int)
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: "int".to_string(),
                                found: expr_type.to_string(),
                            })
                        }
                    }
                    
                    UnaryOp::Not => {
                        if expr_type == Type::Bool {
                            Ok(Type::Bool)
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: "bool".to_string(),
                                found: expr_type.to_string(),
                            })
                        }
                    }
                }
            }
            
            Expr::Call { func, args } => {
                // Check if it's a built-in function
                if let Expr::Ident(name) = func.as_ref() {
                    match name.as_str() {
                        "print" | "println" => {
                            // Print accepts any type and returns unit
                            if args.len() != 1 {
                                return Err(TypeError::ArgumentCountMismatch {
                                    expected: 1,
                                    found: args.len(),
                                });
                            }
                            // Check the argument for any valid type
                            self.check_expression(&args[0])?;
                            return Ok(Type::Unit);
                        }
                        "input" => {
                            // Input takes no arguments and returns string
                            if args.len() != 0 {
                                return Err(TypeError::ArgumentCountMismatch {
                                    expected: 0,
                                    found: args.len(),
                                });
                            }
                            return Ok(Type::String);
                        }
                        "len" => {
                            // Len takes one string argument and returns int
                            if args.len() != 1 {
                                return Err(TypeError::ArgumentCountMismatch {
                                    expected: 1,
                                    found: args.len(),
                                });
                            }
                            let arg_type = self.check_expression(&args[0])?;
                            if arg_type != Type::String {
                                return Err(TypeError::TypeMismatch {
                                    expected: "string".to_string(),
                                    found: arg_type.to_string(),
                                });
                            }
                            return Ok(Type::Int);
                        }
                        _ => {}
                    }
                }
                
                // Check function type
                let func_type = self.check_expression(func)?;
                
                match func_type {
                    Type::Function(param_types, return_type) => {
                        // Check argument count
                        if args.len() != param_types.len() {
                            return Err(TypeError::ArgumentCountMismatch {
                                expected: param_types.len(),
                                found: args.len(),
                            });
                        }
                        
                        // Check argument types
                        for (arg, expected_type) in args.iter().zip(param_types.iter()) {
                            let arg_type = self.check_expression(arg)?;
                            if arg_type != *expected_type {
                                return Err(TypeError::TypeMismatch {
                                    expected: expected_type.to_string(),
                                    found: arg_type.to_string(),
                                });
                            }
                        }
                        
                        Ok(*return_type)
                    }
                    _ => {
                        Err(TypeError::TypeMismatch {
                            expected: "function".to_string(),
                            found: func_type.to_string(),
                        })
                    }
                }
            }
            
            Expr::If { cond, then_branch, else_branch } => {
                let cond_type = self.check_expression(cond)?;
                if cond_type != Type::Bool {
                    return Err(TypeError::TypeMismatch {
                        expected: "bool".to_string(),
                        found: cond_type.to_string(),
                    });
                }
                
                let then_type = self.check_expression(then_branch)?;
                let else_type = if let Some(e) = else_branch {
                    self.check_expression(e)?
                } else {
                    Type::Unit
                };
                
                if then_type == else_type {
                    Ok(then_type)
                } else {
                    Err(TypeError::TypeMismatch {
                        expected: then_type.to_string(),
                        found: else_type.to_string(),
                    })
                }
            }
            
            Expr::While { cond, body } => {
                let cond_type = self.check_expression(cond)?;
                if cond_type != Type::Bool {
                    return Err(TypeError::TypeMismatch {
                        expected: "bool".to_string(),
                        found: cond_type.to_string(),
                    });
                }
                
                // Set loop context
                let old_in_loop = self.in_loop;
                self.in_loop = true;
                
                let _body_type = self.check_expression(body)?;
                
                // Restore loop context
                self.in_loop = old_in_loop;
                
                // While loops always return unit
                Ok(Type::Unit)
            }
            
            Expr::For { var, range, body } => {
                // Check range type
                let range_type = self.check_expression(range)?;
                if range_type != Type::Int {
                    return Err(TypeError::TypeMismatch {
                        expected: "int".to_string(),
                        found: range_type.to_string(),
                    });
                }
                
                // Set loop context and declare loop variable
                let old_in_loop = self.in_loop;
                self.in_loop = true;
                
                self.enter_scope();
                
                // Declare loop variable
                let symbol = Symbol {
                    name: var.clone(),
                    type_: Type::Int,
                    mutable: false,
                };
                self.declare_symbol(symbol)?;
                
                let _body_type = self.check_expression(body)?;
                
                self.exit_scope();
                self.in_loop = old_in_loop;
                
                // For loops always return unit
                Ok(Type::Unit)
            }
            
            Expr::Block { stmts } => {
                self.enter_scope();
                
                let mut last_type = Type::Unit;
                for stmt in stmts {
                    self.check_statement(stmt)?;
                    
                    // If it's an expression statement, track its type
                    if let Stmt::Expr(expr) = stmt {
                        last_type = self.check_expression(expr)?;
                    }
                }
                
                self.exit_scope();
                Ok(last_type)
            }
            
            Expr::Return { value } => {
                let return_type = if let Some((_, return_type)) = &self.current_function {
                    return_type.clone()
                } else {
                    return Err(TypeError::ReturnAtTopLevel);
                };
                
                let value_type = if let Some(v) = value {
                    self.check_expression(v)?
                } else {
                    Type::Unit
                };
                
                if return_type != value_type {
                    return Err(TypeError::ReturnMismatch {
                        expected: return_type.to_string(),
                        found: value_type.to_string(),
                    });
                }
                
                // Return expressions don't actually produce a value
                Ok(Type::Unit)
            }
            
            Expr::ArrayLiteral { elements } => {
                if elements.is_empty() {
                    // Empty array - we can't infer type, this should be an error
                    // or require explicit type annotation
                    return Err(TypeError::TypeMismatch { 
                        expected: "non-empty array".to_string(), 
                        found: "empty array".to_string() 
                    });
                }
                
                // Check all elements have the same type
                let first_type = self.check_expression(&elements[0])?;
                for elem in &elements[1..] {
                    let elem_type = self.check_expression(elem)?;
                    if elem_type != first_type {
                        return Err(TypeError::TypeMismatch { 
                            expected: first_type.to_string(), 
                            found: elem_type.to_string() 
                        });
                    }
                }
                
                Ok(Type::array(first_type))
            }
            
            Expr::Index { array, index } => {
                let array_type = self.check_expression(array)?;
                let index_type = self.check_expression(index)?;
                
                // Check index is int
                if index_type != Type::Int {
                    return Err(TypeError::TypeMismatch { 
                        expected: "int".to_string(), 
                        found: index_type.to_string() 
                    });
                }
                
                // Check array is actually an array type
                match array_type {
                    Type::Array(elem_type) => Ok(*elem_type),
                    _ => Err(TypeError::TypeMismatch { 
                        expected: "array type".to_string(), 
                        found: array_type.to_string() 
                    }),
                }
            }
            
            Expr::Cast { expr, type_ } => {
                let _expr_type = self.check_expression(expr)?;
                // For now, we'll allow any cast
                // In a real implementation, we would check if the cast is valid
                Ok(type_.clone())
            }
        }
    }
    
    fn enter_scope(&mut self) {
        let parent = self.scopes.len() - 1;
        self.scopes.push(Scope::new(Some(parent)));
    }
    
    fn exit_scope(&mut self) {
        self.scopes.pop();
    }
    
    fn declare_symbol(&mut self, symbol: Symbol) -> Result<(), TypeError> {
        let current_scope = &mut self.scopes.last_mut().unwrap();
        if current_scope.symbols.contains_key(&symbol.name) {
            // For now, we'll allow shadowing
            // In a stricter implementation, we might return an error
        }
        current_scope.symbols.insert(symbol.name.clone(), symbol);
        Ok(())
    }
    
    fn lookup_symbol(&self, name: &str) -> Option<Symbol> {
        for i in (0..self.scopes.len()).rev() {
            if let Some(symbol) = self.scopes[i].symbols.get(name) {
                return Some(symbol.clone());
            }
        }
        None
    }
}

impl Scope {
    fn new(parent: Option<usize>) -> Self {
        Scope {
            symbols: HashMap::new(),
            parent,
        }
    }
}