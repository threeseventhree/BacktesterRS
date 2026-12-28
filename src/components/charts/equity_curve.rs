use dioxus::prelude::*;

use crate::services::analytics::EquityPoint;
use crate::components::charts::interactive_line_chart::{
    ChartPoint,
    InteractiveLineChart,
};

#[component]
pub fn EquityCurve(
    points: Vec<EquityPoint>,
    currency: String,
    point_value: f64,
    quantity: f64,
) -> Element {
    let chart_points: Vec<ChartPoint> = points
        .iter()
        .map(|point| ChartPoint {
            date: point.date,
            trade_number: point.trade_number,
            value: point.equity,
            percent: None,
        })
        .collect();

    rsx! {
        if chart_points.len() > 1 {
            InteractiveLineChart {
                points: chart_points,
                line_color: "#22c55e".to_string(),
                height: 300,
                currency,
                point_value,
                quantity,
                value_label: "Cumulative Equity".to_string(),
            }
        } else {
            div {
                class: "h-[300px] flex items-center justify-center text-sm text-muted",
                "Not enough data to display equity curve."
            }
        }
    }
}