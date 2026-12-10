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

    LAng,             // <
    RAng,             // >
    LessThanEqual,    // <=
    GreaterThanEqual, // >=
    Equal,            // =
    NotEqual,         // !=
    EqualEqual,       // ==

    // Data Types
    String(&'src str),
    Integer,
    Float,
    Boolean,

    // Literals
    Variable(&'src str), // Identifier?
    // Comment?

    // Keywords
    If,
    Else,
    Fn,
    Search,
    Insert,
    Create,
    Index,
    Table,

    EOF, // End Of source File.
}

// How the interpreter represents the minimal syntactic unit from source code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Token<'src> {
    pub token: TokenType<'src>,
    pub literal: &'src str,
    // Include byte position? char index (using CharIndices)? line?
    pub offset: usize,
}

impl<'src> Token<'src> {
    pub fn new(ttype: TokenType<'src>, literal: &'src str, offset: usize) -> Self {
        Self {
            token: ttype,
            literal,
            offset,
        }
    }
}
