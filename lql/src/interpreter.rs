#![allow(unused)]
use indexmap::{IndexMap, IndexSet};
use miette::{Error, miette};

use std::{
    collections::{HashMap, HashSet},
    fmt,
    io::{Stdout, Write},
    rc::Rc,
};

use crate::ast::CompOp;

use super::{ast, db};

// LQL variable types
enum LQLVarType {
    Array,
    Bool,
    Float,
    Integer,
    String,
    Result,
    Table,
}

// LQL Values that can be returned by expressions.
#[derive(Debug)]
pub enum LQLValue {
    Ok, // Successful statements return this.
    Array(Vec<LQLValue>),
    Bool(bool),
    Float(f64),
    Var(String),
    Int(i64),
    Str(String),
    Result(db::SearchResult),
    Table(db::Table),
}

// Helper function for Interpreter's visit_comparison()
fn cmp_vals<T: PartialOrd>(a: T, b: T, op: CompOp) -> bool {
    match op {
        CompOp::Lt => a < b,
        CompOp::Gt => a > b,
        CompOp::Le => a <= b,
        CompOp::Ge => a >= b,
        CompOp::Eq => a == b,
        CompOp::Ne => a != b,
        _ => panic!("And and Or were already checked."),
    }
}

impl fmt::Display for LQLValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LQLValue::Ok => write!(f, "Ok"),
            LQLValue::Array(values) => write!(f, "Array({:?})", values),
            LQLValue::Bool(b) => write!(f, "Bool: {}", b),
            LQLValue::Float(val) => write!(f, "Float: {}", val),
            LQLValue::Int(val) => write!(f, "Int: {}", val),
            LQLValue::Str(s) => write!(f, "String: {}", s),
            LQLValue::Result(search_result) => write!(f, "Result: {:?}", search_result),
            LQLValue::Table(table) => write!(f, "Table: todo!(add a `name` field to Table)"),
            LQLValue::Var(s) => write!(f, "Var: {}", s),
        }
    }
}

impl LQLValue {
    // Returns true if the other LQLValue is the same variant as self.
    pub fn matches_variant(&self, other: &LQLValue) -> bool {
        match (self, other) {
            (LQLValue::Array(_), LQLValue::Array(_)) => true,
            (LQLValue::Bool(_), LQLValue::Bool(_)) => true,
            (LQLValue::Float(_), LQLValue::Float(_)) => true,
            (LQLValue::Str(_), LQLValue::Str(_)) => true,
            (LQLValue::Result(_), LQLValue::Result(_)) => true,
            (LQLValue::Table(_), LQLValue::Table(_)) => true,
            _ => false,
        }
    }
}

pub struct Interpreter<W: Write> {
    // Records variable names and their corresponding values separately.
    // This is more efficient than using a HashMap.
    // Get a variable's index into vals with vars.get_index_of()
    vars: IndexSet<String>,
    vals: Vec<Option<LQLValue>>,
    writer: W,
}

impl Interpreter<Stdout> {
    pub fn new() -> Self {
        Interpreter {
            vars: IndexSet::new(),
            vals: Vec::new(),
            writer: std::io::stdout(),
        }
    }
}

impl Default for Interpreter<Stdout> {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter<Vec<u8>> {
    pub fn new_tester() -> Self {
        Interpreter {
            vars: IndexSet::new(),
            vals: Vec::new(),
            writer: Vec::new(),
        }
    }
}

impl<W: Write> Interpreter<W> {
    // Interprets a complete LQL script.
    pub fn execute(mut self, script: ast::Program) -> Result<(), miette::Error> {
        for prog in script.progs {
            self.eval(&prog);
        }
        Ok(())
    }
    // NOTE: Is there a good reason to have execute() separate from eval()?
    // The idea behind it is to have one entrypoint for interpreting a script,
    // and another for interpreting a line in the REPL.

