// Code here inspired by:
// - Eli Bendersky: https://github.com/eliben/code-for-blog/blob/main/2022/rust-tablegen-lexer/src/slice.rs#L156
// - Jon Gjengset's https://www.youtube.com/watch?v=mNOLaw-_Buc
// - Bob Nystrom's https://craftinginterpreters.com/scanning.html
use std::{collections::HashMap, iter::Peekable, str::CharIndices, sync::Arc};

use miette::{NamedSource, SourceSpan};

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

    LAng,               // <
    RAng,               // >
    LessThanEqual,      // <=
    GreaterThanEqual,   // >=
    Equal,              // =
    NotEqual,           // !=
    EqualEqual,         // ==
    Bang,               // !
    And,                // &&
    Or,                 // ||
    Comment(&'src str), // # ...currently discarded

    // Data Types
    String(&'src str), // "..."
    Integer(i64),
    Float(f64),
    Boolean(bool), // true or false

    Identifier(&'src str),

    // Keywords
    If,
    Else,
    False,
    True,
    Fn,
    Return,
    Create,
    Index,
    Info,
    Insert,
    Load,
    Search,

    Values,
    Primary,
    Foreign,
    Key,
    Table,
    ColumnInt,
    ColumnText,
    ColumnFloat,
    ColumnBool,
    ColumnArray,

    Hint,
    Filter,
    Limit,

    // Comment?
    EOF, // End Of source File.

    Err,
}

// How the interpreter represents the minimal syntactic unit from source code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Token<'src> {
    pub token: TokenType<'src>,
    pub offset: usize,
}

impl<'src> Token<'src> {
    pub fn check_for_keyword(&mut self) {
        todo!();
    }
}

// Tokenizer.
//
pub struct Lexer<'src> {
    input: &'src Arc<str>,
    iter: Peekable<CharIndices<'src>>, // Idea from https://eli.thegreenplace.net/2022/rewriting-the-lexer-benchmark-in-rust/
    // NOTE: It may be more performant to clone the iterator instead of using Peekable.

    // Track the most recently lexed character and its position in the input.
    curr_char: char,
    offset: usize,
    keywords: HashMap<&'static str, TokenType<'src>>,
    error: Option<LexerError>,
}

impl<'src> Lexer<'src> {
    pub fn new(input: &'src Arc<str>) -> Self {
        let mut new_lex = Self {
            input,
            iter: input.char_indices().peekable(),
            curr_char: 0 as char,
            offset: 0,
            keywords: HashMap::from([
                ("if", TokenType::If),
                ("else", TokenType::Else),
                ("false", TokenType::False),
                ("true", TokenType::True),
                ("fn", TokenType::Fn),
                ("return", TokenType::Return),
                ("create", TokenType::Create),
                ("index", TokenType::Index),
                ("info", TokenType::Info),
                ("insert", TokenType::Insert),
                ("load", TokenType::Load),
                ("search", TokenType::Search),
                ("values", TokenType::Values),
                ("primary", TokenType::Primary),
                ("foreign", TokenType::Foreign),
                ("key", TokenType::Key),
                ("int", TokenType::ColumnInt),
                ("text", TokenType::ColumnText),
                ("float", TokenType::ColumnFloat),
                ("bool", TokenType::ColumnBool),
                ("array", TokenType::ColumnArray),
                ("hint", TokenType::Hint),
                ("filter", TokenType::Filter),
                ("limit", TokenType::Limit),
            ]),
            error: None,
        };

        // Call the scan method to consume the initial dummy char.
        new_lex.scan_source();
        new_lex
    }

    pub fn next_token(&mut self) -> Result<Token<'src>, miette::Error> {
        self.skip_whitespace();

        if self.offset >= self.input.len() {
            return Ok(Token {
                token: TokenType::EOF,
                offset: self.offset,
            });
        }

        // Save the offset in case the token it multi-char.
        let start_byte = self.offset;

