use std::fmt::Write;
use thiserror::Error;

use crate::ast::*;

#[derive(Debug, Error)]
pub enum CodeGenError {
    #[error("IO error: {0}")]
    Io(String),
    
    #[error("Unsupported feature: {0}")]
    Unsupported(String),
    
    #[error("Format error: {0}")]
    Format(String),
}

impl From<std::fmt::Error> for CodeGenError {
    fn from(err: std::fmt::Error) -> Self {
        CodeGenError::Format(err.to_string())
    }
}

pub struct CCodeGen {
    output: String,
    indent: usize,
}

impl CCodeGen {
    pub fn new() -> Self {
        CCodeGen {
            output: String::new(),
            indent: 0,
        }
    }
    
    pub fn compile_program(&mut self, program: &Program) -> Result<String, CodeGenError> {
        self.writeln("#include <stdio.h>")?;
        self.writeln("#include <stdbool.h>")?;
        self.writeln("#include <string.h>")?;
        self.writeln("")?;
        
        // Collect all functions including those in modules
        let mut all_functions = program.functions.clone();
        for stmt in &program.statements {
            if let Stmt::Module { name, items } = stmt {
                for item in items {
                    if let ModuleItem::Function(func) = item {
                        // Create a mangled function for the module
                        let mut mangled_func = func.clone();
                        mangled_func.name = format!("{}_{}", name, func.name);
                        all_functions.push(mangled_func);
                    }
                }
            }
        }
        
        // Forward declarations
        for function in &all_functions {
            self.write_function_decl(function)?;
        }
        
        // Top-level statements (modules, imports)
        for stmt in &program.statements {
            self.compile_statement(stmt)?;
        }
        
        // Function implementations
        for function in &program.functions {
            self.compile_function(function)?;
        }
        
        // Module function implementations
        for stmt in &program.statements {
            if let Stmt::Module { name, items } = stmt {
                for item in items {
                    if let ModuleItem::Function(func) = item {
                        self.compile_function_with_prefix(func, Some(name))?;
                    }
                }
            }
        }
        
        Ok(std::mem::take(&mut self.output))
    }
    
    fn write_function_decl(&mut self, function: &Function) -> Result<(), CodeGenError> {
        write!(self.output, "{} {}(", self.type_to_c(&function.return_type), function.name)?;
        
        for (i, (name, type_)) in function.params.iter().enumerate() {
            if i > 0 {
                write!(self.output, ", ")?;
            }
            write!(self.output, "{} {}", self.type_to_c(type_), name)?;
        }
        
        self.writeln(");")?;
        Ok(())
    }
    
    fn compile_function(&mut self, function: &Function) -> Result<(), CodeGenError> {
        self.compile_function_with_prefix(function, None)
    }
    
    fn compile_function_with_prefix(&mut self, function: &Function, module_prefix: Option<&str>) -> Result<(), CodeGenError> {
        let mangled_name = match module_prefix {
            Some(prefix) => format!("{}_{}", prefix, function.name),
            None => function.name.clone(),
        };
        write!(self.output, "{} {}(", self.type_to_c(&function.return_type), mangled_name)?;
        
        for (i, (name, type_)) in function.params.iter().enumerate() {
            if i > 0 {
                write!(self.output, ", ")?;
            }
            write!(self.output, "{} {}", self.type_to_c(type_), name)?;
        }
        
        self.writeln(") {")?;
        self.indent += 1;
        
        // Function body
        for stmt in &function.body {
            self.compile_statement(stmt)?;
        }
        
        // Add implicit return for unit functions
        if function.return_type == Type::Unit {
            // Check if the last statement is a return
            let has_return = function.body.last().map_or(false, |stmt| {
                matches!(stmt, Stmt::Return(_))
            });
            
            if !has_return {
                // For main function, return 0. For other unit functions, just return.
                if function.name == "main" && module_prefix.is_none() {
                    self.writeln("return 0;")?;
                } else {
                    self.writeln("return;")?;
                }
            }
        }
        
        self.indent -= 1;
        self.writeln("}")?;
        self.writeln("")?;
        
        Ok(())
    }
    
