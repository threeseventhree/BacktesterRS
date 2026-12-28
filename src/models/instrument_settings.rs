use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstrumentSettings {
    pub symbol: String,
    pub point_value: f64,
    pub currency: String,
    pub quantity: f64,
}

impl Default for InstrumentSettings {
    fn default() -> Self {
        Self {
            symbol: "ES".to_string(),
            point_value: 50.0,
            currency: "USD".to_string(),
            quantity: 1.0,
        }
    }
}

impl InstrumentSettings {
    pub fn value_per_point(&self) -> f64 {
        self.point_value * self.quantity
    }

    pub fn is_valid(&self) -> bool {
        !self.symbol.trim().is_empty()
            && self.point_value.is_finite()
            && self.point_value > 0.0
            && self.quantity.is_finite()
            && self.quantity > 0.0
            && !self.currency.trim().is_empty()
    }
}