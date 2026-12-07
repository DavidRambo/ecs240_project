//! Contains the types involved in LQL.

use crate::db::{ColType, Column};
use miette::miette;
use std::{fmt, rc::Rc};

use crate::ast::BinOp;

// TODO: switch String out for &'src str or Rc<String>

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    Str,
    Bool,
    Array(Rc<Type>),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::Int => write!(f, "Int"),
            Type::Float => write!(f, "Float"),
            Type::Str => write!(f, "String"),
            Type::Bool => write!(f, "Bool"),
            Type::Array(inner) => write!(f, "Array({})", inner),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Literal {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Int(v) => write!(f, "{v}"),
            Literal::Str(s) => write!(f, "{}", s),
            Literal::Float(v) => write!(f, "{v:?}"),
            Literal::Bool(b) => write!(f, "{}", b),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Value {
    Literal(Literal),
    Array(Vec<Rc<Value>>),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Literal(literal) => write!(f, "{}", literal),
            Value::Array(values) => write!(f, "Array({:?})", values),
            // LQLValue::Value(Value::Table(table)) => write!(f, "Table: todo!(add a `name` field to Table)"),
        }
    }
}

impl Value {
    pub fn as_literal(&self) -> Option<&Literal> {
        match self {
            Value::Literal(lit) => Some(lit),
            _ => None,
        }
    }

    pub fn col_type(&self) -> ColType {
        match self {
            Value::Literal(literal) => match literal {
                Literal::Int(_) => ColType::Int,
                Literal::Float(_) => ColType::Float,
                Literal::Str(_) => ColType::Str,
                Literal::Bool(_) => ColType::Bool,
            },
            Value::Array(_) => ColType::Array,
        }
    }
}

#[derive(Debug)]
pub enum LQLValue {
    Ok, // Successful statements return this.
    Value(Rc<Value>),
    Var(String),
    // Table(String),
}

impl fmt::Display for LQLValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LQLValue::Ok => write!(f, "Ok"),
            LQLValue::Value(v) => write!(f, "{}", v),
            LQLValue::Var(s) => write!(f, "{}", s),
        }
    }
}

impl LQLValue {
    // Returns the contained Value if there is one.
    pub fn get_value(&self) -> Result<&Rc<Value>, miette::Error> {
        // TODO: Change from ref to Rc?
        match self {
            LQLValue::Value(v) => Ok(v),
            _ => Err(miette!("Invalid LQLValue type: {}", self)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Literal),
    Var(String),
    Array(Vec<Rc<Expr>>),
    Binary {
        op: BinOp,
        left: Rc<Expr>,
        right: Rc<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Create {
        table: String,
        fields: Vec<Column>,
    },
    Insert {
        table: String,
        values: Vec<Rc<Expr>>,
    },
    Index {
        table: String,
        column: String,
    },
    Search {
        table: String,
        filter: Option<Rc<Expr>>,
        cost_limit: Option<usize>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        ty: Type,
        name: String,
        value: Rc<Expr>,
    },
    Command(Command),
}

#[derive(Clone, Debug, PartialEq)]
pub enum LQLProg {
    Expr(Rc<Expr>),
    Stmt(Rc<Stmt>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub progs: Vec<Rc<LQLProg>>,
}
