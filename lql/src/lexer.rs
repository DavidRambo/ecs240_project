#![allow(unused)]
// Code here inspired by:
// - Eli Bendersky: https://github.com/eliben/code-for-blog/blob/main/2022/rust-tablegen-lexer/src/slice.rs#L156
// - Jon Gjengset's https://www.youtube.com/watch?v=mNOLaw-_Buc
// - Bob Nystrom's https://craftinginterpreters.com/scanning.html
use std::{iter::Peekable, str::CharIndices};

use crate::syntax::TokenType;

use super::syntax::Token;

// Tokenizer.
// TODO: Do we need to track any state for the iterator, like index or
// previous char?
pub struct Lexer<'src> {
    input: &'src str,
    iter: Peekable<CharIndices<'src>>, // Idea from https://eli.thegreenplace.net/2022/rewriting-the-lexer-benchmark-in-rust/
                                       // NOTE: It may be more performant to clone the iterator instead of using Peekable.
}

impl<'src> Lexer<'src> {
    pub fn new(input: &'src str) -> Self {
        Self {
            input: input,
            iter: input.char_indices().peekable(),
        }
    }

    pub fn next_token(&mut self) -> Token<'src> {
        todo!()
    }

    // Returns a Vec of all the tokens in the input source file.
    pub fn tokenize(&mut self) -> Vec<Token<'src>> {
        self.into_iter().collect()
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        todo!();

        let token = self.next_token();
        if token.token == TokenType::EOF {
            None
        } else {
            Some(token)
        }
    }
}

// TODO: helper functions to:
// - skip various kinds of whitespace
// - look ahead for lexing multi-char tokens
