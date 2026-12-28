use dioxus::prelude::*;

use crate::services::analytics::DrawdownPoint;
use crate::components::charts::interactive_line_chart::{
    ChartPoint,
    InteractiveLineChart,
};

#[component]
pub fn DrawdownCurve(
    points: Vec<DrawdownPoint>,
    currency: String,
    point_value: f64,
    quantity: f64,
) -> Element {
    let chart_points: Vec<ChartPoint> = points
        .iter()
        .map(|point| ChartPoint {
            date: point.date,
            trade_number: point.trade_number,
            value: point.drawdown,
            percent: point.drawdown_percent,
        })
        .collect();

    rsx! {
        if chart_points.len() > 1 {
            InteractiveLineChart {
                points: chart_points,
                line_color: "#ef4444".to_string(),
                height: 260,
                currency,
                point_value,
                quantity,
                value_label: "Drawdown".to_string(),
            }
        } else {
            div {
                class: "h-[260px] flex items-center justify-center text-sm text-muted",
                "Not enough data to display drawdown."
            }
        }
    }
}