        let token_type = match self.curr_char {
            // Single-character tokens
            '(' => TokenType::LParen,
            ')' => TokenType::RParen,
            '[' => TokenType::LBracket,
            ']' => TokenType::RBracket,
            '{' => TokenType::LBrace,
            '}' => TokenType::RBrace,
            ',' => TokenType::Comma,
            ';' => TokenType::Semicolon,
            '+' => TokenType::Plus,
            '-' => TokenType::Minus,
            '*' => TokenType::Star,
            '/' => TokenType::Slash,
            '.' => TokenType::Period,

            // Single-or-more-character tokens
            '=' => self.scan_for_equal(TokenType::Equal, TokenType::EqualEqual),
            '<' => self.scan_for_equal(TokenType::LAng, TokenType::LessThanEqual),
            '>' => self.scan_for_equal(TokenType::RAng, TokenType::GreaterThanEqual),
            '!' => self.scan_for_equal(TokenType::Bang, TokenType::NotEqual),
            '&' => self.scan_for_amp(),
            '|' => self.scan_for_pipe(),

            // Multi-character tokens
            '0'..='9' => self.scan_number(), // Integer or float
            '"' => self.scan_quote(),        // String("...")

            'a'..='z' | 'A'..='Z' | '_' => self.scan_ident(), // Identifier(&str)

            _ => {
                return Err(LexerError {
                    src: NamedSource::new("LQL script", Arc::clone(self.input)),
                    err_span: SourceSpan::from(self.offset),
                    message: Some("Error: invalid character".to_string()),
                }
                .into());
            }
        };

        if matches!(token_type, TokenType::Err) {
            return Err(LexerError {
                src: NamedSource::new("LQL script", Arc::clone(self.input)),
                err_span: SourceSpan::from(self.offset),
                message: Some("Error: invalid character".to_string()),
            }
            .into());
        }

        // Check Identifier for keywords
        let token_type = if let TokenType::Identifier(literal) = token_type {
            let literal = literal.to_lowercase();
            *self.keywords.get(literal.as_str()).unwrap_or(&token_type)
        } else {
            token_type
        };

        self.scan_source(); // Load Lexer with next character.

