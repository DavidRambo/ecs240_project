#![allow(unused)]
use indexmap::{IndexMap, IndexSet};
use miette::{Error, miette};

use std::{
    collections::{HashMap, HashSet},
    fmt,
};

use crate::ast::CompOp;

use super::{ast, db};

// LQL variable types
enum LQLVar {
    Array,
    Bool,
    Float,
    Integer,
    String,
    Db,
    Result,
    Table,
}

// LQL Values that can be returned by expressions.
pub enum LQLValue {
    Array(Box<LQLValue>),
    Bool(bool),
    Float(f64),
    Ident(String),
    Int(i64),
    Str(String),
    Db(db::Db),
    Result(db::SearchResult),
    Table(db::Table),
}

impl fmt::Display for LQLValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LQLValue::Array(values) => write!(f, "Array({})", values),
            LQLValue::Bool(b) => write!(f, "Bool: {}", b),
            LQLValue::Float(val) => write!(f, "Float: {}", val),
            LQLValue::Ident(id) => write!(f, "Idnet: {}", id),
            LQLValue::Int(val) => write!(f, "Int: {}", val),
            LQLValue::Str(s) => write!(f, "String: {}", s),
            LQLValue::Db(db) => write!(f, "Db: todo!(add a `name` field to Db)"),
            LQLValue::Result(search_result) => write!(f, "Result: {:?}", search_result),
            LQLValue::Table(table) => write!(f, "Table: todo!(add a `name` field to Table)"),
        }
    }
}

struct Interpreter {
    // Records variable names and their corresponding values separately.
    // This is more efficient than using a HashMap.
    // Get a variable's index into vals with vars.get_index_of()
    vars: IndexSet<String>,
    vals: Vec<Option<LQLValue>>,
}

impl Interpreter {
    pub fn new(prog: ast::Program) -> Self {
        Interpreter {
            vars: IndexSet::new(),
            vals: Vec::new(),
        }
    }

    // Interprets a complete LQL script.
    pub fn execute(self, prog: ast::Program) {
        todo!("Executes a CST, consuming the interpreter.")
    }
    // NOTE: Is there a good reason to have execute separate from interpret?
    // The idea behind it is to have one entrypoint for interpreting a script,
    // and another for interpreting a line in the REPL.

    // Evaluates a concrete syntax tree, providing output and updating the runtime state.
    pub fn eval(&mut self, prog: ast::Program) -> Result<(), miette::Error> {
        todo!("Interpret the CST")
    }
}

trait Visitor<T> {
    fn visit_ident(&mut self, ident: ast::Ident) -> Result<T, miette::Error>;
    fn visit_stmt(&mut self, stmt: ast::Stmt) -> Result<T, miette::Error>;
    fn visit_expr(&mut self, expr: ast::Expr) -> Result<T, miette::Error>;
    fn visit_binop(
        &mut self,
        op: ast::BinOp,
        lhs: ast::Expr,
        rhs: ast::Expr,
    ) -> Result<T, miette::Error>;
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: ast::Expr,
        rhs: ast::Expr,
    ) -> Result<T, miette::Error>;
    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: ast::Expr,
        rhs: ast::Expr,
    ) -> Result<T, miette::Error>;
}

impl Visitor<LQLValue> for Interpreter {
    // Returns true if the statement succeeds, otherwise false.
    fn visit_stmt(&mut self, stmt: ast::Stmt) -> Result<LQLValue, miette::Error> {
        todo!()
    }

    fn visit_expr(&mut self, expr: ast::Expr) -> Result<LQLValue, miette::Error> {
        match expr {
            ast::Expr::Literal(literal) => todo!(),
            ast::Expr::Var(_) => todo!(),
            ast::Expr::Array(exprs) => todo!(),
            ast::Expr::Binary { op, left, right } => todo!(),
        }

        todo!()
    }

    fn visit_ident(&mut self, ident: ast::Ident) -> Result<LQLValue, miette::Error> {
        todo!()
    }

    fn visit_binop(
        &mut self,
        op: ast::BinOp,
        lhs: ast::Expr,
        rhs: ast::Expr,
    ) -> Result<LQLValue, miette::Error> {
        match op {
            ast::BinOp::CompOp(comp_op) => self.visit_comparison(comp_op, lhs, rhs),
            ast::BinOp::MathOp(math_op) => self.visit_mathop(math_op, lhs, rhs),
        }
    }

    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: ast::Expr,
        rhs: ast::Expr,
    ) -> Result<LQLValue, miette::Error> {
        let lhs = self.visit_expr(lhs)?;

        if let LQLValue::Bool(b) = lhs {
            match op {
                CompOp::And => {
                    if b {
                        return self.visit_expr(rhs);
                    }
                }
                CompOp::Or => {
                    if !b {
                        return self.visit_expr(rhs);
                    }
                }
                _ => todo!("How to skip?"),
            }
        } else {
            return Err(miette!("Expected a boolean, but got {}", lhs));
        };

        // TODO: check that lhs is bool, then if op is AND and lhs is false, or
        // if op is OR and lhs is true, short-circuit return.

        match op {
            CompOp::And => todo!(),
            CompOp::Or => todo!(),
            CompOp::Lt => todo!(),
            CompOp::Gt => todo!(),
            CompOp::Le => todo!(),
            CompOp::Ge => todo!(),
            CompOp::Eq => todo!(),
            CompOp::Ne => todo!(),
        }

        let rhs = self.visit_expr(rhs);
        todo!()
    }

    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: ast::Expr,
        rhs: ast::Expr,
    ) -> Result<LQLValue, miette::Error> {
        let (lhs, rhs) = (self.visit_expr(lhs), self.visit_expr(rhs));

        todo!()
    }
}
