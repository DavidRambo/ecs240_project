#![allow(unused)]
// Code here inspired by:
// - Eli Bendersky: https://github.com/eliben/code-for-blog/blob/main/2022/rust-tablegen-lexer/src/slice.rs#L156
// - Jon Gjengset's https://www.youtube.com/watch?v=mNOLaw-_Buc
// - Bob Nystrom's https://craftinginterpreters.com/scanning.html
use std::{iter::Peekable, str::CharIndices};

use super::syntax::{Token, TokenType};

// Tokenizer.
pub struct Lexer<'src> {
    input: &'src str,
    iter: Peekable<CharIndices<'src>>, // Idea from https://eli.thegreenplace.net/2022/rewriting-the-lexer-benchmark-in-rust/
    // NOTE: It may be more performant to clone the iterator instead of using Peekable.

    // Track the most recently lexed character and its position in the input.
    curr_char: char,
    offset: usize,
}

impl<'src> Lexer<'src> {
    pub fn new(input: &'src str) -> Self {
        let mut new_lex = Self {
            input: input,
            iter: input.char_indices().peekable(),
            curr_char: 0 as char,
            offset: 0,
        };

        // Call the scan method to consume the initialer's dummy char.
        new_lex.scan_source();
        new_lex
    }

    pub fn next_token(&mut self) -> Token<'src> {
        self.skip_whitespace();
        // TODO: check for EOF

        todo!()
    }

    // Scan passed whitespace.
    // Note that this is called between distinct tokens and never inside multi-
    // char tokens such as Strings and Variables.
    fn skip_whitespace(&mut self) {
        while self.curr_char == '\n'
            || self.curr_char == '\t'
            || self.curr_char == ' '
            || self.curr_char == '\r'
        {
            self.scan_source();
        }
    }

    // Returns a Vec of all the tokens in the input source file.
    pub fn tokenize(&mut self) -> Vec<Token<'src>> {
        self.into_iter().collect()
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
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        let token = self.next_token();
        if token.token == TokenType::EOF {
            None
        } else {
            Some(token)
        }
    }
}

// TODO: helper functions to:
// - look ahead for lexing multi-char tokens

mod tests {
    use super::*;

    #[test]
    pub fn test_empty_input() {
        let expected: Vec<Token> = vec![];
        let mut lex = Lexer::new("");
        assert_eq!(expected, lex.tokenize());
    }

    #[test]
    pub fn test_whitespace_1() {
        let input = " hello\n";
        let mut lex = Lexer::new(&input);
        assert_eq!(' ', lex.curr_char);

        lex.skip_whitespace();
        assert_eq!('h', lex.curr_char);
        assert_eq!(1, lex.offset);
    }
}
