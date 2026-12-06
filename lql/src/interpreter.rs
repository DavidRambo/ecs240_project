#![allow(unused)]
use indexmap::{IndexMap, IndexSet};
use miette::{Error, miette};

use std::{
    collections::{HashMap, HashSet},
    fmt,
    io::{Stdout, Write},
    ops::{Add, Div, Mul, Sub},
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
    Table,
}

// LQL Values that can be returned by expressions.
#[derive(Debug)]
pub enum LQLValue {
    Ok, // Successful statements return this.
    Array(Vec<Rc<LQLValue>>),
    Bool(bool),
    Float(f64),
    Int(i64),
    // TODO: switch String out for &'src str
    Var(String),
    Str(String),
    Table(String),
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
            LQLValue::Bool(b) => write!(f, "{}", b),
            LQLValue::Float(val) => write!(f, "{val:?}"),
            LQLValue::Int(val) => write!(f, "{val}"),
            LQLValue::Str(s) => write!(f, "{}", s),
            LQLValue::Table(table) => write!(f, "Table: todo!(add a `name` field to Table)"),
            LQLValue::Var(s) => write!(f, "{}", s),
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
            (LQLValue::Int(_), LQLValue::Int(_)) => true,
            (LQLValue::Str(_), LQLValue::Str(_)) => true,
            (LQLValue::Table(_), LQLValue::Table(_)) => true,
            _ => false,
        }
    }
}

pub struct Interpreter<W: Write> {
    // Records variable names and their corresponding values separately.
    // This is more efficient than using a HashMap.
    // Get a variable's index into vals with vars.get_index_of()
    db: db::Db,
    vars: IndexSet<String>,
    vals: Vec<Option<Rc<LQLValue>>>,
    writer: W,
}

impl Interpreter<Stdout> {
    pub fn new() -> Self {
        Interpreter {
            db: db::Db::new(),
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
    pub fn new_tester(input_db: Option<db::Db>) -> Self {
        Interpreter {
            db: {
                if let Some(new_db) = input_db {
                    new_db
                } else {
                    db::Db::new()
                }
            },
            vars: IndexSet::new(),
            vals: Vec::new(),
            writer: Vec::new(),
        }
    }

    // Returns a str slice of the writer buffer.
    pub fn get_output_str(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.writer)
    }

    // Consumes the writer buffer and returns it as a Rust String.
    pub fn get_output_string(&mut self) -> Result<String, std::str::Utf8Error> {
        let bytes = std::mem::take(&mut self.writer);
        String::from_utf8(bytes).map_err(|err| err.utf8_error())
    }
}

impl<W: Write> Interpreter<W> {
    // Interprets a complete LQL script.
    pub fn execute(&mut self, script: ast::Program) -> Result<(), miette::Error> {
        for prog in script.progs {
            self.eval(&prog);
        }
        Ok(())
    }

    // Evaluates a concrete syntax tree, providing output and updating the runtime state.
    pub fn eval(&mut self, prog: &Rc<ast::LQLProg>) -> Result<(), miette::Error> {
        let res = match prog.as_ref() {
            ast::LQLProg::Expr(expr) => self.visit_expr(expr),
            ast::LQLProg::Stmt(stmt) => self.visit_stmt(stmt),
        }?;

        write!(self.writer, "{}\n", res);

        Ok(())
    }
}

trait Visitor<T> {
    fn visit_stmt(&mut self, stmt: &Rc<ast::Stmt>) -> Result<Rc<T>, miette::Error>;
    fn visit_expr(&mut self, expr: &Rc<ast::Expr>) -> Result<Rc<T>, miette::Error>;
    fn visit_array(&mut self, arr: &Rc<ast::Expr>) -> Result<Rc<T>, miette::Error>;
    fn visit_literal(&mut self, literal: ast::Literal) -> Result<Rc<T>, miette::Error>;
    fn visit_var(&mut self, name: &str) -> Result<Rc<T>, miette::Error>;
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<Rc<T>, miette::Error>;
    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<Rc<T>, miette::Error>;
}

impl<W: Write> Visitor<LQLValue> for Interpreter<W> {
    // Returns LQLValue::Ok if the statement succeeds, otherwise an Err.
    fn visit_stmt(&mut self, stmt: &Rc<ast::Stmt>) -> Result<Rc<LQLValue>, miette::Error> {
        match stmt.as_ref() {
            // NOTE: The static checker will have confirmed the type, so the interpreter ignores it.
            ast::Stmt::Let { ty, name, value } => {
                // Does the variable already exist?
                let idx = self.vars.get_index_of(name).unwrap_or_else(|| {
                    // No, so try to create it and return its index.
                    if self.vars.insert(name.clone()) {
                        // Create its corresponding value item in the vals vec.
                        self.vals.push(None);
                        self.vars
                            .get_index_of(name)
                            .expect("Could not initialize variable")
                    } else {
                        panic!("Could not initialize variable");
                    }
                });
                let new_val = self.visit_expr(value)?;
                self.vals[idx] = Some(new_val);
                Ok(Rc::new(LQLValue::Ok))
            }
            ast::Stmt::Command(command) => match command {
                ast::Command::Create { table, fields } => todo!(),
                ast::Command::Insert { table, values } => todo!(),
                ast::Command::Index { table, column } => todo!(),
                ast::Command::Search {
                    table,
                    filter,
                    cost_limit,
                } => todo!(),
            },
        }
    }

