use std::sync::Arc;

use lql::lexer::Lexer;
use miette::Error;

fn main() -> Result<(), Error> {
    let input = Arc::from("Line 1 is okay.\nLine 2, however...  #");
    let mut lex = Lexer::new(&input);
    lex.tokenize();
    println!("Hello, world!");

    Ok(())
}
