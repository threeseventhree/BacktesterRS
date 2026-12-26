use dioxus::prelude::*;
use dioxus_icons::lucide::{ Plus, X, Import };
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
        }
    }
}

#[component]
fn Sidebar() -> Element {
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
                StrategyOptionModal { toggle_menu }
            }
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

#[component]
fn StrategyOptionModal(toggle_menu: Signal<bool>) -> Element {
    let mut empty_modal = use_signal(|| false);
    let mut csv_modal = use_signal(|| false);
    rsx! {
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm",
            div {
                class: "w-full max-w-lg mx-4 flex flex-col gap-5 p-5 bg-surface rounded-xl border border-border shadow-2xl",
                div {
                    class: "flex items-start justify-between",
                    div {
                        class: "flex flex-col gap-1",
                        h1 {
                            class: "text-primary text-lg font-semibold",
                            "Create New Strategy"
                        }

                        p {
                            class: "text-sm text-secondary",
                            "Choose how you'd like to get started."
                        }
                    }

                    button {
                        class: "p-2 rounded-lg text-muted hover:text-primary hover:bg-surface-hover transition-colors",
                        onclick: move |_| toggle_menu.set(false),
                        X { size: 18 }
                    }
                }

                div {
                    class: "grid grid-cols-2 gap-3",

                    button {
                        class: "group flex flex-col items-start gap-4 p-4 rounded-xl border border-border bg-background hover:bg-surface-hover hover:border-border-hover transition-all text-left",
                        onclick: move |_| { empty_modal.set(true); },
                        div {
                            class: "p-3 rounded-lg bg-surface border border-border group-hover:border-border-hover transition-colors",
                            Plus {
                                class: "w-5 h-5 text-primary"
                            }
                        }

                        div {
                            class: "flex flex-col gap-1",
                            span {
                                class: "text-sm font-semibold text-primary",
                                "Empty Strategy"
                            }

                            span {
                                class: "text-xs text-secondary leading-relaxed",
                                "Start from scratch and manually add your trades."
                            }
                        }
                    }

                    button {
                        class: "group flex flex-col items-start gap-4 p-4 rounded-xl border border-border bg-background hover:bg-surface-hover hover:border-border-hover transition-all text-left",
                        onclick: move |_| { csv_modal.set(true); },
                        div {
                            class: "p-3 rounded-lg bg-surface border border-border group-hover:border-border-hover transition-colors",
                            Import { class: "w-5 h-5 text-primary" }
                        }

                        div {
                            class: "flex flex-col gap-1",
                            span {
                                class: "text-sm font-semibold text-primary",
                                "Import CSV"
                            }

                            span {
                                class: "text-xs text-secondary leading-relaxed",
                                "Import an existing trade history from a CSV file."
                            }
                        }
                    }
                }

                div {
                    class: "flex justify-end pt-2 border-t border-border",
                    button {
                        class: "px-4 py-2 rounded-lg text-sm font-medium text-secondary hover:text-primary hover:bg-surface-hover transition-colors",
                        onclick: move |_| toggle_menu.set(false),
                        "Cancel"
                    }
                }
            }
        }

        if empty_modal() {
            EmptyStrategyModal { empty_modal }
        }

        if csv_modal() {
            
        }
    }
}

#[component]
fn EmptyStrategyModal(empty_modal: Signal<bool>) -> Element {
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut start_year = use_signal(|| "2025".to_string());
    let mut end_year = use_signal(|| "2026".to_string());

    let input_style = "w-full rounded-lg border border-border bg-background px-3 py-2.5 text-sm text-primary placeholder:text-muted outline-none transition-colors focus:border-border-hover";
    let label_style = "text-xs font-medium text-secondary";
    rsx! {
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm",
            div {
                class: "w-full max-w-md mx-4 flex flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-2xl",
                div {
                    class: "flex items-start justify-between",
                    div {
                        class: "flex flex-col gap-1",
                        h1 {
                            class: "text-lg font-semibold text-primary",
                            "Empty Strategy"
                        }

                        p {
                            class: "text-sm text-secondary",
                            "Create a new strategy from scratch."
                        }
                    }

                    button {
                        class: "rounded-lg p-2 text-muted transition-colors hover:bg-surface-hover hover:text-primary",
                        onclick: move |_| { empty_modal.set(false); },
                        X { size: 18 }
                    }
                }

                div {
                    class: "flex flex-col gap-2",
                    label {
                        class: "{label_style}",
                        "Strategy Name"
                    }

                    input {
                        class: "{input_style}",
                        r#type: "text",
                        placeholder: "e.g. 30m Initial Balance",
                        value: "{name}",
                        oninput: move |evt| name.set(evt.value())
                    }
                }

                div {
                    class: "flex flex-col gap-2",
                    label {
                        class: "{label_style}",
                        "Description",
                        span {
                            class: "ml-1 text-muted font-normal",
                            "(Optional)"
                        }
                    }

                    textarea {
                        class: "{input_style} min-h-20 resize-none",
                        placeholder: "Describe your trading strategy...",
                        value: "{description}",
                        oninput: move |evt| description.set(evt.value())
                    }
                }

                div {
                    class: "flex flex-col gap-3",
                    div {
                        class: "flex flex-col gap-1",
                        label {
                            class: "{label_style}",
                            "BACKTEST WINDOW"
                        }

                        p {
                            class: "text-xs text-muted",
                            "Select the years you want to generate data for."
                        }
                    }

                    div {
                        class: "grid grid-cols-2 gap-3",
                        div {
                            class: "flex flex-col gap-2",
                            label {
                                class: "{label_style}",
                                "Start Year"
                            }

                            input {
                                class: "{input_style}",
                                r#type: "number",
                                placeholder: "2025",
                                value: "{start_year}",
                                oninput: move |evt| start_year.set(evt.value())
                            }
                        }

                        div {
                            class: "flex flex-col gap-2",
                            label {
                                class: "{label_style}",
                                "End Year"
                            }

                            input {
                                class: "{input_style}",
                                r#type: "number",
                                placeholder: "2026",
                                value: "{end_year}",
                                oninput: move |evt| end_year.set(evt.value())
                            }
                        }
                    }
                }

                div {
                    class: "flex justify-end gap-2 border-t border-border pt-4",
                    button {
                        class: "rounded-lg px-4 py-2 text-sm font-medium text-secondary transition-colors hover:bg-surface-hover hover:text-primary",
                        onclick: move |_| { empty_modal.set(false); },
                        "Cancel"
                    }

                    button {
                        class: "rounded-lg border border-border bg-surface-hover px-4 py-2 text-sm font-medium text-primary transition-colors hover:bg-surface-active",
                        "Create Strategy"
                    }
                }
            }
        }
    }
}

#[component]
fn ImportedCSVModal() -> Element {
    rsx! {
        //name
        //description
    }
}

