use dioxus::prelude::*;
use uuid::Uuid;
#[component]
pub fn StrategyItem(id: Uuid, name: String, selected: bool, on_select: EventHandler<Uuid>) -> Element {
    let item_style = if selected {
        "bg-surface text-primary"
    } else {
        "text-secondary hover:bg-surface hover:text-primary"
    };

    rsx! {
        button {
            class: "w-full flex items-center gap-3 rounded-lg px-3 py-2.5 text-left text-sm transition-all {item_style}",
            onclick: move |_| on_select.call(id),

            div {
                class: if selected {
                    "h-2 w-2 rounded-full bg-primary"
                } else {
                    "h-2 w-2 rounded-full bg-muted"
                }
            }

            span {
                class: "truncate",
                "{name}"
            }
        }
    }
}