    // Evaluates a concrete syntax tree, providing output and updating the runtime state.
    pub fn eval(&mut self, prog: &Rc<ast::LQLProg>) -> Result<LQLValue, miette::Error> {
        let res = match prog.as_ref() {
            ast::LQLProg::Expr(expr) => self.visit_expr(expr),
            ast::LQLProg::Stmt(stmt) => self.visit_stmt(stmt),
        };

        self.writer.write(&"\n".as_bytes());
        self.writer.flush();

        res
    }
}

trait Visitor<T> {
    fn visit_stmt(&mut self, stmt: &Rc<ast::Stmt>) -> Result<T, miette::Error>;
    fn visit_expr(&mut self, expr: &Rc<ast::Expr>) -> Result<T, miette::Error>;
    fn visit_literal(&mut self, literal: ast::Literal) -> Result<LQLValue, miette::Error>;
    fn visit_var(&mut self, var: ast::Literal) -> Result<LQLValue, miette::Error>;
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<T, miette::Error>;
    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<T, miette::Error>;
}

impl<W: Write> Visitor<LQLValue> for Interpreter<W> {
    // Returns true if the statement succeeds, otherwise false.
    fn visit_stmt(&mut self, stmt: &Rc<ast::Stmt>) -> Result<LQLValue, miette::Error> {
        todo!()
    }

    fn visit_expr(&mut self, expr: &Rc<ast::Expr>) -> Result<LQLValue, miette::Error> {
        match expr.as_ref() {
            ast::Expr::Literal(literal) => self.visit_literal(literal.clone()),
            ast::Expr::Array(exprs) => todo!("Create an LQLValue::Array"),
            ast::Expr::Binary { op, left, right } => match op {
                ast::BinOp::CompOp(comp_op) => self.visit_comparison(*comp_op, left, right),
                ast::BinOp::MathOp(math_op) => self.visit_mathop(*math_op, left, right),
            },
            ast::Expr::Var(_) => todo!(),
        }
    }

    fn visit_literal(&mut self, literal: ast::Literal) -> Result<LQLValue, miette::Error> {
        match literal {
            ast::Literal::Int(a) => {
                let n = self.writer.write(a.to_string().as_bytes());
                Ok(LQLValue::Int(a))
            }
            ast::Literal::Float(a) => {
                self.writer.write(a.to_string().as_bytes());
                Ok(LQLValue::Float(a))
            }
            ast::Literal::Str(a) => {
                self.writer.write(&a.as_bytes());
                Ok(LQLValue::Str(a))
            }
            ast::Literal::Bool(a) => {
                match a {
                    true => self.writer.write(&"true".as_bytes()),
                    false => self.writer.write(&"false".as_bytes()),
                };
                Ok(LQLValue::Bool(a))
            }
        }
    }

    // Evaluates a comparison binary operation.
    // It first evaluates the left operand, since it could short-circuit AND and OR comparisons.
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<LQLValue, miette::Error> {
        let lhs = self.visit_expr(lhs)?;

        // Check that lhs is bool, then if op is AND and lhs is false, or
        // if op is OR and lhs is true, short-circuit return.
        if let LQLValue::Bool(b) = lhs {
            match op {
                CompOp::And => {
                    if !b {
                        return Ok(LQLValue::Bool(false));
                    }
                }
                CompOp::Or => {
                    if b {
                        return Ok(LQLValue::Bool(true));
                    }
                }
                _ => (),
            }
        };

        let rhs = self.visit_expr(rhs)?;

        // TODO: This would probably be better if I were to impl PartialOrd for LQLValue instead.
        if (match (&lhs, &rhs) {
            (LQLValue::Array(a), LQLValue::Array(b)) => {
                todo!("Need to implement PartialOrd for LQLValue")
            }
            (LQLValue::Float(a), LQLValue::Float(b)) => cmp_vals(&a, &b, op),
            (LQLValue::Int(a), LQLValue::Int(b)) => cmp_vals(&a, &b, op),
            (LQLValue::Str(a), LQLValue::Str(b)) => cmp_vals(&a, &b, op),
            _ => {
                return Err(miette!("Cannot compare {} to {}", lhs, rhs));
            }
        }) {
            Ok(LQLValue::Bool(true))
        } else {
            Ok(LQLValue::Bool(false))
        }
    }

    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<LQLValue, miette::Error> {
        let (lhs, rhs) = (self.visit_expr(lhs), self.visit_expr(rhs));

        todo!()
    }

    fn visit_var(&mut self, var: ast::Literal) -> Result<LQLValue, miette::Error> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{Expr, LQLProg};

    use super::*;

    #[test]
    pub fn test_lqlval_int() {
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Literal(ast::Literal::Int(42)))));
        let mut interp = Interpreter::new_tester();
        let res = interp.eval(&prog);
        assert!(res.is_ok());
        let expected = "42\n".as_bytes();
        assert!(&interp.writer.starts_with(&expected));
    }
}
