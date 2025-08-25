mod lexer;
mod ast;
mod parser;
mod type_checker;
mod c_code_gen;
#[cfg(feature = "llvm")]
mod code_gen;
mod optimizer;
mod module_resolver;

use clap::Parser as ClapParser;
use colored::*;
use std::fs;

#[derive(ClapParser)]
#[command(name = "simplelang")]
#[command(about = "A simple language compiler for learning compiler theory")]
struct Args {
    #[arg(help = "Source file to compile")]
    file: Option<String>,
    
    #[arg(short, long, help = "Print tokens")]
    tokens: bool,
    
    #[arg(short, long, help = "Print AST")]
    ast: bool,
    
    #[arg(short = 'c', long, help = "Generate C code")]
    c_code: bool,
    
    #[arg(long, help = "Start REPL")]
    repl: bool,
    
    #[arg(short = 'O', long, help = "Optimization level (0-3, default: 0)")]
    optimize: Option<u8>,
    
    #[arg(long, help = "Generate LLVM IR")]
    llvm_ir: bool,
}

fn main() {
    let args = Args::parse();

    if args.repl {
        start_repl();
        return;
    }

    let Some(file) = args.file else {
        eprintln!("{} No input file specified. Use --repl for REPL mode.", "Error:".red());
        std::process::exit(1);
    };

    let source = match fs::read_to_string(&file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("{} Failed to read file {}: {}", "Error:".red(), file, e);
            std::process::exit(1);
        }
    };

    let mut lexer = lexer::Lexer::new(&source);
    let tokens = match lexer.tokenize() {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("{} Lexical error: {}", "Error:".red(), e);
            std::process::exit(1);
        }
    };

    if args.tokens {
        println!("{}", "Tokens:".green().bold());
        for token in &tokens {
            println!("  {}", token.token);
        }
        println!();
    }

    let mut parser = parser::Parser::new(tokens);
    let ast = match parser.parse() {
        Ok(ast) => ast,
        Err(e) => {
            eprintln!("{} Parse error: {}", "Error:".red(), e);
            std::process::exit(1);
        }
    };

    if args.ast {
        println!("{}", "AST:".green().bold());
        println!("Statements: {}", ast.statements.len());
        println!("Functions: {}", ast.functions.len());
        for func in &ast.functions {
            println!("Function: {}", func.name);
            println!("  Parameters: {:?}", func.params);
            println!("  Return type: {}", func.return_type);
            println!("  Body: {} statements", func.body.len());
        }
    }

    // Type checking
    let mut module_resolver = module_resolver::ModuleResolver::new();
    module_resolver.add_search_path(".");
    module_resolver.add_search_path(std::path::Path::new(&file).parent().unwrap_or_else(|| std::path::Path::new(".")));
    
    let mut type_checker = type_checker::TypeChecker::with_module_resolver(module_resolver, file.clone());
    if let Err(e) = type_checker.check_program(&ast) {
        eprintln!("{} Type error: {}", "Error:".red(), e);
        std::process::exit(1);
    }

    // Apply optimizations if requested
    let opt_level = args.optimize.unwrap_or(0);
    let mut optimized_ast = ast.clone();
    
    if opt_level > 0 {
        println!("{} Applying optimizations (level {})...", "Info:".blue().bold(), opt_level);
        
        // Apply constant folding
        for func in &mut optimized_ast.functions {
            for stmt in &mut func.body {
                if let ast::Stmt::Expr(expr) = stmt {
                    if let Some(folded) = optimizer::Optimizer::constant_folding_expr(expr) {
                        *expr = folded;
                    }
                }
            }
        }
        
        // Apply dead code elimination
        for func in &mut optimized_ast.functions {
            optimizer::Optimizer::eliminate_dead_code(&mut func.body);
        }
        
        println!("{} Optimizations applied.", "Success:".green());
    }

    // Code generation
    let mut code_gen = c_code_gen::CCodeGen::new();
    match code_gen.compile_program(&optimized_ast) {
        Ok(c_code) => {
            if args.c_code {
                println!("{}", "Generated C Code:".green().bold());
                println!("{}", c_code);
            } else {
                // Write to .c file
                let c_file = file.replace(".sl", ".c");
                match std::fs::write(&c_file, c_code) {
                    Ok(_) => println!("{} Generated C code to {}", "Success:".green(), c_file),
                    Err(e) => eprintln!("{} Failed to write C file: {}", "Error:".red(), e),
                }
            }
        }
        Err(e) => {
            eprintln!("{} Code generation error: {}", "Error:".red(), e);
            std::process::exit(1);
        }
    }

    // Generate LLVM IR if requested (only available with LLVM feature)
    #[cfg(feature = "llvm")]
    if args.llvm_ir {
        println!("{} Generating LLVM IR...", "Info:".blue().bold());
        let context = inkwell::context::Context::create();
        let mut llvm_codegen = code_gen::CodeGen::new(&context);
        match llvm_codegen.compile_program(&optimized_ast) {
            Ok(_) => {
                let ir_file = file.replace(".sl", ".ll");
                match std::fs::write(&ir_file, llvm_codegen.module.print_to_string().to_string()) {
                    Ok(_) => println!("{} Generated LLVM IR to {}", "Success:".green(), ir_file),
                    Err(e) => eprintln!("{} Failed to write LLVM IR file: {}", "Error:".red(), e),
                }
                
                // Apply LLVM optimizations if requested
                if opt_level > 0 {
                    println!("{} Applying LLVM optimizations...", "Info:".blue().bold());
                    let opt_level = match opt_level {
                        1 => inkwell::OptimizationLevel::Less,
                        2 => inkwell::OptimizationLevel::Default,
                        3 => inkwell::OptimizationLevel::Aggressive,
                        _ => inkwell::OptimizationLevel::None,
                    };
                    optimizer::Optimizer::optimize_module(&llvm_codegen.module, opt_level);
                    
                    let opt_ir_file = file.replace(".sl", ".opt.ll");
                    match std::fs::write(&opt_ir_file, llvm_codegen.module.print_to_string().to_string()) {
                        Ok(_) => println!("{} Generated optimized LLVM IR to {}", "Success:".green(), opt_ir_file),
                        Err(e) => eprintln!("{} Failed to write optimized LLVM IR file: {}", "Error:".red(), e),
                    }
                }
            }
            Err(e) => {
                eprintln!("{} LLVM code generation error: {}", "Error:".red(), e);
                std::process::exit(1);
            }
        }
    }
    
    #[cfg(not(feature = "llvm"))]
    if args.llvm_ir {
        eprintln!("{} LLVM support not enabled. Compile with --features llvm to enable LLVM IR generation.", "Error:".red());
    }

    println!("{} Compilation successful!", "Success:".green());
}

