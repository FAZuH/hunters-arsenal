use dioxus::prelude::*;

use crate::components::ConfidenceCalculator;

#[component]
pub fn Confidence() -> Element {
    rsx! {
        ConfidenceCalculator {}
    }
}
