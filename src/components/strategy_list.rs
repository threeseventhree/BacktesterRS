use dioxus::prelude::*;

use crate::components::strategy_item::StrategyItem;

#[component]
pub fn StrategyList() -> Element {
    let strategies: Vec<String> = vec![];
    rsx! {
        div {
            class: "flex flex-col gap-1 px-3",
            span {
                class: "px-2 mb-2 text-xs font-semibold uppercase tracking-wider text-muted",
                "Your Strategies"
            }

            if strategies.is_empty() {
                div {
                    class: "py-6 flex flex-col items-center gap-2",
                    span {
                        class: "text-sm text-muted",
                        "No strategies yet"
                    }
                }
            } else {
                for name in strategies {
                    StrategyItem {
                        key: "{name}",
                        name: name.to_string()
                    }
                }
            }
        }
    }
}