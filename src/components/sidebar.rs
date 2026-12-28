use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;

use crate::{components::{modals::strategy_option::StrategyOptionModal, strategy_list::StrategyList}, services::csv_import::CsvImportDraft};

#[component]
pub fn Sidebar(on_import: EventHandler<CsvImportDraft>) -> Element {
    let button_style = "mx-3 mt-2 flex items-center gap-3 rounded-lg border border-border bg-surface px-3 py-2.5 text-sm font-medium text-primary transition-all duration-200 hover:bg-surface-hover hover:border-border-hover active:scale-[0.98]";
    let mut toggle_menu = use_signal(|| false);
    rsx! {
        div {
            class: "w-1/6 flex flex-col bg-sidebar",
            div {
                class: "p-4",
                h1 {
                    class: "text-primary text-xl font-bold",
                    "BacktesterRS"
                }
            }

            button {
                class: button_style,
                onclick: move |_| { toggle_menu.toggle(); },

                Plus { class: "h-4 w-4 text-secondary" }

                span { "New Strategy" }
            }

            div {
                class: "mx-4 my-4 border-t border-border"
            }

            StrategyList {}

            if toggle_menu() {
                StrategyOptionModal { toggle_menu, on_import }
            }
        }
    }
}