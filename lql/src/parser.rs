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

use crate::types::{Column, Expr, Filter, Literal, Stmt, Type, Value};

use super::ast::{BinOp, CompOp, MathOp, Program, Unary, UnaryOp, build};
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

    pub fn parse(&mut self) -> ParseResult<Program<'src>> {
        // Start
        self.lex();

        //set start at 1st token in lexed string
        self.parser_index = 0;

        self.parse_all_statements()
    }

    pub fn parse_all_statements(&mut self) -> ParseResult<Program<'src>> {
        let mut program: Program = Program {
            statements: Vec::new(),
        };
        while self.has_next(0) {
            println!("parsing statement: {:?}", self.peak_next(0));
            program.statements.push(self.parse_statement()?)
        }
        Ok(program)
    }

    pub fn parse_statement(&mut self) -> ParseResult<Rc<Stmt<'src>>> {
        // match for all statements
        println!("PEAKING PARSE_STATEMENT {:?}", self.peak_next(0));

        if self.has_next(0) {
            println!("PARSE_STATEMENT: {:?}", self.peak_next(0));
            match self.peak_next(0)? {
                TokenType::Create => Ok(Rc::new(self.create()?)),
                TokenType::Insert => Ok(Rc::new(self.insert()?)),
                TokenType::Index => Ok(Rc::new(self.index()?)),
                TokenType::Search => Ok(Rc::new(self.search_stmt()?)),
                TokenType::Identifier(name) => {
                    self.go_next();
                    let result = Rc::new(self.assign(name)?);
                    if self.peak_next(0)? == TokenType::Semicolon {
                        self.go_next();
                    }
                    Ok(result)
                }
                _ => Err("Invalid Statement"),
            }
        } else {
            Err("Invalid Program End")
        }
    }

    pub fn infix_bp(&mut self, op: TokenType) -> Option<(u8, u8)> {
        match op {
            TokenType::Or => Some((1, 2)),
            TokenType::And => Some((3, 4)),
            TokenType::LAng
            | TokenType::RAng
            | TokenType::LessThanEqual
            | TokenType::GreaterThanEqual
            | TokenType::EqualEqual => Some((5, 6)),
            TokenType::Plus | TokenType::Minus => Some((7, 8)),
            TokenType::Star | TokenType::Slash => Some((9, 10)),
            _ => None,
        }
    }

    pub fn prefix_bp(&mut self, op: TokenType) -> Option<u8> {
        match op {
            TokenType::Bang => Some(11),
            _ => None,
        }
    }

    pub fn parse_expression(&mut self, min_bp: u8) -> ParseResult<(Option<Type>, Rc<Expr>)> {
        // basic pratt parsing
        let mut lhs = match self.peak_next(0)? {
            TokenType::String(s) => {
                self.go_next();
                Rc::new(Expr::Literal(Literal::Str(s.to_string())))
            }
            TokenType::Bang => {
                let op = self.peak_next(0)?;
                // consume op
                self.go_next();
                let Some(r_bp) = self.prefix_bp(op) else {
                    return Err("unexpected unary op return value");
                };
                #[allow(unused)]
                let (rhs_type, rhs) = self.parse_expression(r_bp)?;

                build::unary(self.token_ast_op_conversion_unary(op)?, &rhs)
            }
            TokenType::Identifier(id) => {
                self.go_next();
                Rc::new(Expr::Var(id.to_string()))
            }
            TokenType::Integer(n) => {
                self.go_next();
                Rc::new(Expr::Literal(Literal::Int(n)))
            }
            TokenType::Float(f) => {
                self.go_next();
                Rc::new(Expr::Literal(Literal::Float(f)))
            }
            TokenType::Boolean(b) => {
                self.go_next();
                Rc::new(Expr::Literal(Literal::Bool(b)))
            } // Optional TODO: Add in string comparison operations
            TokenType::LParen => {
                self.go_next();
                let expression = self.parse_expression(0);
                if self.peak_next(0)? != TokenType::RParen {
                    return Err("expected RParen, but found none");
                }
                self.go_next();

                #[allow(unused)] //TODO: Handle type passing, for now just consume it
                let (expr_type, expr_val) = expression?;

                expr_val
            }
            TokenType::LBracket => {
                self.go_next(); // consume '['

                let mut items: Vec<Rc<Expr>> = vec![];
                loop {
                    if self.peak_next(0)? == TokenType::RBracket {
                        self.go_next(); // consume ']'
                        break;
                    }
                    let (_ty, item) = self.parse_expression(0)?;
                    items.push(item);

                    match self.peak_next(0)? {
                        TokenType::Comma => self.go_next(),
                        TokenType::RBracket => {} // loop will consume it
                        _ => return Err("expected ',' or ']' in array"),
                    }
                }

                let ty = self.infer_array_elem_type(&items)?;
                Rc::new(Expr::Array {
                    container: items,
                    ty: Rc::new(ty),
                })
            }
            _ => return Err("Invalid expression format"),
        };

        while let Ok(op) = self.peak_next(0) {
            // get precedence for op
            let Some((l_bp, r_bp)) = self.infix_bp(op) else {
                break;
            };

            // if left hand precedence is lower, break to enter higher precedence
            if l_bp < min_bp {
                break;
            }

            // consume operator
            self.go_next();
            #[allow(unused)] // TODO handle typing
            let (rhs_type, rhs) = self.parse_expression(r_bp)?;

            lhs = build::bin(self.token_ast_op_conversion(op)?, &lhs, &rhs);
        }

        Ok((None, lhs))
    }

    fn infer_array_elem_type(&self, items: &[Rc<Expr>]) -> ParseResult<Type> {
        let Some(first) = items.first() else {
            return Err("cannot infer type of empty array");
        };
        match &**first {
            Expr::Literal(Literal::Int(_)) => Ok(Type::Int),
            Expr::Literal(Literal::Float(_)) => Ok(Type::Float),
            Expr::Literal(Literal::Str(_)) => Ok(Type::Str),
            Expr::Literal(Literal::Bool(_)) => Ok(Type::Bool),
            Expr::Array { ty, .. } => Ok(Type::Array(Rc::clone(ty))),
            _ => Err("cannot infer array element type here"),
        }
    }

    // fn parse_type(&mut self) -> ParseResult<Type> {
    //     match self.peak_next(0)? {
    //         TokenType::ColumnArray => {
    //             self.go_next();
    //             if self.peak_next(0)? != TokenType::LAng { return Err("expected '<'"); }
    //             self.go_next();
    //             let inner = self.parse_type()?;
    //             if self.peak_next(0)? != TokenType::RAng { return Err("expected '>'"); }
    //             self.go_next();
    //             Ok(Type::Array(Rc::new(inner)))
    //         }
    //         t => self.lexer_ast_type_conversion(t).map(|ty| { self.go_next(); ty }),
    //     }
    // }

    // TODO:: Unary ops (not strictly necessary, could just be sugared out)

    pub fn token_ast_op_conversion(&mut self, op: TokenType) -> ParseResult<BinOp> {
        match op {
            TokenType::LAng => Ok(BinOp::CompOp(CompOp::Lt)),
            TokenType::RAng => Ok(BinOp::CompOp(CompOp::Gt)),
            TokenType::LessThanEqual => Ok(BinOp::CompOp(CompOp::Le)),
            TokenType::GreaterThanEqual => Ok(BinOp::CompOp(CompOp::Ge)),
            TokenType::EqualEqual => Ok(BinOp::CompOp(CompOp::Eq)),
            TokenType::NotEqual => Ok(BinOp::CompOp(CompOp::Ne)),
            TokenType::And => Ok(BinOp::CompOp(CompOp::And)),
            TokenType::Or => Ok(BinOp::CompOp(CompOp::Or)),

            TokenType::Plus => Ok(BinOp::MathOp(MathOp::Add)),
            TokenType::Minus => Ok(BinOp::MathOp(MathOp::Sub)),
            TokenType::Star => Ok(BinOp::MathOp(MathOp::Mul)),
            TokenType::Slash => Ok(BinOp::MathOp(MathOp::Div)),

            _ => Err("No valid operator found in expression"),
        }
    }

    pub fn token_ast_op_conversion_unary(&mut self, op: TokenType) -> ParseResult<UnaryOp> {
        match op {
            TokenType::Bang => Ok(UnaryOp::Unary(Unary::Bang)),
            _ => Err("no valid unary operation found for terminal"),
        }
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
                            TokenType::RParen => Ok(build::field(
                                name,
                                self.lexer_ast_type_conversion(token)?,
                                false,
                            )),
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

    pub fn create(&mut self) -> ParseResult<Stmt<'src>> {
        // consume "create" token
        self.go_next();

        println!("CREATE: {:?}", self.peak_next(0)?);

        // Match to start terminals
        match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                // consume identifier
                self.go_next();
                println!("CREATE2: {:?}", self.peak_next(0)?);

                // Parse Columns
                let column_vec = self.parse_col_names(Self::create_column_callback)?;
                Ok(build::create(name, column_vec))
            }
            _ => Err("Expected some type for CREATE"),
        }

        // match
    }

    pub fn value_field_callback(&mut self) -> ParseResult<Vec<Rc<Expr>>> {
        if self.peak_next(0)? != TokenType::LParen {
            return Err("Expected '(' to start a value row");
        }
        self.go_next();

        let mut row: Vec<Rc<Expr>> = vec![];
        loop {
            match self.peak_next(0)? {
                TokenType::RParen => {
                    self.go_next();
                    break;
                }
                TokenType::String(s) => {
                    self.go_next();
                    row.push(Rc::new(Expr::Literal(Literal::Str(s.to_string()))));
                }
                _ => {
                    let (_ty, expr) = self.parse_expression(0)?;
                    row.push(expr);
                }
            }
            if self.peak_next(0)? == TokenType::Comma {
                self.go_next();
            }
        }

        if matches!(self.peak_next(0), Ok(TokenType::Comma)) {
            self.go_next();
        }

        Ok(row)
    }

    pub fn insert(&mut self) -> ParseResult<Stmt<'src>> {
        self.go_next(); // consume Insert

        match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                self.go_next();

                match self.peak_next(0)? {
                    TokenType::Values => {
                        self.go_next();
                        let rows = self.parse_col_names(Self::value_field_callback)?;
                        Ok(build::insert(name, rows))
                    }
                    _ => Err("Expected Values Keyword after Insert Statement"),
                }
            }
            _ => Err("Expected an identifier for insert"),
        }
    }

    pub fn index(&mut self) -> ParseResult<Stmt<'src>> {
        // consume Index keyword
        self.go_next();

        let table = match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                self.go_next();
                name
            }
            _ => return Err("Expected table name after Index"),
        };

        let column = match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                self.go_next();
                name
            }
            _ => return Err("Expected column name after table"),
        };

        if self.peak_next(0)? == TokenType::Semicolon {
            self.go_next();
        }

        Ok(build::index(table, column))
    }

    pub fn search_stmt(&mut self) -> ParseResult<Stmt<'src>> {
        // consume Search keyword
        self.go_next();

        let table = match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                self.go_next();
                name
            }
            _ => return Err("Expected table name after Search"),
        };

        let mut hint: Option<(&'src str, Rc<Value>)> = None;
        let mut filter: Option<Rc<Filter>> = None;
        let mut cost_limit: Option<usize> = None;

        loop {
            match self.peak_next(0) {
                Ok(TokenType::Semicolon) => {
                    self.go_next();
                    break;
                }
                Ok(TokenType::Hint) => {
                    self.go_next();
                    if self.peak_next(0)? != TokenType::LParen {
                        return Err("Expected ( after Hint");
                    }
                    self.go_next();
                    let hint_col = match self.peak_next(0)? {
                        TokenType::Identifier(name) => {
                            self.go_next();
                            name
                        }
                        _ => return Err("Expected column name in Hint"),
                    };
                    if self.peak_next(0)? == TokenType::Comma {
                        self.go_next();
                    }
                    let hint_val = match self.peak_next(0)? {
                        TokenType::Integer(n) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Int(n)))
                        }
                        TokenType::Float(f) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Float(f)))
                        }
                        TokenType::String(s) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Str(s.to_string())))
                        }
                        TokenType::Boolean(b) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Bool(b)))
                        }
                        _ => return Err("Expected literal value in Hint"),
                    };
                    if self.peak_next(0)? != TokenType::RParen {
                        return Err("Expected ) after Hint value");
                    }
                    self.go_next();
                    hint = Some((hint_col, hint_val));
                }
                Ok(TokenType::Filter) => {
                    self.go_next();
                    if self.peak_next(0)? != TokenType::LParen {
                        return Err("Expected ( after Filter");
                    }
                    self.go_next();

                    let col_name = match self.peak_next(0)? {
                        TokenType::Identifier(n) => {
                            self.go_next();
                            n.to_string()
                        }
                        _ => return Err("Expected column name in Filter"),
                    };

                    if self.peak_next(0)? == TokenType::Comma {
                        self.go_next();
                    }

                    let comp_op = match self.peak_next(0)? {
                        TokenType::EqualEqual => {
                            self.go_next();
                            CompOp::Eq
                        }
                        TokenType::NotEqual => {
                            self.go_next();
                            CompOp::Ne
                        }
                        TokenType::LAng => {
                            self.go_next();
                            CompOp::Lt
                        }
                        TokenType::RAng => {
                            self.go_next();
                            CompOp::Gt
                        }
                        TokenType::LessThanEqual => {
                            self.go_next();
                            CompOp::Le
                        }
                        TokenType::GreaterThanEqual => {
                            self.go_next();
                            CompOp::Ge
                        }
                        _ => return Err("Expected comparison operator in Filter"),
                    };

                    let target = match self.peak_next(0)? {
                        TokenType::Integer(n) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Int(n)))
                        }
                        TokenType::Float(f) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Float(f)))
                        }
                        TokenType::String(s) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Str(s.to_string())))
                        }
                        TokenType::Boolean(b) => {
                            self.go_next();
                            Rc::new(Value::Literal(Literal::Bool(b)))
                        }
                        _ => return Err("Expected value in Filter"),
                    };

                    if self.peak_next(0)? != TokenType::RParen {
                        return Err("Expected ) after Filter value");
                    }
                    self.go_next();

                    filter = Some(Rc::new(Filter {
                        col_name,
                        comp_op,
                        target,
                    }));
                }
                Ok(TokenType::Limit) => {
                    self.go_next();
                    match self.peak_next(0)? {
                        TokenType::Integer(n) => {
                            self.go_next();
                            cost_limit = Some(n as usize);
                        }
                        _ => return Err("Expected integer after Limit"),
                    }
                }
                Ok(_) => return Err("Unexpected token in Search"),
                Err(_) => return Err("Unexpected end of Search"),
            }
        }

        Ok(build::search(table, hint, filter, cost_limit))
    }
    pub fn assign(&mut self, name: &'src str) -> ParseResult<Stmt<'src>> {
        println!("ASSIGN: {:?}", self.peak_next(0)?);
        match self.peak_next(0)? {
            TokenType::Equal => {
                // consume equal token
                self.go_next();

                let (expr_type, expression) = self.parse_expression(0)?;
                let statement = Stmt::Let {
                    ty: expr_type,
                    name: name.to_string(),
                    value: expression,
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
    let src_str: &Arc<str> = &Arc::from("Create book (); Insert book Values ();");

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

// #[test]
// fn basic_index_test() -> Result<(), Box<dyn std::error::Error>> {
//     let src_str: &Arc<str> = &Arc::from("Create camera(name Text); Index camera name;");

//     let mut lexer = Lexer::new(src_str);
//     let tokens: Vec<Token<'_>> = lexer.tokenize();

//     for token in tokens {
//         println!("{:?}", token.token);
//     }

//     let mut parser = Parser::new(src_str);
//     let parse_result = parser.parse()?;

//     for statement in parse_result.statements {
//         println!("{:?}", statement);
//     }

//     Ok(())
// }

// #[test]
// fn search_test_basic() -> Result<(), Box<dyn std::error::Error>> {
//     let src_str: &Arc<str> = &Arc::from("result_arr = Search books Hint 0 Where length > 3 Max_depth;");

//     let mut lexer = Lexer::new(src_str);
//     let tokens: Vec<Token<'_>> = lexer.tokenize();

//     for token in tokens {
//         println!("{:?}", token.token);
//     }

//     let mut parser = Parser::new(src_str);
//     let parse_result = parser.parse()?;

//     for statement in parse_result.statements {
//         println!("{:?}", statement);
//     }

//     Ok(())
// }

#[test]
fn basic_insert_columns_only() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> =
        &Arc::from("Insert book Values ((\"book1\", \"chapters1\"), (\"book2\", \"chapters2\"));");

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
fn basic_insert_with_literals() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> =
        &Arc::from("Insert book Values ((3, \"chapters1\"), (1.0, \"chapters2\"));");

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
fn basic_insert_with_literals_arrays_strings() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("Insert book Values (([1, 2, 3], [0.1]), (1.0));");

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
fn basic_assign_and_expr_test() -> Result<(), Box<dyn std::error::Error>> {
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
fn math_op_assign_expr_test() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("variable = (10 + 2) * (10 - 2 + 3 * 4) + 3 / 2;");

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
fn bin_op_assign_expr_test() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("variable = 3 > 2;");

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
fn assign_complex_expression() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("variable = 3 > 2 - 3 || 3 < 2 / 4 + 3 && 2 > 3;");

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
fn assign_with_variable_expression() -> Result<(), Box<dyn std::error::Error>> {
    let src_str: &Arc<str> = &Arc::from("variable = x > 2;");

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
    let src_str: &Arc<str> = &Arc::from("Insert book Values ((0, \"The Name of the Wind\", 3));");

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
        "Create book (id Int Primary Key, name Text,); Insert book Values ((0, \"The Name of the Wind\", 3));",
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
