use dioxus::prelude::*;
use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq)]
pub struct ChartPoint {
    pub date: NaiveDate,
    pub trade_number: usize,
    pub value: f64,
    pub percent: Option<f64>,
}

#[component]
pub fn InteractiveLineChart(
    points: Vec<ChartPoint>,
    line_color: String,
    height: u32,
    currency: String,
    point_value: f64,
    quantity: f64,
    value_label: String,
) -> Element {
    let mut hovered = use_signal(|| None::<usize>);

    let width = 1200.0;
    let top = 20.0;
    let bottom = height as f64 - 40.0;
    let left = 85.0;
    let right = width - 20.0;

    let plot_width = right - left;
    let plot_height = bottom - top;

    let min_value = points
        .iter()
        .map(|p| p.value)
        .fold(0.0_f64, f64::min);

    let max_value = points
        .iter()
        .map(|p| p.value)
        .fold(0.0_f64, f64::max);

    let range = (max_value - min_value).max(1.0);

    let coordinates: Vec<(f64, f64)> = points
        .iter()
        .enumerate()
        .map(|(i, point)| {
            let x = if points.len() > 1 {
                left + (i as f64 / (points.len() - 1) as f64) * plot_width
            } else {
                left
            };

            let y = top + ((max_value - point.value) / range) * plot_height;

            (x, y)
        })
        .collect();

    let path = coordinates
        .iter()
        .map(|(x, y)| format!("{x:.2},{y:.2}"))
        .collect::<Vec<_>>()
        .join(" ");

    let date_step = ((points.len() - 1) / 5).max(1);

    let hovered_index = hovered();

    if points.is_empty() {
        return rsx! {
            div {
                class: "h-full flex items-center justify-center text-sm text-muted",
                "No chart data available."
            }
        };
    }

    rsx! {
        div {
            class: "relative w-full",
            style: "height: {height}px;",

            svg {
                view_box: "0 0 1200 {height}",
                width: "100%",
                height: "100%",
                preserve_aspect_ratio: "none",

                for tick in 0..=4 {
                    {
                        let value = max_value - range * tick as f64 / 4.0;
                        let y = top + plot_height * tick as f64 / 4.0;

                        rsx! {
                            line {
                                x1: "{left}",
                                y1: "{y}",
                                x2: "{right}",
                                y2: "{y}",
                                stroke: "#292929",
                                stroke_width: "1",
                                stroke_dasharray: "4 4",
                            }

                            text {
                                x: "{left - 12.0}",
                                y: "{y + 4.0}",
                                text_anchor: "end",
                                fill: "#a1a1aa",
                                font_size: "12",
                                "{value:.1}"
                            }
                        }
                    }
                }

                for i in (0..points.len()).step_by(date_step) {
                    {
                        let x = coordinates[i].0;
                        let date = points[i].date.format("%b %y").to_string();

                        rsx! {
                            text {
                                x: "{x}",
                                y: "{height as f64 - 10.0}",
                                text_anchor: "middle",
                                fill: "#a1a1aa",
                                font_size: "11",
                                "{date}"
                            }
                        }
                    }
                }

                polyline {
                    points: "{path}",
                    fill: "none",
                    stroke: "{line_color}",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                for (i, (x, y)) in coordinates.iter().enumerate() {
                    circle {
                        cx: "{x}",
                        cy: "{y}",
                        r: "7",
                        fill: "transparent",
                        stroke: "transparent",

                        onmouseenter: move |_| hovered.set(Some(i)),
                        onmouseleave: move |_| hovered.set(None),
                    }
                }

                if let Some(index) = hovered_index {
                    if let Some((x, y)) = coordinates.get(index) {
                        circle {
                            cx: "{x}",
                            cy: "{y}",
                            r: "5",
                            fill: "{line_color}",
                            stroke: "#ffffff",
                            stroke_width: "2",
                        }

                        line {
                            x1: "{x}",
                            y1: "{top}",
                            x2: "{x}",
                            y2: "{bottom}",
                            stroke: "#777777",
                            stroke_dasharray: "4 4",
                        }
                    }
                }
            }

            if let Some(index) = hovered_index {
                if let Some(point) = points.get(index) {
                    {
                        let (x, y) = coordinates[index];

                        let left_percent = x / width * 100.0;
                        let top_percent = y / height as f64 * 100.0;

                        let monetary_value =
                            point.value * point_value * quantity;

                        rsx! {
                            div {
                                class: "absolute z-20 pointer-events-none min-w-48 rounded-lg border border-border bg-surface p-3 shadow-xl",
                                style: "left: {left_percent}%; top: {top_percent}%; transform: translate(-50%, -110%);",

                                span {
                                    class: "block text-xs text-secondary mb-2",
                                    "{point.date.format(\"%d %B %Y\")}"
                                }

                                span {
                                    class: "block text-sm font-semibold text-primary",
                                    "{value_label}"
                                }

                                span {
                                    class: "block text-lg font-bold text-primary tabular-nums",
                                    "{point.value:+.2} pts"
                                }

                                div {
                                    class: "border-t border-border my-2"
                                }

                                div {
                                    class: "flex justify-between gap-4 text-xs",
                                    span { class: "text-secondary", "Trade" }
                                    span { class: "text-primary", "#{point.trade_number}" }
                                }

                                div {
                                    class: "flex justify-between gap-4 text-xs mt-1",
                                    span { class: "text-secondary", "Monetary value" }
                                    span { class: "text-primary font-semibold", "{currency} {monetary_value:+.2}" }
                                }

                                if let Some(percent) = point.percent {
                                    div {
                                        class: "flex justify-between gap-4 text-xs mt-1",
                                        span { class: "text-secondary", "Drawdown %" }
                                        span { class: "text-primary", "{percent:.2}%" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}