        Ok(Token {
            token: token_type,
            offset: start_byte,
        })
    }

    // Scan passed whitespace.
    // Note that this is called between distinct tokens and never inside multi-
    // char tokens such as Strings and Variables.
    fn skip_whitespace(&mut self) {
        while self.curr_char == ' '
            || self.curr_char == '\t'
            || self.curr_char == '\n'
            || self.curr_char == '\r'
        {
            self.scan_source();
        }

        if self.curr_char == '#' {
            self.scan_for_comment();
            self.scan_source();
        }
    }

    // Checks the next character for an equal sign.
    fn scan_for_equal<'a>(
        &mut self,
        curr_token_type: TokenType<'a>,
        if_yes: TokenType<'a>,
    ) -> TokenType<'a> {
        if let Some((_, '=')) = self.iter.peek() {
            self.scan_source(); // Consume second character.
            if_yes
        } else {
            curr_token_type
        }
    }

    fn scan_for_amp(&mut self) -> TokenType<'src> {
        if let Some((_, '&')) = self.iter.peek() {
            self.scan_source(); // Consume second character.
            TokenType::And
        } else {
            self.error = Some(LexerError {
                src: NamedSource::new("LQL script", Arc::clone(self.input)),
                err_span: SourceSpan::from(self.offset..self.offset),
                message: Some("Error: invalid character".to_string()),
            });
            TokenType::Err
        }
    }

    fn scan_for_pipe(&mut self) -> TokenType<'src> {
        if let Some((_, '|')) = self.iter.peek() {
            self.scan_source(); // Consume second character.
            TokenType::Or
        } else {
            self.error = Some(LexerError {
                src: NamedSource::new("LQL script", Arc::clone(self.input)),
                err_span: SourceSpan::from(self.offset..self.offset),
                message: Some("Error: invalid character".to_string()),
            });
            TokenType::Err
        }
    }

    // Consumes a comment, which is skipped by treating it as whitespace.
    // Thus, this method is called by skip_whitespace().
    fn scan_for_comment(&mut self) {
        // Scan source until reaching a \n or EOF.
        while let Some((_, ch)) = self.iter.peek() {
            if *ch == '\n' {
                self.scan_source();
                break;
            }
            self.scan_source();
        }
    }

    // Returns a Vec of all the tokens in the input source file.
    pub fn tokenize(&mut self) -> Vec<Token<'src>> {
        self.into_iter().map(|tk| tk.unwrap()).collect()
    }

    // Advances the lexer to the next possible token in the input.
    fn scan_source(&mut self) {
        if let Some((idx, ch)) = self.iter.next() {
            self.curr_char = ch;
            self.offset = idx;
        } else {
            self.curr_char = 0 as char;
            self.offset = self.input.len();
        }
    }

    fn scan_quote(&mut self) -> TokenType<'src> {
        self.scan_source(); // Get first character after open quote.
        let start = self.offset;
        let mut prev_char = '"';

        // Looking for quote to close the open string.
        while self.curr_char != '"' || prev_char == '\\' {
            // Reached end of file before finding a closing quotation mark.
            if self.offset >= self.input.len() && (self.curr_char != '"' || prev_char == '\\') {
                self.error = Some(LexerError {
                    src: NamedSource::new("LQL script", Arc::clone(self.input)),
                    err_span: SourceSpan::from(start..self.offset),
                    message: Some("Error: string left open at end of file".to_string()),
                });
                return TokenType::Err;
            }

            prev_char = self.curr_char;
            self.scan_source();
        }
        // Avoid referencing the end quote, hence offset - 1.
        TokenType::String(&self.input[start..self.offset])
    }

    fn scan_number(&mut self) -> TokenType<'src> {
        let start = self.offset;

        // First, scan for contiguous numerals.
        while let Some((_, ch)) = self.iter.peek() {
            if ch.is_ascii_digit() || *ch == '_' {
                self.scan_source();
            } else {
                break;
            }
        }

        // Second, check for decimal point.
        if let Some((_, '.')) = self.iter.peek() {
            self.scan_source(); // Consume decimal point.

            // Third, scan for mantissa.
            while let Some((_, ch)) = self.iter.peek() {
                if ch.is_ascii_digit() || *ch == '_' {
                    self.scan_source();
                } else {
                    break;
                }
            }

            // Convert &str into float.
            let f_str = self.input[start..self.offset + 1].replace('_', "");
            let f: f64 = f_str
                .parse()
                .expect("The &str should be all ascii digits and one period.");

            TokenType::Float(f)
        } else {
            // Convert numerals into an integer.
            let i_str = self.input[start..self.offset + 1].replace('_', "");
            let i: i64 = i_str.parse().expect("The &str should be all ascii digits.");

            TokenType::Integer(i)
        }
    }

    fn scan_ident(&mut self) -> TokenType<'src> {
        let start = self.offset;

        // Scan for valid characters that could make up the identifier.
        // Use peek() in order to stop scanning at the last character.
        while let Some((_, ch)) = self.iter.peek() {
            if ch.is_ascii_alphanumeric() || *ch == '_' {
                self.scan_source();
            } else {
                break;
            }
        }

        TokenType::Identifier(&self.input[start..self.offset + 1])
    }
}

#[derive(miette::Diagnostic, Debug, thiserror::Error)]
#[error("Syntax error")]
pub struct LexerError {
    #[source_code]
    src: miette::NamedSource<std::sync::Arc<str>>,

    #[label = "Problem here"]
    err_span: SourceSpan,

    #[help]
    message: Option<String>,
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Result<Token<'src>, miette::Error>;

