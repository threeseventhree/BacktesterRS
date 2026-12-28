use dioxus::prelude::*;
use dioxus_charts::LineChart;

use crate::services::analytics::EquityPoint;

#[component]
pub fn EquityCurve(points: Vec<EquityPoint>) -> Element {
    let values: Vec<f32> = points
        .iter()
        .map(|point| point.equity as f32)
        .collect();

    // Display approximately 6 date labels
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
            class: "analytics-chart equity-chart w-full h-[300px]",

            if values.len() > 1 {
                LineChart {
                    width: "100%",
                    height: "300px",
                    viewbox_width: 1200,
                    viewbox_height: 300,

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
                    class_line_path: "equity-line",
                    class_grid_label: "chart-axis-label",
                    class_grid_line: "chart-grid-line",
                }
            } else {
                div {
                    class: "h-full flex items-center justify-center text-sm text-muted",
                    "Not enough data to display equity curve."
                }
            }
        }
    }
}