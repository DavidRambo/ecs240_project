// REFERENCES
// High level parsing concepts: https://www.youtube.com/watch?v=HuSCzN5IPAo
// Types of parsers: https://www.geeksforgeeks.org/compiler-design/types-of-parsers-in-compiler-design/

// CFG Reference
// Prog -> Statement
// Statement -> Term


use super::syntax::{Token, TokenType};
use super::lexer::{Lexer};

pub struct Parser {
    input: str,
    lexer_core: Lexer,
    tokens: Vec<Token>,
}

impl Parser {
    pub fn new(input_str: str) -> Self {
        Self {
            input: input_str,
            lexer_core: Lexer::new(input),
            tokens: Vec::new(),
        }
    } 

    pub fn lex() {
        // TODO: replace with actual lexer

    }
}

pub struct AST {

}

pub struct 


// based on books.lql in examples/
#[test]
fn book_create() {
    // source string for below token vec
    let src_str = "CREATE TABLE book (id INT PRIMARY KEY,name TEXT,);";

    let create_keyword = Token::new(TokenType::Create, &src_str[0..6], 0);
    let table_keyword = Token::new(TokenType::Table, &src_str[7..11], 7);
    let table_book_identifier = Token::new(TokenType::Variable(&src_str[12..17]), &src_str[12..17], 12);
    let table_book_l_delimiter = Token::new(TokenType::LBracket, &src_str[17..18], 17);
    let table_book_id_identifier = Token::new(TokenType::Variable(&src_str[18..21]), &src_str[18..21], 18);
    let table_book_id_type_0_keyword = Token::new(TokenType::String(&src_str[21..24]), &src_str[21..24], 21);
    let table_book_id_type_1_keyword = Token::new(TokenType::String(&src_str[24..27]), &src_str[24..27], 24);
    let table_book_id_type_2_keyword = Token::new(TokenType::String(&src_str[27..30]), &src_str[27..30], 27);
    let table_book_id_end_delimiter = Token::new(TokenType::RBracket, &src_str[30..31], 30);
    let table_book_name_identifier = Token::new(TokenType::Variable(&src_str[31..36]), &src_str[31..36], 31);
    let table_book_name_type_0_keyword = Token::new(TokenType::String(&src_str[36..39]), &src_str[36..39], 36);
    let table_book_r_delimiter = Token::new(TokenType::RBracket, &src_str[39..40], 39);
    let table_end_delimiter = Token::new(TokenType::Semicolon, &src_str[40..41], 40);

    let book_tokens: Vec<Token> = vec![
        create_keyword, 
        table_keyword, 
        table_book_identifier, 
        table_book_l_delimiter, 
        table_book_id_identifier, 
        table_book_id_type_0_keyword, 
        table_book_id_type_1_keyword, 
        table_book_id_type_2_keyword, 
        table_book_id_end_delimiter, 
        table_book_name_identifier, 
        table_book_name_type_0_keyword, 
        table_book_r_delimiter, 
        table_end_delimiter
    ];


}
