use dioxus::prelude::*;

#[component]
pub fn StrategyItem(name: String) -> Element {
    rsx! {
        button {
            class: "w-full flex items-center gap-3 rounded-lg px-3 py-2.5 text-left text-sm text-secondary transition-all duration-200 hover:bg-surface hover:text-primary group",
            div { class: "h-1 w-1 rounded-full bg-muted group-hover:bg-primary transition-colors"}

            span {
                class: "truncate",
                "{name}"
            }
        }
    }
}
