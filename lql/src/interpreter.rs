use indexmap::IndexSet;
use miette::{Error, miette};

use std::{
    io::{Stdout, Write},
    rc::Rc,
    sync::Arc,
};

use crate::{
    ast::{self, CompOp, Program},
    db::{self, RowView},
    parser::Parser,
    types::*,
    utils::*,
};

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
    pub fn run(&mut self, script: Program) -> Result<(), miette::Error> {
        for stmt in script.statements {
            self.visit_stmt(&stmt)?;
        }
        Ok(())
    }

    // Entrypoint for running the interpreter on LQL source code.
    pub fn recv(&mut self, input: Arc<str>) -> Result<(), miette::Error> {
        let mut parser = Parser::new(&input);
        let Ok(syntax_tree) = parser.parse() else {
            return Err(miette!("Parser error: "));
        };
        self.run(syntax_tree)?;

        Ok(())
    }
}

trait Visitor<T> {
    fn visit_stmt(&mut self, stmt: &Rc<Stmt>) -> Result<Rc<T>, miette::Error>;
    fn visit_expr(&mut self, expr: &Rc<Expr>) -> Result<Rc<T>, miette::Error>;
    fn expr_to_val(&mut self, expr: &Rc<Expr>) -> Result<Rc<Value>, miette::Error>;
    fn visit_array(&mut self, arr: &Rc<Expr>) -> Result<Rc<T>, miette::Error>;
    fn visit_literal(&mut self, literal: Literal) -> Result<Rc<T>, miette::Error>;
    fn visit_var(&mut self, name: &str) -> Result<Rc<T>, miette::Error>;
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: &Rc<Expr>,
        rhs: &Rc<Expr>,
    ) -> Result<Rc<T>, miette::Error>;
    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: &Rc<Expr>,
        rhs: &Rc<Expr>,
    ) -> Result<Rc<T>, miette::Error>;
    fn visit_unary(&mut self, op: &ast::UnaryOp, rhs: &Rc<Expr>) -> Result<Rc<T>, miette::Error>;
}

