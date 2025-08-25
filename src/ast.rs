use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Bool(bool),
    String(String),
    Unit,
    Ident(String),
    QualifiedIdent {
        module: String,
        name: String,
    },
    
    BinaryOp {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    UnaryOp {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
    
    If {
        cond: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },
    
    While {
        cond: Box<Expr>,
        body: Box<Expr>,
    },
    
    For {
        var: String,
        range: Box<Expr>,
        body: Box<Expr>,
    },
    
    Block {
        stmts: Vec<Stmt>,
    },
    
    Return {
        value: Option<Box<Expr>>,
    },
    
    Cast {
        expr: Box<Expr>,
        type_: Type,
    },
    
    ArrayLiteral {
        elements: Vec<Expr>,
    },
    
    Index {
        array: Box<Expr>,
        index: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        name: String,
        type_: Option<Type>,
        value: Expr,
    },
    LetMut {
        name: String,
        type_: Option<Type>,
        value: Expr,
    },
    Assign {
        name: String,
        value: Expr,
    },
    Expr(Expr),
    Return(Option<Expr>),
    Module {
        name: String,
        items: Vec<ModuleItem>,
    },
    Import {
        module_name: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Visibility {
    Private,
    Public,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Bool,
    String,
    Unit,
    Function(Vec<Type>, Box<Type>),
    Array(Box<Type>),
}

impl Type {
    pub fn array(elem_type: Type) -> Self {
        Type::Array(Box::new(elem_type))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEq,
    GreaterEq,
    And,
    Or,
    Range,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModuleItem {
    Function(Function),
    Statement(Stmt),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub return_type: Type,
    pub body: Vec<Stmt>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub statements: Vec<Stmt>,
    pub functions: Vec<Function>,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Int => write!(f, "int"),
            Type::Bool => write!(f, "bool"),
            Type::String => write!(f, "string"),
            Type::Unit => write!(f, "unit"),
            Type::Function(args, ret) => {
                write!(f, "(")?;
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", arg)?;
                }
                write!(f, ") -> {}", ret)
            }
            Type::Array(elem_type) => write!(f, "[{}]", elem_type),
        }
    }
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BinaryOp::Add => write!(f, "+"),
            BinaryOp::Subtract => write!(f, "-"),
            BinaryOp::Multiply => write!(f, "*"),
            BinaryOp::Divide => write!(f, "/"),
            BinaryOp::Modulo => write!(f, "%"),
            BinaryOp::Equal => write!(f, "=="),
            BinaryOp::NotEqual => write!(f, "!="),
            BinaryOp::Less => write!(f, "<"),
            BinaryOp::Greater => write!(f, ">"),
            BinaryOp::LessEq => write!(f, "<="),
            BinaryOp::GreaterEq => write!(f, ">="),
            BinaryOp::And => write!(f, "&&"),
            BinaryOp::Or => write!(f, "||"),
            BinaryOp::Range => write!(f, ".."),
        }
    }
}

impl fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnaryOp::Neg => write!(f, "-"),
            UnaryOp::Not => write!(f, "!"),
        }
    }
}

impl Expr {
    pub fn binary_op(left: Expr, op: BinaryOp, right: Expr) -> Self {
        Expr::BinaryOp {
            left: Box::new(left),
            op,
            right: Box::new(right),
        }
    }

    pub fn unary_op(op: UnaryOp, expr: Expr) -> Self {
        Expr::UnaryOp {
            op,
            expr: Box::new(expr),
        }
    }

    pub fn call(func: Expr, args: Vec<Expr>) -> Self {
        Expr::Call {
            func: Box::new(func),
            args,
        }
    }

    pub fn if_expr(cond: Expr, then_branch: Expr, else_branch: Option<Expr>) -> Self {
        Expr::If {
            cond: Box::new(cond),
            then_branch: Box::new(then_branch),
            else_branch: else_branch.map(Box::new),
        }
    }

    pub fn block(stmts: Vec<Stmt>) -> Self {
        Expr::Block { stmts }
    }
    
    pub fn cast(expr: Expr, type_: Type) -> Self {
        Expr::Cast {
            expr: Box::new(expr),
            type_,
        }
    }
    
    pub fn qualified_ident(module: &str, name: &str) -> Self {
        Expr::QualifiedIdent {
            module: module.to_string(),
            name: name.to_string(),
        }
    }
    
    pub fn array_literal(elements: Vec<Expr>) -> Self {
        Expr::ArrayLiteral { elements }
    }
    
    pub fn index(array: Expr, index: Expr) -> Self {
        Expr::Index {
            array: Box::new(array),
            index: Box::new(index),
        }
    }
}

impl Stmt {
    pub fn let_stmt(name: &str, type_: Option<Type>, value: Expr) -> Self {
        Stmt::Let {
            name: name.to_string(),
            type_,
            value,
        }
    }

    pub fn let_mut(name: &str, type_: Option<Type>, value: Expr) -> Self {
        Stmt::LetMut {
            name: name.to_string(),
            type_,
            value,
        }
    }

    pub fn assign(name: &str, value: Expr) -> Self {
        Stmt::Assign {
            name: name.to_string(),
            value,
        }
    }
    
    pub fn module(name: &str, items: Vec<ModuleItem>) -> Self {
        Stmt::Module {
            name: name.to_string(),
            items,
        }
    }
    
    pub fn import(module_name: &str) -> Self {
        Stmt::Import {
            module_name: module_name.to_string(),
        }
    }
}

impl Function {
    pub fn new(name: &str, params: Vec<(String, Type)>, return_type: Type, body: Vec<Stmt>) -> Self {
        Function {
            name: name.to_string(),
            params,
            return_type,
            body,
            visibility: Visibility::Private,
        }
    }
    
    pub fn with_visibility(name: &str, params: Vec<(String, Type)>, return_type: Type, body: Vec<Stmt>, visibility: Visibility) -> Self {
        Function {
            name: name.to_string(),
            params,
            return_type,
            body,
            visibility,
        }
    }
}

impl Program {
    pub fn new(statements: Vec<Stmt>, functions: Vec<Function>) -> Self {
        Program { statements, functions }
    }
}