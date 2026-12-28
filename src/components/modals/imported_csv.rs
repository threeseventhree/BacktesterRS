use dioxus::prelude::*;
use dioxus_icons::lucide::{Import, X};
use rfd::FileDialog;

use crate::components::instrument_settings_form::InstrumentSettingsForm;
use crate::models::instrument_settings::InstrumentSettings;
use crate::models::table::Row;
use crate::services::csv_import::{import_csv, CsvImportDraft};
use crate::components::csv_preview::CsvPreview;

#[component]
pub fn ImportedCSVModal(csv_modal: Signal<bool>, on_import: EventHandler<CsvImportDraft>) -> Element {
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut preview_rows = use_signal(|| None::<Vec<Row>>);
    let mut error = use_signal(|| None::<String>);
    let mut selected_file = use_signal(|| None::<String>);
    let instrument = use_signal(InstrumentSettings::default);

    let input_style = "w-full rounded-lg border border-border bg-background px-3 py-2.5 text-sm text-primary placeholder:text-muted outline-none transition-colors focus:border-border-hover";
    let label_style = "text-xs font-medium text-secondary";

    let preview = preview_rows.read().clone();
    rsx! {
        if let Some(rows) = preview {
            CsvPreview {
                rows,
                on_confirm: move |confirmed_rows: Vec<Row>| {
                    if !instrument.read().is_valid() {
                        error.set(Some("Invalid instrument settings.".to_string()));
                        return;
                    }
                
                    if name.read().trim().is_empty() {
                        error.set(Some("Please enter a strategy name.".to_string()));
                        return;
                    }
                
                    on_import.call(CsvImportDraft {
                        name: name(),
                        description: description(),
                        rows: confirmed_rows,
                        instrument: instrument(),
                    });
                
                    csv_modal.set(false);
                },

                on_cancel: move |_| {
                    preview_rows.set(None);
                }
            }
        } else {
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
                            class: "rounded-lg p-2 text-muted hover:bg-surface-hover hover:text-primary transition-colors",
                            onclick: move |_| csv_modal.set(false),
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
                        class: "flex flex-col gap-2",
                        label {
                            class: "{label_style}",
                            "CSV FILE"
                        }

                        button {
                            class: "group flex flex-col items-center justify-center gap-3 rounded-xl border border-dashed border-border bg-background p-7 text-center hover:border-border-hover hover:bg-surface-hover transition-colors",
                            onclick: move |_| {
                                error.set(None);
                                if let Some(path) = FileDialog::new()
                                    .add_filter("CSV", &["csv"])
                                    .pick_file()
                                {
                                    let filename = path
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string();

                                    match std::fs::read(&path) {
                                        Ok(bytes) => {
                                            match import_csv(bytes.as_slice()) {
                                                Ok(rows) => {
                                                    if rows.is_empty() {
                                                        error.set(Some(
                                                            "The CSV file contains no data.".to_string()
                                                        ));
                                                    } else {
                                                        selected_file.set(Some(filename));
                                                        preview_rows.set(Some(rows));
                                                    }
                                                }

                                                Err(err) => {
                                                    error.set(Some(err.to_string()));
                                                }
                                            }
                                        }

                                        Err(err) => {
                                            error.set(Some(format!(
                                                "Could not read file: {}",
                                                err
                                            )));
                                        }
                                    }
                                }
                            },

                            Import {
                                class: "h-7 w-7 text-secondary group-hover:text-primary transition-colors"
                            }

                            span {
                                class: "text-sm font-medium text-primary",
                                "Choose a CSV file"
                            }

                            span {
                                class: "text-xs text-muted",
                                "Click to browse your files"
                            }

                            span {
                                class: "text-[10px] uppercase tracking-wider text-muted",
                                "CSV files only"
                            }
                        }

                        if let Some(filename) = selected_file() {
                            p {
                                class: "text-xs text-secondary",
                                "Selected: {filename}"
                            }
                        }

                        if let Some(message) = error() {
                            p {
                                class: "text-xs text-loss",
                                "{message}"
                            }
                        }
                    }

                    div {
                        class: "flex justify-end gap-2 border-t border-border pt-4",
                        button {
                            class: "rounded-lg px-4 py-2 text-sm font-medium text-secondary hover:bg-surface-hover hover:text-primary transition-colors",
                            onclick: move |_| csv_modal.set(false),
                            "Cancel"
                        }
                    }
                }
            }
        }
    }
}