use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::builder::Builder;
use inkwell::types::{BasicType, IntType, BasicTypeEnum};
use inkwell::values::{BasicValue, IntValue, FunctionValue, PointerValue};
use inkwell::AddressSpace;
use std::collections::HashMap;
use thiserror::Error;

use crate::ast::*;
use crate::type_checker::Symbol;

#[derive(Debug, Error)]
pub enum CodeGenError {
    #[error("Undefined variable '{0}'")]
    UndefinedVariable(String),
    
    #[error("Undefined function '{0}'")]
    UndefinedFunction(String),
    
    #[error("Type not supported: {0}")]
    UnsupportedType(String),
    
    #[error("Return statement outside of function")]
    ReturnOutsideFunction,
    
    #[error("Break or continue outside of loop")]
    BreakContinueOutsideLoop,
}

#[derive(Debug)]
pub struct CodeGen<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    
    // Type mappings
    i64_type: IntType<'ctx>,
    i1_type: IntType<'ctx>,
    
    // Symbol table for variables
    variables: HashMap<String, PointerValue<'ctx>>,
    
    // Function stack
    functions: HashMap<String, FunctionValue<'ctx>>,
    current_function: Option<FunctionValue<'ctx>>,
    
    // Control flow
    loop_blocks: Vec<(inkwell::basic_block::BasicBlock<'ctx>, inkwell::basic_block::BasicBlock<'ctx>)>,
}

impl<'ctx> CodeGen<'ctx> {
    pub fn new(context: &'ctx Context) -> Self {
        let module = context.create_module("simplelang");
        let builder = context.create_builder();
        
        CodeGen {
            context,
            module,
            builder,
            i64_type: context.i64_type(),
            i1_type: context.bool_type(),
            variables: HashMap::new(),
            functions: HashMap::new(),
            current_function: None,
            loop_blocks: Vec::new(),
        }
    }
    
    pub fn compile_program(&mut self, program: &Program) -> Result<(), CodeGenError> {
        // Declare external functions
        self.declare_externals()?;
        
        // Compile all functions
        for function in &program.functions {
            self.compile_function(function)?;
        }
        
        Ok(())
    }
    
    fn declare_externals(&mut self) -> Result<(), CodeGenError> {
        // Declare print function
        let i8_type = self.context.i8_type();
        let i8_ptr_type = i8_type.ptr_type(AddressSpace::default());
        let printf_type = self.i64_type.fn_type(&[i8_ptr_type.into()], true);
        self.module.add_function("printf", printf_type, None);
        
        Ok(())
    }
    
    fn compile_function(&mut self, function: &Function) -> Result<(), CodeGenError> {
        // Get parameter types
        let param_types: Vec<BasicTypeEnum> = function.params
            .iter()
            .map(|(_, t)| self.get_llvm_type(t))
            .collect::<Result<Vec<_>, _>>()?;
        
        // Get return type
        let return_type = self.get_llvm_type(&function.return_type)?;
        
        // Create function type
        let fn_type = return_type.fn_type(&param_types, false);
        
        // Add function to module
        let fn_value = self.module.add_function(&function.name, fn_type, None);
        self.functions.insert(function.name.clone(), fn_value);
        
        // Set current function
        self.current_function = Some(fn_value);
        
        // Create entry block
        let entry_block = self.context.append_basic_block(fn_value, "entry");
        self.builder.position_at_end(entry_block);
        
        // Allocate parameters
        for (i, (name, _)) in function.params.iter().enumerate() {
            let param = fn_value.get_nth_param(i as u32).unwrap();
            let alloca = self.builder.build_alloca(
                self.get_llvm_type(&function.params[i].1)?,
                name
            );
            self.builder.build_store(alloca, param);
            self.variables.insert(name.clone(), alloca);
        }
        
        // Compile function body
        for stmt in &function.body {
            self.compile_statement(stmt)?;
        }
        
        // Add implicit return for unit functions
        if function.return_type == Type::Unit {
            self.builder.build_return(None);
        }
        
        // Clear function-scoped variables
        self.variables.retain(|_, _| false);
        self.current_function = None;
        
        Ok(())
    }
    
