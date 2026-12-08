#![allow(unused)]
use std::{path::PathBuf, rc::Rc, sync::Arc};

use clap::{Parser, Subcommand};

use lql::{
    interpreter::Interpreter,
    lexer::Lexer,
    types::{Expr, LQLProg, Literal},
};
use miette::Error;

#[derive(Debug, Parser)]
#[command(name = "lql")]
#[command(about = "a lazy query language for ECS 240, UC Davis, Fall 2026", long_about = None)]
struct Cli {
    /// Optional filepath to an LQL script
    script: Option<PathBuf>,

    /// Run the static checker on a script file
    #[arg(short, long, value_name = "SCRIPT.lql", conflicts_with = "script")]
    checker: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Runs the static checker on an LQL script
    Check { filepath: PathBuf },
}

fn main() -> Result<(), Error> {
    // let input = Arc::from("Line 1 is okay.\nLine 2, however...  #");
    // let mut lex = Lexer::new(&input);
    // lex.tokenize();

    // let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Literal(Literal::Int(42)))));
    // let mut interp = Interpreter::new();
    // let _ = interp.eval(&prog);

    let cli = Cli::parse();

    match (cli.script, cli.checker) {
        (None, None) => todo!("REPL"),
        (None, Some(script)) => todo!("Check script"),
        (Some(script), None) => {}
        (Some(_), Some(_)) => {
            unreachable!("clap handles when both interpreter and checker are called on a script")
        }
    }

    Ok(())
}
