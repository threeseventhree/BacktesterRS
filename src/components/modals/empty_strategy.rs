use dioxus::prelude::*;

use crate::models::instrument_settings::InstrumentSettings;
use crate::models::strategy_draft::StrategyDraft;
use crate::services::table::create_empty_table;
use crate::components::instrument_settings_form::InstrumentSettingsForm;

#[component]
pub fn EmptyStrategyModal(
    empty_modal: Signal<bool>,
    on_create: EventHandler<StrategyDraft>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut start_year = use_signal(|| "2025".to_string());
    let mut end_year = use_signal(|| "2026".to_string());
    let instrument = use_signal(InstrumentSettings::default);
    let mut error = use_signal(String::new);

    let input_style = "w-full bg-background border border-border rounded-lg px-3 py-2 text-sm text-primary outline-none focus:border-border-hover";
    let label_style = "text-xs text-secondary";

    rsx! {
        div {
            class: "fixed inset-0 z-[60] flex items-center justify-center bg-black/70 backdrop-blur-sm",

            div {
                class: "w-full max-w-lg mx-4 flex flex-col gap-5 p-5 bg-surface rounded-xl border border-border shadow-2xl",

                div {
                    h2 {
                        class: "text-lg font-semibold text-primary",
                        "Empty Strategy"
                    }
                    p {
                        class: "text-sm text-secondary mt-1",
                        "Configure your strategy before adding trades."
                    }
                }

                div { class: "flex flex-col gap-1",
                    label { class: "{label_style}", "Strategy name" }
                    input {
                        class: "{input_style}",
                        placeholder: "e.g. ES Opening Range",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }

                div { class: "flex flex-col gap-1",
                    label { class: "{label_style}", "Description" }
                    textarea {
                        class: "{input_style}",
                        placeholder: "Optional description...",
                        rows: "2",
                        value: "{description}",
                        oninput: move |e| description.set(e.value()),
                    }
                }

                div { class: "flex flex-col gap-2",
                    label { class: "{label_style}", "Date range" }
                    div { class: "grid grid-cols-2 gap-3",
                        div { class: "flex flex-col gap-1",
                            label { class: "{label_style}", "Start year" }
                            input {
                                class: "{input_style}",
                                r#type: "number",
                                value: "{start_year}",
                                oninput: move |e| start_year.set(e.value()),
                            }
                        }
                        div { class: "flex flex-col gap-1",
                            label { class: "{label_style}", "End year" }
                            input {
                                class: "{input_style}",
                                r#type: "number",
                                value: "{end_year}",
                                oninput: move |e| end_year.set(e.value()),
                            }
                        }
                    }
                }

                div { class: "border-t border-border pt-4 flex flex-col gap-3",
                    h3 {
                        class: "text-sm font-semibold text-primary",
                        "Instrument settings"
                    }
                    InstrumentSettingsForm { settings: instrument }
                }

                if !error.read().is_empty() {
                    p { class: "text-xs text-red-400", "{error}" }
                }

                div { class: "flex justify-end gap-2 border-t border-border pt-4",
                    button {
                        class: "px-4 py-2 rounded-lg text-sm text-secondary hover:bg-surface-hover",
                        onclick: move |_| empty_modal.set(false),
                        "Cancel"
                    }

                    button {
                        class: "px-4 py-2 rounded-lg text-sm font-medium bg-primary text-background hover:opacity-90",
                        onclick: move |_| {
                            let strategy_name = name.read().trim().to_string();

                            if strategy_name.is_empty() {
                                error.set("Please enter a strategy name.".to_string());
                                return;
                            }

                            if !instrument.read().is_valid() {
                                error.set("Please enter valid instrument settings.".to_string());
                                return;
                            }

                            let start = match start_year.read().parse::<i32>() {
                                Ok(year) => year,
                                Err(_) => {
                                    error.set("Invalid start year.".to_string());
                                    return;
                                }
                            };

                            let end = match end_year.read().parse::<i32>() {
                                Ok(year) => year,
                                Err(_) => {
                                    error.set("Invalid end year.".to_string());
                                    return;
                                }
                            };

                            let Some(table) = create_empty_table(start, end) else {
                                error.set("Invalid date range.".to_string());
                                return;
                            };

                            on_create.call(StrategyDraft {
                                name: strategy_name,
                                description: description(),
                                table,
                                instrument: instrument(),
                            });

                            empty_modal.set(false);
                        },
                        "Create Strategy"
                    }
                }
            }
        }
    }
}