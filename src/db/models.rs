use rusqlite::{Connection, Result};

pub struct Model {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn get_all(connection: &Connection) -> Result<Vec<Model>> {
    let mut stmt = connection.prepare("SELECT * FROM model")?;

    let rows = stmt.query_map([], |row| {
        Ok(Model {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })?;

    rows.collect()
}