    fn compile_statement(&mut self, stmt: &Stmt) -> Result<(), CodeGenError> {
        match stmt {
            Stmt::Let { name, type_, value } => {
                let type_str = type_.as_ref()
                    .map(|t| self.type_to_c(t))
                    .unwrap_or_else(|| {
                        // Infer type from value
                        match value {
                            Expr::Int(_) => "long".to_string(),
                            Expr::Bool(_) => "bool".to_string(),
                            Expr::String(_) => "char*".to_string(),
                            Expr::ArrayLiteral { .. } => "long*".to_string(), // Array pointer
                            _ => "long".to_string(), // Default to long
                        }
                    });
                write!(self.output, "{}{} {} = ", self.indent_str(), type_str, name)?;
                self.compile_expression(value)?;
                self.writeln(";")?;
            }
            
            Stmt::LetMut { name, type_, value } => {
                let type_str = type_.as_ref()
                    .map(|t| self.type_to_c(t))
                    .unwrap_or_else(|| {
                        // Infer type from value
                        match value {
                            Expr::Int(_) => "long".to_string(),
                            Expr::Bool(_) => "bool".to_string(),
                            Expr::String(_) => "char*".to_string(),
                            Expr::ArrayLiteral { .. } => "long*".to_string(), // Array pointer
                            _ => "long".to_string(), // Default to long
                        }
                    });
                write!(self.output, "{}{} {} = ", self.indent_str(), type_str, name)?;
                self.compile_expression(value)?;
                self.writeln(";")?;
            }
            
            Stmt::Assign { name, value } => {
                write!(self.output, "{}{} = ", self.indent_str(), name)?;
                self.compile_expression(value)?;
                self.writeln(";")?;
            }
            
            Stmt::Expr(expr) => {
                write!(self.output, "{}", self.indent_str())?;
                self.compile_expression(expr)?;
                self.writeln(";")?;
            }
            
            Stmt::Return(value) => {
                write!(self.output, "{}return", self.indent_str())?;
                if let Some(expr) = value {
                    write!(self.output, " ")?;
                    self.compile_expression(expr)?;
                }
                self.writeln(";")?;
            }
            
            Stmt::Module { name, items } => {
                // For C code generation, modules are flattened
                // Just compile the module items
                for item in items {
                    match item {
                        ModuleItem::Function(_func) => {
                            // Functions are already compiled with forward declarations
                        }
                        ModuleItem::Statement(stmt) => {
                            self.compile_statement(stmt)?;
                        }
                    }
                }
            }
            
            Stmt::Import { module_name } => {
                // For C code generation, we need to include the imported module's functions
                // The module resolver should have already loaded the module
                // TODO: Actually get the module from the resolver and compile its functions
            }
        }
        
        Ok(())
    }
    
