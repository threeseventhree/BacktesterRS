use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::models::trade::Trade;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Row {
    pub date: NaiveDate,
    pub trades: Vec<Trade>,
} impl Row {
    pub fn trade_count(&self) -> usize {
        self.trades.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StrategyTable {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub rows: Vec<Row>,
}