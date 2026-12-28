use dioxus::prelude::*;
use dioxus_icons::lucide::{ Plus, X, Import };

use crate::{components::modals::{empty_strategy::EmptyStrategyModal, imported_csv::ImportedCSVModal}, models::strategy_draft::StrategyDraft, services::csv_import::CsvImportDraft};

#[component]
pub fn StrategyOptionModal(toggle_menu: Signal<bool>, on_import: EventHandler<CsvImportDraft>, on_create: EventHandler<StrategyDraft>) -> Element {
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
            EmptyStrategyModal { empty_modal, on_create }
        }

        if csv_modal() {
            ImportedCSVModal {
                csv_modal, 
                on_import 
            }
        }
    }
}