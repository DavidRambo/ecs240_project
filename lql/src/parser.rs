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

use std::{fs, sync::Arc};

use super::lexer::{Token, Lexer, TokenType};
use super::ast::{Program, Stmt, Field, Type, build};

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
            lexer_core: Lexer::new(&input_str),
            tokens: vec![],
            parser_index: 0,
        }
    }

    pub fn lex(&mut self) -> Result<(), &str> {
        // TODO: replace with actual lexer
        Err("not implemented")
    }

    pub fn has_next(&mut self, offset: usize) -> bool {
        (self.parser_index + offset) >= 0 && (self.parser_index + offset) < self.tokens.len()
    }

    pub fn peak_next(&mut self, offset: usize) -> ParseResult<TokenType<'src>> {
        if self.has_next(offset) {
            Ok(self.tokens[self.parser_index + offset].token)
        } else {
            Err("No value found error")
        }
    }

    pub fn go_next(&mut self) {
        self.parser_index += 1
    }

    pub fn parse(&mut self) -> Program {
        // Start

        //set start at 1st token in lexed string
        self.parser_index = 0;

        self.parse_all_statements()
    }

    pub fn parse_all_statements(&mut self) -> Program {
        let mut ast: Program = Program {
            statements: Vec::new(),
        };
        while self.has_next(0) {
            self.parse_statement();
        }
        ast
    }

    pub fn parse_statement(&mut self) -> ParseResult<Stmt> {
        // match for all statements
        if self.has_next(0) {
            match self.peak_next(0)? {
                TokenType::Create => {
                    self.create()
                }
                TokenType::Insert => {
                    self.insert()
                }
                _ => {
                    Err("Invalid Statement")
                }
            }
        } else {
            Err("Invalid Program End")
        }
    }

    pub fn create(&mut self) -> ParseResult<Stmt> {
        // consume "create" token
        self.go_next();

        // Match to start terminals
        match self.peak_next(0)? {
            TokenType::Identifier(name) => {
                // push terminal to AST

                // consume identifier
                self.go_next();

                match self.peak_next(0)? {
                    TokenType::LParen => {
                        let fields = self.parse_fields()?;
                        let statement = {build::create(name, fields)};

                        Ok(statement)
                    }
                    _ => {
                        Err("Invalid Create Statement")
                    }
                }
            }
            _ => {
                Err("Expected some type for CREATE")
            }
        }

        // match
    }

    pub fn insert(&mut self) -> ParseResult<Stmt> {
        // consume "insert" token
        self.go_next();

        // match self.peak_next(0)? {
        //     // consume LParen
        //     self.go_next();
            
        // }

        Err("not implemented")
    }

    pub fn parse_fields(&mut self) -> ParseResult<Vec<Field>> {
        // consume open paren
        self.go_next();

        let mut field_vec = Vec::new();
        
        match self.peak_next(0)? {
            TokenType::LParen => {
                while let Some(field) = self.field()? {
                    field_vec.push(field);
                    
                    // consume for Comma/RParen
                    self.go_next();
                    match self.peak_next(0)? {
                        TokenType::Comma => {
                            //handle case with trailing comma,)
                            if self.peak_next(1)? == TokenType::RParen {
                                self.go_next();
                                break
                            }
                        }
                        TokenType::RParen => {
                            break
                        }
                        _ => {
                            return Err("Invalid Closing format for create")
                        }
                    }
                }
                Ok(field_vec)
            }
            _ => {
                Err("Invalid field formatting")
            }
        }
    }

    pub fn field(&mut self) -> ParseResult<Option<Field>> {
        let mut field: Field = Field {
            name: "".to_string(),
            ty: Type::Bool,
            primary: false,
        };
        
        self.go_next();
        if let TokenType::Identifier(name) = self.peak_next(0)? {
            field.name = name.to_string().clone(); // Optional clone - avoids issues with ownership
        } else {
            return Err("invalid identifier name for field")
        }

        
        let mut i = 0;
        while i < 2 && !matches!(self.peak_next(0), Ok(TokenType::Comma | TokenType::RParen)) {
            match self.peak_next(0)? {
                TokenType::PrimaryKey => {
                    field.primary = true;
                }
                TokenType::ColumnInt => {
                    field.ty = Type::Int;
                }
                TokenType::ColumnFloat => {
                    field.ty = Type::Float;
                }
                TokenType::ColumnText => {
                    field.ty = Type::String;
                }
                TokenType::ColumnBool => {
                    field.ty = Type::Bool;
                }
                TokenType::ColumnArray => {
                    // specify array type after array keyword
                    let mut array_type: Type = Type::Bool; //TODO: Defaults to bool, should probably be changed to some better default/null

                    self.go_next();
                    match self.peak_next(0)? { //TODO: should consolidate repetitive matching to function/macro
                        TokenType::ColumnInt => {
                            array_type = Type::Int;
                        }
                        TokenType::ColumnFloat => {
                            array_type = Type::Float;
                        }
                        TokenType::ColumnText => {
                            array_type = Type::String;
                        }
                        TokenType::ColumnBool => {
                            array_type = Type::Bool;
                        }
                        _ => {
                            return Err("Invalid type of array in table")
                        }
                    }

                    field.ty = Type::Array(Box::new(array_type));
                }
                _ => {
                    return Err("Found invalid type for field in table")
                }
            }
        }
        Ok(Some(field))
    }
}


