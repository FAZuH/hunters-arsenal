use dioxus::prelude::*;

use crate::components::PoissonCalculator;

#[component]
pub fn DropDistribution() -> Element {
    rsx! {
        PoissonCalculator {}
    }
}
