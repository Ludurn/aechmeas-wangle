use std::path::Path;

use rusqlite::Connection;

pub mod components;
mod connection;
mod migrations;
pub mod models;
pub mod pages;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn open(path: impl AsRef<Path>) -> Result<Connection> {
    initialize(connection::open(path)?)
}

pub fn open_in_memory() -> Result<Connection> {
    initialize(connection::open_in_memory()?)
}

fn initialize(mut connection: Connection) -> Result<Connection> {
    migrations::run(&mut connection)?;

    Ok(connection)
}
