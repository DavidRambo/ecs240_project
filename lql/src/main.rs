#![allow(unused)]
use std::{rc::Rc, sync::Arc};

use lql::{
    ast::{self, Expr, LQLProg},
    interpreter::Interpreter,
    lexer::Lexer,
};
use miette::Error;

fn main() -> Result<(), Error> {
    // let input = Arc::from("Line 1 is okay.\nLine 2, however...  #");
    // let mut lex = Lexer::new(&input);
    // lex.tokenize();

    let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Literal(ast::Literal::Int(42)))));
    let mut interp = Interpreter::new();
    let _ = interp.eval(&prog);

    Ok(())
}