// based on books.lql in examples/
#[test]
fn book_parser_hard_code() {
    let src: &str = "CREATE TABLE book (id INT PRIMARY KEY,name TEXT,);";

    fn ident<'src>(src: &'src str, s: usize, e: usize) -> Token<'src> {
        Token { token: TokenType::Identifier(&src[s..e]), offset: s }
    }
    fn sym<'src>(t: TokenType<'src>, s: usize) -> Token<'src> {
        Token { token: t, offset: s }
    }

    let tokens: Vec<Token<'_>> = vec![
        sym(TokenType::Create, 0),       // CREATE       0..6
        sym(TokenType::Table, 7),        // TABLE        7..12
        ident(src, 13, 17),              // book
        sym(TokenType::LParen, 18),      // (
        ident(src, 19, 21),              // id
        sym(TokenType::ColumnInt, 22),   // INT          22..25
        sym(TokenType::PrimaryKey, 26),  // PRIMARY KEY  26..37
        sym(TokenType::Comma, 37),       // ,
        ident(src, 38, 42),              // name
        sym(TokenType::ColumnText, 43),  // TEXT         43..47
        sym(TokenType::Comma, 47),       // ,
        sym(TokenType::RParen, 48),      // )
        sym(TokenType::Semicolon, 49),   // ;
        sym(TokenType::EOF, 50),         // end of input
    ];

    // let mut parser = Parser::new(src);

    // let prog_AST = parser.parse();

    // println!("{:?}", prog_AST);
    // let program = parser.parse().unwrap();
}

#[test]
fn book_lexer_and_parser() {
    let src_str: &Arc<str> = &Arc::from("CREATE book (id INT PRIMARY KEY,name TEXT,);");

    let mut lexer = Lexer::new(src_str);

    let mut tokens: Vec<Token<'_>> = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }
}
#[test]
fn book_lexer_and_parser_full() -> Result<(), Box<dyn std::error::Error>> {
    // println!("CWD: {:?}", std::env::current_dir().unwrap());
    let src_str_from_file = Arc::from(fs::read_to_string("examples/books/books_db.lql")?.as_str());
    // println!("{}", src_str_from_file);
    let mut lexer = Lexer::new(&src_str_from_file);

    let mut tokens = lexer.tokenize();

    for token in tokens {
        println!("{:?}", token.token);
    }

    Ok(())
}