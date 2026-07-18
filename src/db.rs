use anyhow::{Context, Result};
use dirs;
use rusqlite::Connection;
use std::path::PathBuf;

pub fn get_db_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Cannot find home directory")?;
    Ok(home.join(".local").join("share").join("opencode").join("opencode.db"))
}

pub fn connect() -> Result<Connection> {
    let path = get_db_path()?;
    if !path.exists() {
        anyhow::bail!("Database not found at: {}", path.display());
    }
    let conn = Connection::open(&path)
        .with_context(|| format!("Failed to open database at: {}", path.display()))?;
    Ok(conn)
}

pub fn list_tables(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
    )?;
    let all: Vec<String> = stmt.query_map([], |row| row.get(0))?.collect::<Result<Vec<_>, _>>()?;
    let tables = all.into_iter()
        .filter(|n| !n.starts_with("__") && !n.starts_with("sqlite"))
        .collect();
    Ok(tables)
}

pub fn table_info(conn: &Connection, table: &str) -> Result<Vec<(String, String, bool)>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
    let cols = stmt
        .query_map([], |row| {
            let name: String = row.get(1)?;
            let dtype: String = row.get(2)?;
            let notnull: bool = row.get(3)?;
            Ok((name, dtype, notnull))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cols)
}
