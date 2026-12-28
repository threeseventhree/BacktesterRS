use dioxus::prelude::*;
use uuid::Uuid;

use crate::{components::strategy_item::StrategyItem, models::strategy::Strategy};

#[component]
pub fn StrategyList(
    strategies: Vec<Strategy>,
    selected_id: Option<Uuid>,
    on_select: EventHandler<Uuid>,
) -> Element {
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
                for strategy in strategies.iter() {
                    StrategyItem {
                        key: "{strategy.id}",
                        id: strategy.id,
                        name: strategy.name.clone(),
                        selected: selected_id == Some(strategy.id),
                        on_select,
                    }
                }
            }
        }
    }
}

