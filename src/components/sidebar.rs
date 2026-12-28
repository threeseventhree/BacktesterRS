use dioxus::prelude::*;
use uuid::Uuid;
use dioxus_icons::lucide::Plus;

use crate::models::strategy::Strategy;
use crate::models::strategy_draft::StrategyDraft;
use crate::services::csv_import::CsvImportDraft;
use crate::components::{
    modals::strategy_option::StrategyOptionModal,
    strategy_list::StrategyList,
};

#[component]
pub fn Sidebar(strategies: Vec<Strategy>, selected_id: Option<Uuid>, on_select: EventHandler<Uuid>, on_import: EventHandler<CsvImportDraft>, on_create: EventHandler<StrategyDraft>) -> Element {
    let button_style = "mx-3 mt-2 flex items-center gap-3 rounded-lg border border-border bg-surface px-3 py-2.5 text-sm font-medium text-primary transition-all duration-200 hover:bg-surface-hover hover:border-border-hover active:scale-[0.98]";

    let mut toggle_menu = use_signal(|| false);

    rsx! {
        div {
            class: "w-1/6 min-h-screen flex flex-col bg-sidebar",

            div {
                class: "p-4",
                h1 {
                    class: "text-primary text-xl font-bold",
                    "BacktesterRS"
                }
            }

            button {
                class: button_style,
                onclick: move |_| toggle_menu.toggle(),

                Plus { class: "h-4 w-4 text-secondary" }
                span { "New Strategy" }
            }

            div {
                class: "mx-4 my-4 border-t border-border"
            }

            StrategyList {
                strategies,
                selected_id,
                on_select
            }

            if toggle_menu() {
                StrategyOptionModal {
                    toggle_menu,
                    on_import: move |draft| {
                        on_import.call(draft);
                        toggle_menu.set(false);
                    },
                    on_create: move |draft| {
                        on_create.call(draft);
                        toggle_menu.set(false);
                    }
                }
            }
        }
    }
}