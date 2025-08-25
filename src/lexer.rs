use std::fmt;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Int(i64),
    Bool(bool),
    String(String),
    Unit,
    
    // Identifiers
    Ident(String),
    
    // Keywords
    Fn,
    Let,
    Mut,
    If,
    Else,
    While,
    For,
    In,
    As,
    Return,
    Module,
    Pub,
    Import,
    True,
    False,
    
    // Operators
    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,
    Assign,
    Equals,
    NotEquals,
    Less,
    Greater,
    LessEq,
    GreaterEq,
    And,
    Or,
    Not,
    Range,
    
    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Semicolon,
    Colon,
    DoubleColon,
    Arrow,
    
    // Special
    EOF,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Int(n) => write!(f, "INT({})", n),
            Token::Bool(b) => write!(f, "BOOL({})", b),
            Token::String(s) => write!(f, "STRING({})", s),
            Token::Unit => write!(f, "UNIT"),
            Token::Ident(id) => write!(f, "IDENT({})", id),
            Token::Fn => write!(f, "FN"),
            Token::Let => write!(f, "LET"),
            Token::Mut => write!(f, "MUT"),
            Token::If => write!(f, "IF"),
            Token::Else => write!(f, "ELSE"),
            Token::While => write!(f, "WHILE"),
            Token::For => write!(f, "FOR"),
            Token::In => write!(f, "IN"),
            Token::As => write!(f, "AS"),
            Token::Return => write!(f, "RETURN"),
            Token::Module => write!(f, "MODULE"),
            Token::Pub => write!(f, "PUB"),
            Token::Import => write!(f, "IMPORT"),
            Token::True => write!(f, "TRUE"),
            Token::False => write!(f, "FALSE"),
            Token::Plus => write!(f, "PLUS"),
            Token::Minus => write!(f, "MINUS"),
            Token::Multiply => write!(f, "MULTIPLY"),
            Token::Divide => write!(f, "DIVIDE"),
            Token::Modulo => write!(f, "MODULO"),
            Token::Assign => write!(f, "ASSIGN"),
            Token::Equals => write!(f, "EQUALS"),
            Token::NotEquals => write!(f, "NOTEQUALS"),
            Token::Less => write!(f, "LESS"),
            Token::Greater => write!(f, "GREATER"),
            Token::LessEq => write!(f, "LESSEQ"),
            Token::GreaterEq => write!(f, "GREATEREQ"),
            Token::And => write!(f, "AND"),
            Token::Or => write!(f, "OR"),
            Token::Not => write!(f, "NOT"),
            Token::Range => write!(f, "RANGE"),
            Token::LParen => write!(f, "LPAREN"),
            Token::RParen => write!(f, "RPAREN"),
            Token::LBrace => write!(f, "LBRACE"),
            Token::RBrace => write!(f, "RBRACE"),
            Token::LBracket => write!(f, "LBRACKET"),
            Token::RBracket => write!(f, "RBRACKET"),
            Token::Comma => write!(f, "COMMA"),
            Token::Semicolon => write!(f, "SEMICOLON"),
            Token::Colon => write!(f, "COLON"),
            Token::DoubleColon => write!(f, "DOUBLECOLON"),
            Token::Arrow => write!(f, "ARROW"),
            Token::EOF => write!(f, "EOF"),
        }
    }
}

#[derive(Debug, Error)]
pub enum LexicalError {
    #[error("Invalid character '{}' at line {}, column {}", ch, line, column)]
    InvalidCharacter {
        ch: char,
        line: usize,
        column: usize,
    },
    #[error("Unterminated string literal at line {}, column {}", line, column)]
    UnterminatedString { line: usize, column: usize },
    #[error("Invalid integer literal at line {}, column {}", line, column)]
    InvalidInteger { line: usize, column: usize },
}

#[derive(Debug, Clone)]
pub struct TokenWithPos {
    pub token: Token,
    pub line: usize,
    pub column: usize,
}