    fn compile_statement(&mut self, stmt: &Stmt) -> Result<(), CodeGenError> {
        match stmt {
            Stmt::Let { name, type_, value } => {
                let value = self.compile_expression(value)?;
                let alloca = self.builder.build_alloca(
                    self.get_llvm_type(type_.as_ref().unwrap_or(&self.infer_type(value)))?,
                    name
                );
                self.builder.build_store(alloca, value);
                self.variables.insert(name.clone(), alloca);
            }
            
            Stmt::LetMut { name, type_, value } => {
                let value = self.compile_expression(value)?;
                let alloca = self.builder.build_alloca(
                    self.get_llvm_type(type_.as_ref().unwrap_or(&self.infer_type(value)))?,
                    name
                );
                self.builder.build_store(alloca, value);
                self.variables.insert(name.clone(), alloca);
            }
            
            Stmt::Assign { name, value } => {
                let value = self.compile_expression(value)?;
                if let Some(alloca) = self.variables.get(name) {
                    self.builder.build_store(*alloca, value);
                } else {
                    return Err(CodeGenError::UndefinedVariable(name.clone()));
                }
            }
            
            Stmt::Expr(expr) => {
                self.compile_expression(expr)?;
            }
            
            Stmt::Return(value) => {
                let value = self.compile_expression(value)?;
                self.builder.build_return(Some(&value));
            }
        }
        
        Ok(())
    }
    
