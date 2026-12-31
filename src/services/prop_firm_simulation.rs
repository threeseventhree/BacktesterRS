use rand::Rng;

use crate::models::{
    instrument_settings::InstrumentSettings,
    prop_firm::{
        ChallengeConfig,
        DrawdownType,
        FailureReason,
        SimulationOutcome,
        SimulationPath,
        SimulationResult,
    },
    table::StrategyTable,
    trade::Outcome,
};

#[derive(Debug)]
pub enum SimulationError {
    InvalidConfiguration(String),
    NoHistoricalTrades,
}

struct HistoricalDay {
    trade_pnls: Vec<f64>,
}

pub fn simulate_prop_firm(table: &StrategyTable, instrument: &InstrumentSettings, config: &ChallengeConfig) -> Result<SimulationResult, SimulationError> {
    validate_config(config, instrument)?;

    let multiplier = instrument.value_per_point();

    let historical_days: Vec<HistoricalDay> = table.rows
        .iter()
        .filter(|row| !row.trades.is_empty())
        .map(|row| HistoricalDay {
            trade_pnls: row.trades.iter().map(|trade| {
                let points = match trade.outcome {
                    Outcome::Win => trade.pts_reward,
                    Outcome::Loss => -trade.pts_risk,
                };

                points * multiplier - config.fee_per_trade
            }).collect(),
        })
        .collect();

    if historical_days.is_empty() {
        return Err(SimulationError::NoHistoricalTrades);
    }

    let mut rng = rand::thread_rng();

    let mut passed = 0;
    let mut failed = 0;
    let mut timed_out = 0;

    let mut pass_days = Vec::new();

    let mut max_drawdown_failures = 0;
    let mut daily_loss_failures = 0;

    let mut sample_paths = Vec::new();

    for simulation_index in 0..config.simulations {
        let mut balance = config.starting_balance;
        let mut peak_balance = balance;

        let mut trading_days = 0;
        let mut daily_balances = vec![balance];

        let mut outcome = SimulationOutcome::TimedOut;

        for _ in 0..config.max_trading_days {
            let day_index = rng.gen_range(0..historical_days.len());
            let day = &historical_days[day_index];

            trading_days += 1;

            let day_start_balance = balance;
            let mut daily_pnl = 0.0;

            for trade_pnl in &day.trade_pnls {
                balance += trade_pnl;
                daily_pnl += trade_pnl;

                if config.drawdown_type == DrawdownType::IntradayTrailing {
                    peak_balance = peak_balance.max(balance);

                    if balance <= peak_balance - config.max_drawdown {
                        outcome = SimulationOutcome::Failed(
                            FailureReason::MaxDrawdown,
                        );
                        break;
                    }
                }
            }

            if matches!(outcome, SimulationOutcome::Failed(_)) {
                break;
            }

            if let Some(limit) = config.daily_loss_limit {
                if daily_pnl <= -limit {
                    outcome = SimulationOutcome::Failed(
                        FailureReason::DailyLossLimit,
                    );
                    break;
                }
            }

            match config.drawdown_type {
                DrawdownType::Static => {
                    if balance <= config.starting_balance - config.max_drawdown {
                        outcome = SimulationOutcome::Failed(
                            FailureReason::MaxDrawdown,
                        );
                        break;
                    }
                }

                DrawdownType::EndOfDayTrailing => {
                    if balance <= peak_balance - config.max_drawdown {
                        outcome = SimulationOutcome::Failed(
                            FailureReason::MaxDrawdown,
                        );
                        break;
                    }

                    peak_balance = peak_balance.max(balance);
                }

                DrawdownType::IntradayTrailing => {}
            }

            daily_balances.push(balance);

            if trading_days >= config.min_trading_days
                && balance >= config.starting_balance + config.profit_target
            {
                outcome = SimulationOutcome::Passed;
                break;
            }

            let _ = day_start_balance;
        }

        match outcome {
            SimulationOutcome::Passed => {
                passed += 1;
                pass_days.push(trading_days);
            }

            SimulationOutcome::Failed(reason) => {
                failed += 1;

                match reason {
                    FailureReason::MaxDrawdown => max_drawdown_failures += 1,
                    FailureReason::DailyLossLimit => daily_loss_failures += 1,
                    FailureReason::Timeout => {}
                }
            }

            SimulationOutcome::TimedOut => {
                timed_out += 1;
                outcome = SimulationOutcome::TimedOut;
            }
        }

        if simulation_index < 100 {
            sample_paths.push(SimulationPath {
                daily_balances,
                outcome,
                trading_days,
            });
        }
    }

    let total = config.simulations as f64;

    pass_days.sort_unstable();

    let average_days_to_pass = if pass_days.is_empty() {
        None
    } else {
        Some(
            pass_days.iter().sum::<usize>() as f64
                / pass_days.len() as f64
        )
    };

    let median_days_to_pass = if pass_days.is_empty() {
        None
    } else {
        let middle = pass_days.len() / 2;

        Some(if pass_days.len() % 2 == 0 {
            (pass_days[middle - 1] + pass_days[middle]) as f64 / 2.0
        } else {
            pass_days[middle] as f64
        })
    };

    Ok(SimulationResult {
        total_simulations: config.simulations,
        passed,
        failed,
        timed_out,

        pass_rate: passed as f64 / total * 100.0,
        fail_rate: failed as f64 / total * 100.0,
        timeout_rate: timed_out as f64 / total * 100.0,

        average_days_to_pass,
        median_days_to_pass,

        failure_reasons: vec![
            (FailureReason::MaxDrawdown, max_drawdown_failures),
            (FailureReason::DailyLossLimit, daily_loss_failures),
        ],

        sample_paths,
    })
}

fn validate_config(config: &ChallengeConfig, instrument: &InstrumentSettings) -> Result<(), SimulationError> {
    if !instrument.is_valid() {
        return Err(SimulationError::InvalidConfiguration(
            "Invalid instrument settings.".to_string(),
        ));
    }

    if config.starting_balance <= 0.0
        || !config.starting_balance.is_finite()
    {
        return Err(SimulationError::InvalidConfiguration(
            "Starting balance must be positive.".to_string(),
        ));
    }

    if config.profit_target <= 0.0
        || !config.profit_target.is_finite()
    {
        return Err(SimulationError::InvalidConfiguration(
            "Profit target must be positive.".to_string(),
        ));
    }

    if config.max_drawdown <= 0.0
        || !config.max_drawdown.is_finite()
    {
        return Err(SimulationError::InvalidConfiguration(
            "Maximum drawdown must be positive.".to_string(),
        ));
    }

    if config.simulations == 0 {
        return Err(SimulationError::InvalidConfiguration(
            "Simulation count must be greater than zero.".to_string(),
        ));
    }

    if config.max_trading_days == 0
        || config.min_trading_days > config.max_trading_days
    {
        return Err(SimulationError::InvalidConfiguration(
            "Invalid trading day limits.".to_string(),
        ));
    }

    if !config.fee_per_trade.is_finite() || config.fee_per_trade < 0.0 {
        return Err(SimulationError::InvalidConfiguration(
            "Fee per trade cannot be negative.".to_string(),
        ));
    }

    if let Some(limit) = config.daily_loss_limit {
        if !limit.is_finite() || limit <= 0.0 {
            return Err(SimulationError::InvalidConfiguration(
                "Daily loss limit must be positive.".to_string(),
            ));
        }
    }

    Ok(())
}