pub struct Lexer<'a> {
    input: &'a str,
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            chars: input.chars().peekable(),
            line: 1,
            column: 1,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<TokenWithPos>, LexicalError> {
        let mut tokens = Vec::new();
        
        while let Some(token) = self.next_token()? {
            tokens.push(token);
        }
        
        tokens.push(TokenWithPos {
            token: Token::EOF,
            line: self.line,
            column: self.column,
        });
        
        Ok(tokens)
    }

    fn next_token(&mut self) -> Result<Option<TokenWithPos>, LexicalError> {
        self.skip_whitespace();
        self.skip_comments();
        
        let start_line = self.line;
        let start_column = self.column;
        
        match self.chars.next() {
            Some(c) => {
                let token = match c {
                    // Single character tokens
                    '+' => Token::Plus,
                    '-' => {
                        if self.peek_char() == Some('>') {
                            self.chars.next();
                            self.column += 1;
                            Token::Arrow
                        } else {
                            Token::Minus
                        }
                    },
                    '*' => Token::Multiply,
                    '/' => Token::Divide,
                    '%' => Token::Modulo,
                    '(' => Token::LParen,
                    ')' => Token::RParen,
                    '{' => Token::LBrace,
                    '}' => Token::RBrace,
                    '[' => Token::LBracket,
                    ']' => Token::RBracket,
                    ',' => Token::Comma,
                    ';' => Token::Semicolon,
                    ':' => {
                        if self.peek_char() == Some(':') {
                            self.chars.next();
                            self.column += 1;
                            Token::DoubleColon
                        } else {
                            Token::Colon
                        }
                    },
                    '.' => {
                        if self.peek_char() == Some('.') {
                            self.chars.next();
                            self.column += 1;
                            Token::Range
                        } else {
                            return Err(LexicalError::InvalidCharacter {
                                ch: '.',
                                line: start_line,
                                column: start_column,
                            });
                        }
                    },
                    
                    // Two character tokens
                    '=' => {
                        if self.peek_char() == Some('=') {
                            self.chars.next();
                            self.column += 1;
                            Token::Equals
                        } else {
                            Token::Assign
                        }
                    },
                    '!' => {
                        if self.peek_char() == Some('=') {
                            self.chars.next();
                            self.column += 1;
                            Token::NotEquals
                        } else {
                            Token::Not
                        }
                    },
                    '<' => {
                        if self.peek_char() == Some('=') {
                            self.chars.next();
                            self.column += 1;
                            Token::LessEq
                        } else {
                            Token::Less
                        }
                    },
                    '>' => {
                        if self.peek_char() == Some('=') {
                            self.chars.next();
                            self.column += 1;
                            Token::GreaterEq
                        } else {
                            Token::Greater
                        }
                    },
                    '&' => {
                        if self.peek_char() == Some('&') {
                            self.chars.next();
                            self.column += 1;
                            Token::And
                        } else {
                            return Err(LexicalError::InvalidCharacter {
                                ch: '&',
                                line: start_line,
                                column: start_column,
                            });
                        }
                    },
                    '|' => {
                        if self.peek_char() == Some('|') {
                            self.chars.next();
                            self.column += 1;
                            Token::Or
                        } else {
                            return Err(LexicalError::InvalidCharacter {
                                ch: '|',
                                line: start_line,
                                column: start_column,
                            });
                        }
                    },
                    
                    // String literals
                    '"' => {
                        let mut string = String::new();
                        let mut found_closing_quote = false;
                        
                        while let Some(c) = self.chars.next() {
                            if c == '"' {
                                found_closing_quote = true;
                                break;
                            }
                            if c == '\\' {
                                match self.chars.next() {
                                    Some('n') => string.push('\n'),
                                    Some('t') => string.push('\t'),
                                    Some('\\') => string.push('\\'),
                                    Some('"') => string.push('"'),
                                    Some(c) => string.push(c),
                                    None => return Err(LexicalError::UnterminatedString {
                                        line: start_line,
                                        column: start_column,
                                    }),
                                }
                            } else {
                                string.push(c);
                            }
                        }
                        
                        if !found_closing_quote {
                            return Err(LexicalError::UnterminatedString {
                                line: start_line,
                                column: start_column,
                            });
                        }
                        
                        self.column += string.len() + 2; // +2 for the quotes
                        Token::String(string)
                    },
                    
                    // Numbers
                    '0'..='9' => {
                        let mut num = c.to_string();
                        while let Some('0'..='9') = self.peek_char() {
                            num.push(self.chars.next().unwrap());
                        }
                        match num.parse() {
                            Ok(n) => Token::Int(n),
                            Err(_) => return Err(LexicalError::InvalidInteger {
                                line: start_line,
                                column: start_column,
                            }),
                        }
                    },
                    
                    // Identifiers and keywords
                    'a'..='z' | 'A'..='Z' | '_' => {
                        let mut ident = c.to_string();
                        while let Some('a'..='z' | 'A'..='Z' | '_' | '0'..='9') = self.peek_char() {
                            ident.push(self.chars.next().unwrap());
                        }
                        
                        match ident.as_str() {
                            "fn" => Token::Fn,
                            "let" => Token::Let,
                            "mut" => Token::Mut,
                            "if" => Token::If,
                            "else" => Token::Else,
                            "while" => Token::While,
                            "for" => Token::For,
                            "in" => Token::In,
                            "as" => Token::As,
                            "return" => Token::Return,
                            "module" => Token::Module,
                            "pub" => Token::Pub,
                            "import" => Token::Import,
                            "true" => Token::True,
                            "false" => Token::False,
                            _ => Token::Ident(ident),
                        }
                    },
                    
                    _ => {
                        return Err(LexicalError::InvalidCharacter {
                            ch: c,
                            line: start_line,
                            column: start_column,
                        });
                    }
                };
                
                self.column += 1;
                
                Ok(Some(TokenWithPos {
                    token,
                    line: start_line,
                    column: start_column,
                }))
            },
            None => Ok(None),
        }
    }

    fn peek_char(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek_char() {
            match c {
                ' ' | '\t' => {
                    self.chars.next();
                    self.column += 1;
                },
                '\n' => {
                    self.chars.next();
                    self.line += 1;
                    self.column = 1;
                },
                '\r' => {
                    self.chars.next();
                    if self.peek_char() == Some('\n') {
                        self.chars.next();
                        self.line += 1;
                        self.column = 1;
                    }
                },
                _ => break,
            }
        }
    }
    
    fn skip_comments(&mut self) {
        while let Some(c) = self.peek_char() {
            if c == '/' {
                let mut iter = self.chars.clone();
                let next_char = iter.nth(1);
                
                if next_char == Some('/') {
                    // Skip line comment
                    self.chars.next(); // '/'
                    self.chars.next(); // '/'
                    self.column += 2;
                    
                    while let Some(c) = self.chars.next() {
                        if c == '\n' {
                            self.line += 1;
                            self.column = 1;
                            break;
                        }
                        self.column += 1;
                    }
                } else if next_char == Some('*') {
                    // Skip block comment
                    self.chars.next(); // '/'
                    self.chars.next(); // '*'
                    self.column += 2;
                    
                    while let Some(c) = self.chars.next() {
                        match c {
                            '\n' => {
                                self.line += 1;
                                self.column = 1;
                            },
                            '*' => {
                                if self.peek_char() == Some('/') {
                                    self.chars.next(); // '/'
                                    self.column += 1;
                                    break;
                                }
                            },
                            _ => {
                                self.column += 1;
                            }
                        }
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let input = "+ - * / % = == != < > <= >= && || !";
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        
        let expected = vec![
            Token::Plus,
            Token::Minus,
            Token::Multiply,
            Token::Divide,
            Token::Modulo,
            Token::Assign,
            Token::Equals,
            Token::NotEquals,
            Token::Less,
            Token::Greater,
            Token::LessEq,
            Token::GreaterEq,
            Token::And,
            Token::Or,
            Token::Not,
            Token::EOF,
        ];
        
        for (i, (actual, expected)) in tokens.iter().zip(expected.iter()).enumerate() {
            assert_eq!(actual.token, *expected, "Mismatch at token {}", i);
        }
    }

    #[test]
    fn test_keywords_and_identifiers() {
        let input = "fn let mut if else while for in return true false my_var";
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        
        let expected = vec![
            Token::Fn,
            Token::Let,
            Token::Mut,
            Token::If,
            Token::Else,
            Token::While,
            Token::For,
            Token::In,
            Token::Return,
            Token::True,
            Token::False,
            Token::Ident("my_var".to_string()),
            Token::EOF,
        ];
        
        for (i, (actual, expected)) in tokens.iter().zip(expected.iter()).enumerate() {
            assert_eq!(actual.token, *expected, "Mismatch at token {}", i);
        }
    }

    #[test]
    fn test_literals() {
        let input = "42 true false \"hello world\"";
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        
        let expected = vec![
            Token::Int(42),
            Token::True,
            Token::False,
            Token::String("hello world".to_string()),
            Token::EOF,
        ];
        
        for (i, (actual, expected)) in tokens.iter().zip(expected.iter()).enumerate() {
            assert_eq!(actual.token, *expected, "Mismatch at token {}", i);
        }
    }

    #[test]
    fn test_arrows() {
        let input = "fn test() -> int";
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        
        let expected = vec![
            Token::Fn,
            Token::Ident("test".to_string()),
            Token::LParen,
            Token::RParen,
            Token::Arrow,
            Token::Ident("int".to_string()),
            Token::EOF,
        ];
        
        for (i, (actual, expected)) in tokens.iter().zip(expected.iter()).enumerate() {
            assert_eq!(actual.token, *expected, "Mismatch at token {}", i);
        }
    }

    #[test]
    fn test_string_escapes() {
        let input = "\"hello\\nworld\\t\"";
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].token, Token::String("hello\nworld\t".to_string()));
    }

    #[test]
    fn test_error_unterminated_string() {
        let input = "\"hello world";
        let mut lexer = Lexer::new(input);
        let result = lexer.tokenize();
        
        assert!(matches!(result, Err(LexicalError::UnterminatedString { .. })));
    }
}