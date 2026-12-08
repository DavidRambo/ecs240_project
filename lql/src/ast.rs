use std::rc::Rc;

use crate::types::{Command, Expr, Literal, Stmt, Type};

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
pub enum BinOp {
    CompOp(CompOp),
    MathOp(MathOp),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub primary: bool,
}

#[derive(Clone)]
pub enum LQLProg<'a> {
    Expr(Rc<Expr>),
    Stmt(Rc<Stmt<'a>>),
}

#[derive(Clone)]
pub struct Program<'a> {
    pub progs: Vec<Rc<LQLProg<'a>>>,
}

pub mod build {
    use std::rc::Rc;

    use crate::{
        db::{Column, RowView},
        types::Value,
    };

    use super::*;

    pub fn int(n: i64) -> Expr {
        Expr::Literal(Literal::Int(n))
    }

    pub fn float(x: f64) -> Expr {
        Expr::Literal(Literal::Float(x))
    }

    pub fn string(s: &str) -> Expr {
        Expr::Literal(Literal::Str(s.to_string()))
    }

    pub fn boolean(b: bool) -> Expr {
        Expr::Literal(Literal::Bool(b))
    }

    pub fn var(name: &str) -> Expr {
        Expr::Var(name.to_string())
    }

    pub fn array(items: Vec<Rc<Expr>>) -> Expr {
        Expr::Array(items)
    }

    pub fn bin(op: BinOp, left: &Rc<Expr>, right: &Rc<Expr>) -> Expr {
        Expr::Binary {
            op,
            left: Rc::clone(left),
            right: Rc::clone(right),
        }
    }

    pub fn field(name: &str, ty: Type, primary: bool) -> Field {
        Field {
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

    pub fn insert<'a>(table: &'a str, values: Vec<Rc<Expr>>) -> Stmt<'a> {
        Stmt::Command(Command::Insert {
            table: table.to_string(),
            values,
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
        predicate: &'a dyn Fn(&RowView) -> bool,
        cost_limit: Option<usize>,
    ) -> Stmt<'a> {
        Stmt::Command(Command::Search {
            table,
            hint,
            predicate,
            cost_limit,
        })
    }

    pub fn let_<'a>(ty: Type, name: &'a str, value: Expr) -> Stmt<'a> {
        Stmt::Let {
            ty,
            name: name.to_string(),
            value: Rc::new(value),
        }
    }
}
