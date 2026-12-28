use dioxus::prelude::*;
use chrono::{Datelike, NaiveDate};
use uuid::Uuid;

use crate::models::{
    table::StrategyTable, trade::{Outcome, Trade},
};

#[component]
pub fn StrategyData(table: StrategyTable, on_table_change: EventHandler<StrategyTable>) -> Element {
    let mut adding_date = use_signal(|| None::<NaiveDate>);
    let mut outcome = use_signal(|| "Win".to_string());
    let mut reward = use_signal(|| "10".to_string());
    let mut risk = use_signal(|| "5".to_string());
    let mut error = use_signal(String::new);

    let mut selected_year = use_signal(|| table.start_date.year());

    let years: Vec<i32> = (table.start_date.year()..=table.end_date.year())
        .collect();

    let filtered_rows: Vec<_> = table.rows
        .iter()
        .filter(|row| row.date.year() == selected_year())
        .cloned()
        .collect();

    let total_trades: usize = filtered_rows
        .iter()
        .map(|row| row.trades.len())
        .sum();

    let year_options = years.iter().map(|year| {
        rsx! {
            option {
                value: "{year}",
                "{year}"
            }
        }
    });
    let formatted_date = adding_date()
    .map(|date| date.format("%B %d, %Y").to_string())
    .unwrap_or_default();
    
    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex items-center justify-between",
                div { class: "flex flex-col gap-1",
                    h2 { class: "text-lg font-semibold text-primary", "Trade History" }
                    p { class: "text-xs text-secondary",
                        "{total_trades} trades recorded in {selected_year}"
                    }
                }

                select {
                    class: "bg-surface border border-border rounded-lg px-3 py-2 text-sm text-primary outline-none",
                    value: "{selected_year}",
                    oninput: move |e| {
                        if let Ok(year) = e.value().parse::<i32>() {
                            selected_year.set(year);
                        }
                    },
                    {year_options}
                }
            }

            div { class: "overflow-x-auto rounded-xl border border-border",
                table { class: "w-full text-sm text-left",
                    thead { class: "bg-surface text-secondary text-xs",
                        tr {
                            th { class: "px-4 py-3 font-medium", "Date" }
                            th { class: "px-4 py-3 font-medium text-center", "Trades" }
                            th { class: "px-4 py-3 font-medium text-right", "Wins" }
                            th { class: "px-4 py-3 font-medium text-right", "Losses" }
                            th { class: "px-4 py-3 font-medium text-right", "Net P&L" }
                            th { class: "px-4 py-3", "" }
                        }
                    }

                    tbody {
                        for row in filtered_rows.iter() {
                            {
                                let wins = row.trades.iter()
                                    .filter(|trade| matches!(trade.outcome, Outcome::Win))
                                    .count();

                                let losses = row.trades.iter()
                                    .filter(|trade| matches!(trade.outcome, Outcome::Loss))
                                    .count();

                                let net_profit: f64 = row.trades.iter()
                                    .map(|trade| match &trade.outcome {
                                        Outcome::Win => trade.pts_reward,
                                        Outcome::Loss => -trade.pts_risk,
                                    })
                                    .sum();

                                let date = row.date.format("%b %d, %Y").to_string();
                                let has_trades = !row.trades.is_empty();

                                rsx! {
                                    tr {
                                        class: "border-t border-border hover:bg-surface-hover transition-colors",

                                        td { class: "px-4 py-3 text-primary font-medium",
                                            "{date}"
                                        }

                                        td { class: "px-4 py-3 text-center text-secondary tabular-nums",
                                            "{row.trades.len()}"
                                        }

                                        td { class: "px-4 py-3 text-right text-green-400 tabular-nums",
                                            "{wins}"
                                        }

                                        td { class: "px-4 py-3 text-right text-red-400 tabular-nums",
                                            "{losses}"
                                        }

                                        td {
                                            class: if net_profit > 0.0 {
                                                "px-4 py-3 text-right text-green-400 font-medium tabular-nums"
                                            } else if net_profit < 0.0 {
                                                "px-4 py-3 text-right text-red-400 font-medium tabular-nums"
                                            } else {
                                                "px-4 py-3 text-right text-secondary tabular-nums"
                                            },
                                            "{net_profit:+.2} pts"
                                        }

                                        td { class: "px-4 py-3 text-right",
                                            div {
                                            class: "flex items-center justify-end gap-3 whitespace-nowrap",
                                            if has_trades {
                                                details {
                                                    class: "text-secondary",
                                                    summary {
                                                        class: "cursor-pointer text-xs hover:text-primary",
                                                        "Details"
                                                    }

                                                    div {
                                                        class: "absolute z-10 mt-2 right-8 min-w-64 rounded-lg border border-border bg-surface p-3 shadow-xl",

                                                        div { class: "flex justify-between text-xs text-secondary pb-2 border-b border-border",
                                                            span { "Outcome" }
                                                            span { "Reward / Risk" }
                                                        }

                                                        for (index, trade) in row.trades.iter().enumerate() {
                                                            div {
                                                                class: "flex justify-between items-center py-2 text-xs border-b border-border last:border-0",
                                                                span { class: "text-secondary", "Trade {index + 1}" }

                                                                match &trade.outcome {
                                                                    Outcome::Win => {
                                                                        let reward = format!("{:.2}", trade.pts_reward);
                                                                    
                                                                        rsx! {
                                                                            span {
                                                                                class: "text-green-400",
                                                                                "WIN · +{reward} pts"
                                                                            }
                                                                        }
                                                                    }
                                                                
                                                                    Outcome::Loss => {
                                                                        let risk = format!("{:.2}", trade.pts_risk);
                                                                    
                                                                        rsx! {
                                                                            span {
                                                                                class: "text-red-400",
                                                                                "LOSS · -{risk} pts"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            } else {
                                                span { class: "text-xs text-muted", "—" }
                                            }
                                            {
                                                let row_date = row.date;                         
                                                rsx! {
                                                    button {
                                                        class: "ml-3 text-xs text-secondary hover:text-primary transition-colors",
                                                        onclick: move |_| {
                                                            adding_date.set(Some(row_date));
                                                            error.set(String::new());
                                                        },
                                                        "+ Add"
                                                    }
                                                }
                                            }
                                        }}
                                        
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(date) = adding_date() {
                div {
                    class: "fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm",
                
                    div {
                        class: "w-full max-w-md mx-4 flex flex-col gap-5 p-5 bg-surface rounded-xl border border-border shadow-2xl",
                    
                        div {
                            h2 {
                                class: "text-lg font-semibold text-primary",
                                "Add Trade"
                            }
                        
                            p {
                                class: "text-sm text-secondary",
                                "{formatted_date}"
                            }
                        }
                    
                        div { class: "flex flex-col gap-1",
                            label { class: "text-xs text-secondary", "Outcome" }
                    
                            select {
                                class: "bg-background border border-border rounded-lg px-3 py-2 text-sm text-primary",
                                value: "{outcome}",
                                onchange: move |e| outcome.set(e.value()),
                                option { value: "Win", "Win" }
                                option { value: "Loss", "Loss" }
                            }
                        }
                    
                        div { class: "grid grid-cols-2 gap-3",
                            div { class: "flex flex-col gap-1",
                                label { class: "text-xs text-secondary", "Reward (points)" }
                                input {
                                    class: "bg-background border border-border rounded-lg px-3 py-2 text-sm text-primary",
                                    r#type: "number",
                                    step: "0.01",
                                    value: "{reward}",
                                    oninput: move |e| reward.set(e.value()),
                                }
                            }
                        
                            div { class: "flex flex-col gap-1",
                                label { class: "text-xs text-secondary", "Risk (points)" }
                                input {
                                    class: "bg-background border border-border rounded-lg px-3 py-2 text-sm text-primary",
                                    r#type: "number",
                                    step: "0.01",
                                    value: "{risk}",
                                    oninput: move |e| risk.set(e.value()),
                                }
                            }
                        }
                    
                        if !error.read().is_empty() {
                            p { class: "text-xs text-red-400", "{error}" }
                        }
                    
                        div { class: "flex justify-end gap-2 pt-3 border-t border-border",
                            button {
                                class: "px-4 py-2 text-sm text-secondary hover:bg-surface-hover rounded-lg",
                                onclick: move |_| adding_date.set(None),
                                "Cancel"
                            }
                        
                            button {
                                class: "px-4 py-2 text-sm font-medium bg-primary text-background rounded-lg hover:opacity-90",
                                onclick: move |_| {
                                    let reward_value = match reward.read().parse::<f64>() {
                                        Ok(v) if v.is_finite() && v >= 0.0 => v,
                                        _ => {
                                            error.set("Invalid reward value.".to_string());
                                            return;
                                        }
                                    };
                                
                                    let risk_value = match risk.read().parse::<f64>() {
                                        Ok(v) if v.is_finite() && v >= 0.0 => v,
                                        _ => {
                                            error.set("Invalid risk value.".to_string());
                                            return;
                                        }
                                    };
                                
                                    let new_trade = Trade {
                                        id: Uuid::new_v4(),
                                        outcome: if outcome() == "Win" {
                                            Outcome::Win
                                        } else {
                                            Outcome::Loss
                                        },
                                        pts_reward: reward_value,
                                        pts_risk: risk_value,
                                    };
                                
                                    let mut updated_table = table.clone();
                                
                                    if let Some(row) = updated_table.rows
                                        .iter_mut()
                                        .find(|row| row.date == date)
                                    {
                                        row.trades.push(new_trade);
                                    } else {
                                        error.set("Date not found.".to_string());
                                        return;
                                    }
                                
                                    on_table_change.call(updated_table);
                                    adding_date.set(None);
                                },
                                "Add Trade"
                            }
                        }
                    }
                }
            }
        }
    }
}