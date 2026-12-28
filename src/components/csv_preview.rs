use dioxus::prelude::*;
use dioxus_icons::lucide::X;

use crate::models::table::Row;
use crate::models::trade::Outcome;

#[component]
pub fn CsvPreview(rows: Vec<Row>, on_confirm: EventHandler<Vec<Row>>, on_cancel: EventHandler<()>) -> Element {
    let total_days = rows.len();
    let total_trades: usize = rows
        .iter()
        .map(|row| row.trades.len())
        .sum();
    rsx! {
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm",
            div {
                class: "w-full max-w-5xl max-h-[85vh] mx-4 flex flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-2xl",
                div {
                    class: "flex items-start justify-between",
                    div {
                        class: "flex flex-col gap-1",
                        h1 {
                            class: "text-lg font-semibold text-primary",
                            "Import Preview"
                        }

                        p {
                            class: "text-sm text-secondary",
                            "Review your trading data before importing."
                        }
                    }

                    button {
                        class: "rounded-lg p-2 text-muted hover:bg-surface-hover hover:text-primary transition-colors",
                        onclick: move |_| on_cancel.call(()),
                        X { size: 18 }
                    }
                }

                div {
                    class: "flex gap-3",
                    div {
                        class: "flex-1 rounded-lg border border-border bg-background p-3",
                        p {
                            class: "text-xs text-muted",
                            "Trading Days"
                        }
                        p {
                            class: "text-xl font-semibold text-primary",
                            "{total_days}"
                        }
                    }

                    div {
                        class: "flex-1 rounded-lg border border-border bg-background p-3",
                        p {
                            class: "text-xs text-muted",
                            "Total Trades"
                        }
                        p {
                            class: "text-xl font-semibold text-primary",
                            "{total_trades}"
                        }
                    }
                }

                div {
                    class: "flex-1 min-h-0 overflow-auto rounded-lg border border-border",
                    div {
                        class: "min-w-[650px]",
                        div {
                            class: "sticky top-0 z-10 grid grid-cols-[1.5fr_0.8fr_1fr_1fr_1fr] gap-2 border-b border-border bg-surface-hover px-4 py-3",
                            for header in ["DATE", "TRADES", "OUTCOME", "PTS REWARD", "PTS RISK"] {
                                span {
                                    class: "text-xs font-semibold tracking-wide text-secondary",
                                    "{header}"
                                }
                            }
                        }

                        for row in rows.iter() {
                            if row.trades.is_empty() {
                                div {
                                    class: "grid grid-cols-[1.5fr_0.8fr_1fr_1fr_1fr] gap-2 border-b border-border/50 px-4 py-3 hover:bg-surface-hover/50 transition-colors",
                                    span {
                                        class: "text-sm text-primary",
                                        {row.date.format("%m-%d-%Y").to_string()}
                                    }

                                    span {
                                        class: "text-sm text-secondary",
                                        "0"
                                    }

                                    span { class: "text-sm text-muted", "—" }
                                    span { class: "text-sm text-muted", "—" }
                                    span { class: "text-sm text-muted", "—" }
                                }
                            } else {
                                for (index, trade) in row.trades.iter().enumerate() {
                                    div {
                                        key: "{trade.id}",
                                        class: "grid grid-cols-[1.5fr_0.8fr_1fr_1fr_1fr] gap-2 border-b border-border/50 px-4 py-3 hover:bg-surface-hover/50 transition-colors",
                                        span {
                                            class: "text-sm text-primary",
                                            if index == 0 {
                                                {row.date.format("%m-%d-%Y").to_string()}
                                            }
                                        }

                                        span {
                                            class: "text-sm text-secondary",
                                            if index == 0 {
                                                "{row.trades.len()}"
                                            }
                                        }

                                        span {
                                            class: match &trade.outcome {
                                                Outcome::Win => "text-xs font-semibold text-profit",
                                                Outcome::Loss => "text-xs font-semibold text-loss",
                                            },
                                            match &trade.outcome {
                                                Outcome::Win => "WIN",
                                                Outcome::Loss => "LOSS",
                                            }
                                        }

                                        span {
                                            class: "text-sm text-primary tabular-nums",
                                            "{trade.pts_reward}"
                                        }

                                        span {
                                            class: "text-sm text-secondary tabular-nums",
                                            "{trade.pts_risk}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                div {
                    class: "flex items-center justify-between border-t border-border pt-4",
                    p {
                        class: "text-xs text-muted",
                        "Review your data before proceeding."
                    }

                    div {
                        class: "flex gap-2",
                        button {
                            class: "rounded-lg px-4 py-2 text-sm font-medium text-secondary hover:bg-surface-hover hover:text-primary transition-colors",
                            onclick: move |_| on_cancel.call(()),
                            "Cancel"
                        }

                        button {
                            class: "rounded-lg border border-border bg-surface-hover px-4 py-2 text-sm font-medium text-primary hover:bg-surface-active transition-colors",
                            onclick: move |_| on_confirm.call(rows.clone()),
                            "Confirm Import"
                        }
                    }
                }
            }
        }
    }
}