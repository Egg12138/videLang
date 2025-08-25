use crate::ast::*;
use crate::lexer::{Token, TokenWithPos, LexicalError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Unexpected token {found} at line {}, column {}", pos.0, pos.1)]
    UnexpectedToken {
        found: String,
        pos: (usize, usize),
    },
    
    #[error("Expected {expected}, found {found} at line {}, column {}", pos.0, pos.1)]
    Expected {
        expected: String,
        found: String,
        pos: (usize, usize),
    },
    
    #[error("Unexpected end of input, expected {expected}")]
    UnexpectedEOF {
        expected: String,
    },
    
    #[error("Lexical error: {0}")]
    LexicalError(#[from] LexicalError),
}

pub struct Parser {
    tokens: Vec<TokenWithPos>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<TokenWithPos>) -> Self {
        Parser { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Program, ParseError> {
        let mut statements = Vec::new();
        let mut functions = Vec::new();

        while !self.is_at_end() {
            if self.check(&Token::EOF) {
                break;
            }
            
            if self.check(&Token::Fn) {
                let function = self.parse_function()?;
                functions.push(function);
            } else {
                let stmt = self.parse_top_level_statement()?;
                statements.push(stmt);
            }
        }

        Ok(Program::new(statements, functions))
    }

    fn parse_top_level_statement(&mut self) -> Result<Stmt, ParseError> {
        if self.match_token(&Token::Import) {
            let module_name = match self.consume_identifier()? {
                Token::Ident(name) => name,
                _ => return Err(self.error("Expected module name after import")),
            };
            self.consume(Token::Semicolon, "Expected ';' after import")?;
            return Ok(Stmt::import(&module_name));
        }
        
        if self.match_token(&Token::Module) {
            let module_name = match self.consume_identifier()? {
                Token::Ident(name) => name,
                _ => return Err(self.error("Expected module name after module keyword")),
            };
            self.consume(Token::LBrace, "Expected '{' after module name")?;
            
            let mut items = Vec::new();
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                items.push(self.parse_module_item()?);
            }
            
            self.consume(Token::RBrace, "Expected '}' after module body")?;
            return Ok(Stmt::module(&module_name, items));
        }
        
        // Default to function
        let function = self.parse_function()?;
        Ok(Stmt::Expr(Expr::Block {
            stmts: vec![
                Stmt::Let {
                    name: function.name.clone(),
                    type_: Some(function.return_type.clone()),
                    value: Expr::Unit,
                },
                Stmt::Assign {
                    name: function.name.clone(),
                    value: Expr::call(Expr::Ident(function.name.clone()), vec![]),
                },
            ],
        }))
    }

    fn parse_module_item(&mut self) -> Result<ModuleItem, ParseError> {
        // Modules can only contain function declarations
        if self.check(&Token::Fn) || self.check(&Token::Pub) {
            Ok(ModuleItem::Function(self.parse_function()?))
        } else {
            Err(self.error("Modules can only contain function declarations"))
        }
    }

    fn parse_function(&mut self) -> Result<Function, ParseError> {
        let visibility = if self.match_token(&Token::Pub) {
            Visibility::Public
        } else {
            Visibility::Private
        };
        
        self.consume(Token::Fn, "Expected 'fn' keyword")?;
        
        let name = match self.consume_identifier()? {
            Token::Ident(name) => name,
            _ => return Err(self.error("Expected function name")),
        };

        self.consume(Token::LParen, "Expected '(' after function name")?;

        let mut params = Vec::new();
        if !self.check(&Token::RParen) {
            loop {
                let param_name = match self.consume_identifier()? {
                    Token::Ident(name) => name,
                    _ => return Err(self.error("Expected parameter name")),
                };

                self.consume(Token::Colon, "Expected ':' after parameter name")?;
                let param_type = self.parse_type()?;
                
                params.push((param_name, param_type));

                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
        }

        self.consume(Token::RParen, "Expected ')' after parameters")?;

        let return_type = if self.match_token(&Token::Arrow) {
            self.parse_type()?
        } else {
            Type::Unit
        };

        self.consume(Token::LBrace, "Expected '{' before function body")?;

        let mut body = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            body.push(self.parse_statement()?);
        }

        self.consume(Token::RBrace, "Expected '}' after function body")?;

        Ok(Function::with_visibility(&name, params, return_type, body, visibility))
    }

    fn parse_statement(&mut self) -> Result<Stmt, ParseError> {
        // Handle function declarations (with optional pub)
        if self.check(&Token::Fn) {
            let function = self.parse_function()?;
            return Ok(Stmt::Expr(Expr::Block {
                stmts: vec![
                    Stmt::Let {
                        name: function.name.clone(),
                        type_: Some(function.return_type.clone()),
                        value: Expr::Unit,
                    },
                    Stmt::Assign {
                        name: function.name.clone(),
                        value: Expr::call(Expr::Ident(function.name.clone()), vec![]),
                    },
                ],
            }));
        }
        
        // Handle pub fn
        if self.match_token(&Token::Pub) {
            if self.peek() == Some(&Token::Fn) {
                let function = self.parse_function()?;
                return Ok(Stmt::Expr(Expr::Block {
                    stmts: vec![
                        Stmt::Let {
                            name: function.name.clone(),
                            type_: Some(function.return_type.clone()),
                            value: Expr::Unit,
                        },
                        Stmt::Assign {
                            name: function.name.clone(),
                            value: Expr::call(Expr::Ident(function.name.clone()), vec![]),
                        },
                    ],
                }));
            } else {
                return Err(self.error("Expected 'fn' after 'pub'"));
            }
        }
        
        if self.match_token(&Token::Let) {
            let is_mut = self.match_token(&Token::Mut);
            
            let name = match self.consume_identifier()? {
                Token::Ident(name) => name,
                _ => return Err(self.error("Expected variable name")),
            };

            let type_ = if self.match_token(&Token::Colon) {
                Some(self.parse_type()?)
            } else {
                None
            };

            self.consume(Token::Assign, "Expected '=' after variable name")?;
            let value = self.parse_expression()?;
            self.consume(Token::Semicolon, "Expected ';' after expression")?;
            
            if is_mut {
                Ok(Stmt::let_mut(&name, type_, value))
            } else {
                Ok(Stmt::let_stmt(&name, type_, value))
            }
        } else if self.match_token(&Token::Return) {
            // Check if there's a value after return
            let value = if self.check(&Token::Semicolon) {
                None
            } else {
                Some(self.parse_expression()?)
            };
            self.consume(Token::Semicolon, "Expected ';' after return")?;
            Ok(Stmt::Return(value))
        } else {
            let expr = self.parse_expression()?;
            self.consume(Token::Semicolon, "Expected ';' after expression")?;
            Ok(Stmt::Expr(expr))
        }
    }

    fn parse_expression(&mut self) -> Result<Expr, ParseError> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr, ParseError> {
        let expr = self.parse_cast()?;

        if self.match_token(&Token::Assign) {
            if let Expr::Ident(name) = expr {
                let value = self.parse_assignment()?;
                return Ok(Expr::Block {
                    stmts: vec![Stmt::Assign { name, value }],
                });
            } else {
                return Err(self.error("Invalid assignment target"));
            }
        }

        Ok(expr)
    }

    fn parse_cast(&mut self) -> Result<Expr, ParseError> {
        let expr = self.parse_logical_or()?;

        if self.match_token(&Token::As) {
            let type_ = self.parse_type()?;
            return Ok(Expr::cast(expr, type_));
        }

        Ok(expr)
    }

    fn parse_logical_or(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_range()?;

        while self.match_token(&Token::Or) {
            let right = self.parse_range()?;
            expr = Expr::binary_op(expr, BinaryOp::Or, right);
        }

        Ok(expr)
    }

    fn parse_range(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_logical_and()?;

        while self.match_token(&Token::Range) {
            let right = self.parse_logical_and()?;
            expr = Expr::binary_op(expr, BinaryOp::Range, right);
        }

        Ok(expr)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_equality()?;

        while self.match_token(&Token::And) {
            let right = self.parse_equality()?;
            expr = Expr::binary_op(expr, BinaryOp::And, right);
        }

        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_comparison()?;

        while let Some(op) = self.match_tokens(&[Token::Equals, Token::NotEquals]) {
            let right = self.parse_comparison()?;
            let binary_op = match op {
                Token::Equals => BinaryOp::Equal,
                Token::NotEquals => BinaryOp::NotEqual,
                _ => unreachable!(),
            };
            expr = Expr::binary_op(expr, binary_op, right);
        }

        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_term()?;

        while let Some(op) = self.match_tokens(&[
            Token::Less,
            Token::Greater,
            Token::LessEq,
            Token::GreaterEq,
        ]) {
            let right = self.parse_term()?;
            let binary_op = match op {
                Token::Less => BinaryOp::Less,
                Token::Greater => BinaryOp::Greater,
                Token::LessEq => BinaryOp::LessEq,
                Token::GreaterEq => BinaryOp::GreaterEq,
                _ => unreachable!(),
            };
            expr = Expr::binary_op(expr, binary_op, right);
        }

        Ok(expr)
    }

    fn parse_term(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_factor()?;

        while let Some(op) = self.match_tokens(&[Token::Plus, Token::Minus]) {
            let right = self.parse_factor()?;
            let binary_op = match op {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Subtract,
                _ => unreachable!(),
            };
            expr = Expr::binary_op(expr, binary_op, right);
        }

        Ok(expr)
    }

    fn parse_factor(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_unary()?;

        while let Some(op) = self.match_tokens(&[Token::Multiply, Token::Divide, Token::Modulo]) {
            let right = self.parse_unary()?;
            let binary_op = match op {
                Token::Multiply => BinaryOp::Multiply,
                Token::Divide => BinaryOp::Divide,
                Token::Modulo => BinaryOp::Modulo,
                _ => unreachable!(),
            };
            expr = Expr::binary_op(expr, binary_op, right);
        }

        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        if let Some(op) = self.match_tokens(&[Token::Minus, Token::Not]) {
            let expr = self.parse_unary()?;
            let unary_op = match op {
                Token::Minus => UnaryOp::Neg,
                Token::Not => UnaryOp::Not,
                _ => unreachable!(),
            };
            return Ok(Expr::unary_op(unary_op, expr));
        }

        self.parse_postfix()
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        if self.match_token(&Token::True) {
            return Ok(Expr::Bool(true));
        }
        if self.match_token(&Token::False) {
            return Ok(Expr::Bool(false));
        }
        if self.match_token(&Token::Unit) {
            return Ok(Expr::Unit);
        }

        if let Some(Token::Int(n)) = self.match_int() {
            return Ok(Expr::Int(n));
        }

        if let Some(Token::String(s)) = self.match_string() {
            return Ok(Expr::String(s));
        }

        if self.match_token(&Token::If) {
            let cond = self.parse_expression()?;
            
            // Parse then branch (expecting a block expression)
            self.consume(Token::LBrace, "Expected '{' after if condition")?;
            let mut then_stmts = Vec::new();
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                let expr = self.parse_expression()?;
                then_stmts.push(Stmt::Expr(expr));
                // Allow optional semicolon after expressions in blocks
                self.match_token(&Token::Semicolon);
            }
            self.consume(Token::RBrace, "Expected '}' after then block")?;
            let then_branch = Expr::Block { stmts: then_stmts };
            
            // Parse else branch if present
            let else_branch = if self.match_token(&Token::Else) {
                self.consume(Token::LBrace, "Expected '{' after else")?;
                let mut else_stmts = Vec::new();
                while !self.check(&Token::RBrace) && !self.is_at_end() {
                    let expr = self.parse_expression()?;
                    else_stmts.push(Stmt::Expr(expr));
                    // Allow optional semicolon after expressions in blocks
                    self.match_token(&Token::Semicolon);
                }
                self.consume(Token::RBrace, "Expected '}' after else block")?;
                Some(Expr::Block { stmts: else_stmts })
            } else {
                None
            };
            
            return Ok(Expr::if_expr(cond, then_branch, else_branch));
        }

        if self.match_token(&Token::While) {
            let cond = self.parse_expression()?;
            
            // Parse while loop body (expecting a block)
            self.consume(Token::LBrace, "Expected '{' after while condition")?;
            let mut body_stmts = Vec::new();
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                let expr = self.parse_expression()?;
                body_stmts.push(Stmt::Expr(expr));
                // Allow optional semicolon after expressions in blocks
                self.match_token(&Token::Semicolon);
            }
            self.consume(Token::RBrace, "Expected '}' after while body")?;
            let body = Expr::Block { stmts: body_stmts };
            
            return Ok(Expr::While {
                cond: Box::new(cond),
                body: Box::new(body),
            });
        }

        if self.match_token(&Token::For) {
            let var_name = match self.consume_identifier()? {
                Token::Ident(name) => name,
                _ => return Err(self.error("Expected variable name after for")),
            };
            self.consume(Token::In, "Expected 'in' after for variable")?;
            let range = self.parse_expression()?;
            
            // Parse for loop body (expecting a block)
            self.consume(Token::LBrace, "Expected '{' after for range")?;
            let mut body_stmts = Vec::new();
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                let expr = self.parse_expression()?;
                body_stmts.push(Stmt::Expr(expr));
                // Allow optional semicolon after expressions in blocks
                self.match_token(&Token::Semicolon);
            }
            self.consume(Token::RBrace, "Expected '}' after for body")?;
            let body = Expr::Block { stmts: body_stmts };
            
            return Ok(Expr::For {
                var: var_name,
                range: Box::new(range),
                body: Box::new(body),
            });
        }

        if let Some(Token::Ident(name)) = self.match_identifier() {
            // Check for qualified identifier (module::name)
            if self.match_token(&Token::DoubleColon) {
                let qual_name = match self.consume_identifier()? {
                    Token::Ident(qual_name) => qual_name,
                    _ => return Err(self.error("Expected identifier after ::")),
                };
                
                return Ok(Expr::qualified_ident(&name, &qual_name));
            }
            
            // Regular identifier
            return Ok(Expr::Ident(name));
        }

        if self.match_token(&Token::LParen) {
            // Check for unit literal ()
            if self.match_token(&Token::RParen) {
                return Ok(Expr::Unit);
            }
            
            let expr = self.parse_expression()?;
            self.consume(Token::RParen, "Expected ')' after expression")?;
            return Ok(expr);
        }

        if self.match_token(&Token::LBrace) {
            let mut stmts = Vec::new();
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                stmts.push(self.parse_statement()?);
            }
            self.consume(Token::RBrace, "Expected '}' after block")?;
            return Ok(Expr::Block { stmts });
        }

        if self.match_token(&Token::LBracket) {
            let mut elements = Vec::new();
            
            // Check for empty array []
            if self.match_token(&Token::RBracket) {
                return Ok(Expr::array_literal(elements));
            }
            
            // Parse elements
            loop {
                elements.push(self.parse_expression()?);
                
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            
            self.consume(Token::RBracket, "Expected ']' after array elements")?;
            return Ok(Expr::array_literal(elements));
        }

        Err(self.error("Expected expression"))
    }

    fn parse_postfix(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_primary()?;
        
        loop {
            // Array indexing: array[index]
            if self.match_token(&Token::LBracket) {
                let index = self.parse_expression()?;
                self.consume(Token::RBracket, "Expected ']' after index")?;
                expr = Expr::index(expr, index);
            }
            // Function call: func(args)
            else if self.match_token(&Token::LParen) {
                let mut args = Vec::new();
                if !self.check(&Token::RParen) {
                    loop {
                        args.push(self.parse_expression()?);
                        if !self.match_token(&Token::Comma) {
                            break;
                        }
                    }
                }
                self.consume(Token::RParen, "Expected ')' after arguments")?;
                expr = Expr::call(expr, args);
            }
            else {
                break;
            }
        }
        
        Ok(expr)
    }

    fn parse_type(&mut self) -> Result<Type, ParseError> {
        // Check for array type [T]
        if self.match_token(&Token::LBracket) {
            let elem_type = self.parse_type()?;
            self.consume(Token::RBracket, "Expected ']' after array element type")?;
            return Ok(Type::array(elem_type));
        }
        
        let type_name = self.consume_identifier()?;
        match type_name {
            Token::Ident(name) => match name.as_str() {
                "int" => Ok(Type::Int),
                "bool" => Ok(Type::Bool),
                "string" => Ok(Type::String),
                "unit" => Ok(Type::Unit),
                _ => Err(self.error("Unknown type")),
            },
            _ => Err(self.error("Expected type name")),
        }
    }

    // Helper methods
    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> Option<&Token> {
        if self.is_at_end() {
            None
        } else {
            Some(&self.tokens[self.pos].token)
        }
    }

    fn previous(&self) -> &TokenWithPos {
        &self.tokens[self.pos - 1]
    }

    fn advance(&mut self) -> &TokenWithPos {
        if !self.is_at_end() {
            self.pos += 1;
        }
        self.previous()
    }

    fn check(&self, token: &Token) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek().unwrap() == token
        }
    }

    fn match_token(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn match_tokens(&mut self, tokens: &[Token]) -> Option<Token> {
        for token in tokens {
            if self.check(token) {
                let result = self.peek().cloned();
                self.advance();
                return result;
            }
        }
        None
    }

    fn consume(&mut self, token: Token, message: &str) -> Result<(), ParseError> {
        if self.check(&token) {
            self.advance();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn consume_identifier(&mut self) -> Result<Token, ParseError> {
        if let Some(Token::Ident(_)) = self.peek() {
            Ok(self.advance().token.clone())
        } else {
            Err(self.error("Expected identifier"))
        }
    }

    fn match_int(&mut self) -> Option<Token> {
        if let Some(Token::Int(_)) = self.peek() {
            Some(self.advance().token.clone())
        } else {
            None
        }
    }

    fn match_string(&mut self) -> Option<Token> {
        if let Some(Token::String(_)) = self.peek() {
            Some(self.advance().token.clone())
        } else {
            None
        }
    }

    fn match_identifier(&mut self) -> Option<Token> {
        if let Some(Token::Ident(_)) = self.peek() {
            Some(self.advance().token.clone())
        } else {
            None
        }
    }
    
    fn backtrack(&mut self) {
        self.pos = self.pos.saturating_sub(1);
    }

    fn error(&self, message: &str) -> ParseError {
        if self.is_at_end() {
            ParseError::UnexpectedEOF {
                expected: message.to_string(),
            }
        } else {
            let current = &self.tokens[self.pos];
            ParseError::UnexpectedToken {
                found: format!("{:?}", current.token),
                pos: (current.line, current.column),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse_program(source: &str) -> Result<Program, ParseError> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_empty_program() {
        let program = parse_program("").unwrap();
        assert!(program.functions.is_empty());
    }

    #[test]
    fn test_simple_function() {
        let program = parse_program("fn main() -> int { return 42; }").unwrap();
        assert_eq!(program.functions.len(), 1);
        let main = &program.functions[0];
        assert_eq!(main.name, "main");
        assert_eq!(main.params.len(), 0);
        assert_eq!(main.return_type, Type::Int);
    }

    #[test]
    fn test_function_with_params() {
        let program = parse_program("fn add(x: int, y: int) -> int { return x + y; }").unwrap();
        assert_eq!(program.functions.len(), 1);
        let add = &program.functions[0];
        assert_eq!(add.name, "add");
        assert_eq!(add.params.len(), 2);
        assert_eq!(add.params[0], ("x".to_string(), Type::Int));
        assert_eq!(add.params[1], ("y".to_string(), Type::Int));
        assert_eq!(add.return_type, Type::Int);
    }

    #[test]
    fn test_variable_declaration() {
        let program = parse_program("fn test() -> unit { let x: int = 42; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
        if let Stmt::Let { name, type_, value } = &test.body[0] {
            assert_eq!(name, "x");
            assert_eq!(type_.as_ref().unwrap(), &Type::Int);
            if let Expr::Int(n) = value {
                assert_eq!(*n, 42);
            } else {
                panic!("Expected integer literal");
            }
        } else {
            panic!("Expected let statement");
        }
    }

    #[test]
    fn test_binary_expression() {
        let program = parse_program("fn test() -> int { return 1 + 2; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
    }

    #[test]
    fn test_function_call() {
        let program = parse_program("fn test() -> int { return foo(1, 2); }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
    }

    #[test]
    fn test_if_expression() {
        let program = parse_program("fn test() -> int { if true { 1 } else { 2 }; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
    }

    #[test]
    fn test_while_loop() {
        let program = parse_program("fn test() -> unit { while true { print(1); }; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
    }

    #[test]
    fn test_for_loop() {
        let program = parse_program("fn test() -> unit { for i in 0..10 { print(i); }; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
    }

    #[test]
    fn test_return_statement() {
        let program = parse_program("fn test() -> int { return 42; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 1);
        if let Stmt::Return(value) = &test.body[0] {
            if let Expr::Int(n) = value {
                assert_eq!(*n, 42);
            } else {
                panic!("Expected integer literal");
            }
        } else {
            panic!("Expected return statement");
        }
    }

    #[test]
    fn test_assignment() {
        let program = parse_program("fn test() -> unit { let mut x = 0; x = 42; }").unwrap();
        let test = &program.functions[0];
        assert_eq!(test.body.len(), 2);
        // Check that the second statement is an expression statement containing an assignment block
        if let Stmt::Expr(expr) = &test.body[1] {
            if let Expr::Block { stmts } = expr {
                assert_eq!(stmts.len(), 1);
                if let Stmt::Assign { name, value } = &stmts[0] {
                    assert_eq!(name, "x");
                    if let Expr::Int(n) = value {
                        assert_eq!(*n, 42);
                    } else {
                        panic!("Expected integer literal");
                    }
                } else {
                    panic!("Expected assignment statement");
                }
            } else {
                panic!("Expected block expression");
            }
        } else {
            panic!("Expected expression statement");
        }
    }
}