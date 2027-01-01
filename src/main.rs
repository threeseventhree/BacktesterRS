use dioxus::prelude::*;
use uuid::Uuid;
use chrono::Local;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod components;
use crate::components::dashboard::Dashboard;
use crate::models::strategy::Strategy;
use crate::components::sidebar::Sidebar;

mod models;
use crate::models::strategy_draft::StrategyDraft;
use crate::models::table::StrategyTable;

mod services;

use crate::services::analytics::analyze_strategy;
use crate::services::csv_import::CsvImportDraft;
use crate::services::storage;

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
    let mut strategies = use_signal(|| {
        match storage::load_strategies() {
            Ok(strategies) => strategies,
            Err(error) => {
                eprintln!("Failed to load strategies: {error}");
                Vec::new()
            }
        }
    });
    let mut selected_id = use_signal(|| None::<Uuid>);
    let current_strategy = {
        let id = selected_id();
        strategies.read()
            .iter()
            .find(|strategy| Some(strategy.id) == id)
            .cloned()
    };
    let analytics = current_strategy
        .as_ref()
        .map(|strategy| analyze_strategy(&strategy.table, &strategy.instrument));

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
                    
                        instrument: draft.instrument,
                    };

                    let id = strategy.id;

                    strategies.write().push(strategy.clone());
                    selected_id.set(Some(id));

                    if let Err(error) = storage::save_strategy(&strategy) {
                        eprintln!("Failed to save imported strategy: {error}");
                    }
                },
                on_create: move |draft: StrategyDraft| {
                    let strategy = Strategy {
                        id: Uuid::new_v4(),
                        name: draft.name,
                        description: draft.description,
                        created_at: Local::now().date_naive(),
                        table: draft.table,
                        instrument: draft.instrument,
                    };
                
                    let id = strategy.id;

                    strategies.write().push(strategy.clone());
                    selected_id.set(Some(id));

                    if let Err(error) = storage::save_strategy(&strategy) {
                        eprintln!("Failed to save new strategy: {error}");
                    }
                },
            }

            Dashboard {
                strategy: current_strategy,
                analytics,
                        
                on_table_change: move |updated_table: StrategyTable| {
                    let Some(id) = selected_id() else {
                        return;
                    };
                
                    let updated_strategy = {
                        let mut list = strategies.write();
                    
                        if let Some(strategy) = list.iter_mut()
                            .find(|strategy| strategy.id == id)
                        {
                            strategy.table = updated_table;
                            Some(strategy.clone())
                        } else {
                            None
                        }
                    };
                
                    if let Some(strategy) = updated_strategy {
                        if let Err(error) = storage::save_strategy(&strategy) {
                            eprintln!("Failed to save updated strategy: {error}");
                        }
                    }
                },
            }
        }
    }
}