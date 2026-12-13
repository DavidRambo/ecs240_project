use crate::ast::{BinOp, CompOp, Program};
use crate::types::{Column, Command, Expr, Literal, Stmt, Type};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Checker {
    tables: HashMap<String, Vec<Column>>,
    vars: HashMap<String, Type>,
}

pub fn check<'a>(program: &Program<'a>) -> Result<(), Vec<String>> {
    let mut c = Checker {
        tables: HashMap::new(),
        vars: HashMap::new(),
    };
    let mut errs = Vec::new();

    for prog in &program.statements {
        if let Err(msg) = c.check_stmt(prog.as_ref()) {
            errs.push(msg);
        };
    }

    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

impl Checker {
    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Let { ty, name, value } => {
                let actual = self.type_of(value)?;
                let bound_ty = match ty {
                    Some(declared) => {
                        if actual != *declared {
                            return Err(format!(
                                "Let {}: declared {} but value is {}",
                                name, declared, actual
                            ));
                        }
                        declared.clone()
                    }
                    None => actual,
                };
                self.vars.insert(name.clone(), bound_ty);
                Ok(())
            }
            Stmt::Command(cmd) => self.check_command(cmd),
        }
    }

    fn check_command(&mut self, cmd: &Command) -> Result<(), String> {
        match cmd {
            Command::Create { table, fields } => {
                if self.tables.contains_key(table) {
                    return Err(format!("Create: table {} already declared", table));
                }
                // check no duplicate column names, at most one primary key
                let mut seen = HashMap::new();
                let mut primary_count = 0;
                for col in fields {
                    if seen.contains_key(&col.name) {
                        return Err(format!("Create {}: duplicate column {}", table, col.name));
                    }
                    seen.insert(col.name.clone(), ());
                    if col.primary {
                        primary_count += 1;
                    }
                }
                if primary_count > 1 {
                    return Err(format!("Create {}: more than one primary key", table));
                }
                self.tables.insert(table.clone(), fields.clone());
                Ok(())
            }

            Command::Insert { table, rows } => {
                let cols = self
                    .tables
                    .get(table)
                    .ok_or_else(|| format!("Insert: table {} not declared", table))?
                    .clone();

                for (row_idx, row) in rows.iter().enumerate() {
                    if row.len() != cols.len() {
                        return Err(format!(
                            "Insert {} row {}: expected {} values but got {}",
                            table,
                            row_idx + 1,
                            cols.len(),
                            row.len()
                        ));
                    }
                    for (col, val) in cols.iter().zip(row.iter()) {
                        let actual = self.type_of(val)?;
                        if actual != col.ty {
                            return Err(format!(
                                "Insert {} row {}: column {} expects {} but got {}",
                                table,
                                row_idx + 1,
                                col.name,
                                col.ty,
                                actual
                            ));
                        }
                    }
                }
                Ok(())
            }
            Command::Index { table, column } => {
                let cols = self
                    .tables
                    .get(table)
                    .ok_or_else(|| format!("Index: table {} not declared", table))?;
                if !cols.iter().any(|c| &c.name == column) {
                    return Err(format!("Index {}: column {} not in table", table, column));
                }
                Ok(())
            }

            Command::Search {
                table,
                hint,
                filter,
                cost_limit: _,
            } => {
                let cols = self
                    .tables
                    .get(*table)
                    .ok_or_else(|| format!("Search: table {} not declared", table))?
                    .clone();

                if let Some((col_name, val)) = hint {
                    let col = cols.iter().find(|c| &c.name == col_name).ok_or_else(|| {
                        format!("Search {}: hint column {} not in table", table, col_name)
                    })?;
                    if val.get_type() != col.ty {
                        return Err(format!(
                            "Search {}: hint column {} expects {} but got {}",
                            table,
                            col_name,
                            col.ty,
                            val.get_type()
                        ));
                    }
                }

                if let Some(f) = filter {
                    let col = cols.iter().find(|c| c.name == f.col_name).ok_or_else(|| {
                        format!(
                            "Search {}: filter column {} not in table",
                            table, f.col_name
                        )
                    })?;
                    if f.target.get_type() != col.ty {
                        return Err(format!(
                            "Search {}: filter column {} expects {} but target is {}",
                            table,
                            f.col_name,
                            col.ty,
                            f.target.get_type()
                        ));
                    }
                    // check comp_op is valid for the column type
                    match f.comp_op {
                        CompOp::And | CompOp::Or => {
                            if col.ty != Type::Bool {
                                return Err(format!(
                                    "Search {}: And/Or filter needs Bool column, got {}",
                                    table, col.ty
                                ));
                            }
                        }
                        CompOp::Lt | CompOp::Gt | CompOp::Le | CompOp::Ge => {
                            if col.ty == Type::Bool {
                                return Err(format!(
                                    "Search {}: ordering filter not valid on Bool column",
                                    table
                                ));
                            }
                        }
                        CompOp::Eq | CompOp::Ne => {}
                    }
                }

                Ok(())
            }
        }
    }

    fn type_of(&self, expr: &Expr) -> Result<Type, String> {
        match expr {
            Expr::Literal(Literal::Int(_)) => Ok(Type::Int),
            Expr::Literal(Literal::Float(_)) => Ok(Type::Float),
            Expr::Literal(Literal::Str(_)) => Ok(Type::Str),
            Expr::Literal(Literal::Bool(_)) => Ok(Type::Bool),
            Expr::Var(name) => self
                .vars
                .get(name)
                .cloned()
                .ok_or_else(|| format!("unknown variable {}", name)),
            Expr::Array { container, ty } => {
                for item in container {
                    let item_ty = self.type_of(item)?;
                    if item_ty != **ty {
                        return Err(format!(
                            "Array element type {} does not match declared {}",
                            item_ty, ty
                        ));
                    }
                }
                Ok(Type::Array(Rc::clone(ty)))
            }
            Expr::Binary { op, left, right } => {
                let lt = self.type_of(left)?;
                let rt = self.type_of(right)?;
                match op {
                    BinOp::MathOp(_) => match (&lt, &rt) {
                        (Type::Int, Type::Int) => Ok(Type::Int),
                        (Type::Float, Type::Float) => Ok(Type::Float),
                        _ => Err(format!(
                            "math op expects same numeric types, got {} and {}",
                            lt, rt
                        )),
                    },
                    BinOp::CompOp(CompOp::And) | BinOp::CompOp(CompOp::Or) => {
                        if lt == Type::Bool && rt == Type::Bool {
                            Ok(Type::Bool)
                        } else {
                            Err(format!("And/Or expects Bool, got {} and {}", lt, rt))
                        }
                    }
                    BinOp::CompOp(_) => {
                        if lt == rt {
                            Ok(Type::Bool)
                        } else {
                            Err(format!(
                                "comparison expects same types, got {} and {}",
                                lt, rt
                            ))
                        }
                    }
                }
            }
            Expr::Unary { op: _, right } => {
                let operand_ty = self.type_of(right)?;
                if operand_ty != Type::Bool {
                    return Err(format!("Unary ! expects Bool, got {}", operand_ty));
                }
                Ok(Type::Bool)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{BinOp, CompOp, MathOp, build};
    use crate::types::{Column, Filter, Literal};
    use crate::utils::{expr_bool, expr_float, expr_int, expr_str, val_int, val_str};
    use std::rc::Rc;

    fn prog<'a>(stmts: Vec<Stmt<'a>>) -> Program<'a> {
        Program {
            statements: stmts.into_iter().map(|s| Rc::new(s)).collect(),
        }
    }

    fn photo_cols() -> Vec<Column> {
        vec![
            Column {
                name: "id".to_string(),
                ty: Type::Int,
                primary: true,
            },
            Column {
                name: "tag".to_string(),
                ty: Type::Str,
                primary: false,
            },
            Column {
                name: "score".to_string(),
                ty: Type::Float,
                primary: false,
            },
        ]
    }

    // ---- Create ----

    #[test]
    fn create_ok() {
        let p = prog(vec![build::create("Photo", photo_cols())]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn create_duplicate_table_rejected() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::create("Photo", photo_cols()),
        ]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn create_duplicate_column_rejected() {
        let cols = vec![
            Column {
                name: "id".to_string(),
                ty: Type::Int,
                primary: true,
            },
            Column {
                name: "id".to_string(),
                ty: Type::Str,
                primary: false,
            },
        ];
        let p = prog(vec![build::create("X", cols)]);
        assert!(check(&p).is_err());
    }

    // ---- Insert ----

    #[test]
    fn insert_ok() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::insert(
                "Photo",
                vec![vec![expr_int(1), expr_str("cat"), expr_float(0.9)]],
            ),
        ]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn insert_unknown_table_rejected() {
        let p = prog(vec![build::insert("NoSuch", vec![vec![expr_int(1)]])]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn insert_wrong_arity_rejected() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::insert("Photo", vec![vec![expr_int(1)]]),
        ]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn insert_wrong_type_rejected() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::insert(
                "Photo",
                vec![vec![expr_str("one"), expr_str("cat"), expr_float(0.9)]],
            ),
        ]);
        assert!(check(&p).is_err());
    }

    // ---- Index ----

    #[test]
    fn index_ok() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::index("Photo", "tag"),
        ]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn index_unknown_table_rejected() {
        let p = prog(vec![build::index("NoSuch", "x")]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn index_unknown_column_rejected() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::index("Photo", "nope"),
        ]);
        assert!(check(&p).is_err());
    }

    // ---- Search ----

    #[test]
    fn search_no_filter_ok() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::search("Photo", None, None, None),
        ]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn search_unknown_table_rejected() {
        let p = prog(vec![build::search("NoSuch", None, None, None)]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn search_good_filter_ok() {
        let filter = Rc::new(Filter {
            col_name: "tag".to_string(),
            comp_op: CompOp::Eq,
            target: val_str("cat"),
        });
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::search("Photo", None, Some(filter), Some(10)),
        ]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn search_unknown_filter_column_rejected() {
        let filter = Rc::new(Filter {
            col_name: "nope".to_string(),
            comp_op: CompOp::Eq,
            target: val_str("x"),
        });
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::search("Photo", None, Some(filter), None),
        ]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn search_filter_type_mismatch_rejected() {
        let filter = Rc::new(Filter {
            col_name: "tag".to_string(),
            comp_op: CompOp::Eq,
            target: val_int(5),
        });
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::search("Photo", None, Some(filter), None),
        ]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn search_hint_type_mismatch_rejected() {
        let p = prog(vec![
            build::create("Photo", photo_cols()),
            build::search("Photo", Some(("tag", val_int(5))), None, None),
        ]);
        assert!(check(&p).is_err());
    }

    // ---- Let ----

    #[test]
    fn let_annotated_ok() {
        let p = prog(vec![build::let_(
            Some(Type::Int),
            "x",
            Expr::Literal(Literal::Int(3)),
        )]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn let_annotated_mismatch_rejected() {
        let p = prog(vec![build::let_(
            Some(Type::Int),
            "x",
            Expr::Literal(Literal::Str("hi".to_string())),
        )]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn let_var_reference_ok() {
        let p = prog(vec![
            build::let_(Some(Type::Int), "x", Expr::Literal(Literal::Int(3))),
            build::let_(Some(Type::Int), "y", Expr::Var("x".to_string())),
        ]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn let_var_reference_type_mismatch_rejected() {
        let p = prog(vec![
            build::let_(Some(Type::Int), "x", Expr::Literal(Literal::Int(3))),
            build::let_(Some(Type::Str), "y", Expr::Var("x".to_string())),
        ]);
        assert!(check(&p).is_err());
    }

    // ---- Binary expressions ----

    #[test]
    fn math_int_int_ok() {
        let expr = Expr::Binary {
            op: BinOp::MathOp(MathOp::Add),
            left: expr_int(3),
            right: expr_int(4),
        };
        let p = prog(vec![build::let_(Some(Type::Int), "x", expr)]);
        assert!(check(&p).is_ok());
    }

    #[test]
    fn math_int_str_rejected() {
        let expr = Expr::Binary {
            op: BinOp::MathOp(MathOp::Add),
            left: expr_int(3),
            right: expr_str("hi"),
        };
        let p = prog(vec![build::let_(Some(Type::Int), "x", expr)]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn and_int_bool_rejected() {
        let expr = Expr::Binary {
            op: BinOp::CompOp(CompOp::And),
            left: expr_int(5),
            right: expr_bool(true),
        };
        let p = prog(vec![build::let_(Some(Type::Bool), "b", expr)]);
        assert!(check(&p).is_err());
    }

    #[test]
    fn comparison_mismatched_types_rejected() {
        let expr = Expr::Binary {
            op: BinOp::CompOp(CompOp::Lt),
            left: expr_int(3),
            right: expr_str("x"),
        };
        let p = prog(vec![build::let_(Some(Type::Bool), "b", expr)]);
        assert!(check(&p).is_err());
    }
}
