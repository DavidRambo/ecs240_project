#![allow(unused)]
//! LQL's Syntax

// Types of minimally valid syntactic units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TokenType<'src> {
    LParen,    // (
    RParen,    // )
    LBracket,  // [
    RBracket,  // ]
    LBrace,    // {
    RBrace,    // }
    Comma,     // ,
    Semicolon, // ;
    Plus,      // +
    Minus,     // -
    Star,      // *
    Slash,     // /
    Period,    // .

    LAng,             // <
    RAng,             // >
    LessThanEqual,    // <=
    GreaterThanEqual, // >=
    Equal,            // =
    NotEqual,         // !=
    EqualEqual,       // ==
    Bang,             // !

    // Data Types
    String(&'src str), // "..."
    Integer(i64),
    Float(f64),
    Boolean(bool), // true or false

    // Literals
    Identifier(&'src str), // Variables, function names
    // Comment?

    // Keywords
    If,     // if
    Else,   // else
    Fn,     // fn
    Search, // search(...)
    Insert, // insert(...)
    Create, // create(...)
    Index,  // index(...)

    EOF, // End Of source File.

    Err(LexerError<'src>),
}

// How the interpreter represents the minimal syntactic unit from source code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Token<'src> {
    pub token: TokenType<'src>,
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LexerError<'a> {
    pub offset: usize, // NOTE: This may be redundant.
    pub message: &'a str,
}
