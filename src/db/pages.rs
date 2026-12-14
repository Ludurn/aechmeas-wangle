use rusqlite::{Connection, Result};

pub struct Page {
    pub id: i64,
    pub id_model: i64,
    pub title: String,
    pub description: String,
}

pub fn get_all(connection: &Connection) -> Result<Vec<Page>> {
    let mut stmt = connection.prepare("SELECT * FROM page")?;

    let rows = stmt.query_map([], |row| {
        Ok(Page {
            id: row.get(0)?,
            id_model: row.get(1)?,
            title: row.get(2)?,
            description: row.get(3)?,
        })
    })?;

    rows.collect()
}

impl Page {
    pub fn new() -> Self {
        Page {
            id: 0,
            id_model: 0,
            title: String::new(),
            description: String::new(),
        }
    }
}