fn execute_repl_code(ast: &ast::Program) -> Result<String, String> {
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};
    
    // Generate C code
    let mut code_gen = c_code_gen::CCodeGen::new();
    let c_code = match code_gen.compile_program(ast) {
        Ok(code) => code,
        Err(e) => return Err(format!("Code generation failed: {}", e)),
    };
    
    // Debug: print the generated C code
    eprintln!("Generated C code:\n{}", c_code);
    
    // Create temporary files
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let c_file = format!("/tmp/repl_{}.c", timestamp);
    let exe_file = format!("/tmp/repl_{}", timestamp);
    
    // Write C code to file
    if let Err(e) = std::fs::write(&c_file, c_code) {
        return Err(format!("Failed to write C file: {}", e));
    }
    
    // Compile C code
    let compile_output = Command::new("gcc")
        .args(&["-o", &exe_file, &c_file])
        .output();
    
    // Debug compilation
    match &compile_output {
        Ok(output) => {
            eprintln!("Compilation stdout: {}", String::from_utf8_lossy(&output.stdout));
            eprintln!("Compilation stderr: {}", String::from_utf8_lossy(&output.stderr));
            eprintln!("Compilation exit code: {}", output.status);
        }
        Err(e) => eprintln!("Compilation command error: {}", e),
    }
    
    match compile_output {
        Ok(output) => {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("Compilation failed: {}", stderr));
            }
        }
        Err(e) => {
            return Err(format!("Failed to run gcc: {}", e));
        }
    }
    
    // Execute the compiled program
    eprintln!("Executing: {}", exe_file);
    let exec_output = Command::new(&exe_file)
        .output();
    
    // Debug execution
    match &exec_output {
        Ok(output) => {
            eprintln!("Execution stdout: {}", String::from_utf8_lossy(&output.stdout));
            eprintln!("Execution stderr: {}", String::from_utf8_lossy(&output.stderr));
            eprintln!("Execution exit code: {}", output.status);
        }
        Err(e) => eprintln!("Execution command error: {}", e),
    }
    
    // Clean up temporary files
    let _ = std::fs::remove_file(&c_file);
    let _ = std::fs::remove_file(&exe_file);
    
    match exec_output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            
            if !output.status.success() {
                Err(format!("Execution failed: {}", stderr))
            } else {
                Ok(stdout.to_string())
            }
        }
        Err(e) => {
            Err(format!("Failed to execute program: {}", e))
        }
    }
}

