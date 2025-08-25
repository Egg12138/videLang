#[cfg(feature = "llvm")]
use inkwell::context::Context;
#[cfg(feature = "llvm")]
use inkwell::module::Module;
#[cfg(feature = "llvm")]
use inkwell::passes::PassManager;
#[cfg(feature = "llvm")]
use inkwell::OptimizationLevel;

pub struct Optimizer;

impl Optimizer {
    #[cfg(feature = "llvm")]
    pub fn optimize_module<'ctx>(module: &Module<'ctx>, level: OptimizationLevel) {
        // Create a pass manager for the module
        let pass_manager = PassManager::create(());
        
        // Add passes based on optimization level
        match level {
            OptimizationLevel::None => {
                // No optimizations
            }
            OptimizationLevel::Less => {
                // Basic optimizations
                pass_manager.add_instruction_combining_pass();
                pass_manager.add_constant_propagation_pass();
                pass_manager.add_cfg_simplification_pass();
            }
            OptimizationLevel::Default => {
                // Standard optimizations
                pass_manager.add_instruction_combining_pass();
                pass_manager.add_reassociate_pass();
                pass_manager.add_gvn_pass();
                pass_manager.add_cfg_simplification_pass();
                pass_manager.add_basic_alias_analysis_pass();
                pass_manager.add_promote_memory_to_register_pass();
                pass_manager.add_instruction_combining_pass();
                pass_manager.add_reassociate_pass();
            }
            OptimizationLevel::Aggressive => {
                // Aggressive optimizations
                pass_manager.add_instruction_combining_pass();
                pass_manager.add_reassociate_pass();
                pass_manager.add_gvn_pass();
                pass_manager.add_cfg_simplification_pass();
                pass_manager.add_basic_alias_analysis_pass();
                pass_manager.add_promote_memory_to_register_pass();
                pass_manager.add_instruction_combining_pass();
                pass_manager.add_reassociate_pass();
                pass_manager.add_loop_rotate_pass();
                pass_manager.add_loop_unroll_pass();
                pass_manager.add_loop_unswitch_pass();
                pass_manager.add_function_attrs_pass();
                pass_manager.add_constant_merge_pass();
            }
        }
        
        // Run the passes on the module
        pass_manager.run_on(module);
    }
    
    #[cfg(not(feature = "llvm"))]
    pub fn optimize_module(_module: &(), _level: ()) {
        // No-op when LLVM is not available
    }
    
    /// Simple constant folding for expressions
    pub fn constant_folding_expr(expr: &crate::ast::Expr) -> Option<crate::ast::Expr> {
        use crate::ast::{Expr, BinaryOp};
        
        match expr {
            Expr::BinaryOp { left, op, right } => {
                // Try to evaluate both operands
                let left_val = Self::constant_folding_expr(left);
                let right_val = Self::constant_folding_expr(right);
                
                if let (Some(Expr::Int(l)), Some(Expr::Int(r))) = (left_val, right_val) {
                    let result = match op {
                        BinaryOp::Add => l + r,
                        BinaryOp::Subtract => l - r,
                        BinaryOp::Multiply => l * r,
                        BinaryOp::Divide => {
                            if r != 0 {
                                l / r
                            } else {
                                return None;
                            }
                        }
                        BinaryOp::Modulo => {
                            if r != 0 {
                                l % r
                            } else {
                                return None;
                            }
                        }
                        BinaryOp::Equal => {
                            if l == r { 1 } else { 0 }
                        }
                        BinaryOp::NotEqual => {
                            if l != r { 1 } else { 0 }
                        }
                        BinaryOp::Less => {
                            if l < r { 1 } else { 0 }
                        }
                        BinaryOp::Greater => {
                            if l > r { 1 } else { 0 }
                        }
                        BinaryOp::LessEq => {
                            if l <= r { 1 } else { 0 }
                        }
                        BinaryOp::GreaterEq => {
                            if l >= r { 1 } else { 0 }
                        }
                        _ => return None,
                    };
                    Some(Expr::Int(result))
                } else {
                    None
                }
            }
            
            Expr::UnaryOp { op, expr } => {
                if let Some(Expr::Int(n)) = Self::constant_folding_expr(expr) {
                    match op {
                        crate::ast::UnaryOp::Neg => Some(Expr::Int(-n)),
                        crate::ast::UnaryOp::Not => Some(Expr::Bool(n == 0)),
                    }
                } else {
                    None
                }
            }
            
            _ => None,
        }
    }
    
    /// Dead code elimination for blocks
    pub fn eliminate_dead_code(stmts: &mut Vec<crate::ast::Stmt>) {
        use crate::ast::{Stmt, Expr};
        
        // Remove unreachable statements after return
        let mut return_found = false;
        stmts.retain(|stmt| {
            if return_found {
                false
            } else if matches!(stmt, Stmt::Return(_)) {
                return_found = true;
                true
            } else {
                true
            }
        });
        
        // Recursive elimination in nested blocks
        for stmt in stmts.iter_mut() {
            match stmt {
                Stmt::Expr(expr) => {
                    if let Expr::Block { stmts } = expr {
                        Self::eliminate_dead_code(stmts);
                    }
                }
                // Handle other statement types that might contain blocks
                _ => {}
            }
        }
    }
}