    fn visit_expr(&mut self, expr: &Rc<ast::Expr>) -> Result<Rc<LQLValue>, miette::Error> {
        match expr.as_ref() {
            ast::Expr::Literal(literal) => self.visit_literal(literal.clone()),
            ast::Expr::Array(vec_of_items) => {
                let mut inner_vec = vec![];
                for item in vec_of_items {
                    let lqlval = self.visit_expr(item)?;
                    inner_vec.push(lqlval.into());
                }
                let lql_arr = LQLValue::Array(inner_vec);
                Ok(Rc::new(lql_arr))
            }
            ast::Expr::Binary { op, left, right } => match op {
                ast::BinOp::CompOp(comp_op) => self.visit_comparison(*comp_op, left, right),
                ast::BinOp::MathOp(math_op) => self.visit_mathop(*math_op, left, right),
            },
            ast::Expr::Var(name) => self.visit_var(name),
        }
    }

    fn visit_literal(&mut self, literal: ast::Literal) -> Result<Rc<LQLValue>, miette::Error> {
        match literal {
            ast::Literal::Int(a) => Ok(Rc::new(LQLValue::Int(a))),
            ast::Literal::Float(a) => Ok(Rc::new(LQLValue::Float(a))),
            ast::Literal::Str(a) => Ok(Rc::new(LQLValue::Str(a))),
            ast::Literal::Bool(a) => Ok(Rc::new(LQLValue::Bool(a))),
        }
    }

    // Evaluates a comparison binary operation.
    // It first evaluates the left operand, since it could short-circuit AND and OR comparisons.
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<Rc<LQLValue>, miette::Error> {
        let lhs = self.visit_expr(lhs)?;

        // Check that lhs is bool, then if op is AND and lhs is false, or
        // if op is OR and lhs is true, short-circuit return.
        if let LQLValue::Bool(b) = lhs.as_ref() {
            match op {
                CompOp::And => {
                    if !b {
                        return Ok(Rc::new(LQLValue::Bool(false)));
                    }
                }
                CompOp::Or => {
                    if *b {
                        return Ok(Rc::new(LQLValue::Bool(true)));
                    }
                }
                _ => (),
            }
        };

        let rhs = self.visit_expr(rhs)?;

        if (match (&lhs.as_ref(), &rhs.as_ref()) {
            (LQLValue::Array(a), LQLValue::Array(b)) => {
                if matches!(op, ast::CompOp::Eq) {
                    for (aval, bval) in a.iter().zip(b) {
                        let cmp_res = match (aval.as_ref(), bval.as_ref()) {
                            (LQLValue::Bool(a), LQLValue::Bool(b)) => cmp_vals(&a, &b, op),
                            (LQLValue::Float(a), LQLValue::Float(b)) => cmp_vals(&a, &b, op),
                            (LQLValue::Int(a), LQLValue::Int(b)) => cmp_vals(&a, &b, op),
                            (LQLValue::Str(a), LQLValue::Str(b)) => cmp_vals(&a, &b, op),
                            _ => {
                                return Err(miette!(
                                    "Arrays only support equality comparison between literals."
                                ));
                            }
                        };
                        if !cmp_res {
                            return Ok(Rc::new(LQLValue::Bool(false)));
                        }
                    }
                    true
                } else if matches!(op, ast::CompOp::Ne) {
                    for (aval, bval) in a.iter().zip(b) {
                        let cmp_res = match (aval.as_ref(), bval.as_ref()) {
                            (LQLValue::Bool(a), LQLValue::Bool(b)) => cmp_vals(&a, &b, op),
                            (LQLValue::Float(a), LQLValue::Float(b)) => cmp_vals(&a, &b, op),
                            (LQLValue::Int(a), LQLValue::Int(b)) => cmp_vals(&a, &b, op),
                            (LQLValue::Str(a), LQLValue::Str(b)) => cmp_vals(&a, &b, op),
                            _ => {
                                return Err(miette!(
                                    "Arrays only support equality comparisons between literals."
                                ));
                            }
                        };
                        if cmp_res {
                            return Ok(Rc::new(LQLValue::Bool(false)));
                        }
                    }
                    true
                } else {
                    return Err(miette!("Arrays only support equality comparison"));
                }
            }
            (LQLValue::Float(a), LQLValue::Float(b)) => cmp_vals(&a, &b, op),
            (LQLValue::Int(a), LQLValue::Int(b)) => cmp_vals(&a, &b, op),
            (LQLValue::Str(a), LQLValue::Str(b)) => cmp_vals(&a, &b, op),
            _ => {
                return Err(miette!("Cannot compare {} to {}", lhs, rhs));
            }
        }) {
            Ok(Rc::new(LQLValue::Bool(true)))
        } else {
            Ok(Rc::new(LQLValue::Bool(false)))
        }
    }

    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: &Rc<ast::Expr>,
        rhs: &Rc<ast::Expr>,
    ) -> Result<Rc<LQLValue>, miette::Error> {
        let (lhs, rhs) = (self.visit_expr(lhs)?, self.visit_expr(rhs)?);

        // Operands need to be number types. If either one is a float, then create a float.
        match (&lhs.as_ref(), &rhs.as_ref()) {
            (LQLValue::Int(a), LQLValue::Int(b)) => eval_int_math(op, *a, *b),
            (LQLValue::Int(a), LQLValue::Float(b)) => eval_float_math(op, *a as f64, *b),
            (LQLValue::Float(a), LQLValue::Int(b)) => eval_float_math(op, *a, *b as f64),
            (LQLValue::Float(a), LQLValue::Float(b)) => eval_float_math(op, *a, *b),
            _ => {
                return Err(miette!(
                    "Cannot perform math operation on {} and {}",
                    lhs,
                    rhs
                ));
            }
        }
    }

