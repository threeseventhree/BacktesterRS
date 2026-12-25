use dioxus::prelude::*;
use dioxus_icons::lucide::{ Plus };
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() { dioxus::launch(App); }

#[component]
pub fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Main {  }
    }
}

#[component]
fn Main() -> Element {
    rsx! {
        div {
            class: "w-full min-h-screen flex flex-row bg-background",
            Sidebar {  }
            Dashboard {  }
        }
    }
}

#[component]
fn Dashboard() -> Element {
    rsx! {
        div {
            class: "w-full h-full flex justify-center items-center",
            h1 {
                class: "text-primary",
                "Hello World"
            }
        }
    }
}

#[component]
fn Sidebar() -> Element {
    let button_style = "mx-3 mt-2 flex items-center gap-3 rounded-lg border border-border bg-surface px-3 py-2.5 text-sm font-medium text-primary transition-all duration-200 hover:bg-surface-hover hover:border-border-hover active:scale-[0.98]";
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
                Plus { class: "h-4 w-4 text-secondary" }
                span { "New Strategy" }
            }
            div {
                class: "mx-4 my-4 border-t border-border"
            }
            StrategyList {}
        }
    }
}

#[component]
fn StrategyList() -> Element {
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

#[component]
fn StrategyItem(name: String) -> Element {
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