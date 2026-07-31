use dioxus::prelude::*;

use crate::components::KillCounterCalculator;

#[component]
pub fn KillCounter() -> Element {
    rsx! {
        KillCounterCalculator {}
    }
}