    fn compile_expression(&mut self, expr: &Expr) -> Result<(), CodeGenError> {
        match expr {
            Expr::Int(n) => write!(self.output, "{}", n)?,
            Expr::Bool(b) => write!(self.output, "{}", b)?,
            Expr::String(s) => {
                // Escape string literals
                let escaped = s.replace("\\", "\\\\")
                    .replace("\"", "\\\"")
                    .replace("\n", "\\n");
                write!(self.output, "\"{}\"", escaped)?;
            }
            Expr::Unit => write!(self.output, "0")?,
            Expr::Ident(name) => write!(self.output, "{}", name)?,
            Expr::QualifiedIdent { module, name } => {
                // For C code generation, qualified names are mangled
                write!(self.output, "{}_{}", module, name)?;
            },
            
            Expr::BinaryOp { left, op, right } => {
                self.write_binary_op(left, op, right)?;
            }
            
            Expr::UnaryOp { op, expr } => {
                self.write_unary_op(op, expr)?;
            }
            
            Expr::Call { func, args } => {
                match func.as_ref() {
                    Expr::Ident(name) => match name.as_str() {
                        "print" => {
                            write!(self.output, "printf(")?;
                            if args.len() == 1 {
                                match &args[0] {
                                    Expr::String(_) => {
                                        self.compile_expression(&args[0])?;
                                    }
                                    Expr::Int(_) => {
                                        write!(self.output, "\"%ld\", ")?;
                                        self.compile_expression(&args[0])?;
                                    }
                                    Expr::Bool(_) => {
                                        write!(self.output, "\"%s\", ")?;
                                        self.compile_expression(&args[0])?;
                                        write!(self.output, " ? \"true\" : \"false\"")?;
                                    }
                                    Expr::Call { func, .. } => {
                                        if let Expr::Ident(name) = func.as_ref() {
                                            if name == "input" {
                                                write!(self.output, "\"%s\", (char*)(")?;
                                                self.compile_expression(&args[0])?;
                                                write!(self.output, ")")?;
                                            } else {
                                                write!(self.output, "\"%ld\", ")?;
                                                self.compile_expression(&args[0])?;
                                            }
                                        } else {
                                            write!(self.output, "\"%ld\", ")?;
                                            self.compile_expression(&args[0])?;
                                        }
                                    }
                                    Expr::Cast { .. } => {
                                        // Check if this is a cast to string
                                        if let Expr::Cast { type_, .. } = &args[0] {
                                            if type_ == &Type::String {
                                                write!(self.output, "\"%s\", ")?;
                                                self.compile_expression(&args[0])?;
                                            } else {
                                                write!(self.output, "\"%ld\", ")?;
                                                self.compile_expression(&args[0])?;
                                            }
                                        } else {
                                            write!(self.output, "\"%ld\", ")?;
                                            self.compile_expression(&args[0])?;
                                        }
                                    }
                                    Expr::Ident(_) => {
                                        // For identifiers, we need to use the generic format
                                        write!(self.output, "\"%ld\", ")?;
                                        self.compile_expression(&args[0])?;
                                    }
                                    _ => {
                                        write!(self.output, "\"%ld\", ")?;
                                        self.compile_expression(&args[0])?;
                                    }
                                }
                            } else {
                                return Err(CodeGenError::Unsupported("print expects exactly one argument".to_string()));
                            }
                            write!(self.output, ")")?;
                        }
                        "println" => {
                            write!(self.output, "printf(")?;
                            if args.len() == 1 {
                                match &args[0] {
                                    Expr::String(_) => {
                                        self.compile_expression(&args[0])?;
                                        write!(self.output, "\"\\n\"")?;
                                    }
                                    Expr::Int(_) => {
                                        write!(self.output, "\"%ld\\n\", ")?;
                                        self.compile_expression(&args[0])?;
                                    }
                                    Expr::Bool(_) => {
                                        write!(self.output, "\"%s\\n\", ")?;
                                        self.compile_expression(&args[0])?;
                                        write!(self.output, " ? \"true\" : \"false\"")?;
                                    }
                                    Expr::Call { func, args: call_args } => {
                                        if let Expr::Ident(name) = func.as_ref() {
                                            if name == "input" {
                                                write!(self.output, "\"%s\\n\", (char*)(")?;
                                                self.compile_expression(&args[0])?;
                                                write!(self.output, ")")?;
                                            } else {
                                                write!(self.output, "\"%ld\\n\", ")?;
                                                self.compile_expression(&args[0])?;
                                            }
                                        } else {
                                            write!(self.output, "\"%ld\\n\", ")?;
                                            self.compile_expression(&args[0])?;
                                        }
                                    }
                                    Expr::Cast { .. } => {
                                        // Check if this is a cast to string
                                        if let Expr::Cast { type_, .. } = &args[0] {
                                            if type_ == &Type::String {
                                                write!(self.output, "\"%s\\n\", ")?;
                                                self.compile_expression(&args[0])?;
                                            } else {
                                                write!(self.output, "\"%ld\\n\", ")?;
                                                self.compile_expression(&args[0])?;
                                            }
                                        } else {
                                            write!(self.output, "\"%ld\\n\", ")?;
                                            self.compile_expression(&args[0])?;
                                        }
                                    }
                                    _ => {
                                        write!(self.output, "\"%ld\\n\", ")?;
                                        self.compile_expression(&args[0])?;
                                    }
                                }
                            } else {
                                return Err(CodeGenError::Unsupported("println expects exactly one argument".to_string()));
                            }
                            write!(self.output, ")")?;
                        }
                        "input" => {
                            // For simplicity, we'll use a fixed buffer
                            write!(self.output, "({{")?;
                            self.writeln("static char buffer[1024];")?;
                            self.writeln("fgets(buffer, sizeof(buffer), stdin);")?;
                            self.writeln("buffer[strcspn(buffer, \"\\n\")] = '\\0';")?;
                            self.write("(long)buffer;})")?;
                        }
                        "len" => {
                            write!(self.output, "strlen((char*)(")?;
                            self.compile_expression(&args[0])?;
                            write!(self.output, "))")?;
                        }
                        _ => {
                            // Regular function call
                            write!(self.output, "{}(", name)?;
                            for (i, arg) in args.iter().enumerate() {
                                if i > 0 {
                                    write!(self.output, ", ")?;
                                }
                                self.compile_expression(arg)?;
                            }
                            write!(self.output, ")")?;
                        }
                    }
                    Expr::QualifiedIdent { module, name } => {
                        // For C code generation, qualified identifiers become mangled names
                        let mangled_name = format!("{}_{}", module, name);
                        write!(self.output, "{}(", mangled_name)?;
                        for (i, arg) in args.iter().enumerate() {
                            if i > 0 {
                                write!(self.output, ", ")?;
                            }
                            self.compile_expression(arg)?;
                        }
                        write!(self.output, ")")?;
                    }
                    _ => return Err(CodeGenError::Unsupported("function calls through expressions".to_string())),
                }
            }
            
            Expr::If { cond, then_branch, else_branch } => {
                write!(self.output, "(")?;
                self.compile_expression(cond)?;
                write!(self.output, ") ? ")?;
                
                // Handle block expressions specially
                match then_branch.as_ref() {
                    Expr::Block { stmts } => {
                        if let Some(Stmt::Expr(expr)) = stmts.last() {
                            self.compile_expression(expr)?;
                        } else {
                            write!(self.output, "0")?;
                        }
                    }
                    _ => self.compile_expression(then_branch)?,
                }
                
                write!(self.output, " : ")?;
                
                if let Some(e) = else_branch {
                    match e.as_ref() {
                        Expr::Block { stmts } => {
                            if let Some(Stmt::Expr(expr)) = stmts.last() {
                                self.compile_expression(expr)?;
                            } else {
                                write!(self.output, "0")?;
                            }
                        }
                        _ => self.compile_expression(e)?,
                    }
                } else {
                    write!(self.output, "0")?;
                }
            }
            
            Expr::While { cond, body } => {
                self.writeln("while (1) {")?;
                self.indent += 1;
                write!(self.output, "{}if (!(", self.indent_str())?;
                self.compile_expression(cond)?;
                self.writeln(")) break;")?;
                write!(self.output, "{}", self.indent_str())?;
                self.compile_expression(body)?;
                self.writeln(";")?;
                self.indent -= 1;
                self.writeln("}")?;
            }
            
            Expr::For { var, range, body } => {
                write!(self.output, "for (int {} = 0; {} < ", var, var)?;
                self.compile_expression(range)?;
                write!(self.output, "; {}++) {{", var)?;
                self.writeln("")?;
                self.indent += 1;
                write!(self.output, "{}", self.indent_str())?;
                self.compile_expression(body)?;
                self.writeln(";")?;
                self.indent -= 1;
                self.writeln("}")?;
            }
            
            Expr::Block { stmts } => {
                self.writeln("({")?;
                self.indent += 1;
                for stmt in stmts {
                    self.compile_statement(stmt)?;
                }
                // Return the last expression's value
                if let Some(Stmt::Expr(expr)) = stmts.last() {
                    write!(self.output, "{}", self.indent_str())?;
                    self.compile_expression(expr)?;
                    self.writeln(";")?;
                }
                self.indent -= 1;
                write!(self.output, "{})", self.indent_str())?;
            }
            
            Expr::Return { value } => {
                write!(self.output, "return ")?;
                if let Some(v) = value {
                    self.compile_expression(v)?;
                } else {
                    write!(self.output, "0")?;
                }
            }
            
            Expr::ArrayLiteral { elements } => {
                // For now, generate array literals as compound literals in C
                // Default to long array for simplicity
                if elements.is_empty() {
                    write!(self.output, "NULL")?;
                } else {
                    write!(self.output, "((long[]){{")?;
                    
                    for (i, elem) in elements.iter().enumerate() {
                        if i > 0 {
                            write!(self.output, ", ")?;
                        }
                        self.compile_expression(elem)?;
                    }
                    
                    write!(self.output, "}})")?;
                }
            }
            
            Expr::Index { array, index } => {
                // Generate array indexing
                write!(self.output, "(")?;
                self.compile_expression(array)?;
                write!(self.output, ")[(")?;
                self.compile_expression(index)?;
                write!(self.output, ")]")?;
            }
            
            Expr::Cast { expr, type_ } => {
                match type_ {
                    Type::String => {
                        // Cast to string - handle input() special case
                        write!(self.output, "(char*)(")?;
                        self.compile_expression(expr)?;
                        write!(self.output, ")")?;
                    }
                    _ => {
                        // For other casts, just compile the expression
                        self.compile_expression(expr)?;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    fn write_binary_op(&mut self, left: &Expr, op: &BinaryOp, right: &Expr) -> Result<(), CodeGenError> {
        write!(self.output, "(")?;
        self.compile_expression(left)?;
        write!(self.output, " {} ", self.op_to_c(op))?;
        self.compile_expression(right)?;
        write!(self.output, ")")?;
        Ok(())
    }
    
    fn write_unary_op(&mut self, op: &UnaryOp, expr: &Expr) -> Result<(), CodeGenError> {
        write!(self.output, "(")?;
        match op {
            UnaryOp::Neg => write!(self.output, "-")?,
            UnaryOp::Not => write!(self.output, "!")?,
        }
        self.compile_expression(expr)?;
        write!(self.output, ")")?;
        Ok(())
    }
    
    fn type_to_c(&self, type_: &Type) -> String {
        match type_ {
            Type::Int => "long".to_string(),
            Type::Bool => "bool".to_string(),
            Type::String => "char*".to_string(),
            Type::Unit => "void".to_string(),
            Type::Function(_, _) => "void*".to_string(), // Function pointers
            Type::Array(elem_type) => format!("{}*", self.type_to_c(elem_type)),
        }
    }
    
    fn op_to_c(&self, op: &BinaryOp) -> &'static str {
        match op {
            BinaryOp::Add => "+",
            BinaryOp::Subtract => "-",
            BinaryOp::Multiply => "*",
            BinaryOp::Divide => "/",
            BinaryOp::Modulo => "%",
            BinaryOp::Equal => "==",
            BinaryOp::NotEqual => "!=",
            BinaryOp::Less => "<",
            BinaryOp::Greater => ">",
            BinaryOp::LessEq => "<=",
            BinaryOp::GreaterEq => ">=",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
            BinaryOp::Range => "...", // Not directly supported in C
        }
    }
    
    fn indent_str(&self) -> String {
        "    ".repeat(self.indent)
    }
    
    fn write(&mut self, s: &str) -> Result<(), CodeGenError> {
        write!(self.output, "{}", s)
            .map_err(|e| CodeGenError::Io(e.to_string()))
    }
    
    fn writeln(&mut self, s: &str) -> Result<(), CodeGenError> {
        writeln!(self.output, "{}", s)
            .map_err(|e| CodeGenError::Io(e.to_string()))
    }
}