use dioxus::prelude::*;

use crate::models::instrument_settings::InstrumentSettings;

#[component]
pub fn InstrumentSettingsForm(
    settings: Signal<InstrumentSettings>,
) -> Element {
    let mut update_symbol = move |value: String| {
        settings.with_mut(|s| s.symbol = value);
    };

    let mut update_point_value = move |value: String| {
        if let Ok(value) = value.parse::<f64>() {
            settings.with_mut(|s| s.point_value = value);
        }
    };

    let mut update_quantity = move |value: String| {
        if let Ok(value) = value.parse::<f64>() {
            settings.with_mut(|s| s.quantity = value);
        }
    };

    let mut update_currency = move |value: String| {
        settings.with_mut(|s| s.currency = value);
    };

    rsx! {
        div {
            class: "flex flex-col gap-4",

            div {
                class: "flex flex-col gap-1",

                label {
                    class: "text-xs font-medium text-secondary",
                    "Instrument"
                }

                input {
                    class: "w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-primary outline-none focus:border-border-hover",
                    value: "{settings.read().symbol}",
                    oninput: move |e| update_symbol(e.value()),
                    placeholder: "ES, NQ, MES..."
                }
            }

            div {
                class: "grid grid-cols-2 gap-3",

                div {
                    class: "flex flex-col gap-1",

                    label {
                        class: "text-xs font-medium text-secondary",
                        "Point Value"
                    }

                    input {
                        class: "w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-primary outline-none",
                        r#type: "number",
                        value: "{settings.read().point_value}",
                        oninput: move |e| update_point_value(e.value()),
                    }
                }

                div {
                    class: "flex flex-col gap-1",

                    label {
                        class: "text-xs font-medium text-secondary",
                        "Quantity"
                    }

                    input {
                        class: "w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-primary outline-none",
                        r#type: "number",
                        value: "{settings.read().quantity}",
                        oninput: move |e| update_quantity(e.value()),
                    }
                }
            }

            div {
                class: "flex flex-col gap-1",

                label {
                    class: "text-xs font-medium text-secondary",
                    "Currency"
                }

                input {
                    class: "w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-primary outline-none",
                    value: "{settings.read().currency}",
                    oninput: move |e| update_currency(e.value()),
                    placeholder: "USD"
                }
            }

            div {
                class: "rounded-lg border border-border bg-background p-3 flex justify-between items-center",

                span {
                    class: "text-xs text-secondary",
                    "Value per point"
                }

                span {
                    class: "text-sm font-semibold text-primary",
                    "{settings.read().currency} {(settings.read().point_value * settings.read().quantity):.2}"
                }
            }

            if !settings.read().is_valid() {
                p {
                    class: "text-xs text-loss",
                    "Please enter valid instrument settings."
                }
            }
        }
    }
}