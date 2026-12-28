use std::io::Read;

use chrono::NaiveDate;
use csv::{ReaderBuilder, StringRecord};
use thiserror::Error;
use uuid::Uuid;

use crate::models::{instrument_settings::InstrumentSettings, table::Row, trade::{Outcome, Trade}};

#[derive(Debug, Error)]
pub enum CsvImportError {
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    #[error("Missing required column: {0}")]
    MissingColumn(String),

    #[error("Invalid data on row {row}: {message}")]
    InvalidRecord {
        row: usize,
        message: String,
    },
}

pub fn import_csv<R: Read>(reader: R) -> Result<Vec<Row>, CsvImportError> {
    let mut csv_reader = ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(reader);

    let headers = csv_reader.headers()?.clone();

    let date_col = find_column(&headers, "DATE")?;
    let trades_col = find_column(&headers, "TRADES")?;
    let outcome_col = find_column(&headers, "OUTCOME")?;
    let reward_col = find_column(&headers, "PTS REWARD")?;
    let risk_col = find_column(&headers, "PTS RISK")?;

    let mut rows = Vec::new();

    for (index, record) in csv_reader.records().enumerate() {
        let record = record?;
        let row_number = index + 2;

        let date = parse_date(
            get_field(&record, date_col, row_number)?
        ).map_err(|message| CsvImportError::InvalidRecord {
            row: row_number,
            message,
        })?;

        let trade_count: usize = get_field(
            &record,
            trades_col,
            row_number,
        )?
        .parse()
        .map_err(|_| CsvImportError::InvalidRecord {
            row: row_number,
            message: "Invalid trade count".to_string(),
        })?;

        if trade_count == 0 {
            rows.push(Row {
                date,
                trades: Vec::new(),
            });
            continue;
        }

        let outcomes = parse_outcomes(
            get_field(&record, outcome_col, row_number)?
        ).map_err(|message| CsvImportError::InvalidRecord {
            row: row_number,
            message,
        })?;

        let rewards = parse_numbers(
            get_field(&record, reward_col, row_number)?
        ).map_err(|message| CsvImportError::InvalidRecord {
            row: row_number,
            message,
        })?;

        let risks = parse_numbers(
            get_field(&record, risk_col, row_number)?
        ).map_err(|message| CsvImportError::InvalidRecord {
            row: row_number,
            message,
        })?;

        if outcomes.len() != trade_count
            || rewards.len() != trade_count
            || risks.len() != trade_count
        {
            return Err(CsvImportError::InvalidRecord {
                row: row_number,
                message: format!(
                    "Expected {} trades, but found {} outcomes, {} rewards and {} risks",
                    trade_count,
                    outcomes.len(),
                    rewards.len(),
                    risks.len()
                ),
            });
        }

        let trades = (0..trade_count)
            .map(|i| Trade {
                id: Uuid::new_v4(),
                outcome: outcomes[i].clone(),
                pts_reward: rewards[i],
                pts_risk: risks[i],
            })
            .collect();

        rows.push(Row {
            date,
            trades,
        });
    }

    rows.sort_by_key(|row| row.date);

    Ok(rows)
}

fn find_column(headers: &StringRecord, name: &str) -> Result<usize, CsvImportError> {
    headers
        .iter()
        .position(|header| normalize(header) == normalize(name))
        .ok_or_else(|| CsvImportError::MissingColumn(name.to_string()))
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_')
        .flat_map(char::to_uppercase)
        .collect()
}

fn get_field<'a>(record: &'a StringRecord, index: usize, row: usize) -> Result<&'a str, CsvImportError> {
    record
        .get(index)
        .ok_or_else(|| CsvImportError::InvalidRecord {
            row,
            message: format!("Missing value at column {}", index + 1),
        })
}

fn parse_date(value: &str) -> Result<NaiveDate, String> {
    let formats = [
        "%m-%d-%y",
        "%m-%d-%Y",
        "%Y-%m-%d",
    ];

    for format in formats {
        if let Ok(date) = NaiveDate::parse_from_str(value, format) {
            return Ok(date);
        }
    }

    Err(format!("Invalid date format: {}", value))
}

fn parse_outcomes(value: &str) -> Result<Vec<Outcome>, String> {
    value
        .split_whitespace()
        .map(|value| match value.to_uppercase().as_str() {
            "WIN" => Ok(Outcome::Win),
            "LOSS" => Ok(Outcome::Loss),
            _ => Err(format!("Unknown outcome: {}", value)),
        })
        .collect()
}

fn parse_numbers(value: &str) -> Result<Vec<f64>, String> {
    value
        .split_whitespace()
        .map(|value| {
            value
                .parse::<f64>()
                .map_err(|_| format!("Invalid number: {}", value))
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct CsvImportDraft {
    pub name: String,
    pub description: String,
    pub rows: Vec<Row>,
    pub instrument: InstrumentSettings,
}