impl<W: Write> Visitor<LQLValue> for Interpreter<W> {
    // Returns LQLValue::Ok if the statement succeeds, otherwise an Err.
    fn visit_stmt(&mut self, stmt: &Rc<Stmt>) -> Result<Rc<LQLValue>, miette::Error> {
        match stmt.as_ref() {
            // NOTE: The static checker will have confirmed the type, so the interpreter ignores it.
            Stmt::Let { ty: _, name, value } => {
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
            Stmt::Command(command) => match command {
                Command::Create { table, fields } => {
                    if let Err(e) = self.db.create(table, fields.clone()) {
                        // NOTE: Currently, if the table already exists, an error
                        // message will print, but the interpreter will continue.
                        let _ = writeln!(self.writer, "{}", e);
                    } else {
                        let _ = writeln!(self.writer, "Created table \"{}\"", table);
                    }
                    Ok(Rc::new(LQLValue::Ok))
                }
                Command::Insert { table, rows } => {
                    for row in rows {
                        let values: Vec<Rc<Value>> = row
                            .iter()
                            .map(|exp| self.expr_to_val(exp).expect("Invalid expression"))
                            .collect();
                        if let Err(msg) = self.db.insert(table, values) {
                            return Err(miette!(msg));
                        }
                    }
                    Ok(Rc::new(LQLValue::Ok))
                }
                Command::Index { table, column } => {
                    if let Err(msg) = self.db.index(table, column) {
                        return Err(miette!(msg));
                    }
                    Ok(Rc::new(LQLValue::Ok))
                }
                Command::Search {
                    table,
                    hint,
                    cost_limit,
                    filter,
                } => {
                    let predicate = create_predicate(filter.clone());
                    let res = self.db.search(table, hint.clone(), *cost_limit, &predicate);
                    if let Ok(res) = res {
                        let _ = write!(self.writer, "{}", res);
                    } else {
                        let _ = writeln!(self.writer, "No results");
                    }
                    Ok(Rc::new(LQLValue::Ok))
                }
            },
        }
    }

    fn visit_expr(&mut self, expr: &Rc<Expr>) -> Result<Rc<LQLValue>, miette::Error> {
        match expr.as_ref() {
            Expr::Literal(literal) => self.visit_literal(literal.clone()),
            Expr::Array {
                container: _,
                ty: _,
            } => self.visit_array(expr),
            Expr::Binary { op, left, right } => match op {
                ast::BinOp::CompOp(comp_op) => self.visit_comparison(*comp_op, left, right),
                ast::BinOp::MathOp(math_op) => self.visit_mathop(*math_op, left, right),
            },
            Expr::Var(name) => self.visit_var(name),
            Expr::Unary { op, right } => self.visit_unary(op, right),
        }
    }

    // Evaluates an expression to a Value. For use in cases where an expression must
    // evaluate to a Value instead of an LQLValue.
    fn expr_to_val(&mut self, expr: &Rc<Expr>) -> Result<Rc<Value>, miette::Error> {
        let lqlval = self.visit_expr(expr)?;
        let LQLValue::Value(val) = lqlval.as_ref() else {
            return Err(miette!("{} is not a Value type", lqlval));
        };
        Ok(Rc::clone(val))
    }

    fn visit_literal(&mut self, literal: Literal) -> Result<Rc<LQLValue>, miette::Error> {
        match literal {
            Literal::Int(a) => Ok(Rc::new(lql_int(a))),
            Literal::Float(a) => Ok(Rc::new(lql_float(a))),
            Literal::Bool(a) => Ok(Rc::new(lql_bool(a))),
            Literal::Str(a) => Ok(Rc::new(lql_str(a))),
        }
    }

    // Evaluates a comparison binary operation.
    // It first evaluates the left operand, since it could short-circuit AND and OR comparisons.
    fn visit_comparison(
        &mut self,
        op: ast::CompOp,
        lhs: &Rc<Expr>,
        rhs: &Rc<Expr>,
    ) -> Result<Rc<LQLValue>, miette::Error> {
        let lhs = self.visit_expr(lhs)?;

        // Check that lhs is bool, then if op is AND and lhs is false, or
        // if op is OR and lhs is true, short-circuit return.
        if let LQLValue::Value(v) = lhs.as_ref()
            && let Value::Literal(Literal::Bool(b)) = v.as_ref()
        {
            match op {
                CompOp::And if !b => {
                    return Ok(Rc::new(lql_bool(false)));
                }
                CompOp::And => {}
                CompOp::Or if *b => {
                    return Ok(Rc::new(lql_bool(true)));
                }
                _ => (),
            }
        };

        let rhs = self.visit_expr(rhs)?;

        let (LQLValue::Value(lhs), LQLValue::Value(rhs)) = (lhs.as_ref(), rhs.as_ref()) else {
            return Err(miette!("Cannot compare {} to {}", lhs, rhs));
        };

        if match (&lhs.as_ref(), &rhs.as_ref()) {
            (
                Value::Array {
                    container: a,
                    ty: _,
                },
                Value::Array {
                    container: b,
                    ty: _,
                },
            ) => {
                if matches!(op, ast::CompOp::Eq) {
                    if a.len() != b.len() {
                        return Ok(Rc::new(lql_bool(false)));
                    }

                    for (aval, bval) in a.iter().zip(b) {
                        let (Some(alit), Some(blit)) = (aval.as_literal(), bval.as_literal())
                        else {
                            return Err(miette!(
                                "Arrays only support equality comparison between literals."
                            ));
                        };
                        let res = cmp_vals(alit, blit, op);
                        if !res {
                            return Ok(Rc::new(lql_bool(false)));
                        }
                    }
                    true
                } else if matches!(op, ast::CompOp::Ne) {
                    if a.len() != b.len() {
                        return Ok(Rc::new(lql_bool(true)));
                    }

                    for (aval, bval) in a.iter().zip(b) {
                        let (Some(alit), Some(blit)) = (aval.as_literal(), bval.as_literal())
                        else {
                            return Err(miette!(
                                "Arrays only support equality comparison between literals."
                            ));
                        };
                        let res = cmp_vals(alit, blit, op);
                        if !res {
                            return Ok(Rc::new(lql_bool(true)));
                        }
                    }
                    false
                } else {
                    return Err(miette!("Arrays only support equality comparison"));
                }
            }
            _ => {
                let (Some(lhs), Some(rhs)) = (lhs.as_literal(), rhs.as_literal()) else {
                    return Err(miette!("Cannot compare {} to {}", lhs, rhs));
                };
                match (lhs, rhs) {
                    (Literal::Float(a), Literal::Float(b)) => cmp_vals(&a, &b, op),
                    (Literal::Int(a), Literal::Int(b)) => cmp_vals(&a, &b, op),
                    (Literal::Str(a), Literal::Str(b)) => cmp_vals(&a, &b, op),
                    _ => return Err(miette!("Cannot compare {} to {}", lhs, rhs)),
                }
            }
        } {
            Ok(Rc::new(lql_bool(true)))
        } else {
            Ok(Rc::new(lql_bool(false)))
        }
    }

    fn visit_mathop(
        &mut self,
        op: ast::MathOp,
        lhs: &Rc<Expr>,
        rhs: &Rc<Expr>,
    ) -> Result<Rc<LQLValue>, miette::Error> {
        let (lhs, rhs) = (self.visit_expr(lhs)?, self.visit_expr(rhs)?);

        let (LQLValue::Value(lhs), LQLValue::Value(rhs)) = (lhs.as_ref(), rhs.as_ref()) else {
            return Err(miette!(
                "Cannot perform math operation on {} and {}",
                lhs,
                rhs
            ));
        };

        // Operands need to be number types. If either one is a float, then create a float.
        let (Some(lhs), Some(rhs)) = (lhs.as_literal(), rhs.as_literal()) else {
            return Err(miette!(
                "Cannot perform math operation on {} and {}",
                lhs,
                rhs
            ));
        };
        match (lhs, rhs) {
            (Literal::Int(a), Literal::Int(b)) => eval_int_math(op, *a, *b),
            (Literal::Int(a), Literal::Float(b)) => eval_float_math(op, *a as f64, *b),
            (Literal::Float(a), Literal::Int(b)) => eval_float_math(op, *a, *b as f64),
            (Literal::Float(a), Literal::Float(b)) => eval_float_math(op, *a, *b),
            _ => Err(miette!(
                "Cannot perform math operation on {} and {}",
                lhs,
                rhs
            )),
        }
    }

    // Called when an Expr is the Var(String) variant, where the contained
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

    fn visit_array(&mut self, arr: &Rc<Expr>) -> Result<Rc<LQLValue>, miette::Error> {
        match arr.as_ref() {
            Expr::Array { container, ty } => {
                let mut items: Vec<Rc<Value>> = Vec::new();

                for node in container {
                    let eval_expr = self.visit_expr(node)?;
                    let LQLValue::Value(next_item) = eval_expr.as_ref() else {
                        return Err(miette!("Can only add Value type to Arrays"));
                    };
                    items.push(Rc::clone(next_item));
                }

                Ok(Rc::new(LQLValue::Value(Rc::new(Value::Array {
                    container: items,
                    ty: Rc::clone(ty),
                }))))
            }
            _ => unreachable!("visit_array() should only ever be called on an ast::Expr::Array"),
        }
    }

    fn visit_unary(
        &mut self,
        op: &ast::UnaryOp,
        rhs: &Rc<Expr>,
    ) -> Result<Rc<LQLValue>, miette::Error> {
        let val = self.visit_expr(rhs)?;
        let val = val.get_value()?;

        if val.get_type() != Type::Bool {
            return Err(miette!(
                "Cannot apply bang unary op to a Type::{}",
                val.get_type()
            ));
        }
        let val = val.as_literal().expect("Already verified it is a Bool");
        match op {
            ast::UnaryOp::Unary(unary) => match unary {
                ast::Unary::Bang => match val {
                    Literal::Bool(b) => Ok(Rc::new(lql_bool(!b))),
                    _ => unreachable!("Verified that val is a Bool"),
                },
            },
        }
    }
}

fn create_predicate(filter: Option<Rc<Filter>>) -> Box<dyn Fn(&RowView) -> bool> {
    match filter {
        Some(f) => Box::new(move |row: &RowView| -> bool {
            let actual = row.get(&f.col_name);
            match f.comp_op {
                CompOp::Lt => actual < f.target,
                CompOp::Gt => actual > f.target,
                CompOp::Le => actual <= f.target,
                CompOp::Ge => actual >= f.target,
                CompOp::Eq => actual == f.target,
                CompOp::Ne => actual != f.target,
                _ => panic!("Cannot filter with boolean AND and OR operators"),
            }
        }),
        None => Box::new(|_row: &RowView| true),
    }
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

    Ok(Rc::new(lql_int(res)))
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

    Ok(Rc::new(lql_float(res)))
}

#[cfg(test)]
mod tests {
    use crate::ast::{BinOp, MathOp};

