use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};

use crate::models::{
    instrument_settings::InstrumentSettings, table::StrategyTable, trade::Outcome,
};

#[derive(Debug, Clone, PartialEq)]
pub struct StrategyStats {
    pub total_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,

    pub win_rate: f64,
    pub loss_rate: f64,

    pub total_profit: f64,
    pub total_loss: f64,
    pub net_profit: f64,

    pub profit_factor: Option<f64>,
    pub expectancy: f64,

    pub average_win: f64,
    pub average_loss: f64,

    pub largest_win: f64,
    pub largest_loss: f64,

    pub max_drawdown: f64,
    pub max_drawdown_percent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonetaryStats {
    pub currency: String,

    pub total_profit: f64,
    pub total_loss: f64,
    pub net_profit: f64,

    pub expectancy: f64,

    pub average_win: f64,
    pub average_loss: f64,

    pub largest_win: f64,
    pub largest_loss: f64,

    pub max_drawdown: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EquityPoint {
    pub date: NaiveDate,
    pub trade_number: usize,
    pub equity: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DrawdownPoint {
    pub date: NaiveDate,
    pub trade_number: usize,
    pub drawdown: f64,
    pub drawdown_percent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonthlyPerformance {
    pub year: i32,
    pub month: u32,

    pub net_profit: f64,
    pub trades: usize,
    pub wins: usize,
    pub losses: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnalyticsResult {
    pub stats: StrategyStats,
    pub monetary_stats: MonetaryStats,

    pub equity_curve: Vec<EquityPoint>,
    pub drawdown_curve: Vec<DrawdownPoint>,

    pub monthly_performance: Vec<MonthlyPerformance>,
}

pub fn analyze_strategy(table: &StrategyTable,instrument: &InstrumentSettings) -> AnalyticsResult {
    let mut total_trades = 0;
    let mut winning_trades = 0;
    let mut losing_trades = 0;

    let mut total_profit: f64 = 0.0;
    let mut total_loss: f64 = 0.0;

    let mut largest_win: f64 = 0.0;
    let mut largest_loss: f64 = 0.0;

    let mut equity: f64 = 0.0;
    let mut peak: f64 = 0.0;

    let mut max_drawdown: f64 = 0.0;
    let mut max_drawdown_percent: Option<f64> = None;

    let mut equity_curve = Vec::new();
    let mut drawdown_curve = Vec::new();

    equity_curve.push(EquityPoint {
        date: table.start_date,
        trade_number: 0,
        equity: 0.0,
    });

    drawdown_curve.push(DrawdownPoint {
        date: table.start_date,
        trade_number: 0,
        drawdown: 0.0,
        drawdown_percent: Some(0.0),
    });


    for row in &table.rows {
        for trade in &row.trades {
            total_trades += 1;

            let pnl = match &trade.outcome {
                Outcome::Win => {
                    winning_trades += 1;

                    total_profit += trade.pts_reward;
                    largest_win = largest_win.max(trade.pts_reward);

                    trade.pts_reward
                }

                Outcome::Loss => {
                    losing_trades += 1;

                    total_loss += trade.pts_risk;
                    largest_loss = largest_loss.max(trade.pts_risk);

                    -trade.pts_risk
                }
            };

            equity += pnl;

            peak = peak.max(equity);

            let drawdown = equity - peak;

            let drawdown_percent = if peak > 0.0 {
                Some(drawdown / peak * 100.0)
            } else {
                None
            };

            max_drawdown = max_drawdown.max(drawdown.abs());

            if let Some(percent) = drawdown_percent {
                max_drawdown_percent = Some(
                    max_drawdown_percent
                        .unwrap_or(0.0)
                        .max(percent.abs())
                );
            }

            equity_curve.push(EquityPoint {
                date: row.date,
                trade_number: total_trades,
                equity,
            });

            drawdown_curve.push(DrawdownPoint {
                date: row.date,
                trade_number: total_trades,
                drawdown,
                drawdown_percent,
            });
        }
    }

    let win_rate = if total_trades > 0 {
        winning_trades as f64 / total_trades as f64 * 100.0
    } else {
        0.0
    };

    let loss_rate = if total_trades > 0 {
        losing_trades as f64 / total_trades as f64 * 100.0
    } else {
        0.0
    };

    let net_profit = total_profit - total_loss;

    let profit_factor = if total_loss > 0.0 {
        Some(total_profit / total_loss)
    } else {
        None
    };

    let expectancy = if total_trades > 0 {
        net_profit / total_trades as f64
    } else {
        0.0
    };

    let average_win = if winning_trades > 0 {
        total_profit / winning_trades as f64
    } else {
        0.0
    };

    let average_loss = if losing_trades > 0 {
        total_loss / losing_trades as f64
    } else {
        0.0
    };

    let stats = StrategyStats {
        total_trades,
        winning_trades,
        losing_trades,

        win_rate,
        loss_rate,

        total_profit,
        total_loss,
        net_profit,

        profit_factor,
        expectancy,

        average_win,
        average_loss,

        largest_win,
        largest_loss,

        max_drawdown,
        max_drawdown_percent,
    };

    let monthly_performance = calculate_monthly_performance(table);
    let multiplier = instrument.value_per_point();

    let monetary_stats = MonetaryStats {
        currency: instrument.currency.clone(),

        total_profit: stats.total_profit * multiplier,
        total_loss: stats.total_loss * multiplier,
        net_profit: stats.net_profit * multiplier,

        expectancy: stats.expectancy * multiplier,

        average_win: stats.average_win * multiplier,
        average_loss: stats.average_loss * multiplier,

        largest_win: stats.largest_win * multiplier,
        largest_loss: stats.largest_loss * multiplier,

        max_drawdown: stats.max_drawdown * multiplier,
    };

    AnalyticsResult {
        stats,
        monetary_stats,
        equity_curve,
        drawdown_curve,
        monthly_performance,
    }
}

fn calculate_monthly_performance(table: &StrategyTable) -> Vec<MonthlyPerformance> {
    let mut months: BTreeMap<(i32, u32), MonthlyPerformance> =
        BTreeMap::new();

    for row in &table.rows {
        let year = row.date.year();
        let month = row.date.month();

        let entry = months
            .entry((year, month))
            .or_insert(MonthlyPerformance {
                year,
                month,
                net_profit: 0.0,
                trades: 0,
                wins: 0,
                losses: 0,
            });

        for trade in &row.trades {
            entry.trades += 1;

            match &trade.outcome {
                Outcome::Win => {
                    entry.wins += 1;
                    entry.net_profit += trade.pts_reward;
                }

                Outcome::Loss => {
                    entry.losses += 1;
                    entry.net_profit -= trade.pts_risk;
                }
            }
        }
    }

    months.into_values().collect()
}