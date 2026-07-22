use dioxus::prelude::*;

use crate::components::DropCalculator;

#[component]
pub fn DropChance() -> Element {
    rsx! {
        DropCalculator {}
    }
}
