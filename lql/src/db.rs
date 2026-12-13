use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::{collections::HashMap, rc::Rc};

use crate::types::{Column, Literal, Type, Value};

pub struct RowView<'a> {
    columns: &'a [Column],
    values: &'a [Rc<Value>],
}

impl<'a> RowView<'a> {
    pub fn get(&self, name: &str) -> Rc<Value> {
        let i = self
            .columns
            .iter()
            .position(|c| c.name == name)
            .unwrap_or_else(|| panic!("no column {}", name));
        self.values[i].clone()
    }
}

#[derive(Debug)]
pub struct Table {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Rc<Value>>>,
    indexes: HashMap<String, Vec<usize>>,
}

impl Table {
    fn col_index(&self, name: &str) -> Result<usize, String> {
        self.columns
            .iter()
            .position(|c| c.name == name)
            .ok_or_else(|| format!("no such column {}", name))
    }

    fn rebuild_indexes(&mut self) {
        let names: Vec<String> = self.indexes.keys().cloned().collect();
        for name in names {
            let idx = self.col_index(&name).unwrap();
            let mut order: Vec<usize> = (0..self.rows.len()).collect();
            order.sort_by(|a, b| {
                self.rows[*a][idx]
                    .partial_cmp(&self.rows[*b][idx])
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            self.indexes.insert(name, order);
        }
    }
}

#[derive(Debug)]
pub struct SearchResult {
    pub rows: Vec<Vec<Rc<Value>>>, // i.e. a Vec of an LQL Array
    pub scanned: usize,
    pub exhausted: bool,
}

impl Display for SearchResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.rows {
            // Non-trailing comma separator code from: https://stackoverflow.com/a/37374330
            let mut sep = "";
            for val in row {
                f.write_str(sep)?;
                write!(f, "{}, ", val)?;
                sep = ", ";
            }
            writeln!(f)?;
        }

        write!(f, "{} rows scanned. ", self.scanned)?;
        if self.exhausted {
            writeln!(f, "Table exhausted.")?;
        } else {
            writeln!(f, "Table not exhausted.")?;
        }

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct Db {
    tables: HashMap<String, Table>,
}

impl Db {
    pub fn new() -> Self {
        Db {
            tables: HashMap::new(),
        }
    }

    pub fn create(&mut self, name: &str, columns: Vec<Column>) -> Result<(), String> {
        if self.tables.contains_key(name) {
            return Err(format!("table {} already exists", name));
        }
        self.tables.insert(
            name.to_string(),
            Table {
                columns,
                rows: Vec::new(),
                indexes: HashMap::new(),
            },
        );
        Ok(())
    }

    pub fn insert(&mut self, name: &str, row: Vec<Rc<Value>>) -> Result<(), String> {
        let table = self
            .tables
            .get_mut(name)
            .ok_or_else(|| format!("no such table {}", name))?;
        if row.len() != table.columns.len() {
            return Err(format!(
                "table {} has {} columns but received {} values",
                name,
                table.columns.len(),
                row.len()
            ));
        }
        for (col, val) in table.columns.iter().zip(row.iter()) {
            if col.ty != val.get_type() {
                return Err(format!(
                    "column {} expects {:?} but received {:?}",
                    col.name,
                    col.ty,
                    val.get_type()
                ));
            }
        }
        for (i, col) in table.columns.iter().enumerate() {
            if col.primary && table.rows.iter().any(|r| r[i] == row[i]) {
                return Err(format!("duplicate primary key in column {}", col.name));
            }
        }
        table.rows.push(row);
        table.rebuild_indexes();
        Ok(())
    }

    pub fn index(&mut self, name: &str, column: &str) -> Result<(), String> {
        let table = self
            .tables
            .get_mut(name)
            .ok_or_else(|| format!("no such table {}", name))?;
        table.col_index(column)?;
        table.indexes.insert(column.to_string(), Vec::new());
        table.rebuild_indexes();
        Ok(())
    }

    pub fn search(
        &self,
        name: &str,                      // Table name
        hint: Option<(&str, Rc<Value>)>, // (column name, value)
        limit: Option<usize>,            // max number of rows to read
        pred: &dyn Fn(&RowView) -> bool, // filter predicate
    ) -> Result<SearchResult, String> {
        let table = self
            .tables
            .get(name)
            .ok_or_else(|| format!("no such table {}", name))?;

        let candidates: Vec<usize> = match &hint {
            Some((col, val)) if table.indexes.contains_key(*col) => {
                let order = &table.indexes[*col];
                let idx = table.col_index(col)?;
                let lo = order.partition_point(|&p| table.rows[p][idx].as_ref() < val);
                let hi = order.partition_point(|&p| table.rows[p][idx].as_ref() <= val);
                let mut found: Vec<usize> = order[lo..hi].to_vec();
                found.sort();
                found
            }
            _ => (0..table.rows.len()).collect(),
        };

        let mut rows = Vec::new();
        let mut scanned = 0;
        let mut exhausted = true;
        for &pos in &candidates {
            if let Some(l) = limit
                && scanned >= l
            {
                exhausted = false;
                break;
            }
            scanned += 1;
            let view = RowView {
                columns: &table.columns,
                values: &table.rows[pos],
            };
            if pred(&view) {
                rows.push(table.rows[pos].clone());
            }
        }
        Ok(SearchResult {
            rows,
            scanned,
            exhausted,
        })
    }

    pub fn update(
        &mut self,
        name: &str,
        assignments: Vec<(String, Rc<Value>)>,
        pred: &dyn Fn(&RowView) -> bool,
    ) -> Result<usize, String> {
        let table = self
            .tables
            .get_mut(name)
            .ok_or_else(|| format!("no such table {}", name))?;

        let mut targets = Vec::new();
        for (pos, row) in table.rows.iter().enumerate() {
            let view = RowView {
                columns: &table.columns,
                values: row,
            };
            if pred(&view) {
                targets.push(pos);
            }
        }

        let mut resolved = Vec::new();
        for (col, val) in &assignments {
            let i = table.col_index(col)?;
            if table.columns[i].ty != val.get_type() {
                return Err(format!(
                    "column {} expects {:?} but got {:?}",
                    col,
                    table.columns[i].ty,
                    val.get_type()
                ));
            }
            resolved.push((i, val.clone()));
        }

        for (i, val) in &resolved {
            if table.columns[*i].primary {
                if targets.len() > 1 {
                    return Err("update would give several rows the same primary key".to_string());
                }
                let clash = table
                    .rows
                    .iter()
                    .enumerate()
                    .any(|(pos, r)| !targets.contains(&pos) && r[*i].as_ref() == val.as_ref());
                if clash {
                    return Err(format!(
                        "duplicate primary key in column {}",
                        table.columns[*i].name
                    ));
                }
            }
        }

        for pos in &targets {
            for (i, val) in &resolved {
                table.rows[*pos][*i] = val.clone();
            }
        }
        table.rebuild_indexes();
        Ok(targets.len())
    }

    pub fn delete(&mut self, name: &str, pred: &dyn Fn(&RowView) -> bool) -> Result<usize, String> {
        let table = self
            .tables
            .get_mut(name)
            .ok_or_else(|| format!("no such table {}", name))?;
        let before = table.rows.len();
        let columns = &table.columns;
        table.rows.retain(|row| {
            !pred(&RowView {
                columns,
                values: row,
            })
        });
        let removed = before - table.rows.len();
        table.rebuild_indexes();
        Ok(removed)
    }

    pub fn save(&self, dir: &str) -> Result<usize, String> {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {}", dir, e))?;
        for (name, table) in &self.tables {
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return Err(format!("table name {} cannot be used as a file name", name));
            }
            let mut text = String::new();
            let columns: Vec<String> = table
                .columns
                .iter()
                .map(|c| format!("{}:{:?}:{}", c.name, c.ty, if c.primary { 1 } else { 0 }))
                .collect();
            println!(">>> columns: {:?}", columns);
            text.push_str(&columns.join("\t"));
            text.push('\n');
            let mut indexed: Vec<&str> = table.indexes.keys().map(|k| k.as_str()).collect();
            indexed.sort();
            text.push_str(&indexed.join("\t"));
            text.push('\n');
            for row in &table.rows {
                let fields: Vec<String> = row.iter().map(|arg0: &Rc<Value>| encode(arg0)).collect();
                text.push_str(&fields.join("\t"));
                text.push('\n');
            }
            let path = Path::new(dir).join(format!("{}.tbl", name));
            fs::write(&path, text)
                .map_err(|e| format!("cannot write {}: {}", path.display(), e))?;
        }
        Ok(self.tables.len())
    }

    pub fn load(&mut self, dir: &str) -> Result<usize, String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {}", dir, e))?;
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read {}: {}", dir, e))?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("tbl") {
                paths.push(path);
            }
        }
        paths.sort();
        let mut count = 0;
        for path in paths {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| format!("bad file name {}", path.display()))?
                .to_string();
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
            self.load_table(&name, &text)?;
            count += 1;
        }
        Ok(count)
    }

    fn load_table(&mut self, name: &str, text: &str) -> Result<(), String> {
        if self.tables.contains_key(name) {
            return Err(format!("table {} already exists", name));
        }
        let mut lines = text.lines();
        let header = lines
            .next()
            .ok_or_else(|| format!("table file {} is empty", name))?;
        let mut columns = Vec::new();
        for part in header.split('\t') {
            let pieces: Vec<&str> = part.split(':').collect();
            if pieces.len() != 3 {
                return Err(format!("bad column description {} in table {}", part, name));
            }
            columns.push(Column {
                name: pieces[0].to_string(),
                ty: parse_col_type(pieces[1])?,
                primary: pieces[2] == "1",
            });
        }
        let index_line = lines.next().unwrap_or("");
        let rows: Vec<&str> = lines.collect();
        self.create(name, columns)?;
        let result = self.fill_table(name, index_line, &rows);
        if result.is_err() {
            self.tables.remove(name);
        }
        result
    }

    fn fill_table(&mut self, name: &str, index_line: &str, rows: &[&str]) -> Result<(), String> {
        for (n, line) in rows.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let mut row = Vec::new();
            for field in line.split('\t') {
                let value = decode_field(field)
                    .map_err(|e| format!("table {} row {}: {}", name, n + 1, e))?;
                row.push(value);
            }
            self.insert(name, row)?;
        }
        for column in index_line.split('\t') {
            if !column.is_empty() {
                self.index(name, column)?;
            }
        }
        Ok(())
    }
}

fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            ',' => out.push_str("\\,"),
            '[' => out.push_str("\\["),
            ']' => out.push_str("\\]"),
            _ => out.push(c),
        }
    }
    out
}

fn encode(value: &Value) -> String {
    match value {
        Value::Literal(literal) => match literal {
            Literal::Int(n) => format!("i{}", n),
            Literal::Float(x) => format!("f{:?}", x),
            Literal::Str(s) => format!("s{}", escape(s)),
            Literal::Bool(b) => format!("b{}", b),
        },
        Value::Array {
            container: items,
            ty: _,
        } => {
            let parts: Vec<String> = items.iter().map(|arg0: &Rc<Value>| encode(arg0)).collect();
            format!("a[{}]", parts.join(",")) // TODO: Check that this still works with typed arrays.
        }
    }
}

fn read_plain(chars: &[char], pos: &mut usize) -> String {
    let mut out = String::new();
    while *pos < chars.len() && chars[*pos] != ',' && chars[*pos] != ']' {
        out.push(chars[*pos]);
        *pos += 1;
    }
    out
}

fn read_escaped(chars: &[char], pos: &mut usize) -> String {
    let mut out = String::new();
    while *pos < chars.len() && chars[*pos] != ',' && chars[*pos] != ']' {
        let c = chars[*pos];
        *pos += 1;
        if c == '\\' && *pos < chars.len() {
            let next = chars[*pos];
            *pos += 1;
            out.push(match next {
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                other => other,
            });
        } else {
            out.push(c);
        }
    }
    out
}

