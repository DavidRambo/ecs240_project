use super::syntax::Token;

// Tokenizer.
pub struct Lexer<'src> {
    input: &'src str,
}

impl<'src> Lexer<'src> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn next_token(&mut self) -> Token<'src> {
        todo!()
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
