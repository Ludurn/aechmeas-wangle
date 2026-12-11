use aechmeas_wangle::db;

#[test]
fn applies_migrations() {
    let connection = db::open_in_memory().expect("failed to open and migrate in-memory database");

    let models_table_exists: bool = connection
        .query_row(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM sqlite_schema
                WHERE type = 'table'
                  AND name = 'model'
            )
            "#,
            [],
            |row| row.get(0),
        )
        .expect("failed to inspect database schema");

    assert!(
        models_table_exists,
        "migration did not create the `model` table"
    );
}

#[test]
fn seeds_default_components() {
    let connection = db::open_in_memory().expect("failed to open and migrate in-memory database");

    let expected = ["textbox", "numericbox", "checkbox", "checklist", "slider"];

    let mut stmt = connection
        .prepare("SELECT cpt_type FROM component ORDER BY id_component")
        .unwrap();

    let actual: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(actual, expected);
}
