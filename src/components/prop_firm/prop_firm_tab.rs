use dioxus::prelude::*;

use crate::models::{
    prop_firm::{
        ChallengeConfig,
        DrawdownType,
        FailureReason,
        SimulationResult,
    },
    strategy::Strategy,
};

use crate::services::prop_firm_simulation::{
    simulate_prop_firm,
    SimulationError,
};

#[component]
pub fn PropFirmTab(strategy: Strategy) -> Element {
    let mut config = use_signal(ChallengeConfig::default);
    let mut result = use_signal(|| None::<SimulationResult>);
    let mut error = use_signal(|| None::<String>);

    let input_style = "w-full bg-background border border-border rounded-lg px-3 py-2 text-sm text-primary outline-none focus:border-border-hover";
    let label_style = "text-xs text-secondary";

    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold text-primary",
                    "Prop Firm Challenge"
                }
                p { class: "text-sm text-secondary",
                    "Estimate your probability of passing using historical trading performance."
                }
            }

            div {
                class: "rounded-xl border border-border bg-surface p-5 flex flex-col gap-5",

                h3 { class: "text-sm font-semibold text-primary",
                    "Challenge Configuration"
                }

                div { class: "grid grid-cols-2 xl:grid-cols-3 gap-4",

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Starting balance" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            step: "1000",
                            value: "{config.read().starting_balance}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    config.write().starting_balance = v;
                                }
                            }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Profit target" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            step: "100",
                            value: "{config.read().profit_target}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    config.write().profit_target = v;
                                }
                            }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Maximum drawdown" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            step: "100",
                            value: "{config.read().max_drawdown}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    config.write().max_drawdown = v;
                                }
                            }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Drawdown type" }
                        select {
                            class: "{input_style}",
                            value: match config.read().drawdown_type {
                                DrawdownType::Static => "static",
                                DrawdownType::EndOfDayTrailing => "eod",
                                DrawdownType::IntradayTrailing => "intraday",
                            },
                            onchange: move |e| {
                                config.write().drawdown_type = match e.value().as_str() {
                                    "static" => DrawdownType::Static,
                                    "intraday" => DrawdownType::IntradayTrailing,
                                    _ => DrawdownType::EndOfDayTrailing,
                                };
                            },
                            option { value: "static", "Static" }
                            option { value: "eod", "End-of-day trailing" }
                            option { value: "intraday", "Intraday trailing" }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Daily loss limit" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            step: "100",
                            value: "{config.read().daily_loss_limit.unwrap_or(0.0)}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    config.write().daily_loss_limit =
                                        if v > 0.0 { Some(v) } else { None };
                                }
                            }
                        }
                        span { class: "text-[11px] text-muted",
                            "Enter 0 to disable."
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Fee per trade" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            step: "0.01",
                            value: "{config.read().fee_per_trade}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    config.write().fee_per_trade = v;
                                }
                            }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Minimum trading days" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            min: "0",
                            value: "{config.read().min_trading_days}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<usize>() {
                                    config.write().min_trading_days = v;
                                }
                            }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Maximum trading days" }
                        input {
                            class: "{input_style}",
                            r#type: "number",
                            min: "1",
                            value: "{config.read().max_trading_days}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<usize>() {
                                    config.write().max_trading_days = v;
                                }
                            }
                        }
                    }

                    div { class: "flex flex-col gap-1",
                        label { class: "{label_style}", "Number of simulations" }
                        select {
                            class: "{input_style}",
                            value: "{config.read().simulations}",
                            onchange: move |e| {
                                if let Ok(v) = e.value().parse::<usize>() {
                                    config.write().simulations = v;
                                }
                            },
                            option { value: "1000", "1,000" }
                            option { value: "5000", "5,000" }
                            option { value: "10000", "10,000" }
                            option { value: "25000", "25,000" }
                            option { value: "50000", "50,000" }
                        }
                    }
                }

                div { class: "flex items-center justify-between border-t border-border pt-4",
                    div { class: "text-xs text-secondary",
                        "Instrument: "
                        span { class: "text-primary font-medium",
                            "{strategy.instrument.symbol} · {strategy.instrument.quantity} contracts"
                        }
                    }

                    button {
                        class: "px-5 py-2.5 rounded-lg bg-primary text-background text-sm font-semibold hover:opacity-90 transition-opacity",
                        onclick: {
                            let strategy = strategy.clone();

                            move |_| {
                                error.set(None);

                                match simulate_prop_firm(
                                    &strategy.table,
                                    &strategy.instrument,
                                    &config(),
                                ) {
                                    Ok(simulation_result) => {
                                        result.set(Some(simulation_result));
                                    }
                                    Err(SimulationError::NoHistoricalTrades) => {
                                        error.set(Some(
                                            "No historical trading days are available.".to_string()
                                        ));
                                        result.set(None);
                                    }
                                    Err(SimulationError::InvalidConfiguration(message)) => {
                                        error.set(Some(message));
                                        result.set(None);
                                    }
                                }
                            }
                        },
                        "Run Simulation"
                    }
                }

                if let Some(message) = error() {
                    p { class: "text-sm text-red-400", "{message}" }
                }
            }

            if let Some(simulation) = result() {
                div { class: "flex flex-col gap-4",

                    h3 { class: "text-sm font-semibold text-primary",
                        "Simulation Results"
                    }

                    div { class: "rounded-xl border border-border bg-surface p-5 flex flex-col gap-3",
                        span { class: "text-xs text-secondary",
                            "Probability of passing"
                        }

                        div { class: "flex items-end justify-between",
                            span { class: "text-4xl font-semibold text-green-400 tabular-nums",
                                "{simulation.pass_rate:.2}%"
                            }
                            span { class: "text-xs text-secondary pb-1",
                                "{simulation.passed} / {simulation.total_simulations} passed"
                            }
                        }

                        div { class: "w-full h-3 bg-background rounded-full overflow-hidden flex",
                            div {
                                class: "h-full bg-green-500",
                                style: "width: {simulation.pass_rate}%;"
                            }
                            div {
                                class: "h-full bg-red-500",
                                style: "width: {simulation.fail_rate}%;"
                            }
                        }

                        div { class: "flex flex-wrap gap-4 text-xs",
                            span { class: "text-green-400",
                                "Passed: {simulation.pass_rate:.2}%"
                            }
                            span { class: "text-red-400",
                                "Failed: {simulation.fail_rate:.2}%"
                            }
                            span { class: "text-secondary",
                                "Timed out: {simulation.timeout_rate:.2}%"
                            }
                        }
                    }

                    div { class: "grid grid-cols-2 xl:grid-cols-3 gap-3",
                        ResultCard {
                            label: "Successful simulations",
                            value: simulation.passed.to_string()
                        }

                        ResultCard {
                            label: "Failed simulations",
                            value: simulation.failed.to_string()
                        }

                        ResultCard {
                            label: "Timed out",
                            value: simulation.timed_out.to_string()
                        }

                        ResultCard {
                            label: "Average days to pass",
                            value: simulation.average_days_to_pass
                                .map(|v| format!("{v:.1}"))
                                .unwrap_or_else(|| "—".to_string())
                        }

                        ResultCard {
                            label: "Median days to pass",
                            value: simulation.median_days_to_pass
                                .map(|v| format!("{v:.1}"))
                                .unwrap_or_else(|| "—".to_string())
                        }

                        ResultCard {
                            label: "Simulations",
                            value: simulation.total_simulations.to_string()
                        }
                    }

                    div { class: "rounded-xl border border-border bg-surface p-5 flex flex-col gap-3",
                        h3 { class: "text-sm font-semibold text-primary",
                            "Failure Breakdown"
                        }

                        for (reason, count) in simulation.failure_reasons.iter() {
                            div { class: "flex items-center justify-between text-sm",
                                span { class: "text-secondary",
                                    match reason {
                                        FailureReason::MaxDrawdown => "Maximum drawdown",
                                        FailureReason::DailyLossLimit => "Daily loss limit",
                                        FailureReason::Timeout => "Timeout",
                                    }
                                }
                                span { class: "text-primary tabular-nums",
                                    "{count}"
                                }
                            }
                        }
                    }

                    p { class: "text-xs text-muted",
                        "Results are estimates based on random resampling of historical trading days. They are not a guarantee of future performance."
                    }
                }
            }
        }
    }
}

#[component]
fn ResultCard(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "rounded-xl border border-border bg-surface p-4 flex flex-col gap-2",
            span { class: "text-xs text-secondary", "{label}" }
            span { class: "text-lg font-semibold text-primary tabular-nums", "{value}" }
        }
    }
}