use dioxus::prelude::*;

use crate::models::strategy::Strategy;
use crate::models::table::StrategyTable;
use crate::services::analytics::AnalyticsResult;

use crate::components::charts::{
    equity_curve::EquityCurve,
    drawdown_curve::DrawdownCurve,
};

use crate::components::strategy_data::StrategyData;

use crate::components::prop_firm::prop_firm_tab::PropFirmTab;
#[component]
pub fn Dashboard(strategy: Option<Strategy>, analytics: Option<AnalyticsResult>, on_table_change: EventHandler<StrategyTable>) -> Element {
    let mut active_tab = use_signal(|| 0u8);

    let tab_style = "px-4 py-2 text-sm font-medium rounded-lg transition-colors";

    rsx! {
        div {
            class: "flex-1 min-h-screen bg-background p-8 overflow-y-auto",

            if let (Some(strategy), Some(analytics)) = (&strategy, &analytics) {
                div {
                    class: "flex flex-col gap-1 mb-5",
                    h1 {
                        class: "text-2xl font-semibold text-primary",
                        "{strategy.name}"
                    }

                    p {
                        class: "text-sm text-secondary",
                        "{strategy.description}"
                    }
                }

                div {
                    class: "flex items-center gap-2 border-b border-border pb-3 mb-6",

                    button {
                        class: if active_tab() == 0 {
                            "{tab_style} bg-surface text-primary"
                        } else {
                            "{tab_style} text-secondary hover:text-primary hover:bg-surface"
                        },
                        onclick: move |_| active_tab.set(0),
                        "Dashboard"
                    }
                
                    button {
                        class: if active_tab() == 1 {
                            "{tab_style} bg-surface text-primary"
                        } else {
                            "{tab_style} text-secondary hover:text-primary hover:bg-surface"
                        },
                        onclick: move |_| active_tab.set(1),
                        "Data"
                    }
                
                    button {
                        class: if active_tab() == 2 {
                            "{tab_style} bg-surface text-primary"
                        } else {
                            "{tab_style} text-secondary hover:text-primary hover:bg-surface"
                        },
                        onclick: move |_| active_tab.set(2),
                        "Prop Firm"
                    }
                }

                if active_tab() == 1 {
                    StrategyData {
                        table: strategy.table.clone(),
                        on_table_change,
                    }
                } else if active_tab() == 2 {
                    PropFirmTab {
                        strategy: strategy.clone(),
                    }
                } else {
                    div {
                        class: "grid grid-cols-2 xl:grid-cols-3 gap-3 mb-6",

                        MetricCard {
                            label: "Win Rate".to_string(),
                            value: format!("{:.2}%", analytics.stats.win_rate),
                        }

                        MetricCard {
                            label: "Profit Factor".to_string(),
                            value: match analytics.stats.profit_factor {
                                Some(value) => format!("{:.2}", value),
                                None if analytics.stats.total_trades > 0 => "∞".to_string(),
                                None => "—".to_string(),
                            },
                        }

                        MetricCard {
                            label: "Net Profit".to_string(),
                            value: format!("{:+.2} pts", analytics.stats.net_profit),
                        }

                        MetricCard {
                            label: "Expectancy".to_string(),
                            value: format!("{:+.2} pts", analytics.stats.expectancy),
                        }

                        MetricCard {
                            label: "Total Trades".to_string(),
                            value: analytics.stats.total_trades.to_string(),
                        }

                        MetricCard {
                            label: "Max Drawdown".to_string(),
                            value: format!("{:.2} pts", analytics.stats.max_drawdown),
                        }
                    }

                    div {
                        class: "flex flex-col gap-4 rounded-xl border border-border bg-surface p-5 mb-5",

                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-primary", "Equity Curve" }
                            span { class: "text-xs text-muted", "Cumulative P&L (Points)" }
                        }

                        EquityCurve {
                            points: analytics.equity_curve.clone(),
                            currency: strategy.instrument.currency.clone(),
                            point_value: strategy.instrument.point_value,
                            quantity: strategy.instrument.quantity,
                        }
                    }

                    div {
                        class: "flex flex-col gap-4 rounded-xl border border-border bg-surface p-5 mb-5",

                        div {
                            class: "flex items-center justify-between",
                            h2 { class: "text-sm font-semibold text-primary", "Drawdown" }
                            span { class: "text-xs text-muted", "Drawdown (Points)" }
                        }

                        DrawdownCurve {
                            points: analytics.drawdown_curve.clone(),
                            currency: strategy.instrument.currency.clone(),
                            point_value: strategy.instrument.point_value,
                            quantity: strategy.instrument.quantity,
                        }
                    }

                    div {
                        class: "grid grid-cols-2 xl:grid-cols-4 gap-3 mb-5",

                        MetricCard {
                            label: "Winning Trades".to_string(),
                            value: analytics.stats.winning_trades.to_string(),
                        }

                        MetricCard {
                            label: "Losing Trades".to_string(),
                            value: analytics.stats.losing_trades.to_string(),
                        }

                        MetricCard {
                            label: "Average Win".to_string(),
                            value: format!("{:.2} pts", analytics.stats.average_win),
                        }

                        MetricCard {
                            label: "Average Loss".to_string(),
                            value: format!("{:.2} pts", analytics.stats.average_loss),
                        }
                    }
                }
            } else {
                div {
                    class: "w-full h-[80vh] flex flex-col items-center justify-center gap-2",
                    h1 { class: "text-lg font-medium text-primary", "No Strategy Selected" }
                    p { class: "text-sm text-muted", "Create or import a strategy to get started." }
                }
            }
        }
    }
}

#[component]
fn MetricCard(label: String, value: String) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-2 rounded-xl border border-border bg-surface p-4",
            span { class: "text-xs font-medium text-secondary", "{label}" }
            span { class: "text-xl font-semibold text-primary tabular-nums", "{value}" }
        }
    }
}