    // Called when an ast::Expr is the Var(String) variant, where the contained
    // String is a variable's name. The Interpreter stores variable names in an
    // IndexSet and their corresponding values in a Vec<Option<LQLValue>>.
    fn visit_var(&mut self, name: &str) -> Result<Rc<LQLValue>, miette::Error> {
        // First, try to get the index for the named variable.
        let Some(idx) = self.vars.get_index_of(name) else {
            return Err(miette!("No variable '{}' exists", name));
        };

        // Now try to get its value.
        let Some(Some(val)) = self.vals.get(idx) else {
            return Err(miette!("The variable '{}' has not been initialized", name));
        };

        Ok(Rc::clone(val))
    }

    fn visit_array(&mut self, arr: &Rc<ast::Expr>) -> Result<Rc<LQLValue>, miette::Error> {
        match arr.as_ref() {
            ast::Expr::Array(nodes) => {
                let mut items: Vec<Rc<LQLValue>> = Vec::new();

                for node in nodes {
                    // NOTE: Arrays containing variables will have those variable evaluated.
                    // In other words, if z = [x, y], and x := 1 and y := 2, then z := [1, 2].
                    // If z = [x, y] and either x or y are uninitialized, then error.
                    // We don’t have a tuple type, so it doesn’t make sense to preserve
                    // variables as references in arrays, since there would be no way to
                    // access them, and we wouldn’t want to insert runtime variables into a
                    // database.
                    items.push(self.visit_expr(node)?);
                }

                Ok(Rc::new(LQLValue::Array(items)))
            }
            _ => unreachable!("visit_array() should only ever be called on an ast::Expr::Array"),
        }
    }
}

fn eval_int_math(op: ast::MathOp, a: i64, b: i64) -> Result<Rc<LQLValue>, Error> {
    let res = match op {
        ast::MathOp::Add => a.wrapping_add(b),
        ast::MathOp::Sub => a.wrapping_sub(b),
        ast::MathOp::Div => {
            if b == 0 {
                return Err(miette!("Division by zero"));
            } else {
                a.wrapping_div(b)
            }
        }
        ast::MathOp::Mul => a.wrapping_mul(b),
    };

    Ok(Rc::new(LQLValue::Int(res)))
}

fn eval_float_math(op: ast::MathOp, a: f64, b: f64) -> Result<Rc<LQLValue>, Error> {
    let res = match op {
        ast::MathOp::Add => a + b,
        ast::MathOp::Sub => a - b,
        ast::MathOp::Div => {
            if b == 0.0 {
                return Err(miette!("Division by zero"));
            } else {
                a / b
            }
        }
        ast::MathOp::Mul => a * b,
    };

    Ok(Rc::new(LQLValue::Float(res)))
}

