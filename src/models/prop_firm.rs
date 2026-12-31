use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DrawdownType {
    Static,
    EndOfDayTrailing,
    IntradayTrailing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChallengeConfig {
    pub starting_balance: f64,
    pub profit_target: f64,
    pub max_drawdown: f64,
    pub drawdown_type: DrawdownType,
    pub daily_loss_limit: Option<f64>,
    pub min_trading_days: usize,
    pub max_trading_days: usize,
    pub simulations: usize,
    pub fee_per_trade: f64,
}

impl Default for ChallengeConfig {
    fn default() -> Self {
        Self {
            starting_balance: 50_000.0,
            profit_target: 3_000.0,
            max_drawdown: 2_000.0,
            drawdown_type: DrawdownType::EndOfDayTrailing,
            daily_loss_limit: Some(1_000.0),
            min_trading_days: 5,
            max_trading_days: 30,
            simulations: 10_000,
            fee_per_trade: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FailureReason {
    MaxDrawdown,
    DailyLossLimit,
    Timeout,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SimulationOutcome {
    Passed,
    Failed(FailureReason),
    TimedOut,
}

#[derive(Debug, Clone)]
pub struct SimulationPath {
    pub daily_balances: Vec<f64>,
    pub outcome: SimulationOutcome,
    pub trading_days: usize,
}

#[derive(Debug, Clone)]
pub struct SimulationResult {
    pub total_simulations: usize,
    pub passed: usize,
    pub failed: usize,
    pub timed_out: usize,
    pub pass_rate: f64,
    pub fail_rate: f64,
    pub timeout_rate: f64,
    pub average_days_to_pass: Option<f64>,
    pub median_days_to_pass: Option<f64>,
    pub failure_reasons: Vec<(FailureReason, usize)>,
    pub sample_paths: Vec<SimulationPath>,
}