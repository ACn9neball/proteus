use rusqlite::{Connection, Result};

pub fn db_setup(data: &str) -> Result<()> {
    let c = Connection::open(data)?;

    c.execute(
        "CREATE TABLE IF NOT EXISTS accounts (
            id INTEGER PRIMARY KEY,
            username TEXT NOT NULL,
            password TEXT NOT NULL
        )",
        (),
    )?;

    c.execute(
        "CREATE TABLE IF NOT EXISTS passwords (
            id INTEGER PRIMARY KEY,
            address TEXT NOT NULL,
            username TEXT NOT NULL,
            password TEXT NOT NULL,
            unique_id INTEGER
        )",
        (),
    )?;

    Ok(())
}
