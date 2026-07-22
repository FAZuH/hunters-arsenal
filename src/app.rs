use dioxus::prelude::*;
use dioxus_router::components::Router;

use crate::route::Route;

#[component]
pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