    fn next(&mut self) -> Option<Self::Item> {
        let next_token = self.next_token();

        if let Ok(next_token) = next_token {
            if next_token.token == TokenType::EOF {
                None
            } else {
                Some(Ok(next_token))
            }
        } else {
            Some(next_token)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_empty_input() {
        let expected: Vec<Token> = vec![];
        let input = Arc::from("");
        let mut lex = Lexer::new(&input);
        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_whitespace_1() {
        let input = Arc::from(" hello\n");
        let mut lex = Lexer::new(&input);
        assert_eq!(' ', lex.curr_char);

        lex.skip_whitespace();
        assert_eq!('h', lex.curr_char);
        assert_eq!(1, lex.offset);
    }

    #[test]
    pub fn test_single_chars() {
        let input = Arc::from("{([])}-+*/,; .");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::LBrace, offset: 0 },
            Token {token: TokenType::LParen, offset: 1,},
            Token {token: TokenType::LBracket, offset: 2,},
            Token {token: TokenType::RBracket, offset: 3,},
            Token {token: TokenType::RParen, offset: 4,},
            Token {token: TokenType::RBrace, offset: 5,},
            Token {token: TokenType::Minus, offset: 6,},
            Token {token: TokenType::Plus, offset: 7,},
            Token {token: TokenType::Star, offset: 8,},
            Token {token: TokenType::Slash, offset: 9,},
            Token {token: TokenType::Comma, offset: 10,},
            Token {token: TokenType::Semicolon, offset: 11,},
            Token {token: TokenType::Period, offset: 13,},
        ];

        assert_eq!(expected, actual);
    }

    #[test]
    pub fn test_equals_chars() {
        let input = Arc::from("= == <= != !");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        assert_eq!(
            Token {
                token: TokenType::Equal,
                offset: 0
            },
            actual[0]
        );

        assert_eq!(
            Token {
                token: TokenType::LessThanEqual,
                offset: 5
            },
            actual[2]
        );

        assert_eq!(
            Token {
                token: TokenType::NotEqual,
                offset: 8
            },
            actual[3]
        );

        assert_eq!(
            Token {
                token: TokenType::Bang,
                offset: 11
            },
            actual[4]
        );
    }

    #[test]
    pub fn test_empty_string() {
        let input = Arc::from(r#""""#);
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::String(""),
                offset: 0,
            },
            lex.next_token().unwrap()
        );
    }