#[cfg(test)]
mod tests {
    use crate::ast::{BinOp, Expr, LQLProg};

    use super::*;

    #[test]
    pub fn test_lqlval_int() {
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Literal(ast::Literal::Int(42)))));
        let mut interp = Interpreter::new_tester(None);
        let res = interp.eval(&prog);
        assert!(res.is_ok());
        let expected = "42\n".as_bytes();
        assert!(&interp.writer.starts_with(&expected));
    }

    #[test]
    pub fn test_lqlval_float() {
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Literal(ast::Literal::Float(
            4.2,
        )))));
        let mut interp = Interpreter::new_tester(None);
        let res = interp.eval(&prog);
        assert!(res.is_ok());
        let expected = "4.2\n".as_bytes();
        assert!(&interp.writer.starts_with(&expected));
    }

    #[test]
    pub fn test_lqlval_string() {
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Literal(ast::Literal::Str(
            "42".to_string(),
        )))));
        let mut interp = Interpreter::new_tester(None);
        let res = interp.eval(&prog);
        assert!(res.is_ok());
        let expected = "42\n".as_bytes();
        assert!(&interp.writer.starts_with(&expected));
    }

    #[test]
    pub fn test_add_int() {
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Binary {
            op: BinOp::MathOp(ast::MathOp::Add),
            left: (Rc::new(Expr::Literal(ast::Literal::Int(42)))),
            right: (Rc::new(Expr::Literal(ast::Literal::Int(42)))),
        })));
        let mut interp = Interpreter::new_tester(None);
        let res = interp.eval(&prog);
        assert!(res.is_ok());
        let expected = "84\n".as_bytes();
        assert!(&interp.writer.starts_with(&expected));
    }

    #[test]
    pub fn test_sub_int_float() {
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Binary {
            op: BinOp::MathOp(ast::MathOp::Sub),
            left: (Rc::new(Expr::Literal(ast::Literal::Int(42)))),
            right: (Rc::new(Expr::Literal(ast::Literal::Float(2.0)))),
        })));
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.eval(&prog).is_ok());
        assert_eq!("40.0\n", interp.get_output_str().unwrap());
    }

    #[test]
    pub fn test_add_mul() {
        // 2 + (2.0 * 3.5) = 9.0
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Binary {
            op: BinOp::MathOp(ast::MathOp::Add),
            left: Rc::new(Expr::Literal(ast::Literal::Int(2))),
            right: Rc::new(Expr::Binary {
                op: BinOp::MathOp(ast::MathOp::Mul),
                left: Rc::new(Expr::Literal(ast::Literal::Float(2.0))),
                right: Rc::new(Expr::Literal(ast::Literal::Float(3.5))),
            }),
        })));
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.eval(&prog).is_ok());
        assert_eq!("9.0\n", interp.get_output_str().unwrap());
    }

    #[test]
    pub fn test_array_eq() {
        // [1, 2, 3] == [1, 2, 3]
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Binary {
            op: BinOp::CompOp(ast::CompOp::Eq),
            left: (Rc::new(Expr::Array(
                vec![
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(1))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(2))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(3))),
                ]
                .into(),
            ))),
            right: (Rc::new(Expr::Array(
                vec![
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(1))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(2))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(3))),
                ]
                .into(),
            ))),
        })));
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.eval(&prog).is_ok());
        assert_eq!("true\n", interp.get_output_str().unwrap());
    }

    #[test]
    pub fn test_array_mathop_err() {
        // [1, 2, 3] == [1, 2, 3]
        let prog = Rc::new(LQLProg::Expr(Rc::new(Expr::Binary {
            op: BinOp::MathOp(ast::MathOp::Sub),
            left: (Rc::new(Expr::Array(
                vec![
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(1))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(2))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(3))),
                ]
                .into(),
            ))),
            right: (Rc::new(Expr::Array(
                vec![
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(1))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(2))),
                    Rc::new(ast::Expr::Literal(ast::Literal::Int(3))),
                ]
                .into(),
            ))),
        })));
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.eval(&prog).is_err());
    }

    #[test]
    pub fn test_set_new_var() {
        let line1 = Rc::new(LQLProg::Stmt(Rc::new(ast::Stmt::Let {
            ty: ast::Type::Int,
            name: "x".to_string(),
            value: Rc::new(ast::Expr::Literal(ast::Literal::Int(3))),
        })));
        let line2 = Rc::new(LQLProg::Expr(Rc::new(Expr::Var("x".to_string()))));
        let prog = ast::Program {
            progs: vec![line1, line2],
        };
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.execute(prog).is_ok());
        assert_eq!("Ok\n3\n", interp.get_output_str().unwrap());
    }
}