    fn compile_expression(&mut self, expr: &Expr) -> Result<inkwell::values::BasicValueEnum<'ctx>, CodeGenError> {
        match expr {
            Expr::Int(n) => Ok(self.i64_type.const_int(*n as u64, false).into()),
            
            Expr::Bool(b) => Ok(self.i1_type.const_int(*b as u64, false).into()),
            
            Expr::String(s) => {
                // Create global string constant
                let str_const = self.builder.build_global_string_ptr(s, "str");
                Ok(str_const.as_basic_value_enum())
            }
            
            Expr::Unit => Ok(self.i64_type.const_int(0, false).into()),
            
            Expr::Ident(name) => {
                if let Some(alloca) = self.variables.get(name) {
                    Ok(self.builder.build_load(*alloca, name))
                } else {
                    Err(CodeGenError::UndefinedVariable(name.clone()))
                }
            }
            
            Expr::BinaryOp { left, op, right } => {
                let left = self.compile_expression(left)?;
                let right = self.compile_expression(right)?;
                
                match op {
                    BinaryOp::Add => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_add(left, right, "addtmp").into())
                    }
                    
                    BinaryOp::Subtract => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_sub(left, right, "subtmp").into())
                    }
                    
                    BinaryOp::Multiply => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_mul(left, right, "multmp").into())
                    }
                    
                    BinaryOp::Divide => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_signed_div(left, right, "divtmp").into())
                    }
                    
                    BinaryOp::Modulo => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_signed_rem(left, right, "modtmp").into())
                    }
                    
                    BinaryOp::Equal => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_compare(
                            inkwell::IntPredicate::EQ,
                            left,
                            right,
                            "cmptmp"
                        ).into())
                    }
                    
                    BinaryOp::NotEqual => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_compare(
                            inkwell::IntPredicate::NE,
                            left,
                            right,
                            "cmptmp"
                        ).into())
                    }
                    
                    BinaryOp::Less => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_compare(
                            inkwell::IntPredicate::SLT,
                            left,
                            right,
                            "cmptmp"
                        ).into())
                    }
                    
                    BinaryOp::Greater => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_compare(
                            inkwell::IntPredicate::SGT,
                            left,
                            right,
                            "cmptmp"
                        ).into())
                    }
                    
                    BinaryOp::LessEq => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_compare(
                            inkwell::IntPredicate::SLE,
                            left,
                            right,
                            "cmptmp"
                        ).into())
                    }
                    
                    BinaryOp::GreaterEq => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_int_compare(
                            inkwell::IntPredicate::SGE,
                            left,
                            right,
                            "cmptmp"
                        ).into())
                    }
                    
                    BinaryOp::And => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_and(left, right, "andtmp").into())
                    }
                    
                    BinaryOp::Or => {
                        let left = left.into_int_value();
                        let right = right.into_int_value();
                        Ok(self.builder.build_or(left, right, "ortmp").into())
                    }
                    
                    BinaryOp::Range => {
                        // For now, just return the start of the range
                        Ok(left)
                    }
                }
            }
            
            Expr::UnaryOp { op, expr } => {
                let expr = self.compile_expression(expr)?;
                
                match op {
                    UnaryOp::Neg => {
                        let expr = expr.into_int_value();
                        let zero = self.i64_type.const_int(0, false);
                        Ok(self.builder.build_int_sub(zero, expr, "negtmp").into())
                    }
                    
                    UnaryOp::Not => {
                        let expr = expr.into_int_value();
                        let one = self.i1_type.const_int(1, false);
                        Ok(self.builder.build_xor(expr, one, "nottmp").into())
                    }
                }
            }
            
            Expr::Call { func, args } => {
                let func_name = match func.as_ref() {
                    Expr::Ident(name) => name,
                    _ => return Err(CodeGenError::UndefinedFunction("closure".to_string())),
                };
                
                let fn_value = if let Some(f) = self.functions.get(func_name) {
                    *f
                } else if func_name == "print" {
                    // Handle built-in print function
                    return self.compile_print_call(args);
                } else {
                    return Err(CodeGenError::UndefinedFunction(func_name.clone()));
                };
                
                let mut arg_values = Vec::new();
                for arg in args {
                    arg_values.push(self.compile_expression(arg)?);
                }
                
                Ok(self.builder.build_call(fn_value, &arg_values, "calltmp")
                    .try_as_basic_value()
                    .left()
                    .unwrap_or(self.i64_type.const_int(0, false).into()))
            }
            
            Expr::If { cond, then_branch, else_branch } => {
                let cond = self.compile_expression(cond)?;
                let cond = self.builder.build_int_compare(
                    inkwell::IntPredicate::NE,
                    cond.into_int_value(),
                    self.i1_type.const_int(0, false),
                    "ifcond"
                );
                
                let function = self.current_function.unwrap();
                
                let then_block = self.context.append_basic_block(function, "then");
                let else_block = self.context.append_basic_block(function, "else");
                let merge_block = self.context.append_basic_block(function, "ifcont");
                
                self.builder.build_conditional_branch(cond, then_block, else_block);
                
                // Build then block
                self.builder.position_at_end(then_block);
                let then_value = self.compile_expression(then_branch)?;
                self.builder.build_br(merge_block);
                let then_block = self.builder.get_insert_block().unwrap();
                
                // Build else block
                self.builder.position_at_end(else_block);
                let else_value = if let Some(e) = else_branch {
                    self.compile_expression(e)?
                } else {
                    self.i64_type.const_int(0, false).into()
                };
                self.builder.build_br(merge_block);
                let else_block = self.builder.get_insert_block().unwrap();
                
                // Build merge block
                self.builder.position_at_end(merge_block);
                
                let phi = self.builder.build_phi(self.i64_type, "iftmp");
                phi.add_incoming(&[(&then_value, then_block), (&else_value, else_block)]);
                
                Ok(phi.as_basic_value())
            }
            
            Expr::While { cond, body } => {
                let function = self.current_function.unwrap();
                
                let cond_block = self.context.append_basic_block(function, "whilecond");
                let loop_block = self.context.append_basic_block(function, "whileloop");
                let after_block = self.context.append_basic_block(function, "whileafter");
                
                // Store loop context for break/continue
                self.loop_blocks.push((loop_block, after_block));
                
                // Jump to condition
                self.builder.build_br(cond_block);
                
                // Build condition block
                self.builder.position_at_end(cond_block);
                let cond_value = self.compile_expression(cond)?;
                let cond = self.builder.build_int_compare(
                    inkwell::IntPredicate::NE,
                    cond_value.into_int_value(),
                    self.i1_type.const_int(0, false),
                    "whilecond"
                );
                self.builder.build_conditional_branch(cond, loop_block, after_block);
                
                // Build loop body
                self.builder.position_at_end(loop_block);
                self.compile_expression(body)?;
                self.builder.build_br(cond_block);
                
                // Position at after block
                self.builder.position_at_end(after_block);
                
                // Restore loop context
                self.loop_blocks.pop();
                
                Ok(self.i64_type.const_int(0, false).into())
            }
            
            Expr::For { var, range, body } => {
                // Simple for loop: for i in 0..n { body }
                let range_value = self.compile_expression(range)?;
                let range_end = range_value.into_int_value();
                
                let function = self.current_function.unwrap();
                
                let cond_block = self.context.append_basic_block(function, "forcond");
                let loop_block = self.context.append_basic_block(function, "forloop");
                let after_block = self.context.append_basic_block(function, "forafter");
                
                // Store loop context
                self.loop_blocks.push((loop_block, after_block));
                
                // Initialize loop variable
                let zero = self.i64_type.const_int(0, false);
                let alloca = self.builder.build_alloca(self.i64_type, var);
                self.builder.build_store(alloca, zero);
                self.variables.insert(var.clone(), alloca);
                
                // Jump to condition
                self.builder.build_br(cond_block);
                
                // Build condition block
                self.builder.position_at_end(cond_block);
                let i_value = self.builder.build_load(alloca, var).into_int_value();
                let cond = self.builder.build_int_compare(
                    inkwell::IntPredicate::SLT,
                    i_value,
                    range_end,
                    "forcond"
                );
                self.builder.build_conditional_branch(cond, loop_block, after_block);
                
                // Build loop body
                self.builder.position_at_end(loop_block);
                self.compile_expression(body)?;
                
                // Increment loop variable
                let next_i = self.builder.build_int_add(i_value, self.i64_type.const_int(1, false), "nexti");
                self.builder.build_store(alloca, next_i);
                self.builder.build_br(cond_block);
                
                // Position at after block
                self.builder.position_at_end(after_block);
                
                // Clean up
                self.variables.remove(var);
                self.loop_blocks.pop();
                
                Ok(self.i64_type.const_int(0, false).into())
            }
            
            Expr::Block { stmts } => {
                let mut last_value = self.i64_type.const_int(0, false).into();
                
                for stmt in stmts {
                    self.compile_statement(stmt)?;
                    
                    if let Stmt::Expr(expr) = stmt {
                        last_value = self.compile_expression(expr)?;
                    }
                }
                
                Ok(last_value)
            }
            
            Expr::Return { value } => {
                let value = if let Some(v) = value {
                    self.compile_expression(v)?
                } else {
                    self.i64_type.const_int(0, false).into()
                };
                self.builder.build_return(Some(&value));
                Ok(value)
            }
        }
    }
    
    fn compile_print_call(&mut self, args: &[Expr]) -> Result<inkwell::values::BasicValueEnum<'ctx>, CodeGenError> {
        if args.len() != 1 {
            return Err(CodeGenError::UnsupportedType("print expects exactly one argument".to_string()));
        }
        
        let arg = self.compile_expression(&args[0])?;
        
        // Get printf function
        let printf = self.module.get_function("printf").unwrap();
        
        // Create format string based on argument type
        let format_str = match arg.get_type() {
            t if t == self.i64_type.as_basic_type_enum() => "%d\n\0",
            t if t == self.i1_type.as_basic_type_enum() => "%s\n\0",
            _ => "%s\n\0",
        };
        
        let format_const = self.builder.build_global_string_ptr(format_str, "format");
        
        // For boolean, convert to string first
        let actual_arg = if arg.get_type() == self.i1_type.as_basic_type_enum() {
            // Convert bool to "true"/"false" string
            let true_str = self.builder.build_global_string_ptr("true\0", "true_str");
            let false_str = self.builder.build_global_string_ptr("false\0", "false_str");
            self.builder.build_select(
                arg.into_int_value(),
                true_str.as_basic_value_enum(),
                false_str.as_basic_value_enum(),
                "bool_to_str"
            )
        } else {
            arg
        };
        
        Ok(self.builder.build_call(printf, &[format_const.as_basic_value_enum(), actual_arg], "printcall")
            .try_as_basic_value()
            .left()
            .unwrap_or(self.i64_type.const_int(0, false).into()))
    }
    
    fn get_llvm_type(&self, type_: &Type) -> Result<BasicTypeEnum<'ctx>, CodeGenError> {
        match type_ {
            Type::Int => Ok(self.i64_type.as_basic_type_enum()),
            Type::Bool => Ok(self.i1_type.as_basic_type_enum()),
            Type::String => Ok(self.context.i8_type().ptr_type(AddressSpace::default()).into()),
            Type::Unit => Ok(self.i64_type.as_basic_type_enum()),
            Type::Function(_, _) => {
                Err(CodeGenError::UnsupportedType("functions as values".to_string()))
            }
        }
    }
    
    fn infer_type(&self, value: inkwell::values::BasicValueEnum<'ctx>) -> Type {
        match value.get_type() {
            t if t == self.i64_type.as_basic_type_enum() => Type::Int,
            t if t == self.i1_type.as_basic_type_enum() => Type::Bool,
            _ => Type::Unit,
        }
    }
    
    pub fn print_ir(&self) {
        self.module.print_to_stderr();
    }
    
    pub fn verify(&self) -> bool {
        self.module.verify().is_ok()
    }
}