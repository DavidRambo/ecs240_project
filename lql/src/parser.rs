// REFERENCES
// High level parsing concepts: https://www.youtube.com/watch?v=HuSCzN5IPAo
// Types of parsers: https://www.geeksforgeeks.org/compiler-design/types-of-parsers-in-compiler-design/

// CFG Reference
// Production rules: ->
// Non-terminals: Uppercase_Words
// terminals: symbols or UPPERCASE
// identifiers: id
// or: |

// Start -> All_Statements
// All_Statements -> All_Statements Statement | ε
// Statement -> Create
// Create -> CREATE TABLE id (Primary_Column All_Columns);

// Primary_Column -> id Primary_Types,
// Primary_Types -> Types PRIMARY Types

// All_Columns -> All_Columns Column | ε
// Column -> id Types

// Types -> Type Types | ε
// Type -> INT | KEY | TEXT

use std::rc::Rc;
use std::sync::Arc;

use crate::types::{Column, Expr, Stmt, Type};

use super::ast::{Program, build};
use super::lexer::{Lexer, Token, TokenType};

// Temporary error type to enable forward compatibility with error handling
pub type ParseError = &'static str;
pub type ParseResult<T> = Result<T, ParseError>;

pub struct Parser<'src> {
    lexer_core: Lexer<'src>,
    tokens: Vec<Token<'src>>,
    parser_index: usize,
}

impl<'src> Parser<'src> {
    pub fn new(input_str: &'src Arc<str>) -> Self {
        Self {
            lexer_core: Lexer::new(input_str),
            tokens: vec![],
            parser_index: 0,
        }
    }

    pub fn lex(&mut self) {
        self.tokens = self.lexer_core.tokenize();
    }

    pub fn has_next(&mut self, offset: isize) -> bool {
        // println!("first_bool: {}", self.parser_index + offset >= 0);
        // println!("second_bool: {}", self.parser_index + offset < self.tokens.len());
        // println!("tokens len: {}", self.tokens.len());
        (self.parser_index.checked_add_signed(offset).is_some())
            && (self.parser_index.checked_add_signed(offset)).is_some_and(|i| i < self.tokens.len())
    }

