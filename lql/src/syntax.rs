//! LQL's Syntax

// Types of minimally valid syntactic units.
pub enum TokenType {
    LeftParen,    // (
    RightParen,   // )
    LeftBracket,  // [
    RightBracket, // ]
    LeftBrace,    // {
    RightBrace,   // }

    LessThan,         // <
    GreaterThan,      // >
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
    Search,
    Insert,
    Create,
    Index,
}

// How the interpreter represents the minimal syntactic unit from source code.
pub struct Token<'src> {
    token: TokenType,
    literal: &'src str,
    // Include byte position? char index (using CharIndices)? line?
}
