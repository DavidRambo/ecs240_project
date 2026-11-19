//! LQL's Syntax

// Types of minimally valid syntactic units.
pub enum TokenType {
    LParen,    // (
    RParen,    // )
    LBracket,  // [
    RBracket,  // ]
    LBrace,    // {
    RBrace,    // }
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
    String,
    Integer,
    Float,
    Boolean,

    // Keywords
    If,
    Else,
    Fn,
    Search,
    Insert,
    Create,
    Index,

    EOF, // End Of source File.
}

// How the interpreter represents the minimal syntactic unit from source code.
pub struct Token<'src> {
    token: TokenType,
    literal: &'src str,
    // Include byte position? char index (using CharIndices)? line?
}
