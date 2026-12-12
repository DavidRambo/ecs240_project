use std::rc::Rc;

use crate::types::{Command, Expr, Stmt, Type};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompOp {
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MathOp {
    Add,
    Sub,
    Div,
    Mul,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unary {
    Bang,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    CompOp(CompOp),
    MathOp(MathOp),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    Unary(Unary),
}

#[derive(Clone)]
pub struct Program<'a> {
    pub statements: Vec<Rc<Stmt<'a>>>,
}

pub mod build {
    use crate::types::Column;
    use std::rc::Rc;

    use crate::types::{Filter, Value};

    use super::*;

    pub fn unary(op: UnaryOp, right: &Rc<Expr>) -> Rc<Expr> {
        Rc::new(Expr::Unary {
            op,
            right: Rc::clone(right),
        })
    }

    pub fn bin(op: BinOp, left: &Rc<Expr>, right: &Rc<Expr>) -> Rc<Expr> {
        Rc::new(Expr::Binary {
            op,
            left: Rc::clone(left),
            right: Rc::clone(right),
        })
    }

    pub fn field(name: &str, ty: Type, primary: bool) -> Column {
        Column {
            name: name.to_string(),
            ty,
            primary,
        }
    }

    pub fn create<'a>(table: &'a str, fields: Vec<Column>) -> Stmt<'a> {
        Stmt::Command(Command::Create {
            table: table.to_string(),
            fields,
        })
    }

    pub fn insert<'a>(table: &'a str, rows: Vec<Vec<Rc<Expr>>>) -> Stmt<'a> {
        Stmt::Command(Command::Insert {
            table: table.to_string(),
            rows,
        })
    }

    pub fn index<'a>(table: &'a str, column: &'a str) -> Stmt<'a> {
        Stmt::Command(Command::Index {
            table: table.to_string(),
            column: column.to_string(),
        })
    }

    pub fn search<'a>(
        table: &'a str,
        hint: Option<(&'a str, Rc<Value>)>,
        filter: Option<Rc<Filter>>,
        cost_limit: Option<usize>,
    ) -> Stmt<'a> {
        Stmt::Command(Command::Search {
            table,
            hint,
            filter,
            cost_limit,
        })
    }

    pub fn let_<'a>(ty: Option<Type>, name: &'a str, value: Expr) -> Stmt<'a> {
        Stmt::Let {
            ty,
            name: name.to_string(),
            value: Rc::new(value),
        }
    }
}
