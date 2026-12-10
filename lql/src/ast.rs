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
    use crate::types::Column;
    use std::rc::Rc;

    use crate::types::{Filter, Value};

    use super::*;

    pub fn int(n: i64) -> Rc<Expr> {
        Rc::new(Expr::Literal(Literal::Int(n)))
    }

    pub fn float(x: f64) -> Rc<Expr> {
        Rc::new(Expr::Literal(Literal::Float(x)))
    }

    pub fn string(s: &str) -> Rc<Expr> {
        Rc::new(Expr::Literal(Literal::Str(s.to_string())))
    }

    pub fn boolean(b: bool) -> Rc<Expr> {
        Rc::new(Expr::Literal(Literal::Bool(b)))
    }

    pub fn var(name: &str) -> Rc<Expr> {
        Rc::new(Expr::Var(name.to_string()))
    }

    pub fn array(items: Vec<Rc<Expr>>, ty: Type) -> Rc<Expr> {
        Rc::new(Expr::Array {
            container: items,
            ty: Rc::new(ty),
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

    pub fn let_<'a>(ty: Type, name: &'a str, value: Expr) -> Stmt<'a> {
        Stmt::Let {
            ty,
            name: name.to_string(),
            value: Rc::new(value),
        }
    }
}