fn start_repl() {
    println!("{} SimpleLang REPL", "Welcome to".green().bold());
    println!("Type 'exit' to quit, 'help' for help.\n");

    let mut rl = rustyline::Editor::<(), rustyline::history::DefaultHistory>::new().unwrap();
    if rl.load_history(".simplelang_history").is_err() {
        println!("No previous history.");
    }
    
    // Program buffer for multi-line input
    let mut program_buffer = String::new();

    loop {
        let readline = rl.readline("simplelang> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str());
                
                let trimmed_line = line.trim();
                
                if trimmed_line == "exit" {
                    break;
                }
                
                if trimmed_line == "help" {
                    println!("Commands:");
                    println!("  exit - Exit the REPL");
                    println!("  help - Show this help");
                    println!("  :run - Execute the current program buffer");
                    println!("  :clear - Clear the program buffer");
                    println!("  Any SimpleLang expression or statement");
                    continue;
                }
                
                // Handle special commands
                if trimmed_line == ":run" {
                    if program_buffer.is_empty() {
                        println!("No program to execute. Add some code first.");
                        continue;
                    }
                    
                    // Parse and execute the entire program buffer
                    let mut lexer = lexer::Lexer::new(&program_buffer);
                    match lexer.tokenize() {
                        Ok(tokens) => {
                            let mut parser = parser::Parser::new(tokens);
                            match parser.parse() {
                                Ok(ast) => {
                                    let mut type_checker = type_checker::TypeChecker::new();
                                    match type_checker.check_program(&ast) {
                                        Ok(_) => {
                                            println!("{} Executing program...", "→".blue());
                                            match execute_repl_code(&ast) {
                                                Ok(output) => {
                                                    if !output.is_empty() {
                                                        println!("{}", output);
                                                    }
                                                    println!("{} Program executed successfully!", "✓".green());
                                                }
                                                Err(e) => {
                                                    eprintln!("{} Execution error: {}", "Error:".red(), e);
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            eprintln!("{} Type error: {}", "Error:".red(), e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    eprintln!("{} Parse error: {}", "Error:".red(), e);
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("{} Lexical error: {}", "Error:".red(), e);
                        }
                    }
                    continue;
                }
                
                if trimmed_line == ":clear" {
                    program_buffer.clear();
                    println!("{} Program buffer cleared.", "✓".green());
                    continue;
                }

                // For single expressions/statements, wrap them in a main function
                let wrapped_line = if !line.trim().starts_with("fn") && !program_buffer.contains("fn main") {
                    format!("fn main() -> unit {{\n    {}\n}}", line)
                } else {
                    line.clone()
                };
                
                let mut lexer = lexer::Lexer::new(&wrapped_line);
                match lexer.tokenize() {
                    Ok(tokens) => {
                        let mut parser = parser::Parser::new(tokens);
                        match parser.parse() {
                            Ok(ast) => {
                                let mut type_checker = type_checker::TypeChecker::new();
                                match type_checker.check_program(&ast) {
                                    Ok(_) => {
                                        println!("{} Valid syntax and types!", "✓".green());
                                        
                                        // Add to program buffer for future execution
                                        if !program_buffer.is_empty() {
                                            program_buffer.push('\n');
                                        }
                                        program_buffer.push_str(&line);
                                        
                                        // Generate and execute C code
                                        match execute_repl_code(&ast) {
                                            Ok(output) => {
                                                if !output.is_empty() {
                                                    println!("{}", output);
                                                }
                                            }
                                            Err(e) => {
                                                eprintln!("{} Execution error: {}", "Error:".red(), e);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("{} {}", "Type error:".red(), e);
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("{} {}", "Parse error:".red(), e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("{} {}", "Lexical error:".red(), e);
                    }
                }
            }
            Err(_) => {
                break;
            }
        }
    }

    rl.save_history(".simplelang_history").unwrap();
    println!("Goodbye!");
}
