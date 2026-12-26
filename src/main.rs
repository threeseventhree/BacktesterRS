use dioxus::prelude::*;
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod components;
use crate::components::sidebar::Sidebar;

fn main() { dioxus::launch(App); }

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






