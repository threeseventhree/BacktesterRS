use dioxus::prelude::*;
use dioxus_icons::lucide::X;

use crate::{components::instrument_settings_form::InstrumentSettingsForm, models::{instrument_settings::InstrumentSettings, strategy_draft::StrategyDraft}};

#[component]
pub fn EmptyStrategyModal(empty_modal: Signal<bool>, on_create: EventHandler<StrategyDraft>) -> Element {
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut start_year = use_signal(|| "2025".to_string());
    let mut end_year = use_signal(|| "2026".to_string());
    let instrument = use_signal(InstrumentSettings::default);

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
                    class: "flex flex-col gap-3 border-t border-border pt-4",

                    h2 {
                        class: "text-sm font-semibold text-primary",
                        "Instrument Settings"
                    }
                
                    InstrumentSettingsForm {
                        settings: instrument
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
                        disabled: name.read().trim().is_empty()
                            || !instrument.read().is_valid(),

                        class: "rounded-lg border border-border bg-surface-hover px-4 py-2 text-sm font-medium text-primary transition-colors hover:bg-surface-active disabled:opacity-40",

                        onclick: move |_| {
                            let start = start_year.read().parse::<i32>();
                            let end = end_year.read().parse::<i32>();
                        
                            let (Ok(start), Ok(end)) = (start, end) else {
                                return;
                            };
                        
                            if start > end || start < 1900 || end > 2200 {
                                return;
                            }
                        
                            empty_modal.set(false);
                        },
                    
                        "Create Strategy"
                    }
                }
            }
        }
    }
}