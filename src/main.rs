use dioxus::prelude::*;
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod components;
use crate::components::sidebar::Sidebar;

mod models;

mod services;

use std::fs::File;
use std::io::BufReader;

use crate::services::csv_import::import_csv;

fn test_import() {
    let file = File::open("data.csv").unwrap();
    let reader = BufReader::new(file);

    match import_csv(reader) {
        Ok(rows) => {
            println!("Imported {} days", rows.len());

            for row in rows {
                println!(
                    "{}: {} trades",
                    row.date,
                    row.trades.len()
                );
            }
        }

        Err(error) => {
            println!("Import failed: {}", error);
        }
    }
}

fn main() { test_import(); dioxus::launch(App); }

#[component]
pub fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Main {  }
    }
}

#[component]
fn Main() -> Element {
    rsx! {
        div {
            class: "w-full min-h-screen flex flex-row bg-background",
            Sidebar {  }
            Dashboard {  }
        }
    }
}

#[component]
fn Dashboard() -> Element {
    rsx! {
        div {
            class: "w-full h-full flex justify-center items-center",
        }
    }
}






