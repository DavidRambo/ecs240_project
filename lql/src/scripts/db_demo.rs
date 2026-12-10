use lql::db::{ColType, Column, Db, RowView, Value};

fn text(s: &str) -> Value {
    Value::Str(s.to_string())
}

fn main() {
    let mut database = Db::new();

    database
        .create(
            "Photo",
            vec![
                Column {
                    name: "id".to_string(),
                    ty: ColType::Int,
                    primary: true,
                },
                Column {
                    name: "tag".to_string(),
                    ty: ColType::Str,
                    primary: false,
                },
                Column {
                    name: "score".to_string(),
                    ty: ColType::Float,
                    primary: false,
                },
            ],
        )
        .unwrap();

    let data = [
        (1, "cat", 0.9),
        (2, "dog", 0.4),
        (3, "cat", 0.7),
        (4, "bird", 0.8),
        (5, "cat", 0.2),
    ];
    for (id, tag, score) in data {
        database
            .insert(
                "Photo",
                vec![Value::Int(id), text(tag), Value::Float(score)],
            )
            .unwrap();
    }

    let is_cat = |row: &RowView| row.get("tag") == text("cat");

    let all_cats = database.search("Photo", None, None, &is_cat).unwrap();
    println!(
        "1. cats: {} rows, looked at {}, finished: {}",
        all_cats.rows.len(),
        all_cats.scanned,
        all_cats.exhausted
    );

    let lazy = database.search("Photo", None, Some(2), &is_cat).unwrap();
    println!(
        "2. lazy limit 2: {} rows, looked at {}, finished: {}",
        lazy.rows.len(),
        lazy.scanned,
        lazy.exhausted
    );

    database.index("Photo", "tag").unwrap();
    let hint = Some(("tag", text("cat")));
    let fast = database.search("Photo", hint, None, &is_cat).unwrap();
    println!(
        "3. with index: {} rows, looked at {}",
        fast.rows.len(),
        fast.scanned
    );

    let duplicate = database.insert("Photo", vec![Value::Int(1), text("x"), Value::Float(0.0)]);
    println!("4. duplicate id: {:?}", duplicate);

    let wrong_type = database.insert("Photo", vec![text("six"), text("x"), Value::Float(0.0)]);
    println!("5. wrong type: {:?}", wrong_type);

    let changed = database
        .update(
            "Photo",
            vec![("tag".to_string(), text("lion"))],
            &|row: &RowView| row.get("score") > Value::Float(0.8),
        )
        .unwrap();
    println!("6. updated {} row", changed);

    let removed = database
        .delete("Photo", &|row: &RowView| {
            row.get("score") < Value::Float(0.3)
        })
        .unwrap();
    println!("7. deleted {} row", removed);

    let folder = std::env::temp_dir().join("lql_db_demo");
    let folder = folder.to_str().unwrap();
    database.save(folder).unwrap();
    println!("8. saved to {}", folder);

    let mut fresh = Db::new();
    fresh.load(folder).unwrap();
    let after = fresh
        .search("Photo", None, None, &|_: &RowView| true)
        .unwrap();
    println!("9. loaded back, {} rows:", after.rows.len());
    for row in &after.rows {
        println!("   {:?}", row);
    }
}
