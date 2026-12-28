use dioxus::prelude::*;
use uuid::Uuid;
use chrono::Local;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod components;
use crate::models::strategy::Strategy;
use crate::components::sidebar::Sidebar;

mod models;
use crate::models::table::StrategyTable;

mod services;

use std::fs::File;
use std::io::BufReader;

use crate::services::csv_import::{CsvImportDraft, import_csv};

fn main() { dioxus::launch(App); }

#[component]
pub fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Main {  }
    }
}

#[component]
pub fn Main() -> Element {
    let mut strategies = use_signal(Vec::<Strategy>::new);
    let mut selected_id = use_signal(|| None::<Uuid>);
    let current_strategy = {
        let id = selected_id();
        strategies.read()
            .iter()
            .find(|strategy| Some(strategy.id) == id)
            .cloned()
    };

    rsx! {
        div {
            class: "w-full min-h-screen flex flex-row bg-background",
            Sidebar {
                strategies: strategies(),
                selected_id: selected_id(),

                on_select: move |id| {
                    selected_id.set(Some(id));
                },

                on_import: move |draft: CsvImportDraft| {
                    let Some(first) = draft.rows.first() else {
                        return;
                    };

                    let Some(last) = draft.rows.last() else {
                        return;
                    };

                    let strategy = Strategy {
                        id: Uuid::new_v4(),
                        name: draft.name,
                        description: draft.description,
                        created_at: Local::now().date_naive(),

                        table: StrategyTable {
                            start_date: first.date,
                            end_date: last.date,
                            rows: draft.rows,
                        },
                    };

                    let id = strategy.id;

                    strategies.write().push(strategy);
                    selected_id.set(Some(id));
                }
            }

            Dashboard {
                strategy: current_strategy
            }
        }
    }
}

#[component]
pub fn Dashboard(strategy: Option<Strategy>) -> Element {
    rsx! {
        div {
            class: "flex-1 min-h-screen bg-background p-8",
            if let Some(strategy) = strategy {
                div {
                    class: "flex flex-col gap-2",
                    h1 {
                        class: "text-2xl font-semibold text-primary",
                        "{strategy.name}"
                    }

                    p {
                        class: "text-sm text-secondary",
                        "{strategy.description}"
                    }

                    div {
                        class: "grid grid-cols-3 gap-4 mt-6",
                        MetricCard {
                            label: "Trading Days",
                            value: "{strategy.table.rows.len()}"
                        }

                        MetricCard {
                            label: "Total Trades",
                            value: "{strategy.table.rows.iter().map(|r| r.trades.len()).sum::<usize>()}"
                        }

                        MetricCard {
                            label: "Date Range",
                            value: format!(
                                "{} - {}",
                                strategy.table.start_date.format("%Y"),
                                strategy.table.end_date.format("%Y")
                            )
                        }
                    }
                }
            } else {
                div {
                    class: "w-full h-[80vh] flex flex-col items-center justify-center gap-2",
                    h1 {
                        class: "text-lg font-medium text-primary",
                        "No Strategy Selected"
                    }

                    p {
                        class: "text-sm text-muted",
                        "Create or import a strategy to get started."
                    }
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
            span {
                class: "text-xs font-medium text-secondary",
                "{label}"
            }

            span {
                class: "text-2xl font-semibold text-primary",
                "{value}"
            }
        }
    }
}