    #[test]
    pub fn test_string_only() {
        let input = Arc::from(r#""hello""#);
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::String("hello"),
                offset: 0,
            },
            lex.next_token().unwrap()
        );
    }

    #[test]
    pub fn test_string_then_semicolon() {
        let input = Arc::from(r#""hello";"#);
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::String("hello"),
                offset: 0,
            },
            lex.next_token().unwrap()
        );

        assert_eq!(
            Token {
                token: TokenType::Semicolon,
                offset: 7,
            },
            lex.next_token().unwrap()
        );
    }

    #[test]
    pub fn test_string_escaped_quotes() {
        let input = Arc::from(r#""hello, \"world.\"""#);
        let mut lex = Lexer::new(&input); // "hello, \"world.\"
        assert_eq!(
            Token {
                token: TokenType::String("hello, \\\"world.\\\""),
                offset: 0,
            },
            lex.next_token().unwrap()
        );
    }

    #[test]
    pub fn test_int_123() {
        let input = Arc::from("123");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        assert_eq!(
            Token {
                token: TokenType::Integer(123),
                offset: 0,
            },
            actual[0]
        )
    }

    #[test]
    pub fn test_ints_with_comma_sep() {
        let input = Arc::from("1,230");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        assert_eq!(
            Token {
                token: TokenType::Integer(1),
                offset: 0,
            },
            actual[0]
        );

        assert_eq!(
            Token {
                token: TokenType::Comma,
                offset: 1,
            },
            actual[1]
        );

        assert_eq!(
            Token {
                token: TokenType::Integer(230),
                offset: 2,
            },
            actual[2]
        );
    }

    #[test]
    pub fn test_int_1_2_3_42() {
        let input = Arc::from("1 2 3 42");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        assert_eq!(
            Token {
                token: TokenType::Integer(1),
                offset: 0,
            },
            actual[0]
        );

        assert_eq!(
            Token {
                token: TokenType::Integer(42),
                offset: 6,
            },
            actual[3]
        );
    }

    #[test]
    pub fn test_float_1() {
        let input = Arc::from("1.230");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        assert_eq!(
            Token {
                token: TokenType::Float(1.230),
                offset: 0,
            },
            actual[0]
        )
    }

    #[test]
    pub fn test_float_2() {
        let input = Arc::from("1_000.230");
        let mut lex = Lexer::new(&input);
        let actual = lex.tokenize();

        assert_eq!(
            Token {
                token: TokenType::Float(1000.230),
                offset: 0,
            },
            actual[0]
        )
    }

    #[test]
    pub fn test_ident_1() {
        let input = Arc::from("hello");
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::Identifier("hello"),
                offset: 0,
            },
            lex.next_token().unwrap()
        );
    }

    #[test]
    pub fn test_ident_2() {
        let input = Arc::from("hello = dude;");
        let mut lex = Lexer::new(&input);

        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("hello"), offset: 0},
            Token { token: TokenType::Equal, offset: 6},
            Token { token: TokenType::Identifier("dude"), offset: 8},
            Token { token: TokenType::Semicolon, offset: 12 },
        ];

        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_keyword_true() {
        let input = Arc::from("hello = true;");
        let mut lex = Lexer::new(&input);

        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("hello"), offset: 0},
            Token { token: TokenType::Equal, offset: 6},
            Token { token: TokenType::True, offset: 8},
            Token { token: TokenType::Semicolon, offset: 12 },
        ];

        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_search_statement_cstyle() {
        let input = Arc::from("results = SEARCH(table, id > 10);");
        let mut lex = Lexer::new(&input);

        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("results"), offset: 0},
            Token { token: TokenType::Equal, offset: 8},
            Token { token: TokenType::Search, offset: 10},
            Token { token: TokenType::LParen, offset: 16},
            Token { token: TokenType::Identifier("table"), offset: 17},
            Token { token: TokenType::Comma, offset: 22},
            Token { token: TokenType::Identifier("id"), offset: 24},
            Token { token: TokenType::RAng, offset: 27},
            Token { token: TokenType::Integer(10), offset: 29},
            Token { token: TokenType::RParen, offset: 31},
            Token { token: TokenType::Semicolon, offset: 32},
        ];

        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_ampamp() {
        let input = Arc::from("x && y");
        let mut lex = Lexer::new(&input);

        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("x"), offset: 0},
            Token { token: TokenType::And, offset: 2},
            Token { token: TokenType::Identifier("y"), offset: 5},
        ];

        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_pipepipe() {
        let input = Arc::from("x || y");
        let mut lex = Lexer::new(&input);

        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("x"), offset: 0},
            Token { token: TokenType::Or, offset: 2},
            Token { token: TokenType::Identifier("y"), offset: 5},
        ];

        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_amp_err() {
        let input = Arc::from("x & y");
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::Identifier("x"),
                offset: 0
            },
            lex.next_token().unwrap()
        );
        assert!(lex.next_token().is_err());
    }

    #[test]
    pub fn test_pipe_err() {
        let input = Arc::from("x | y");
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::Identifier("x"),
                offset: 0
            },
            lex.next_token().unwrap()
        );
        assert!(lex.next_token().is_err());
    }

    #[test]
    pub fn test_comment_newline() {
        let input = Arc::from("# Set x to 13\nx = 13;");
        let mut lex = Lexer::new(&input);
        assert_eq!(
            Token {
                token: TokenType::Identifier("x"),
                offset: 14,
            },
            lex.next_token().unwrap()
        );
    }

    #[test]
    pub fn test_comment_eof() {
        let input = Arc::from("x = 13;\n# Set x to 13");
        let mut lex = Lexer::new(&input);
        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("x"), offset: 0},
            Token { token: TokenType::Equal, offset: 2},
            Token { token: TokenType::Integer(13), offset: 4},
            Token { token: TokenType::Semicolon, offset: 6},
        ];
        let actual = lex.tokenize();
        assert_eq!(expected, actual);
        assert_eq!(4, actual.len());
    }

    #[test]
    pub fn test_skip_newline_in_stmt() {
        let input = Arc::from("x = 1 + 1\n+ 1;");
        let mut lex = Lexer::new(&input);
        #[rustfmt::skip]
        let expected = vec![
            Token { token: TokenType::Identifier("x"), offset: 0},
            Token { token: TokenType::Equal, offset: 2},
            Token { token: TokenType::Integer(1), offset: 4},
            Token { token: TokenType::Plus, offset: 6},
            Token { token: TokenType::Integer(1), offset: 8},
            Token { token: TokenType::Plus, offset: 10},
            Token { token: TokenType::Integer(1), offset: 12},
            Token { token: TokenType::Semicolon, offset: 13},
        ];
        let actual = lex.tokenize();
        assert_eq!(8, actual.len());
        assert_eq!(expected, actual);
    }
}