    use super::*;

    #[test]
    pub fn test_lqlval_int() {
        let prog = expr_int(42);
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_int(42, res));
    }

    #[test]
    pub fn test_lqlval_float() {
        let prog = expr_float(4.2);
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_float(4.2, res));
    }

    #[test]
    pub fn test_lqlval_string() {
        let prog = expr_str(&"42");
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_str("42", res));
    }

    #[test]
    pub fn test_add_int() {
        let prog = Rc::new(Expr::Binary {
            op: BinOp::MathOp(MathOp::Add),
            left: expr_int(42),
            right: expr_int(42),
        });
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_int(84, res));
    }

    #[test]
    pub fn test_sub_int_float() {
        let prog = Rc::new(Expr::Binary {
            op: BinOp::MathOp(MathOp::Sub),
            left: expr_int(42),
            right: expr_float(2.0),
        });
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_float(40.0, res));
    }

    #[test]
    pub fn test_add_mul() {
        // 2 + (2.0 * 3.5) = 9.0
        let prog = Rc::new(Expr::Binary {
            op: BinOp::MathOp(MathOp::Add),
            left: expr_int(2),
            right: Rc::new(Expr::Binary {
                op: BinOp::MathOp(MathOp::Mul),
                left: expr_float(2.0),
                right: expr_float(3.5),
            }),
        });
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_float(9.0, res));
    }

    #[test]
    pub fn test_array_eq() {
        // [1, 2, 3] == [1, 2, 3]
        let prog = Rc::new(Expr::Binary {
            op: BinOp::CompOp(ast::CompOp::Eq),
            left: (Rc::new(Expr::Array {
                container: vec![expr_int(1), expr_int(2), expr_int(3)].into(),
                ty: Rc::new(Type::Int),
            })),
            right: (Rc::new(Expr::Array {
                container: vec![expr_int(1), expr_int(2), expr_int(3)].into(),
                ty: Rc::new(Type::Int),
            })),
        });
        let mut interp = Interpreter::new_tester(None);
        let res = interp.visit_expr(&prog);
        assert!(res.is_ok());
        let res = res.unwrap();
        assert!(check_value_for_bool(true, res));
    }

    #[test]
    pub fn test_array_mathop_err() {
        // [1, 2, 3] == [1, 2, 3]
        let prog = Rc::new(Expr::Binary {
            op: BinOp::MathOp(MathOp::Sub),
            left: (Rc::new(Expr::Array {
                container: vec![expr_int(1), expr_int(2), expr_int(3)].into(),
                ty: Rc::new(Type::Int),
            })),
            right: (Rc::new(Expr::Array {
                container: vec![expr_int(1), expr_int(2), expr_int(3)].into(),
                ty: Rc::new(Type::Int),
            })),
        });
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.visit_expr(&prog).is_err());
    }

    #[test]
    pub fn test_set_new_var() {
        let line1 = Rc::new(Stmt::Let {
            ty: Some(Type::Int),
            name: "x".to_string(),
            value: expr_int(3),
        });
        let line2 = Rc::new(Stmt::Let {
            ty: Some(Type::Int),
            name: "y".to_string(),
            value: expr_var("x"),
        });
        let prog = Program {
            statements: vec![line1, line2],
        };
        let mut interp = Interpreter::new_tester(None);
        assert!(interp.run(prog).is_ok());
        assert_eq!("x", interp.vars[0]);
        assert_eq!("y", interp.vars[1]);
        // TODO: Need to check that interp.vals contains the correct values.
        // Or I need a PRINT statement.
    }
}
