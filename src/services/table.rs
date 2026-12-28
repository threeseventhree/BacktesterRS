use chrono::{Datelike, NaiveDate};

use crate::models::table::{Row, StrategyTable};

pub fn create_empty_table(
    start_year: i32,
    end_year: i32,
) -> Option<StrategyTable> {
    if start_year > end_year || start_year < 1900 || end_year > 2200 {
        return None;
    }

    let start_date = NaiveDate::from_ymd_opt(start_year, 1, 1)?;
    let end_date = NaiveDate::from_ymd_opt(end_year, 12, 31)?;

    let mut rows = Vec::new();
    let mut current_date = start_date;

    while current_date <= end_date {
        rows.push(Row {
            date: current_date,
            trades: Vec::new(),
        });

        current_date = current_date.succ_opt()?;
    }

    Some(StrategyTable {
        start_date,
        end_date,
        rows,
    })
}