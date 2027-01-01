
use std::fs;
use std::path::PathBuf;

use rusqlite::{params, Connection};
use crate::models::strategy::Strategy;

fn database_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut path = dirs::data_dir()
        .ok_or("Could not determine application data directory")?;

    path.push("BacktesterRS");
    fs::create_dir_all(&path)?;

    path.push("backtester.db");

    Ok(path)
}

fn connect() -> Result<Connection, Box<dyn std::error::Error>> {
    let path = database_path()?;
    let connection = Connection::open(path)?;

    connection.execute(
        "CREATE TABLE IF NOT EXISTS strategies (
            id TEXT PRIMARY KEY NOT NULL,
            data TEXT NOT NULL
        )",
        [],
    )?;

    Ok(connection)
}

pub fn load_strategies() -> Result<Vec<Strategy>, Box<dyn std::error::Error>> {
    let connection = connect()?;

    let mut statement = connection.prepare(
        "SELECT data FROM strategies ORDER BY rowid"
    )?;

    let strategies = statement.query_map([], |row| {
        let json: String = row.get(0)?;

        let strategy: Strategy = serde_json::from_str(&json)
            .map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?;

        Ok(strategy)
    })?;

    let mut result = Vec::new();

    for strategy in strategies {
        result.push(strategy?);
    }

    Ok(result)
}

pub fn save_strategy(
    strategy: &Strategy,
) -> Result<(), Box<dyn std::error::Error>> {
    let connection = connect()?;

    let json = serde_json::to_string(strategy)?;

    connection.execute(
        "INSERT INTO strategies (id, data)
         VALUES (?1, ?2)
         ON CONFLICT(id) DO UPDATE SET data = excluded.data",
        params![strategy.id.to_string(), json],
    )?;

    Ok(())
}
