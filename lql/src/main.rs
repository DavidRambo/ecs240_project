use std::fs;
use std::{path::PathBuf, sync::Arc};

use clap::{Parser, Subcommand};
use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

use lql::interpreter::Interpreter;
use miette::{Context, IntoDiagnostic, miette};

// pub type Result<T> = miette::Result<T>;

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

fn main() -> miette::Result<()> {
    let cli = Cli::parse();

    match (cli.script, cli.checker) {
        (None, None) => repl()?,
        (None, Some(script)) => check_script(&script)?,
        (Some(script), None) => run_script(&script)?,
        (Some(_), Some(_)) => {
            unreachable!("clap handles when both interpreter and checker are called on a script")
        }
    }

    Ok(())
}

// Runs an LQL REPL using rustyline.
// It continues to accept input until a line terminates with a semicolon.
fn repl() -> miette::Result<()> {
    let mut rdln = DefaultEditor::new().into_diagnostic()?;
    let mut interp = Interpreter::new();
    let mut input = String::new();

    let mut prompt = "$> ";

    println!("Entering the LQL REPL... Press <Ctrl-D> or type 'exit' to quit.\n");

    loop {
        // let readline = rdln.readline_with_initial("$> ", ("", ""));
        let readline = rdln.readline(prompt);

        match readline {
            Ok(line) => {
                input.push_str(&line);
                if !line.ends_with(";") {
                    if input.starts_with("#") {
                        input.clear();
                        continue; // Comments end with newlines and should be ignored.
                    }
                    if input.eq("exit") {
                        return Ok(());
                    }
                    input.push('\n');
                    prompt = "   ";
                    continue;
                }
                let query: Arc<str> = Arc::from(line);
                interp.recv(query)?;
                input.clear();
                prompt = "$> ";
            }
            Err(ReadlineError::Interrupted) => print!(""),
            Err(ReadlineError::Eof) => break,
            Err(err) => {
                return Err(miette!("readline: {err}"));
            }
        }
    }

    Ok(())
}

fn run_script(script: &PathBuf) -> miette::Result<()> {
    let source = fs::read_to_string(script)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {}", script.display()))?;
    let source: Arc<str> = Arc::from(source);
    
    let mut parser = lql::parser::Parser::new(&source);
    let program = parser.parse().map_err(|e| miette!("parse error: {}", e))?;
    
    if let Err(errs) = lql::checker::check(&program) {
        for e in &errs {
            eprintln!("type error: {}", e);
        }
        return Err(miette!("{} type error(s)", errs.len()));
    }
    
    Interpreter::new().recv(source)
}

fn check_script(script: &PathBuf) -> miette::Result<()> {
    let source = fs::read_to_string(script)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {}", script.display()))?;
    let source: Arc<str> = Arc::from(source);
    
    let mut parser = lql::parser::Parser::new(&source);
    let program = parser.parse().map_err(|e| miette!("parse error: {}", e))?;
    
    match lql::checker::check(&program) {
        Ok(()) => {
            println!("No type errors.");
            Ok(())
        }
        Err(errs) => {
            for e in &errs {
                eprintln!("error: {}", e);
            }
            Err(miette!("{} type error(s) found", errs.len()))
        }
    }
}