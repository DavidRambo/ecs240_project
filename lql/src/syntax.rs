//! LQL's Syntax

// Minimally valid syntactic units.
pub enum Token {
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
