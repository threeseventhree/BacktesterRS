use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{instrument_settings::InstrumentSettings, table::StrategyTable};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Strategy {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: NaiveDate,
    pub table: StrategyTable,
    pub instrument: InstrumentSettings,
}

