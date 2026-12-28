use dioxus::prelude::*;
use dioxus_charts::LineChart;

use crate::services::analytics::DrawdownPoint;

#[component]
pub fn DrawdownCurve(points: Vec<DrawdownPoint>) -> Element {
    let values: Vec<f32> = points
        .iter()
        .map(|point| point.drawdown as f32)
        .collect();

    let step = (points.len() / 6).max(1);

    let labels: Vec<String> = points
        .iter()
        .enumerate()
        .map(|(i, point)| {
            if i % step == 0 {
                point.date.format("%b %y").to_string()
            } else {
                String::new()
            }
        })
        .collect();

    rsx! {
        div {
            class: "analytics-chart drawdown-chart w-full h-[260px]",

            if values.len() > 1 {
                LineChart {
                    width: "100%",
                    height: "260px",
                    viewbox_width: 1200,
                    viewbox_height: 260,

                    series: vec![values],
                    labels: labels,

                    show_labels: true,
                    show_dots: false,
                    show_line_labels: false,
                    show_grid: true,
                    show_dotted_grid: false,
                    max_ticks: 6,

                    padding_top: 15,
                    padding_bottom: 30,
                    padding_left: 75,
                    padding_right: 25,

                    line_width: "0.5%",
                    class_line_path: "drawdown-line",
                    class_grid_label: "chart-axis-label",
                    class_grid_line: "chart-grid-line",
                }
            } else {
                div {
                    class: "h-full flex items-center justify-center text-sm text-muted",
                    "Not enough data to display drawdown."
                }
            }
        }
    }
}