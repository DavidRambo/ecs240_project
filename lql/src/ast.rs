use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    String,
    Bool,
    Array(Box<Type>),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::Int => write!(f, "Int"),
            Type::Float => write!(f, "Float"),
            Type::String => write!(f, "String"),
            Type::Bool => write!(f, "Bool"),
            Type::Array(inner) => write!(f, "Array({})", inner),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ident(String);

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

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Literal),
    Var(String),
    Array(Vec<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Create {
        table: String,
        fields: Vec<Field>,
    },
    Insert {
        table: String,
        values: Vec<Expr>,
    },
    Update {
        table: String,
        filter: Option<Expr>,
        assignments: Vec<(String, Expr)>,
    },
    Delete {
        table: String,
        filter: Option<Expr>,
    },
    Index {
        table: String,
        column: String,
    },
    Search {
        table: String,
        filter: Option<Expr>,
        cost_limit: Option<usize>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let { ty: Type, name: String, value: Expr },
    Command(Command),
}

#[derive(Clone, Debug, PartialEq)]
pub enum LQLProg {
    Expr(Expr),
    Seq(Box<LQLProg>),
    Stmt(Stmt),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub progs: Vec<LQLProg>,
}

pub mod build {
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

    pub fn array(items: Vec<Expr>) -> Expr {
        Expr::Array(items)
    }

    pub fn bin(op: BinOp, left: Expr, right: Expr) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    pub fn field(name: &str, ty: Type, primary: bool) -> Field {
        Field {
            name: name.to_string(),
            ty,
            primary,
        }
    }

    pub fn create(table: &str, fields: Vec<Field>) -> Stmt {
        Stmt::Command(Command::Create {
            table: table.to_string(),
            fields,
        })
    }

    pub fn insert(table: &str, values: Vec<Expr>) -> Stmt {
        Stmt::Command(Command::Insert {
            table: table.to_string(),
            values,
        })
    }

    pub fn update(table: &str, filter: Option<Expr>, assignments: Vec<(&str, Expr)>) -> Stmt {
        Stmt::Command(Command::Update {
            table: table.to_string(),
            filter,
            assignments: assignments
                .into_iter()
                .map(|(c, e)| (c.to_string(), e))
                .collect(),
        })
    }

    pub fn delete(table: &str, filter: Option<Expr>) -> Stmt {
        Stmt::Command(Command::Delete {
            table: table.to_string(),
            filter,
        })
    }

    pub fn index(table: &str, column: &str) -> Stmt {
        Stmt::Command(Command::Index {
            table: table.to_string(),
            column: column.to_string(),
        })
    }

    pub fn search(table: &str, filter: Option<Expr>, cost_limit: Option<usize>) -> Stmt {
        Stmt::Command(Command::Search {
            table: table.to_string(),
            filter,
            cost_limit,
        })
    }

    pub fn let_(ty: Type, name: &str, value: Expr) -> Stmt {
        Stmt::Let {
            ty,
            name: name.to_string(),
            value,
        }
    }
}