    pub fn peak_next(&mut self, offset: isize) -> ParseResult<TokenType<'src>> {
        self.parser_index
            .checked_add_signed(offset)
            .and_then(|i| self.tokens.get(i))
            .map(|t| t.token)
            .ok_or("Invalid offset")
    }

    pub fn go_next(&mut self) {
        self.parser_index += 1
    }

    pub fn parse(&mut self) -> ParseResult<Program> {
        // Start
        self.lex();

        //set start at 1st token in lexed string
        self.parser_index = 0;

        self.parse_all_statements()
    }

    pub fn parse_all_statements(&mut self) -> ParseResult<Program> {
        let mut program: Program = Program {
            statements: Vec::new(),
        };
        while self.has_next(0) {
            println!("parsing statement: {:?}", self.peak_next(0));
            program.statements.push(self.parse_statement()?)
        }
        Ok(program)
    }

    pub fn parse_statement(&mut self) -> ParseResult<Rc<Stmt>> {
        // match for all statements
        println!("PEAKING PARSE_STATEMENT {:?}", self.peak_next(0));

        if self.has_next(0) {
            match self.peak_next(0)? {
                TokenType::Create => Ok(Rc::new(self.create()?)),
                TokenType::Insert => Ok(Rc::new(self.insert()?)),
                TokenType::Identifier(name) => {
                    // consume terminal identifier
                    self.go_next();

                    Ok(Rc::new(self.assign(name)?))
                }
                _ => Err("Invalid Statement"),
            }
        } else {
            Err("Invalid Program End")
        }
    }

    pub fn parse_expression(&mut self) -> (ParseResult<Expr>, ParseResult<Type>) {
        // match self.peak_next(0) {
        //     Integer()
        //     _ => {
        //         Err("Invalid expression found")
        //     }
        // }

        (
            Err("parse_expression not implemented"),
            Err("parse_expression not implemented"),
        )
    }

    pub fn parse_fields<T>(
        &mut self,
        callback: impl Fn(&mut Self) -> ParseResult<T>,
    ) -> ParseResult<Vec<Rc<T>>> {
        // field vec
        let mut field_vec: Vec<Rc<T>> = vec![];

        match self.peak_next(0)? {
            TokenType::LParen => {
                // consume open paren
                self.go_next();
            }
            _ => return Err("Expected some type for CREATE"),
        }

        loop {
            // println!("PEAKING IN PARSE_FIELDS: {:?}", self.peak_next(0)?);
            match self.peak_next(0) {
                Ok(TokenType::RParen) => {
                    // consume RParen and Semicolon
                    if self.peak_next(1)? == TokenType::Semicolon {
                        self.go_next();
                        self.go_next();
                    } else {
                        // cover insert case where semicolon doesn't follow closed paren
                        self.go_next();
                    }
                    return Ok(field_vec);
                }
                Ok(_) => {
                    let field = Rc::new(callback(self)?);
                    field_vec.push(field);
                }
                Err(_) => return Err("unterminated field list, you may need a closing paren ')'"),
            }
        }
    }

    // NOTE:  We need to distinguish between Vec<Column> for Command::Create and Vec<Rc<Expr>> for Command::Insert.
    // Because of the callback, the quick fix was to copy and paste parse_fields so one returns
    // Vec<T> while the other returns Vec<Rc<T>>.
    pub fn parse_col_names<T>(
        &mut self,
        callback: impl Fn(&mut Self) -> ParseResult<T>,
    ) -> ParseResult<Vec<T>> {
        // field vec
        let mut field_vec: Vec<T> = vec![];

        match self.peak_next(0)? {
            TokenType::LParen => {
                // consume open paren
                self.go_next();
            }
            _ => return Err("Expected some type for CREATE"),
        }

        loop {
            // println!("PEAKING IN PARSE_FIELDS: {:?}", self.peak_next(0)?);
            match self.peak_next(0) {
                Ok(TokenType::RParen) => {
                    // consume RParen and Semicolon
                    if self.peak_next(1)? == TokenType::Semicolon {
                        self.go_next();
                        self.go_next();
                    } else {
                        // cover insert case where semicolon doesn't follow closed paren
                        self.go_next();
                    }
                    return Ok(field_vec);
                }
                Ok(_) => {
                    let field = callback(self)?;
                    field_vec.push(field);
                }
                Err(_) => return Err("unterminated field list, you may need a closing paren ')'"),
            }
        }
    }

    pub fn create_column_callback(&mut self) -> ParseResult<Column> {
        match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                // consume identifier
                self.go_next();
                match self.peak_next(0)? {
                    token @ (TokenType::ColumnInt
                    | TokenType::ColumnText
                    | TokenType::ColumnFloat
                    | TokenType::ColumnBool) => {
                        //consume type token
                        self.go_next();

                        println!("PEAKING NEXT: {:?}", self.peak_next(0)?);

                        match self.peak_next(0)? {
                            TokenType::Comma => {
                                //consume comma
                                self.go_next();
                                Ok(build::field(
                                    name,
                                    self.lexer_ast_type_conversion(token)?,
                                    false,
                                ))
                            }
                            TokenType::Primary => {
                                // TODO: Combine primary and foreign to reduce code redundancy
                                //consume Primary token
                                self.go_next();
                                if self.peak_next(0)? == TokenType::Key {
                                    // consume key token
                                    self.go_next();

                                    if self.peak_next(0)? == TokenType::Comma {
                                        // consume comma token
                                        self.go_next()
                                    }

                                    Ok(build::field(
                                        name,
                                        self.lexer_ast_type_conversion(token)?,
                                        true,
                                    ))
                                } else {
                                    //TODO: Modify this to de-sugar Primary Key into just Primary
                                    Err("Found invalid declaration format of a Primary Key")
                                }
                            }
                            TokenType::Foreign => {
                                //consume Foreign token
                                self.go_next();
                                if self.peak_next(0)? == TokenType::Key {
                                    //consume Key token
                                    if self.peak_next(0)? == TokenType::Comma {
                                        // consume comma token
                                        self.go_next()
                                    }

                                    Ok(build::field(
                                        name,
                                        self.lexer_ast_type_conversion(token)?,
                                        false,
                                    ))
                                } else {
                                    //TODO: Modify this to de-sugar Primary Key into just Primary
                                    Err("Found invalid declaration format of a Foreign key")
                                }
                            }
                            _ => Err("Expected Comma or RParen after type token"),
                        }
                    }
                    TokenType::ColumnArray => {
                        Err("create_field_callback not implemented on arrays yet")
                    }
                    _ => Err("Expected type for create identifier"),
                }
            }
            _ => Err("Expected identifier inside of Create statement"),
        }
    }

    pub fn create(&mut self) -> ParseResult<Stmt> {
        // consume "create" token
        self.go_next();

        // Match to start terminals
        match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                // consume identifier
                self.go_next();

                // Parse Columns
                let column_vec = self.parse_col_names(Self::create_column_callback)?;
                Ok(build::create(name, column_vec))
            }
            _ => Err("Expected some type for CREATE"),
        }

        // match
    }

    pub fn value_field_callback(&mut self) -> ParseResult<Expr> {
        Err("value_field_callback not implemented")
    }

    pub fn insert(&mut self) -> ParseResult<Stmt> {
        // consume "insert" token
        self.go_next();

        // Match to terminals for insert table columns
        match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                // consume identifier
                self.go_next();

                match self.peak_next(0)? {
                    TokenType::Values => {
                        // consume Values keyword token
                        self.go_next();

                        let value_vec = self.parse_fields(Self::value_field_callback)?;
                        Ok(build::insert(name, value_vec))
                    }
                    _ => Err("Expected Values Keyword after Insert Statement"),
                }
            }
            _ => Err("Expected an identifier for insert"),
        }

        // Parse Values
    }

    pub fn assign(&mut self, name: &str) -> ParseResult<Stmt> {
        match self.peak_next(0)? {
            TokenType::Equal => {
                // consume equal token
                self.go_next();

                let (expression, expr_type) = self.parse_expression();
                let statement = Stmt::Let {
                    ty: expr_type?,
                    name: name.to_string(),
                    value: Rc::new(expression?),
                };
                Ok(statement)
            }
            _ => Err("Expected assignment operator '=' "),
        }
    }

    pub fn lexer_ast_type_conversion(&mut self, input_type: TokenType) -> ParseResult<Type> {
        match input_type {
            TokenType::ColumnInt => Ok(Type::Int),
            TokenType::ColumnFloat => Ok(Type::Float),
            TokenType::ColumnText => Ok(Type::Str),
            TokenType::ColumnBool => Ok(Type::Bool),
            // TokenType::ColumnArray(array_type) => {
            //     Ok(Type::Array(Box::new(self.lexer_ast_type_conversion(*array_type)?)))
            // },
            _ => Err("Did not find any type match"),
        }
    }
}