fn decode(chars: &[char], pos: &mut usize) -> Result<Rc<Value>, String> {
    if *pos >= chars.len() {
        return Err("empty value".to_string());
    }
    let tag = chars[*pos];
    *pos += 1;
    match tag {
        'i' => {
            let text = read_plain(chars, pos);
            text.parse::<i64>()
                .map(|i| Rc::new(Value::Literal(Literal::Int(i))))
                .map_err(|_| format!("bad integer {}", text))
        }
        'f' => {
            let text = read_plain(chars, pos);
            text.parse::<f64>()
                .map(|f| Rc::new(Value::Literal(Literal::Float(f))))
                .map_err(|_| format!("bad float {}", text))
        }
        'b' => {
            let text = read_plain(chars, pos);
            match text.as_str() {
                "true" => Ok(Rc::new(Value::Literal(Literal::Bool(true)))),
                "false" => Ok(Rc::new(Value::Literal(Literal::Bool(false)))),
                _ => Err(format!("bad bool {}", text)),
            }
        }
        's' => Ok(Rc::new(Value::Literal(Literal::Str(read_escaped(
            chars, pos,
        ))))),
        // FIX: This no longer works with typed Arrays.
        'a' => {
            if chars.get(*pos) != Some(&'[') {
                return Err("array must start with [".to_string());
            }
            *pos += 1;
            let mut items = Vec::new();
            if chars.get(*pos) == Some(&']') {
                *pos += 1;
                // return Ok(Rc::new(Value::Array {
                //     container: items,
                //     ty: todo!("decode the type"),
                // }));
                todo!("decode the type for Array");
            }
            loop {
                items.push(decode(chars, pos)?);
                match chars.get(*pos) {
                    Some(&',') => *pos += 1,
                    Some(&']') => {
                        *pos += 1;
                        break;
                    }
                    _ => return Err("array is not closed".to_string()),
                }
            }
            // Ok(Rc::new(Value::Array {
            //     container: items,
            //     ty: todo!("decode the type"),
            // }))
            todo!("decode the type for Array")
        }
        other => Err(format!("unknown value tag {}", other)),
    }
}

