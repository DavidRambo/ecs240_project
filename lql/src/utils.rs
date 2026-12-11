// Helper methods for constructing various LQL types.
use crate::types::*;
use std::rc::Rc;

pub fn val_int(i: i64) -> Rc<Value> {
    Rc::new(Value::Literal(Literal::Int(i)))
}

pub fn val_float(f: f64) -> Rc<Value> {
    Rc::new(Value::Literal(Literal::Float(f)))
}

pub fn val_str(s: &str) -> Rc<Value> {
    Rc::new(Value::Literal(Literal::Str(s.to_string())))
}

pub fn val_bool(b: bool) -> Rc<Value> {
    Rc::new(Value::Literal(Literal::Bool(b)))
}

pub fn lql_bool(b: bool) -> LQLValue {
    LQLValue::Value(Rc::new(Value::Literal(Literal::Bool(b))))
}

pub fn lql_int(i: i64) -> LQLValue {
    LQLValue::Value(Rc::new(Value::Literal(Literal::Int(i))))
}

pub fn lql_float(f: f64) -> LQLValue {
    LQLValue::Value(Rc::new(Value::Literal(Literal::Float(f))))
}

pub fn lql_str(s: String) -> LQLValue {
    LQLValue::Value(Rc::new(Value::Literal(Literal::Str(s))))
}

pub fn expr_bool(b: bool) -> Rc<Expr> {
    Rc::new(Expr::Literal(Literal::Bool(b)))
}

pub fn expr_int(i: i64) -> Rc<Expr> {
    Rc::new(Expr::Literal(Literal::Int(i)))
}

pub fn expr_float(f: f64) -> Rc<Expr> {
    Rc::new(Expr::Literal(Literal::Float(f)))
}

pub fn expr_str(s: &str) -> Rc<Expr> {
    Rc::new(Expr::Literal(Literal::Str(s.to_owned())))
}

pub fn expr_var(s: &str) -> Rc<Expr> {
    Rc::new(Expr::Var(s.to_owned()))
}

pub fn expr_array(items: Vec<Rc<Expr>>, ty: Type) -> Rc<Expr> {
    Rc::new(Expr::Array {
        container: items,
        ty: Rc::new(ty),
    })
}

// For tests.
pub fn check_value_for_int(expected: i64, res: Rc<LQLValue>) -> bool {
    let literal = res.get_value().unwrap().as_literal().unwrap();
    match literal {
        Literal::Int(i) => expected == *i,
        _ => false,
    }
}

pub fn check_value_for_float(expected: f64, res: Rc<LQLValue>) -> bool {
    let literal = res.get_value().unwrap().as_literal().unwrap();
    match literal {
        Literal::Float(f) => expected == *f,
        _ => false,
    }
}

pub fn check_value_for_str(expected: &str, res: Rc<LQLValue>) -> bool {
    let literal = res.get_value().unwrap().as_literal().unwrap();
    match literal {
        Literal::Str(s) => expected == *s,
        _ => false,
    }
}

pub fn check_value_for_bool(expected: bool, res: Rc<LQLValue>) -> bool {
    let literal = res.get_value().unwrap().as_literal().unwrap();
    match literal {
        Literal::Bool(b) => expected == *b,
        _ => false,
    }
}