#[test]
fn basic_create() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("Create book ();");

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn complex_create() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("Create book (id Int Primary Key, name Text,);");

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn basic_multi_statement_types() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("Create book (); Insert book () Values ();");

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn basic_insert_columns_only() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("Insert book (id, name) Values ();");

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn basic_assign_test() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("variable = 10;");

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn basic_insert_full() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> =
        &Arc::from("Insert book (id, name, length) Values (0, \"The Name of the Wind\", 3);");

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn multiple_statement_types() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from(
        "Create book (id Int Primary Key, name Text,); Insert book (id, name) Values (0, \"The Name of the Wind\", 3);",
    );

    let mut lexer = Lexer::new(src_str);
    let tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    println!("");
    println!("PARSING");
    let mut parser = Parser::new(src_str);
    let parse_result = parser.parse()?;

    for statement in parse_result.statements {
        println!("{:?}", statement);
    }

    Ok(())
}

#[test]
fn book_lexer_and_parser_full() -> Result<(), Box<dyn std::error::Error>> {
    // println!("CWD: {:?}", std::env::current_dir().unwrap());
    let src_str_from_file =
        Arc::from(std::fs::read_to_string("examples/books/books_db.lql")?.as_str());
    // println!("{}", src_str_from_file);
    let mut lexer = Lexer::new(&src_str_from_file);

    let tokens = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    Ok(())
}