fn decode_field(text: &str) -> Result<Rc<Value>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    let value = decode(&chars, &mut pos)?;
    if pos != chars.len() {
        return Err(format!("unexpected text after value in {}", text));
    }
    Ok(value)
}

fn parse_col_type(text: &str) -> Result<Type, String> {
    match text {
        "Int" => Ok(Type::Int),
        "Float" => Ok(Type::Float),
        "Str" => Ok(Type::Str),
        "Bool" => Ok(Type::Bool),
        other => {
            if other.starts_with("Array(") {
                Ok(Type::Array(Rc::new(parse_col_type(
                    &text[6..text.len() - 1],
                )?)))
            } else {
                Err(format!("unknown column type {}", other))
            }
        }
    }
}

// pub fn run_ok<T>(result: Result<T, String>) -> T {
//     match result {
//         Ok(value) => value,
//         Err(message) => {
//             eprintln!("runtime error: {}", message);
//             std::process::exit(1);
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{val_bool, val_float, val_int, val_str};

    fn photo_db() -> Db {
        let mut db = Db::new();
        db.create(
            "Photo",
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
            ],
        )
        .unwrap();
        for (id, tag) in [(1, "cat"), (2, "dog"), (3, "cat"), (4, "bird"), (5, "cat")] {
            db.insert("Photo", vec![val_int(id), val_str(tag)]).unwrap();
        }
        db
    }

    fn is_cat(row: &RowView) -> bool {
        row.get("tag") == val_str("cat")
    }

    #[test]
    fn search_filters_rows() {
        let db = photo_db();
        let result = db.search("Photo", None, None, &is_cat).unwrap();
        assert_eq!(result.rows.len(), 3);
        assert_eq!(result.scanned, 5);
        assert!(result.exhausted);
    }

    #[test]
    fn duplicate_primary_key_rejected() {
        let mut db = photo_db();
        let row = vec![val_int(1), val_str("x")];
        assert!(db.insert("Photo", row).is_err());
    }

    #[test]
    fn wrong_type_rejected() {
        let mut db = photo_db();
        let row = vec![val_str("a"), val_str("b")];
        assert!(db.insert("Photo", row).is_err());
    }

    #[test]
    fn index_gives_same_rows_with_less_scanning() {
        let mut db = photo_db();
        let hint = Some(("tag", val_str("cat")));
        let plain = db.search("Photo", hint.clone(), None, &is_cat).unwrap();
        db.index("Photo", "tag").unwrap();
        let indexed = db.search("Photo", hint, None, &is_cat).unwrap();
        assert_eq!(plain.rows, indexed.rows);
        assert_eq!(plain.scanned, 5);
        assert_eq!(indexed.scanned, 3);
    }

    #[test]
    fn cost_limit_stops_early() {
        let db = photo_db();
        let result = db.search("Photo", None, Some(2), &is_cat).unwrap();
        assert_eq!(result.scanned, 2);
        assert!(!result.exhausted);
        assert_eq!(result.rows.len(), 1);
    }

    #[test]
    fn update_and_delete_report_counts() {
        let mut db = photo_db();
        let changed = db
            .update("Photo", vec![("tag".to_string(), val_str("lion"))], &is_cat)
            .unwrap();
        assert_eq!(changed, 3);
        let removed = db
            .delete("Photo", &|row: &RowView| row.get("tag") == val_str("lion"))
            .unwrap();
        assert_eq!(removed, 3);
        assert_eq!(
            db.search("Photo", None, None, &|_: &RowView| true)
                .unwrap()
                .rows
                .len(),
            2
        );
    }

    fn temp_dir(tag: &str) -> String {
        format!(
            "{}/lql_{}_{}",
            std::env::temp_dir().display(),
            tag,
            std::process::id()
        )
    }

    #[test]
    #[ignore]
    fn save_and_load_round_trip() {
        let dir = temp_dir("roundtrip");
        let _ = fs::remove_dir_all(&dir);
        let mut db = Db::new();
        db.create(
            "Note",
            vec![
                Column {
                    name: "id".to_string(),
                    ty: Type::Int,
                    primary: true,
                },
                Column {
                    name: "text".to_string(),
                    ty: Type::Str,
                    primary: false,
                },
                Column {
                    name: "score".to_string(),
                    ty: Type::Float,
                    primary: false,
                },
                Column {
                    name: "flag".to_string(),
                    ty: Type::Bool,
                    primary: false,
                },
                Column {
                    name: "vec".to_string(),
                    ty: Type::Array(Rc::new(Type::Float)),
                    primary: false,
                },
            ],
        )
        .unwrap();

        db.insert(
            "Note",
            vec![
                val_int(1),
                val_str("tab\there, [x]\nline \\ end"),
                val_float(0.5),
                val_bool(true),
                // WARN: This Array is an invalid expression b/c it contains mixed items.
                Value::Array {
                    container: vec![
                        val_float(1.0),
                        val_str("a,b]"),
                        Value::Array {
                            container: vec![val_int(2)],
                            ty: Rc::new(Type::Int),
                        }
                        .into(),
                    ],
                    ty: Rc::new(Type::Float),
                }
                .into(),
            ],
        )
        .unwrap_err();

        db.insert(
            "Note",
            vec![
                val_int(2),
                val_str(&String::new()),
                val_float(-1e-7),
                val_bool(false),
                Value::Array {
                    container: vec![],
                    ty: Rc::new(Type::Float),
                }
                .into(),
            ],
        )
        .unwrap();

        db.index("Note", "id").unwrap();
        assert_eq!(db.save(&dir).unwrap(), 1);

        let mut loaded = Db::new();
        assert_eq!(loaded.load(&dir).unwrap(), 1);
        let everything = |_: &RowView| true;
        let before = db.search("Note", None, None, &everything).unwrap();
        let after = loaded.search("Note", None, None, &everything).unwrap();
        assert_eq!(before.rows, after.rows);

        let hint = Some(("id", val_int(2)));
        let found = loaded
            .search("Note", hint, None, &|row: &RowView| {
                row.get("id") == val_int(2)
            })
            .unwrap();
        assert_eq!(found.rows.len(), 1);
        assert_eq!(found.scanned, 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn load_refuses_existing_table() {
        let dir = temp_dir("existing");
        let _ = fs::remove_dir_all(&dir);
        let db = photo_db();
        db.save(&dir).unwrap();
        let mut again = photo_db();
        assert!(again.load(&dir).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn load_rejects_corrupt_file() {
        let dir = temp_dir("corrupt");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(format!("{}/Bad.tbl", dir), "id:Int:1\n\nixyz\n").unwrap();
        let mut db = Db::new();
        assert!(db.load(&dir).is_err());
        assert!(db.search("Bad", None, None, &|_: &RowView| true).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
