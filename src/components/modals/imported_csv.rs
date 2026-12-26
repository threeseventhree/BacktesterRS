use dioxus::prelude::*;
use dioxus_icons::lucide::{ X, Import };

#[component]
pub fn ImportedCSVModal(csv_modal: Signal<bool>) -> Element {
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);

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
                            "Import Strategy"
                        }

                        p {
                            class: "text-sm text-secondary",
                            "Import your existing backtesting data."
                        }
                    }

                    button {
                        class: "rounded-lg p-2 text-muted transition-colors hover:bg-surface-hover hover:text-primary",
                        onclick: move |_| { csv_modal.set(false); },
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
                    class: "flex flex-col gap-2",
                    label {
                        class: "{label_style}",
                        "CSV FILE"
                    }

                    label {
                        class: "group flex flex-col items-center justify-center gap-3 rounded-xl border border-dashed border-border bg-background p-7 text-center transition-colors hover:border-border-hover hover:bg-surface-hover cursor-pointer",
                        Import { class: "h-7 w-7 text-secondary group-hover:text-primary transition-colors" }

                        div {
                            class: "flex flex-col gap-1",
                            span {
                                class: "text-sm font-medium text-primary",
                                "Choose a CSV file"
                            }

                            span {
                                class: "text-xs text-muted",
                                "Click to browse your files"
                            }
                        }

                        span {
                            class: "text-[10px] text-muted uppercase tracking-wider",
                            "CSV files only"
                        }

                        input {
                            class: "hidden",
                            r#type: "file",
                            accept: ".csv,text/csv"
                        }
                    }
                }

                div {
                    class: "flex justify-end gap-2 border-t border-border pt-4",
                    button {
                        class: "rounded-lg px-4 py-2 text-sm font-medium text-secondary transition-colors hover:bg-surface-hover hover:text-primary",
                        onclick: move |_| { csv_modal.set(false); },
                        "Cancel"
                    }

                    button {
                        class: "rounded-lg border border-border bg-surface-hover px-4 py-2 text-sm font-medium text-primary transition-colors hover:bg-surface-active",
                        "Import Strategy"
                    }
                }
            }
        }
    }
}
