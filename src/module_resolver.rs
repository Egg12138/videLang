use std::collections::HashMap;
use std::path::{Path, PathBuf};
use crate::ast::{Program, ModuleItem};
use crate::parser::Parser;
use crate::lexer::Lexer;
use crate::type_checker::TypeChecker;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ModuleError {
    #[error("Module not found: {0}")]
    NotFound(String),
    
    #[error("Failed to read module file: {0}")]
    IoError(String),
    
    #[error("Parse error in module {0}: {1}")]
    ParseError(String, String),
    
    #[error("Type error in module {0}: {1}")]
    TypeError(String, String),
    
    #[error("Circular import detected: {0}")]
    CircularImport(String),
}

#[derive(Debug, Clone)]
pub struct Module {
    pub name: String,
    pub items: Vec<ModuleItem>,
    pub exports: Vec<String>,
}

#[derive(Debug)]
pub struct ModuleResolver {
    modules: HashMap<String, Module>,
    import_stack: Vec<String>,
    search_paths: Vec<PathBuf>,
}

impl ModuleResolver {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            import_stack: Vec::new(),
            search_paths: vec![PathBuf::from(".")],
        }
    }
    
    pub fn add_search_path(&mut self, path: impl AsRef<Path>) {
        self.search_paths.push(path.as_ref().to_path_buf());
    }
    
    pub fn resolve_import(&mut self, module_name: &str, current_file: &Path) -> Result<Module, ModuleError> {
        // Check for circular imports
        if self.import_stack.contains(&module_name.to_string()) {
            return Err(ModuleError::CircularImport(module_name.to_string()));
        }
        
        // Check if already loaded
        if let Some(module) = self.modules.get(module_name) {
            return Ok(module.clone());
        }
        
        // Add to import stack
        self.import_stack.push(module_name.to_string());
        
        // Find the module file
        let module_path = self.find_module_file(module_name, current_file)?;
        
        // Read and parse the module
        let source = std::fs::read_to_string(&module_path)
            .map_err(|e| ModuleError::IoError(e.to_string()))?;
        
        let mut lexer = Lexer::new(&source);
        let tokens = lexer.tokenize()
            .map_err(|e| ModuleError::ParseError(module_name.to_string(), e.to_string()))?;
        
        let mut parser = Parser::new(tokens);
        let ast = parser.parse()
            .map_err(|e| ModuleError::ParseError(module_name.to_string(), e.to_string()))?;
        
        // Type check the module
        let mut type_checker = TypeChecker::new();
        if let Err(e) = type_checker.check_program(&ast) {
            return Err(ModuleError::TypeError(module_name.to_string(), e.to_string()));
        }
        
        // Extract module items and exports
        let mut items = Vec::new();
        let mut exports = Vec::new();
        
        // Process statements to find module definitions
        for stmt in ast.statements {
            if let crate::ast::Stmt::Module { name, items: module_items } = stmt {
                if name == module_name {
                    items = module_items;
                    
                    // Find exported items (public functions)
                    for item in &items {
                        if let ModuleItem::Function(func) = item {
                            if matches!(func.visibility, crate::ast::Visibility::Public) {
                                exports.push(func.name.clone());
                            }
                        }
                    }
                    break;
                }
            }
        }
        
        let module = Module {
            name: module_name.to_string(),
            items,
            exports,
        };
        
        // Cache the module
        self.modules.insert(module_name.to_string(), module.clone());
        
        // Remove from import stack
        self.import_stack.pop();
        
        Ok(module)
    }
    
    fn find_module_file(&self, module_name: &str, current_file: &Path) -> Result<PathBuf, ModuleError> {
        // Try different file extensions
        let extensions = [".sl", ".simple"];
        
        // First, try relative to current file
        let current_dir = current_file.parent().unwrap_or(Path::new("."));
        
        for ext in &extensions {
            let path = current_dir.join(format!("{}{}", module_name, ext));
            if path.exists() {
                return Ok(path);
            }
        }
        
        // Then try search paths
        for search_path in &self.search_paths {
            for ext in &extensions {
                let path = search_path.join(format!("{}{}", module_name, ext));
                if path.exists() {
                    return Ok(path);
                }
            }
        }
        
        Err(ModuleError::NotFound(module_name.to_string()))
    }
    
    pub fn get_exported_function(&self, module_name: &str, function_name: &str) -> Option<&crate::ast::Function> {
        if let Some(module) = self.modules.get(module_name) {
            for item in &module.items {
                if let ModuleItem::Function(func) = item {
                    if func.name == function_name && matches!(func.visibility, crate::ast::Visibility::Public) {
                        return Some(func);
                    }
                }
            }
        }
        None
    }
    
    pub fn list_modules(&self) -> Vec<&str> {
        self.modules.keys().map(|s| s.as_str()).collect()
    }
}