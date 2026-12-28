use crate::models::{
    instrument_settings::InstrumentSettings,
    table::StrategyTable,
};

#[derive(Debug, Clone)]
pub struct StrategyDraft {
    pub name: String,
    pub description: String,
    pub table: StrategyTable,
    pub instrument: InstrumentSettings,
}