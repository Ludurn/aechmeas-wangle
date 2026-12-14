use rusqlite::{Connection, Result};

pub struct Component {
    pub id: i64,
    pub label: String,
    pub description: String,
    pub its_type: String,
}

pub struct PageComponent {
    pub id: i64,
    pub id_page: i64,
    pub id_component: i64,
    pub name: String,
    pub description: String,
    pub value: String,
    pub toggle: bool,
    pub position: u16,
}

pub fn get_all_default(connection: &Connection) -> Result<Vec<Component>> {
    let mut stmt = connection.prepare("SELECT * FROM component")?;

    let rows = stmt.query_map([], |row| {
        Ok(Component {
            id: row.get(0)?,
            label: row.get(1)?,
            description: row.get(2)?,
            its_type: row.get(3)?,
        })
    })?;

    rows.collect()
}
