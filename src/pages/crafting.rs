use dioxus::prelude::*;

use crate::components::CraftingCalculator;

#[component]
pub fn Crafting() -> Element {
    rsx! {
        CraftingCalculator {}
    }
}
