#![allow(unused)]
use miette::Error;

use std::collections::HashSet;

use super::ast;

enum LQLVar {
    String,
    Boolean,
    Integer,
    Float,
}

struct Interpreter {
    vars: HashSet<LQLVar>,
    tables: HashMap<String, todo!("Table type?")>,
}

trait Visitor<T> {
    fn visit_literal(&mut self, lit: ast::Literal) -> T;
    fn visit_stmt(&mut self, stmt: ast::Stmt) -> T;
    fn visit_expr(&mut self, expr: ast::Expr) -> T;
    fn visit_binop(&mut self, binop: ast::BinOp) -> T;
}

impl Visitor<_> for Interpreter {
    fn visit_literal() -> Result<(), Error> {
        todo!()
    }

    fn visit_stmt() -> Result<(), Error> {
        todo!()
    }

    fn visit_expr() -> Result<(), Error> {
        todo!()
    }

    fn visit_binop() -> Result<(), Error> {
        todo!()
    }
}
